# Olaz

> **Olaz** is the renamed **GPUI** build of the Zalo desktop client formerly known as `tilde` / `ctdozlite`. The Cargo package, binary (`olaz`), library crate and user data folder (`olaz`) were renamed. Legacy internal identifiers (`ctdozlite` session-vault/keychain names, updater GitHub URLs, legacy `egui` copy and packaging files) intentionally keep the old name.

A native **Rust** Zalo desktop client (`GPUI` + `ratatui`; the older `egui` GUI remains available via `--gui-egui`) that talks directly to the Zalo Web/PC HTTP API and WebSocket — **no Electron, no Chromium, no Node.js**.

- **Source:** [github.com/bananasoftware01/olaz](https://github.com/bananasoftware01/olaz)
- **Upstream project docs / releases:** [Website](https://ctdozlite.ctdo.net/) · [GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases) · [Install guide](docs/CAI_DAT.md)

> [!CAUTION]
> **Disclaimer:** This project is for **educational and protocol-interoperability research only**, is **fully non-commercial** (no fees, no ads, no telemetry) and is **not affiliated with VNG / Zalo**. See [Legal & credits](#-legal--credits) for details and the 72-hour takedown commitment.

![Olaz GPUI interface](docs/assets/zalo-main.png)

---

## ⌨️ Native GPUI interface

By default `olaz --gui` opens the **GPUI Kit** interface: a keyboard-first "chat as an editor buffer" layout (inspired by Zed and Vim), One Dark colors, monospace text, English UI:

- **Layout:** the whole window is the conversation buffer (color-coded senders, plain text, selected line) with a floating conversation avatar at the top-right (rounded-square frame) and conversation info in the status bar. The left conversation tree sidebar and the right info panel can be toggled from the title bar (`PanelLeft` / `PanelRight` icon buttons) or with `⌘I` for the info panel.
- **Vim navigation:** `j`/`k` selects messages, `gg`/`G` jumps to top/bottom, `H`/`M`/`L` jumps to top/middle/bottom of the visible screen, `ctrl d`/`ctrl u` scrolls a half page, `i` writes a message, `r` replies to the selected line, `y` copies, `R` (or `gr`) opens the reaction panel, `p` pins, `m` mutes, `u` marks unread, `/` opens in-conversation search, `?` shows the shortcut sheet.
- **Reactions:** `R` (or `gr`) opens a floating chip panel over the selected message: 👍 ❤️ 😆 😮 😢 😠 plus ✖ remove. Navigate with `h/j/k/l` or arrows/`tab`, `Enter`/`space` toggles, `0` or the ✖ chip removes your reaction, `Esc` cancels, and chips are clickable. The hover action row on each message also has a react button.
- **Inbox triage:** new messages are detected live (unread count, title-bar inbox queue, `New message · name: preview` toast; unread rows get an accent bar/tint). Navigating (`.` / `,`, jump palette, pinned `1..9`, title-bar chips, `⌘[`/`⌘]`) never marks a conversation read. Reply/send marks read; `x` marks handled and jumps to the next unread; `s` saves for later and jumps to the next unread; `u` marks unread. Startup opens the first unread conversation when one exists; the title bar shows red `inbox N` and clickable unread conversation chips alongside the macOS traffic lights.
- **Jump palette:** `space space`, `⌘K`, or `⌘F` opens the jump palette. By default it lists **only conversations** for jumping (unread first, pinned with `1..9` numbers, later, then recent); typing filters conversations by name/preview. Typing `/` or `:` as the first character switches the palette to **command mode** (folder rows `▸ pin`, `▸ later`, `▸ messages` plus all commands), and `Backspace` on an empty query returns to the conversation list. Message-text search lives in the `▸ messages` sub-folder so typing never scans message bodies by default. In a conversation, `/` opens the command line below the status bar, `↑↓`/`ctrl n/p` cycles matches, `Enter` returns to the chat buffer, then `n`/`N` jumps between matches.
- **Compose:** `Enter` sends · `Shift+Enter` inserts a newline (configurable in Settings) · type `:ship` then `Tab` to insert an emoji · `⌘⇧R` replies to the latest message · `⌘⇧A` attaches files (native picker; the composer is focused automatically after picking) · `⌘V` pastes images/files · attachments appear as colored `#N` chips above the composer, and `Backspace`/`Delete` with an empty composer removes the last attachment · drafts save per conversation · "Export cookie JSON for zca-js" is available in the palette.
- **Status bar:** conversation info (name, type, member count, unread), optional sync indicator/errors, the active macOS input-source name, and the current user name. Vim mode text (`-- NORMAL --`, `-- INSERT --`, …) lives in the command bar below the status bar. `⌘,` Settings (theme, font size 90–130%, send key, privacy, macOS auto input-language switch), `⌘I` info panel, `⌘[` / `⌘]` previous/next conversation, `⌘R` refresh conversations, `⇧⌘S` (or palette: `Sync all messages from phone`) asks Zalo on your phone to sync everything — approve the prompt on your phone; the status bar shows a persistent `⟳ Waiting for approval on your phone…` / `⟳ Receiving messages from phone… N%` indicator. Automatic background sync on login stays silent (no spinner or toast). Palette also has `Sync group & Cloud history` for server-side group/Cloud history without a phone prompt. `⌘Q` quits.
- **Input language (macOS):** when enabled in Settings → Appearance, the app switches the system input source to Vietnamese while the composer is in INSERT mode and restores English in NORMAL/blur. The status bar shows the active input source; the toggle can be turned off if you prefer to switch manually.
- **Cookie export for `zca-js`:** `olaz --export-cookie [path]` writes a `cookie.json` (`imei`, `userAgent`, `language: "vi"`, `zpw_sek`/`zpw_enk` cookies) in the shape expected by `zca-js`'s `zalo.login`; the same action is in the palette. Treat that file as a live session token and keep it private.
- **Fonts:** the UI uses only two text sizes (`13` primary / `12` secondary), scaled by the Font size setting in Settings → Appearance.
- **Smooth caret:** the composer caret glides with a GPUI spring on a root overlay (Insert bar / Normal-Visual block) while the native textarea caret is hidden.
- **Legacy `egui` UI:** run `olaz --gui-egui` (or `--gui-egui --dev`) for advanced features not yet ported to GPUI (call history, backup import, detailed sync screens, etc.).

---

## ✨ Highlights

- **Real-time messaging & media:** 1-1 chat, groups, Cloud, reply quotes, forward, reactions, pin, recall, group polls, UTF-16 `@mention`, paste images (`Ctrl+V`/`Cmd+V`), Vietnamese sticker suggestions and inline preview for PDF/SVG/Word/Excel/PPT/CSV/archives/source files.
- **Dual pure-Rust history sync:** tries pure-Rust iOS Sync V2 first (no Wasmtime by default) and falls back to Android Sync V1 (RSA-2048 + AES-256 + LZMA2) when needed.
- **Three-tier data & multi-account storage:** per-account SQLite WAL databases (`accounts/<uin>_history.db`), separate media/cache/system usage with quick cleanup, and a configurable storage directory.
- **4-digit PIN lock & system tray:** quick lock (`Ctrl+L`), auto-lock on idle/sleep, notification content masking; system tray on Windows and Linux.
- **1-1 voice & video calls in pure Rust:** call signaling, ZRTP handshake, `cpal` + `opus` audio and H.264 RTP/RTCP video without `ZaloCall.exe`.
- **GUI + TUI + automation:** desktop `GPUI`/`egui` GUIs or terminal `ratatui` UI, Local REST/MCP server, Rhai scripts, scheduled messages and a two-way Telegram ↔ Zalo bridge.

---

## ⚡ Performance (`v0.1.4` → `v0.1.8`)

| Metric (Windows 11) | Zalo PC (Electron) | `ctdozlite` (Rust native) |
| :--- | :--- | :--- |
| **Idle RAM (Working Set)** | 1,800 – 1,975 MB | **~97 MB** *(v0.1.7 / v0.1.8; >94% saved)* |
| **Background processes** | 7 processes | **1 single process** |
| **Binary size** | ~136 MB | **~47.6 MB** *(~17.2 MB stripped)* |
| **Window startup** | 2.5 – 4.0 s | **~0.04 – 0.15 s** |
| **Runtime dependencies** | Chromium + Node.js | **Native only** (optional `ffmpeg` for video calls) |

---

## 📥 Install & quick start

Build from source (see below) or grab upstream packages from **[GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases)**.

### macOS (local build)

```bash
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin olaz
# Create a minimal Olaz.app bundle in /Applications:
#   Contents/MacOS/olaz  (release binary)
#   Contents/Info.plist  (CFBundleExecutable=olaz, CFBundleName=Olaz)
#   Contents/Resources/AppIcon.icns
codesign --force --deep --sign - /Applications/Olaz.app
```

Data lives in `~/Library/Application Support/olaz`; on first launch data is auto-migrated (copied) from the legacy `tilde` / `ctdozlite` folders in the same Application Support directory, so existing sessions/settings carry over. Session-vault keychain identifiers intentionally stay `ctdozlite`-scoped, so migrated `session.json` files still decrypt.

### Common CLI flags

| Flag | Purpose |
| :--- | :--- |
| `olaz --gui` | Open the native GPUI interface *(default)* |
| `olaz --gui-egui` | Open the legacy `egui` interface (fallback/advanced features) |
| `olaz --tui --qr` | Open the terminal UI (TUI) with a login QR code |
| `olaz --data-dir <PATH> --gui` | Use a custom folder for session, DB, media and cache |
| `olaz --export-cookie [PATH]` | Export `cookie.json` for `zca-js` automation |
| `olaz --gui --dev` | Enable the network diagnostics inspector |
| `olaz --logout` | Log out and clear the local session |

<details>
<summary><b>🛠️ Build from source (Windows / Linux / macOS)</b></summary>

Requirements: **Rust stable**, **CMake 3.15+**, a C/C++ compiler (to build bundled `libopus` & `sqlite3` statically), and `ffmpeg` on `PATH` *(optional, for video calls)*. With CMake 4.x, set `CMAKE_POLICY_VERSION_MINIMUM=3.5`.

```bash
# Linux (Ubuntu/Debian):
# sudo apt install -y build-essential cmake pkg-config libasound2-dev libxcb-render0-dev \
#   libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev zenity xclip wl-clipboard ffmpeg

git clone https://github.com/bananasoftware01/olaz.git
cd olaz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin olaz
```

On Windows PowerShell: `$env:CMAKE_POLICY_VERSION_MINIMUM="3.5"; cargo build --release --locked --bin olaz` → output `target\release\olaz.exe`.
</details>

---

## 🔒 Security & privacy

> [!CAUTION]
> - **Session protection (`SESSION_SECURITY.md`):** `session.json` (encrypted at rest since `v0.1.7` via `session_vault` — DPAPI on Windows, machine/user-bound key on macOS/Linux) contains the `zpw_sek`, `zpw_enk` and IMEI session secrets. Never send, attach to issues, or commit `session.json`, `*.db`, `app_settings.json`, `cookie.json` or `*.log` files. If leaked, immediately open Zalo on your phone (*Settings → Account & Security → Login history*) and sign out.
> - **Local-first data:** by default the app only talks directly to official Zalo servers (like `chat.zalo.me`). Chat content reaches a third party only when you explicitly enable the **AI assistant** (your chosen LLM endpoint) or the **Telegram ↔ Zalo bridge**.

---

## 📚 Documentation

| Document | Contents |
| :--- | :--- |
| [Features & limitations](docs/TINH_NANG.md) | Actual working status of each feature |
| [Install guide](docs/CAI_DAT.md) · [Usage](docs/HUONG_DAN_SU_DUNG.md) | Cross-platform install, SHA-256 verification, hotkeys & CLI flags |
| [Architecture](docs/KIEN_TRUC_HE_THONG.md) · [Protocol notes](docs/GIAO_THUC_ZALO.md) | UI/worker design, SQLite WAL, `ParamCipher v2` & `signkey` |
| [Troubleshooting](docs/KHAC_PHUC_SU_CO.md) · [Telegram bridge](docs/CAU_TELEGRAM_ZALO.md) | Common Zalo error codes & Telegram sync setup |
| [AGENTS.md](AGENTS.md) · [SESSION_SECURITY.md](SESSION_SECURITY.md) | Security rules, contribution guide & automated invariant checks |

---

## 🏆 Key contributors

| Member | GitHub | Main contributions |
| :--- | :--- | :--- |
| **TIPC1110** | [@TIPC1110](https://github.com/TIPC1110) | Core architecture, VoIP engine, `egui` shell, contacts/history, app lock, three-tier storage & releases |
| **Đỗ Trung Thành** | [@thanhdo1110](https://github.com/thanhdo1110) | Modular GUI, Atom One Dark, MCP/REST API, scheduled messages, auto-updater & 25+ issue fixes |
| **Thuong Tin** | [@thuongtin](https://github.com/thuongtin) | 10 PRs: `--data-dir`, macOS helpers, atomic session, media cache, updater, message identity & quotes |
| **Đỗ Mạnh Cường** | [@cuongdm75](https://github.com/cuongdm75) | Native download-folder picker, UI tweaks, reply quotes, forwarding & link-card preservation |
| **Trần Đức Thịnh** | [@Fin12n](https://github.com/Fin12n) | File card redesign, inline video playback, UI/UX improvements & Sync V2 protobuf decoding |
| **hoanglong149** | [@hoanglong149](https://github.com/hoanglong149) | Wasmtime Sync V2, anti-recall, CPU/RAM tuning, TUI + LLM agent & Telegram ↔ Zalo bridge |
| **Community contributors** | GitHub | Pure-Rust Sync V2 ([#274](https://github.com/ctdoteam1110/ctdozlite/pull/274)), macOS `Cmd+V`/`NSImage` ([#273](https://github.com/ctdoteam1110/ctdozlite/pull/273)), mute & `download_dir` sync ([#269](https://github.com/ctdoteam1110/ctdozlite/pull/269), [#275](https://github.com/ctdoteam1110/ctdozlite/pull/275)), 25% image zoom/notch ([#282](https://github.com/ctdoteam1110/ctdozlite/pull/282)), Linux IME, multi-account, multi-file albums, tray, Twemoji & polls |

👉 Full honor roll of **124+ contributors**: **[Contributors page](https://ctdozlite.ctdo.net/contributors.html)**.

---

## 🙏 Legal & credits

`Olaz` builds on the independent Rust implementation `ctdozlite` and thanks **VNG Corporation** and the **Zalo** team for building a messaging platform used by tens of millions of people.

- **No trademark ownership & no original code redistribution:** the entire application is independently written in Rust from static research of public installers for educational protocol-interoperability purposes. We do not own the `Zalo` trademark/logo (used only descriptively for compatibility) and do not bundle any original Zalo binaries or assets in releases.
- **Third-party test assets:** the test image set under `src/assets/ami_fat_cat/` (original artist's work) is not owned by the project and will be **removed immediately** on the owner's request. The legacy `web-bundle/` folder was removed completely from the repository.
- **72-hour response commitment:** any legitimate request from VNG Corporation, Zalo representatives or rights holders (takedown, rename, content changes) submitted via **GitHub Issues** or maintainer email will be acknowledged and acted on within **72 hours**.

## 📜 License

Distributed under the dual license **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)** for educational and systems-research purposes.
