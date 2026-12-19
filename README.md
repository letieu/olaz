# Olaz

Native **Rust** Zalo desktop client (GPUI + ratatui; legacy egui UI via `--gui-egui`). Talks directly to the Zalo Web/PC HTTP API and WebSocket — no Electron, no Chromium, no Node.js.

Olaz is the renamed GPUI build of `tilde` / `ctdozlite`: the crate, binary (`olaz`), UI brand and data folder (`olaz`) were renamed. Legacy `ctdozlite` identifiers (session-vault/keychain names, updater URLs, packaging) are kept intentionally.

> **Disclaimer:** educational and protocol-interoperability research only, non-commercial, not affiliated with VNG / Zalo. No original Zalo binaries or assets are bundled.

## Features

- **GPUI UI (default `--gui`):** keyboard-first, chat-as-buffer layout, One Dark theme, Vim-style navigation (`j/k`, `gg/G`, `H/M/L`, `ctrl d/u`, `r` reply, `y` copy, `R`/`gr` reaction panel, `p` pin, `m` mute, `u` unread, `x` handled, `s` later, `/` search, `?` shortcuts).
- **Jump palette** (`space space`, `⌘K`, `⌘F`): conversation list by default; type `/` or `:` to switch to command mode (`▸ pin`, `▸ later`, `▸ messages` + commands). `▸ messages` is the only place that scans message text.
- **Compose:** `Enter` sends, `Shift+Enter` newline, `:shortcode` + `Tab` emoji, `⇧⌘A` attach files (composer focuses automatically after picking), `⌘V` paste images/files, colored `#N` attachment chips, `Backspace` on empty text removes the last attachment, drafts saved per conversation.
- **macOS touches:** sidebar/info panel toggle buttons in the title bar, font-size setting (90–130%) in Settings → Appearance, smooth composer caret, optional auto input-language switch (Vietnamese in INSERT / English in NORMAL), `--export-cookie [path]` writes a `zca-js`-compatible `cookie.json`.
- **Legacy `egui` UI** (`--gui-egui`): advanced features not yet ported to GPUI (calls, backup import, detailed sync screens).
- **Core client:** 1-1/group/Cloud messaging, replies, reactions, pin/recall, polls, media previews, pure-Rust dual Sync V1/V2, multi-account SQLite storage, PIN lock, tray, 1-1 voice/video calls, TUI + REST/MCP + Rhai/Telegram bridge.

## Build & run

Requirements: Rust stable, CMake 3.15+ (with CMake 4.x set `CMAKE_POLICY_VERSION_MINIMUM=3.5`), a C/C++ compiler, optional `ffmpeg` for video calls.

```bash
git clone https://github.com/bananasoftware01/olaz.git
cd olaz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin olaz
```

macOS app bundle (local):

```bash
# Put target/release/olaz in Olaz.app/Contents/MacOS/olaz with a minimal Info.plist
# (CFBundleExecutable=olaz, CFBundleName=Olaz) plus AppIcon.icns, then:
codesign --force --deep --sign - /Applications/Olaz.app
```

Data lives in `~/Library/Application Support/olaz` on macOS (`~/.local/share/olaz` on Linux). Existing `tilde` / `ctdozlite` data is copied automatically on first launch; the `ctdozlite` keychain identifiers are unchanged so saved sessions still decrypt.

## CLI flags

| Flag | Purpose |
| :--- | :--- |
| `olaz --gui` | Open the GPUI interface *(default)* |
| `olaz --gui-egui` | Open the legacy egui interface |
| `olaz --tui --qr` | Terminal UI with login QR |
| `olaz --data-dir <PATH>` | Custom data directory |
| `olaz --export-cookie [PATH]` | Write `cookie.json` for `zca-js` |
| `olaz --logout` | Log out and clear local session |

## Security

Never share or commit `session.json`, `*.db`, `app_settings.json`, `cookie.json` or `*.log`. If a session leaks, sign out from Zalo on your phone (*Settings → Account & Security → Login history*). By default the app only talks to official Zalo servers; chat content goes to third parties only if you enable the AI assistant or Telegram bridge.

## Legal & license

Not affiliated with VNG/Zalo; `Zalo` is used descriptively only. Takedown/rename requests via GitHub Issues or maintainer email are handled within 72 hours. Test assets in `src/assets/ami_fat_cat/` belong to their original artist and will be removed on request.

Dual-licensed under **MIT OR Apache-2.0** for educational and systems-research purposes.
