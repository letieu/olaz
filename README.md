# Olaz

> Giao diện GPUI mới mang tên **Olaz**. Package, binary (`olaz`), lib crate và thư mục dữ liệu (`olaz`) đã đổi tên; một số định danh nội bộ (session vault/keychain, URL updater, UI `egui` cũ, packaging) vẫn giữ `ctdozlite`. Dữ liệu phiên cũ trong thư mục `ctdozlite` không được tự động chuyển sang — hãy đăng nhập lại hoặc sao chép thủ công nếu cần.

**[Tiếng Việt](README.md)** · **[English](docs/i18n/README_EN.md)** · **[한국어](docs/i18n/README_KO.md)** · **[日本語](docs/i18n/README_JA.md)** · **[简体中文](docs/i18n/README_ZH.md)**

[![Website](https://img.shields.io/badge/website-ctdozlite.ctdo.net-0068FF.svg)](https://ctdozlite.ctdo.net/)
[![Release](https://img.shields.io/github/v/release/ctdoteam1110/ctdozlite?label=release)](https://github.com/ctdoteam1110/ctdozlite/releases)
[![CI & Release](https://github.com/ctdoteam1110/ctdozlite/actions/workflows/ci-release.yml/badge.svg)](https://github.com/ctdoteam1110/ctdozlite/actions/workflows/ci-release.yml)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue.svg)](https://github.com/ctdoteam1110/ctdozlite/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

Client Zalo Desktop thuần **Rust** (`GPUI` + `ratatui`, giao diện `egui` cũ vẫn dùng được qua `--gui-egui`), kết nối trực tiếp API & WebSocket của Zalo Web/PC — **không Electron, không Chromium, không Node.js**.

- **Tải nhanh:** [Website](https://ctdozlite.ctdo.net/) · [GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases) · [Hướng dẫn cài đặt](docs/CAI_DAT.md)
- **Tra cứu trước khi mở Issue:** [Tính năng & giới hạn](docs/TINH_NANG.md) · [Lỗi đã biết](docs/DA_BIET.md) · [Xử lý sự cố](docs/KHAC_PHUC_SU_CO.md)

![Cảnh báo miễn trừ trách nhiệm & sở hữu trí tuệ](docs/assets/warning-vi.svg)

> [!CAUTION]
> **Miễn trừ trách nhiệm:** Dự án chỉ phục vụ học tập & nghiên cứu tương thích giao thức (*Educational & Interoperability Research Only*), **hoàn toàn phi thương mại** (không thu phí, không quảng cáo, không thu thập dữ liệu) và **không liên kết với VNG / Zalo**. Chi tiết pháp lý & cam kết gỡ bỏ trong 72h xem tại mục [Pháp lý & Ghi công](#-pháp-lý--ghi-công).

![Giao diện ctdozlite Native trên Windows](docs/assets/demo-windows.png)

---

## ⌨️ Native GPUI interface (new)

By default `ctdozlite --gui` opens the **GPUI Kit** interface: a keyboard-first "chat as an editor buffer" layout (inspired by Zed and Vim), One Dark colors, monospace text, English UI:

- **Single-buffer layout (no explorer pane):** the whole window is the conversation buffer — color-coded senders, plain text, selected line — with a floating conversation avatar at the top-right and conversation info in the status bar. No left file-tree/sidebar: switch conversations with the jump palette (`space space` / `⌘K` / `⌘F`, pinned conversations live in the palette’s `pin` folder and are numbered `1..9`), `⌘[` / `⌘]`, or `1..9`. `ctrl o` / `ctrl i` walk the jump history.
- **Vim navigation:** `j`/`k` (or `.` next / `,` previous) selects messages, `gg`/`G` jumps to top/bottom, `H`/`M`/`L` jumps to top/middle/bottom of the visible screen, `ctrl d`/`ctrl u` scrolls a half page, `i` writes a message, `r` replies to the selected line, `y` copies, `p` pins, `m` mutes, `u` marks unread.
- **Inbox triage flow:** new messages are detected live (unread count, title-bar inbox queue and a `New message · name: preview` toast update; unread rows get an accent bar/tint) and processed one conversation at a time. Navigating (`.` / `,`, jump palette, pinned `1..9`, title-bar chips, `⌘[`/`⌘]`) never changes read state — you decide explicitly: reply/send marks the conversation read; `x` marks the current conversation handled (read) and jumps to the next unread; `s` keeps it for later (unread) and jumps to the next unread; `u` marks unread. Startup opens the first unread when one exists; the window title bar row shows red `inbox N` plus clickable unread conversation chips with avatars and red counts, on the same row as the macOS traffic lights.
- **Jump anywhere:** `space space`, `⌘K`, or `⌘F` opens the jump palette: with an empty query it lists unread conversations first (red unread badge + latest preview), then a `▸ pin` folder (select to see pinned conversations; `Esc` returns), then recent conversations and commands; typing searches conversations (including pinned), messages (accent-insensitive), and commands; there is no separate filter/scope — use `/` in the palette to search, `.` / `,` for the unread queue, or type to jump; `/` in a conversation opens a command line below the status bar (`/keyword`) that searches that conversation and highlights every match inline. In the command line type `/keyword`, use `↑↓` / `ctrl n/p` to cycle matches, `Enter` to return to the chat buffer, then `n` / `N` for next / previous match, `Esc` to cancel. `:` opens command mode; `?` or `⌘/` shows the shortcut sheet. Global palette navigation uses `↑↓` / `ctrl n/p`, `Enter`, `Esc`.
- **Compose:** `Enter` sends · `Shift+Enter` inserts a newline (configurable in Settings), type `:ship` then `Tab` to insert an emoji, `⌘⇧R` replies to the latest message, `⌘⇧A` attaches files, double-click a message to reply, drafts save per conversation.
- **Status bar:** conversation info (name, type, member count, unread), optional sync indicator/errors, and the current user name on the right — no mode badge; the title bar shows only `Olaz`. Vim-style mode text (`-- NORMAL --`, `-- INSERT --`, …) lives in the command line below the status bar, like Vim default (not lualine). `⌘,` Settings (Light/Dark/System, send key, privacy), `⌘I` info panel, `⌘[` / `⌘]` previous/next conversation, `⌘R` refresh conversations, `⇧⌘S` (or palette: `Sync all messages from phone`) asks Zalo on your phone to sync everything — approve the prompt on your phone; while running the status bar shows a persistent `⟳ Waiting for approval on your phone…` / `⟳ Receiving messages from phone… N%` indicator. Palette also has `Sync group & Cloud history` for server-side group/Cloud history without phone approval. `⌘Q` quit. Opening a conversation loads history automatically; when older messages exist above the rendered window, the top shows `older messages` to page back through them (and `load older messages` when the local history is exhausted). Phone sync and backup import remain in the legacy `--gui-egui` Settings → Sync screen.
- The legacy `egui` interface remains available for advanced features not yet ported to GPUI: run `ctdozlite --gui-egui` (or `--gui-egui --dev`).

---

## Có gì mới trong v0.1.8 & bản thử nghiệm v0.1.9-beta.2

- **Thử nghiệm ([`v0.1.9-beta.2` Pre-release](https://github.com/ctdoteam1110/ctdozlite/releases/tag/v0.1.9-beta.2)):** Hoàn thiện tính năng **tin nhắn thoại (Voice) native** (`#285` — ghi âm, gửi, thanh tiến độ/tốc độ phát và nhận diện đúng tin thoại đến), khắc phục 4 lỗi nóng trên Windows (`#301` popup khay hệ thống giữ đủ tên/nội dung/avatar, `#302` trạng thái mic người gọi, `#303` khử nháy khung đen Windows 11, `#304` đồng bộ trạng thái đã đọc theo thời gian thực), sửa zoom xem ảnh `±25%` mỗi nấc cuộn (`#282`), tiếp nối giao diện **Cài đặt** & bộ chọn **Nhãn dán & Emoji** nổi từ `v0.1.9-beta`. Xem [Changelog v0.1.9-beta.2](CHANGELOG.md#019-beta2---2026-12-16).
- **Ổn định ([`v0.1.8`](https://github.com/ctdoteam1110/ctdozlite/releases/tag/v0.1.8) — mới nhất cho mọi người dùng):**
  - **Nâng cấp toàn diện gọi thoại & gọi video (Call / Video Call):** Giải mã video nhận & PIP bằng OpenH264 native (hỗ trợ dọc tới 1080p), tối ưu truyền webcam `640×480 @ 24fps` độ trễ thấp giữ nguyên thứ tự P-frame FIFO, sửa trễ âm thanh và bổ sung đầy đủ RTCP `SR+SDES`, TWCC feedback, Audio/Video NACK retransmission, Opus FEC cùng bảo mật log ở Production Mode.
  - **In ảnh trực tiếp ngay trong ứng dụng (`#277`):** Cửa sổ in ảnh native chuyên dụng với xem trước trực tiếp (WYSIWYG), xoay/lật, 8 khổ giấy, lưới `1`–`9` ảnh, chế độ Tài liệu, lưu PNG và in trực tiếp qua Win32 GDI / CUPS `lp`.
  - **Ổn định đồng bộ & trải nghiệm khung chat sau bản beta:** Hợp nhất chuẩn mã nhóm `group_wire_id` ([#296](https://github.com/ctdoteam1110/ctdozlite/pull/296)), phục hồi WebSocket Sync V2 & chống lặp lỗi `502` ([#295](https://github.com/ctdoteam1110/ctdozlite/pull/295)), khôi phục lịch sử nhóm đã lưu sau khởi động lại ([#264](https://github.com/ctdoteam1110/ctdozlite/pull/264)), giữ yên vị trí cuộn khi gộp tin nhắn ([#270](https://github.com/ctdoteam1110/ctdozlite/pull/270)), giữ ngắt dòng trong bong bóng chat ([#292](https://github.com/ctdoteam1110/ctdozlite/pull/292)), chọn thư mục Cài đặt trên luồng nền ([#283](https://github.com/ctdoteam1110/ctdozlite/pull/283)) và gia cố QR / HTTP REST / kiểm chứng rollback trình cập nhật. Xem chi tiết tại [Changelog v0.1.8](CHANGELOG.md#018---2026-12-15).
- *Các bản phát hành trước ([`v0.1.8-beta`](CHANGELOG.md#018-beta---2026-12-12) · [`v0.1.7`](CHANGELOG.md#017---2026-12-12) · [`v0.1.6`](CHANGELOG.md#016---2026-12-08)):* Pure-Rust Phone Sync V2 ([#274](https://github.com/ctdoteam1110/ctdozlite/pull/274)), sửa dán ảnh `Cmd+V` trên macOS ([#273](https://github.com/ctdoteam1110/ctdozlite/pull/273)), đồng bộ tắt thông báo & thư mục tải về ([#269](https://github.com/ctdoteam1110/ctdozlite/pull/269), [#275](https://github.com/ctdoteam1110/ctdozlite/pull/275)), mã hóa `session_vault`, SQLite v8 đa tài khoản và trình xem trước 40+ định dạng.

## ⚡ Hiệu năng thực tế (`v0.1.4` → `v0.1.8`)

| Chỉ số (Windows 11) | Zalo PC (Electron) | `ctdozlite` (Rust Native) |
| :--- | :--- | :--- |
| **RAM khi chờ (Working Set)** | 1.800 – 1.975 MB | **~97 MB** *(v0.1.7 / v0.1.8; tiết kiệm >94%)* |
| **Số tiến trình nền** | 7 tiến trình | **1 tiến trình duy nhất** |
| **Kích thước binary** | ~136 MB | **~47,6 MB** *(~17,2 MB khi strip symbols)* |
| **Khởi động cửa sổ** | 2,5 – 4,0 giây | **~0,04 – 0,15 giây** |
| **Phụ thuộc runtime** | Chromium + Node.js | **Thuần native** (`ffmpeg` tùy chọn khi gọi video) |

---

## ✨ Tính năng nổi bật

- **Nhắn tin & Media thời gian thực:** Chat 1-1, Nhóm, Cloud của tôi, trả lời trích dẫn, chuyển tiếp, thả cảm xúc (`❤️` hover nhanh), ghim, thu hồi, bình chọn nhóm (Polls), `@mention` chuẩn UTF-16, dán ảnh `Ctrl+V` / `Cmd+V`, gợi ý sticker tiếng Việt và xem trực tiếp PDF/SVG/Word/Excel/PPT/CSV/tệp nén/mã nguồn.
- **Đồng bộ lịch sử Dual Sync thuần Rust:** Tự động thử iOS Sync V2 thuần Rust ([#274](https://github.com/ctdoteam1110/ctdozlite/pull/274), không cần Wasmtime mặc định) và chuyển sang Android Sync V1 (RSA-2048 + AES-256 + LZMA2) nếu cần.
- **Quản lý dữ liệu 3 tầng & Đa tài khoản:** Lưu trữ SQLite WAL tách biệt theo từng tài khoản (`accounts/<uin>_history.db`), phân tách dung lượng **Media / Bộ nhớ đệm / Hệ thống**, dọn dẹp nhanh và đổi thư mục lưu trữ.
- **Khóa PIN 4 số & Khay hệ thống:** Đặt PIN khóa nhanh (`Ctrl+L`), tự khóa khi máy rảnh/ngủ, ẩn nội dung thông báo; hỗ trợ System Tray trên Windows & Linux.
- **Gọi thoại & Video 1-1 thuần Rust:** Báo hiệu cuộc gọi, bắt tay ZRTP, âm thanh `cpal` + `opus` và video H.264 RTP/RTCP không cần `ZaloCall.exe`.
- **GUI + TUI + Tự động hóa:** Giao diện desktop `egui` (Dark/Light) hoặc terminal `ratatui`, tích hợp Local REST/MCP Server, kịch bản Rhai, hẹn giờ gửi tin và cầu nối 2 chiều Telegram ↔ Zalo.

---

## 📥 Cài đặt & Sử dụng nhanh

Tải gói dựng sẵn mới nhất tại **[GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases)** (xem kiểm tra SHA-256 chi tiết ở [`docs/CAI_DAT.md`](docs/CAI_DAT.md)):

| Hệ điều hành | Gói phát hành | Cách dùng |
| :--- | :--- | :--- |
| **Windows** | Bộ cài `.exe` / Portable `.exe` | Chạy bộ cài hoặc mở trực tiếp `ctdozlite.exe` |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | Mở `.dmg`, kéo `ctdozlite.app` vào `/Applications` |
| **Linux** | `.deb` (chuẩn & glibc 2.31), `.rpm`, `.AppImage`, `.tar.gz` | Cài qua `apt`/`dnf` hoặc `chmod +x` rồi chạy `.AppImage` |

### Lệnh CLI thường dùng

| Lệnh | Chức năng |
| :--- | :--- |
| `ctdozlite --gui` | Mở giao diện GPUI native *(mặc định)* |
| `ctdozlite --gui-egui` | Mở giao diện `egui` cũ (tính năng chuyên sâu/fallback) |
| `ctdozlite --tui --qr` | Mở giao diện Terminal (TUI) kèm mã QR đăng nhập |
| `ctdozlite --data-dir <PATH> --gui` | Chỉ định thư mục riêng lưu session, DB, media & cache |
| `ctdozlite --gui --dev` | Bật thêm khay chẩn đoán mạng (Dev Inspector) |
| `ctdozlite --logout` | Đăng xuất và xóa phiên lưu cục bộ |

<details>
<summary><b>🛠️ Tự biên dịch từ mã nguồn (Windows / Linux / macOS) — Nhấn để mở</b></summary>

Yêu cầu: **Rust stable**, **CMake 3.15+**, trình biên dịch C/C++ (để biên dịch tĩnh `libopus` & `sqlite3`), và `ffmpeg` trong `PATH` *(tùy chọn cho gọi video)*. Với CMake 4.x, đặt `CMAKE_POLICY_VERSION_MINIMUM=3.5`.

```bash
# Linux (Ubuntu/Debian cài phụ thuộc trước):
# sudo apt install -y build-essential cmake pkg-config libasound2-dev libxcb-render0-dev \
#   libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev zenity xclip wl-clipboard ffmpeg

git clone https://github.com/ctdoteam1110/ctdozlite.git
cd ctdozlite
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin ctdozlite
```

Trên Windows PowerShell: `$env:CMAKE_POLICY_VERSION_MINIMUM="3.5"; cargo build --release --locked --bin ctdozlite` → đầu ra `target\release\ctdozlite.exe`.
</details>

---

## 🔒 Bảo mật & Quyền riêng tư

![Cảnh báo bảo mật dữ liệu & khóa phiên](docs/assets/security-vi.svg)

> [!CAUTION]
> - **Bảo vệ khóa phiên (`SESSION_SECURITY.md`):** Tệp `session.json` (từ `v0.1.7` được mã hoá cục bộ qua `session_vault` — DPAPI trên Windows, khóa theo máy/người dùng trên macOS/Linux) chứa thông tin phiên `zpw_sek`, `zpw_enk` và IMEI. Tuyệt đối **không gửi, đính kèm vào Issue hay commit** `session.json`, `*.db`, `app_settings.json`, `*.log`. Nếu lỡ lộ, mở ngay Zalo trên điện thoại (*Cài đặt → Tài khoản và bảo mật → Lịch sử đăng nhập*) để đăng xuất.
> - **Dữ liệu hoàn toàn cục bộ:** Mặc định ứng dụng chỉ kết nối trực tiếp máy chủ Zalo chính thức (giống `chat.zalo.me`). Nội dung chat chỉ đi tới bên thứ ba khi chính bạn bật **Trợ lý AI** (endpoint LLM tự chọn) hoặc **Cầu nối Telegram ↔ Zalo**.

---

## 📚 Tài liệu dự án

| Tài liệu | Nội dung |
| :--- | :--- |
| [Tính năng & giới hạn](docs/TINH_NANG.md) | Trạng thái hoạt động thực tế của từng tính năng |
| [Hướng dẫn cài đặt](docs/CAI_DAT.md) · [Sử dụng](docs/HUONG_DAN_SU_DUNG.md) | Cài đặt đa nền tảng, kiểm tra SHA-256, phím tắt & cờ CLI |
| [Kiến trúc hệ thống](docs/KIEN_TRUC_HE_THONG.md) · [Giao thức](docs/GIAO_THUC_ZALO.md) | Thiết kế UI/Worker, SQLite WAL, `ParamCipher v2` & `signkey` |
| [Xử lý sự cố](docs/KHAC_PHUC_SU_CO.md) · [Cầu nối Telegram](docs/CAU_TELEGRAM_ZALO.md) | Bảng mã lỗi Zalo thường gặp & thiết lập đồng bộ Telegram |
| [AGENTS.md](AGENTS.md) · [SESSION_SECURITY.md](SESSION_SECURITY.md) | Quy chuẩn bảo mật, đóng góp mã nguồn & cổng kiểm tra tự động |

---

## 🏆 Đóng góp tiêu biểu (Key Contributors)

| Thành viên | GitHub | Đóng góp chính |
| :--- | :--- | :--- |
| **TIPC1110** | [@TIPC1110](https://github.com/TIPC1110) | Kiến trúc lõi, VoIP engine, `egui` shell, Danh bạ/Nhật ký, App Lock, Quản lý dữ liệu 3 tầng & phát hành |
| **Đỗ Trung Thành** | [@thanhdo1110](https://github.com/thanhdo1110) | GUI modular, Atom One Dark, MCP/REST API, Hẹn giờ tin nhắn, Auto-Updater & xử lý 25+ Issues |
| **Thuong Tin** | [@thuongtin](https://github.com/thuongtin) | 10 PRs: `--data-dir`, macOS helpers, atomic session, media cache, updater, định danh tin nhắn & trích dẫn |
| **Đỗ Mạnh Cường** | [@cuongdm75](https://github.com/cuongdm75) | Chọn thư mục tải native, tùy chỉnh UI, trả lời trích dẫn, chuyển tiếp tin nhắn & bảo toàn link card |
| **Trần Đức Thịnh** | [@Fin12n](https://github.com/Fin12n) | Thiết kế lại thẻ tập tin, phát video trực tiếp, cải tiến UI/UX & giải mã Sync V2 protobuf |
| **hoanglong149** | [@hoanglong149](https://github.com/hoanglong149) | Wasmtime Sync V2, chống thu hồi, tối ưu CPU/RAM, TUI + LLM Agent & cầu nối Telegram ↔ Zalo |
| **ngxccc · TraiNguyenVan · ducseul · gr219 · GrootTheDeveloper · minhngoc2512 · Leoaxo098 · ziq3 · NamGTitm · Keinamvy · NguyenThoaizippro · thanhtrieunguyen · teexiii · Trinity030-dev · bangpham9706 · khonloi** | Cộng đồng GitHub | Pure-Rust Sync V2 ([`#274`](https://github.com/ctdoteam1110/ctdozlite/pull/274)), macOS `Cmd+V`/`NSImage` ([`#273`](https://github.com/ctdoteam1110/ctdozlite/pull/273)), đồng bộ tắt thông báo & `download_dir` ([`#269`](https://github.com/ctdoteam1110/ctdozlite/pull/269), [`#275`](https://github.com/ctdoteam1110/ctdozlite/pull/275)), zoom xem ảnh 25%/notch ([`#282`](https://github.com/ctdoteam1110/ctdozlite/pull/282)), bộ gõ Linux IME, đa tài khoản, album đa tệp, Tray, Twemoji & Polls |

👉 Danh sách vinh danh đầy đủ **124+ thành viên** đóng góp mã nguồn, kiểm thử và báo lỗi: **[Bảng vàng Contributors](https://ctdozlite.ctdo.net/contributors.html)**.

---

## 🙏 Pháp lý & Ghi công

`ctdozlite` trân trọng cảm ơn **VNG Corporation** và đội ngũ **Zalo** đã xây dựng nền tảng nhắn tin phục vụ hàng chục triệu người dùng Việt Nam.

- **Không sở hữu thương hiệu & Không phân phối lại mã gốc:** Toàn bộ ứng dụng được viết lại độc lập bằng Rust từ nghiên cứu phân tích tĩnh gói cài đặt công khai nhằm mục đích học tập tương thích giao thức. Chúng tôi không sở hữu thương hiệu/logo `Zalo` (chỉ dùng ở mức mô tả tương thích) và không đóng gói mã máy hay tài nguyên gốc của Zalo trong bản phát hành.
- **Tài nguyên thử nghiệm bên thứ ba:** Bộ ảnh thử nghiệm `src/assets/ami_fat_cat/` (tác phẩm của họa sĩ gốc) không thuộc quyền sở hữu của dự án và sẽ được **gỡ bỏ ngay lập tức** khi chủ sở hữu yêu cầu. Thư mục `web-bundle/` trước đây đã được gỡ bỏ hoàn toàn khỏi kho mã nguồn.
- **Cam kết phản hồi trong 72 giờ:** Mọi yêu cầu hợp pháp từ VNG Corporation, đại diện Zalo hoặc chủ sở hữu quyền (gỡ bỏ, đổi tên, điều chỉnh nội dung) qua **GitHub Issues** hoặc email maintainer đều được phản hồi và thực thi trong vòng **72 giờ**.

## 📜 Giấy phép

Phân phối dưới giấy phép kép **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)** cho mục đích học tập và nghiên cứu kỹ thuật hệ thống.
