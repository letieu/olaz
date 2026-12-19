# Olaz — Architecture

A native Rust desktop client for Zalo (GPUI frontend, no Electron/Chromium/Node).
This document maps the current codebase so you can find things fast. For the
short rules every change must obey, see `AGENTS.md`; for GPUI-specific
invariants, see `src/gui/gpui_ui/AGENTS.md`.

## One-paragraph summary

Single binary (`olaz`). `main` restores the encrypted session, takes the
single-instance lock, then launches the **GPUI** frontend. All network and
disk work happens on a background Tokio worker thread (`zalo-worker`) that
talks to Zalo's HTTP/WebSocket APIs. The UI and the worker communicate over
two channels: `WorkerCmd` (UI → worker) and `GuiEvent` (worker → UI). There
is exactly one GUI — GPUI, keyboard-first (Vim-style). Everything else
(legacy egui shell, TUI, calls, agent/MCP/API modes, Telegram bridge,
backup/print/updater, LLM) has been removed; if you are looking for those,
they no longer exist in this tree.

## Runtime diagram

```
main ──► single_instance lock ──► data_dir::initialize() ──► Session::new()
                                                              │ load_from_file("session.json")
                                                              ▼
                                                     gui::gpui_ui::run()
                                                              │
        ┌─────────────────────────────────────────────────────┘
        ▼
  GPUI frontend (main thread)                    Worker thread "zalo-worker"
  gpui_ui/mod.rs  ── WorkerCmd (mpsc) ─────────►  gui/worker.rs (Tokio runtime)
  render*.rs, vim.rs            ◄── GuiEvent ───  chat / sync / store / session
        │                                                    │
        │                                                    ├─► Zalo HTTP API (Session)
        │                                                    ├─► zpw WebSocket (socket.rs)
        │                                                    └─► Sync V2 wasm host (zproto_host.rs)
        ▼                                                    ▼
  SQLite store (store.rs) ◄────────────────────  history_sync / sync_proto
  per-account DBs under the data dir
```

Channels:

| Direction | Type | Defined in | Sent from |
| :--- | :--- | :--- | :--- |
| UI → worker | `WorkerCmd` (~21 variants) | `src/gui/worker.rs` | `ZaloGpuiApp::send_cmd()` in `gpui_ui/mod.rs`, via the `WORKER_TX` static |
| Worker → UI | `GuiEvent` | `src/gui.rs` | worker handlers, via `GuiTx` (cloneable sender wrapper) |

`GuiTx` used to drag an `egui::Context` through every signature for repaint
wake-ups; it is now a plain sender plus a no-op `WakeContext` threaded
through worker signatures. GPUI wakes itself by draining the `GuiEvent`
channel from its own forwarder thread — do not reintroduce egui types.

## Startup sequence (`src/main.rs`)

1. Parse flags (`--gui` default, `--logout`, `--print-data-dir`, `--export-cookie`,
   `--data-dir`, `--proxy`, `--dev/-v`, `--dump`, `--offline`).
2. `data_dir::initialize()` — resolves/creates the data dir, migrates legacy
   Linux cwd storage, `set_current_dir()` into it (later code uses relative paths).
3. Single-instance lock (`single_instance::acquire`): a second launch notifies
   the running instance (`UiEvent::Show`) and exits; `--logout` alone probes
   the lock, then deletes `session.json`/`threads_cache.json` and exits.
4. `Session::new()` + `load_from_file("session.json")` (vault-decrypted).
5. `gui::gpui_ui::run(session, dev_mode, instance_guard)` — always the GPUI path.

There is no terminal login path anymore: QR/password login happens on the
GPUI login screen (`WorkerCmd::RequestQr` / `LoginPassword`).

## Module map

### Entry, config, process

| File | Owns |
| :--- | :--- |
| `src/main.rs` | Flag parsing, startup sequence above, `--export-cookie`, logout |
| `src/lib.rs` | Module declarations only |
| `src/data_dir.rs` (+ `windows.rs`) | Data-dir resolution per platform, `--data-dir` validation, storage-root setting, port/env helpers |
| `src/account_manager.rs` | Active-account switching, account snapshots, credential wipe (`wipe_all_saved_session_credentials_in`) |
| `src/single_instance.rs` | `olaz.lock`/`olaz.sock` single-instance guard + show-listener socket |
| `src/logger.rs` | Dev/production log gating, per-topic log files, `log_error` |
| `src/clock.rs` | Timestamp normalization, local-time formatting |
| `src/storage_manager.rs` | Download/storage root resolution + probes used by worker and settings |
| `src/background_accounts.rs` | Passive sockets for inactive accounts so they still notify |

### Session, auth, crypto

The Zalo protocol core. Treat the cipher/signing files as frozen unless you
have capture evidence (see guardrails in `AGENTS.md`).

