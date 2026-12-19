pub mod account_manager;
/// Application passcode lock config, PBKDF2-HMAC-SHA256 verification, and sleep/idle policy.
pub mod audio;
pub mod background_accounts;
pub mod chat;
pub mod clock;
pub mod crypto;
pub mod doc_preview;
pub mod endpoints;
pub mod gui;
pub mod history_sync;
/// Location parsing, Web Mercator tile math, stitching, and cookieless tile fetching.
pub mod location;
pub mod logger;
pub mod login;
pub mod message_model;
pub mod message_navigation;
/// Exact quoted-message references in loaded conversations.
pub mod param_cipher;
/// Group poll detail, vote state and request params.
pub mod qr;
pub mod reactions;
pub mod session;
/// Machine- and OS-user-bound encrypted envelope storage for session credentials.
pub mod session_vault;
/// One GUI process per data folder: instance lock and "show window" requests.
pub mod single_instance;
pub mod socket;
pub mod storage_manager;
pub mod store;
/// Pure Sync V2 protobuf decoder, message/conversation normalizer, and bounded decompression.
pub mod sync_proto;
/// Typed, `sync_id`-keyed Sync V2 session state machine and Idle/Active timer engine.
pub mod sync_state;
/// Pure-Rust Sync V2 cryptography matching `libzproto_wasm_bg`.
pub mod sync_v2_crypto;
pub mod unread;
pub mod zproto_host;

/// Writable storage selection and private atomic session writes.
pub mod data_dir;
/// Bounded media downloads, cache isolation, and resource admission.
pub mod media_resources;
/// High-ratio Zstd memory compression and bounded cache eviction helpers.
/// Bounded release downloads and transactional installation.
/// Scheduled message queue backed by SQLite (#38, #24).
/// Local HTTP REST API, MCP JSON-RPC 2.0 server, and auto-reply rules (#35).
/// Fire-and-forget OS desktop banners + notification sound for chat events.
/// Shared backend for chat/message/reaction banners
/// (DailyNotifier is intentionally NOT used: its payload is hardcoded generic).
pub mod os_notify;

/// Native notification authorization without delivery.
/// Direct cross-platform image layout and OS printing backend (#277).

#[cfg(any(windows, test))]
mod clipboard_dib;
pub mod ffmpeg;
