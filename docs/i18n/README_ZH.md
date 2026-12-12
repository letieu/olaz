# ctdozlite

**[Tiếng Việt](../../README.md)** · **[English](README_EN.md)** · **[한국어](README_KO.md)** · **[日本語](README_JA.md)** · **[简体中文](README_ZH.md)**

纯 **Rust**（`eframe`/`egui` + `ratatui`）编写的超轻量 Zalo 桌面客户端，直接连接 Zalo Web/PC API 与 WebSocket —— **无 Electron、无 Chromium、无 Node.js**。

- **快捷入口：** [项目官网](https://ctdozlite.ctdo.net/) · [GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases) · [安装指南](../CAI_DAT.md)
- **提交 Issue 前请查阅：** [功能与限制](../TINH_NANG.md) · [已知问题](../DA_BIET.md) · [故障排除](../KHAC_PHUC_SU_CO.md)

![重要声明 —— 免责条款与知识产权说明](../assets/warning-zh.svg)

> [!CAUTION]
> **免责声明：** 本项目仅用于技术学习与协议互操作性研究，**100% 非商业开源**（无收费、无广告、无遥测），且**与 VNG Corporation 或 Zalo 无任何关联**。72 小时响应下架承诺详见[法律声明与致谢](#-法律声明与致谢)。

![Windows 上的 ctdozlite 原生界面](../assets/demo-windows.png)

---

## v0.1.7 更新亮点

- **纯 Rust Phone Sync V2 ([#274](https://github.com/ctdoteam1110/ctdozlite/pull/274) · `#274`)：** 使用纯 Rust 实现手机端 iOS Sync V2 解密与历史消息同步（`@Keinamvy`），默认不再依赖 Wasmtime。
- **macOS `Cmd+V` 与 `NSImage` 剪贴板粘贴修复 ([#273](https://github.com/ctdoteam1110/ctdozlite/pull/273) · `#273`)：** 支持 `Cmd+V` 快捷键与截图/剪贴板图片直接粘贴（`@NguyenThoaizippro`）。
- **免打扰双向同步与下载目录修复 ([#269](https://github.com/ctdoteam1110/ctdozlite/pull/269) · `#269`, [#275](https://github.com/ctdoteam1110/ctdozlite/pull/275) · `#275`)：** 与 Zalo PC 双向同步会话静音状态，并准确保存到自定义 `download_dir`（`@thanhtrieunguyen`）。
- **`session_vault` 本地加密与 SQLite v8 多账号隔离：** 磁盘会话加密存储（Windows DPAPI / macOS、Linux 绑定机器与用户密钥），通过 `storage_meta` 校验 `owner_uin`，清理重复与错位发送者记录，会话列表改为摘要模式 `accounts/<uin>_threads.json` 并按账号隔离设置。
- **~97 MB 内存、40+ 格式预览与界面优化：** 工作集内存压缩（`src/mem_compact.rs`），内置 PDF（`hayro`）、SVG（`resvg`）、Office/压缩包/代码预览，登录二维码过期自动模糊防误扫，以及更完善的 OA `ZInstant` 卡片展示。

## ⚡ 实测性能对比 (`v0.1.7`)

| 指标 (Windows 11, `--release`) | 官方 Electron 客户端 | `ctdozlite` (Rust 原生) |
| :--- | :--- | :--- |
| **待机内存 (Working Set)** | 1,800 – 1,975 MB | **~97 MB** *(节省 >94%)* |
| **后台进程数** | 7 个进程 | **单一原生进程 (1 个)** |
| **窗口冷启动耗时** | 2.5 – 4.0 秒 | **~0.04 – 0.15 秒** |
| **运行时依赖** | Chromium + Node.js | **纯原生二进制**（仅视频通话可选依赖 `ffmpeg`） |

---

## ✨ 核心功能亮点

- **实时聊天与富媒体：** 单聊、群聊、我的云盘、引用回复、转发、表情回应、群投票（Polls）、UTF-16 `@提及`、`Ctrl+V` / `Cmd+V` 粘贴截图、越南语贴纸联想，以及内置 40+ 格式 PDF/SVG/Office/压缩包/代码预览。
- **双端历史消息同步：** 纯 Rust 实现的 iOS Sync V2（`#274`，默认无需 Wasmtime），超时自动回退至 Android Sync V1（RSA-2048 + AES-256 + LZMA2）。
- **三层存储管理与多账号：** 按账号隔离 SQLite WAL（`accounts/<uin>_history.db`），清晰拆分 **媒体 / 缓存 / 系统数据** 占用，支持一键清理缓存与迁移存储目录。
- **4 位 PIN 应用锁与系统托盘：** 快捷锁定（`Ctrl+L`）、空闲/休眠自动上锁、锁屏隐藏通知内容，支持 Windows 与 Linux 原生托盘。
- **纯 Rust 音视频通话与双界面：** 原生 ZRTP、Opus 音频与 H.264 视频通话；同时提供 `egui` 桌面界面与 `ratatui` 终端界面、本地 REST/MCP 服务、Rhai 脚本及 Telegram 双向桥接。

---

## 📥 下载安装与常用命令

前往 **[GitHub Releases](https://github.com/ctdoteam1110/ctdozlite/releases)** 下载对应系统的预编译包：

| 操作系统 | 安装包类型 | 使用方式 |
| :--- | :--- | :--- |
| **Windows** | `.exe` 安装版 / 便携版 `.exe` | 运行安装程序或直接打开 `ctdozlite.exe` |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | 打开 `.dmg`，将 `ctdozlite.app` 拖入 `/Applications` |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | 使用包管理器安装，或 `chmod +x` 后直接运行 `.AppImage` |

| 常用 CLI 参数 | 说明 |
| :--- | :--- |
| `ctdozlite --gui` | 启动桌面图形界面 *(默认)* |
| `ctdozlite --tui --qr` | 启动终端界面 (TUI) 并立即生成登录二维码 |
| `ctdozlite --data-dir <PATH> --gui` | 自定义会话、数据库、媒体与缓存目录 |
| `ctdozlite --logout` | 清除本地登录会话并退出 |

<details>
<summary><b>🛠️ 从源码编译 (Rust 1.75+ & CMake 3.15+)</b></summary>

```bash
git clone https://github.com/ctdoteam1110/ctdozlite.git
cd ctdozlite
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin ctdozlite
```
</details>

---

## 🔒 安全与数据隐私

![安全警告 —— 会话密钥保护与本地数据隐私](../assets/security-zh.svg)

> [!CAUTION]
> - **保护会话凭证 ([`SESSION_SECURITY.md`](../../SESSION_SECURITY.md))：** 从 `v0.1.7` 起 `session.json` 由 `session_vault` 加密落盘（Windows DPAPI；macOS/Linux 绑定机器与用户的 AEAD 密钥），内含免密访问账号的 `zpw_sek`、`zpw_enk` 密钥。**严禁分享、附带至 Issue 或向 Git 提交** `session.json`、`*.db`、`app_settings.json`、`*.log`。若意外泄露，请立即在手机端 Zalo 远程退出登录。
> - **本地优先隐私：** 默认仅连接 Zalo 官方服务器；仅当您主动启用 **AI 助手** 或 **Telegram 桥接** 时，对应数据才会发往您自行配置的服务。

---

## 🏆 核心贡献者 (Key Contributors)

| 贡献者 | GitHub | 主要贡献 |
| :--- | :--- | :--- |
| **TIPC1110** | [@TIPC1110](https://github.com/TIPC1110) | 核心协议架构、VoIP 引擎、`egui` 框架、通讯录/动态、PIN 应用锁、三层存储管理与版本发布 |
| **Đỗ Trung Thành** | [@thanhdo1110](https://github.com/thanhdo1110) | 模块化 GUI、Atom One Dark、MCP/REST API、定时消息、自动更新器及修复 25+ 项 Issue |
| **Thuong Tin** | [@thuongtin](https://github.com/thuongtin) | 10 项 PR：`--data-dir`、macOS 辅助组件、原子会话写入、媒体缓存、消息唯一标识去重与引用跳转 |
| **社区核心贡献** | [@cuongdm75](https://github.com/cuongdm75) · [@Fin12n](https://github.com/Fin12n) · [@hoanglong149](https://github.com/hoanglong149) · [@ngxccc](https://github.com/ngxccc) · [@TraiNguyenVan](https://github.com/TraiNguyenVan) · [@ducseul](https://github.com/ducseul) · [@gr219](https://github.com/gr219) · [@GrootTheDeveloper](https://github.com/GrootTheDeveloper) · [@minhngoc2512](https://github.com/minhngoc2512) · [@Leoaxo098](https://github.com/Leoaxo098) · [@ziq3](https://github.com/ziq3) · [@NamGTitm](https://github.com/NamGTitm) · [@Keinamvy](https://github.com/Keinamvy) · [@NguyenThoaizippro](https://github.com/NguyenThoaizippro) · [@thanhtrieunguyen](https://github.com/thanhtrieunguyen) | 纯 Rust Sync V2（`#274`）、macOS `Cmd+V`/`NSImage`（`#273`）、静音同步与 `download_dir`（`#269`、`#275`）、Sync V2 / TUI LLM 助手 / Telegram 桥接（`@hoanglong149`）、文件卡片/转发、Linux 输入法修复、多账号、托盘、Twemoji 与群投票 |

👉 完整 **117+ 位贡献者荣誉榜**：**[Contributors Wall](https://ctdozlite.ctdo.net/contributors.html)**。

---

## 🙏 法律声明与致谢

衷心感谢 **VNG Corporation** 与 **Zalo** 团队打造了服务数千万用户的优秀即时通讯平台。

- **独立重写与商标声明：** 所有代码均基于公开协议学习，使用 Rust 从零独立实现，发布包中不含任何 Zalo 专有二进制文件。`Zalo` 名称仅作协议兼容性的描述性说明。
- **第三方素材与 72 小时处理承诺：** 测试贴纸 `src/assets/ami_fat_cat/` 归原权利人所有，如有要求将立即移除（旧版 `web-bundle/` 目录已从仓库彻底删除）；收到 VNG/Zalo 或权利人通过 **GitHub Issues** 或维护者邮箱提出的合法请求后，承诺在 **72 小时内响应并执行**。

## 📜 开源许可证

基于 **[MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE)** 双重许可证分发，仅供学术交流与系统工程研究。