| File | Owns |
| :--- | :--- |
| `src/session.rs` | `Session` (HTTP client, domains, common params, login state, proxy, privacy blockers), `official_imei()` |
| `src/session_vault.rs` | Encrypted-at-rest `session.json` envelope (keychain/DPAPI/machine KEK, HKDF) |
| `src/login.rs` | Password/QR login flows, server-info, session-status checks |
| `src/qr.rs` | QR login state machine + rendering data |
| `src/crypto.rs`, `src/param_cipher.rs`, `src/sync_v2_crypto.rs` | AES/ChaCha/RSA helpers, request param signing, Sync V2 crypto |
| `src/endpoints.rs` | **Single source of truth for Zalo hosts** (enforced by invariant R9) |

### Protocol & sync

| File | Owns |
| :--- | :--- |
| `src/chat.rs` (~16k lines) | Chat domain API: send/receive/forward/react/recall, WS payload extractors (mute, typing/seen, archived-chat, sync controls), thread cache, poll **display** parsing entry points. The largest file — search by function name. |
| `src/history_sync.rs` | Phone-history sync orchestration (Sync V1 + Sync V2 batch import), progress reporting |
| `src/sync_proto.rs` | Sync V1/V2 wire-format decoding into chat messages |
| `src/zproto_host.rs` | Hosts the borrowed Zalo PC `zproto` WASM module (via `wasmtime`) for Sync V2; wasm lookup order: `OLAZ_ZPROTO_WASM` env → app bundle resources → installed Zalo PC → data dir → `scripts/assets/` dev copy |
| `src/socket.rs` | `zpw_ws` WebSocket connection/reconnect used by the worker's realtime loop |
| `src/sync_state.rs` | Sync progress snapshots + failure-reason types surfaced in the UI |

Realtime flow: `socket.rs` delivers WS frames → worker dispatch in
`worker.rs` (`extract_*_controls` in `chat.rs`) → `GuiEvent::ThreadsUpdated`
etc. → GPUI merges into its thread list. Sync V2 batch downloads run through
`history_sync::import_sync_v2_messages_inner` in spawned tasks.

### Storage

| File | Owns |
| :--- | :--- |
| `src/store.rs` | SQLite (`rusqlite`, bundled) `MessageStore`; schema v9 (`threads`, `messages`, `drafts`, `saved_items`, `message_reminders`, `message_edits`, `group_notes`, board/pin tables…). Per-account DB files under `accounts/`. Canonical group-id boundary: bare numeric ids (see `group_wire_id`, invariant R12) |
| `src/media_resources.rs` | Media download/concurrency bookkeeping + LRU used by the worker |

On-disk layout (under the data dir): `session.json` (vault-encrypted),
`app_settings.json` (serde `AppSettings`), `accounts/<uin>.json` snapshots,
`accounts/<uin>_history.db` (+ `-wal`/`-shm`), `accounts/<uin>_threads.json`,
media caches. Full paths resolve through `data_dir`/`storage_manager` —
never hardcode.

### Domain model & helpers

| File | Owns |
| :--- | :--- |
| `src/message_model.rs` | `ChatMessage`/`Thread` kinds, wire refs, `InlineMdRun` support types |
| `src/reactions.rs` | Reaction parsing/aggregation |
| `src/unread.rs` | Unread counts, clear-unread events, mute normalization |
| `src/message_navigation.rs` | Exact quoted-message lookup (`unique_reference_index`, `message_reply_reference`) — replies must resolve unambiguously |
| `src/location.rs` | Location message parsing, coords validation, map tile fetching |
| `src/doc_preview.rs` | Document message previews (pdf/office via `pdf-extract`, `calamine`, `zip`, `hayro`/`resvg`) |
| `src/audio.rs` | **Playback only**: `VoicePlaybackHandle` (ffmpeg-decode → cpal output, seek/speed) |
| `src/ffmpeg.rs` | Locating the external `ffmpeg` binary + bounded pipe transcode (video thumbnails, voice decode) |
| `src/clipboard_dib.rs` | Windows clipboard DIB validation/decoding for image paste |
| `src/os_notify.rs` | OS desktop notifications |
| `src/gui/theme.rs` | Reaction emoji metadata only (`REACTION_LIST`, `emoji_to_tex_key`) |

### GUI (`src/gui.rs`, `src/gui/`)

| File | Owns |
| :--- | :--- |
| `src/gui.rs` | Shared GUI plumbing: `GuiEvent` enum, `GuiTx`, `WakeContext`, `AppSettings` (load/save, defaults), `RgbaImage`/`Vec2`/`Pos2`/`Rect` value types, QR blur, sticker-fetch queueing helpers, sync-status formatting |
| `src/gui/worker.rs` (~5.5k lines) | The background worker: `WorkerCmd` enum + match handlers, Tokio runtime spawn (`spawn_session_worker`), WS realtime loop, HTTP poll fallback, account switching, settings writer thread, media download/prefetch. GPUI-only command set — if GPUI doesn't send it, it shouldn't be here |
| `src/gui/messages.rs` | Pure parsing/layout helpers shared with GPUI: inline-markdown runs, OA-card parsing, photo/video sizing, cover-UV math, clipboard image readback. (The egui `render_*` functions that used to live here are gone.) |
| `src/gui/attachments.rs` | Attachment queue types + native file/folder pickers + clipboard file lists used by `WorkerCmd::PickAttachments` |
| `src/gui/gpui_ui/mod.rs` (~5k lines) | GPUI app: state (`ZaloGpuiApp`), event/command handling, key handling dispatch, settings, login screens |
| `src/gui/gpui_ui/render.rs` + `render/chat.rs` + `render/overlays.rs` | GPUI rendering: sidebar/chat bubbles/composer, popovers/palette/settings overlays |
| `src/gui/gpui_ui/vim.rs` | Vim-style key model (`j/k`, `gg/G`, `H/M/L`, `ctrl-d/u`, search, jump palette…) |
| `src/gui/gpui_ui/theme.rs` | GPUI colors/fonts (One Dark) |
| `src/gui/gpui_ui/AGENTS.md` | **Read before touching GPUI**: key model, buffer/child-index invariants, known gaps |

## Two flows to know by heart

**Sending a message:** keypress in composer (`gpui_ui/mod.rs`/`vim.rs`) →
`WorkerCmd::SendMessage` → worker handler → `chat::send_message_with_client_id`
(optimistic `client_message_id`) → HTTP via `Session` → encrypt/sign →
server ack → `GuiEvent::MessageSent` → GPUI merges the server copy into the
thread (see `merge_sent_message` in `gui.rs`). Attachments go through
`PickAttachments` → `SendAttachments`; voice *playback* is
`WorkerCmd::PlayVoice` → `audio::VoicePlaybackHandle::start_file`.

**Receiving:** `socket.rs` WS frame → worker dispatch (`chat::extract_*`)
→ persisted via `store.rs` → `GuiEvent::ThreadsUpdated` (full list snapshot
for the active account, epoch-guarded) → GPUI replaces/merges its sidebar.
History backfill is separate: `history_sync` (Sync V2 wasm path or V1
fallback) imports batches and reports progress through `sync_state`.

## Settings

`AppSettings` (`src/gui.rs`, serde, `app_settings.json`): theme/density,
per-account preferences, proxy, storage root, privacy blockers
(`block_typing`/`block_delivered`/`block_seen` → `session::set_privacy_blocker`),
hidden/muted/pinned thread lists (per-uin maps). Writes go through the
worker's settings-writer thread (`start_settings_writer`) so the UI thread
never blocks on disk.

## Build, test, verify

```bash
cargo build --locked
cargo build --release --locked --bin olaz
cargo test --locked
cargo clippy --all-targets -- -D warnings
python -B scripts/check_invariants.py   # R1–R12: panic-free GUI code, layer boundaries,
                                       # endpoints single-source, ratchets, hygiene
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build   # required on CMake 4.x
```

Tests live in `tests/` (never `#[cfg(test)]` in `src/`), use `:memory:`
SQLite, temp dirs, and fake `HOME`s — zero live network, zero real
`session.json`. GPUI logic checks: `cargo test --locked --test gpui_ui_logic`.
Known pre-existing failures: two `data_directory_cli` cases are
environment-sensitive (empty stderr when `HOME`/cwd are stripped in some
sandbox setups); they fail on a clean tree too — check before blaming your change.

## Adding a feature (checklist)

1. **UI first**: state + rendering in `gpui_ui/mod.rs` / `render*.rs`,
   keys in `vim.rs` if keyboard-driven.
2. **Command**: add a `WorkerCmd` variant + handler arm in `worker.rs`
   (keep handlers thin — delegate to `chat.rs`/`store.rs`).
3. **Async result**: add a `GuiEvent` variant in `gui.rs` and handle it in
   `gpui_ui/mod.rs`. Carry `account` + `epoch` in events that can race
   account switching.
4. **Domain logic** goes in `chat.rs`/`store.rs`/`history_sync.rs`, never in
   render code. New Zalo hosts go in `endpoints.rs` only.
5. **Tests** in `tests/<area>_regressions.rs`, offline only.
6. Run `scripts/check_invariants.py` + clippy; keep `.unwrap()`/`.expect()`
   out of GUI code (R1/R2).

## Guardrails (from `AGENTS.md`, abridged)

- Rust comments/logs in English; user-facing strings in Vietnamese —
  except `src/gui/gpui_ui/`, which is English by request.
- Never log or commit `session.json`, `*.db`, cookies, `zpw_sek`, `zpw_enk`, IMEI.
- Don't alter cipher/signing flows without capture evidence.
- Never drive the live app with automated keystrokes or send test messages.
- No `git commit`/`git push` without explicit approval.
