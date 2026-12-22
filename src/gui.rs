//! GPUI desktop GUI plus the shared background worker and message helpers.
//!
//! Designed with the UI/UX Pro Max Minimalism & Swiss Style system:
//! - Zero-idle-CPU reactive architecture (event-driven repaint, zero per-frame Thread cloning)
//! - High-contrast Light & Dark semantic color tokens (`#0068FF` / `#2563EB` primary, `#059669` online accent)
//! - Filterable conversation sidebar (`Tất cả`, `Cá nhân`, `Nhóm`), avatar badges, and grouped chat bubbles
//! - Built-in Zalo Sticker rendering & picker (`[Nhãn dán]`)

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::time::Duration;

use crate::chat::{ChatMessage, Thread};
use crate::qr::QrLogin;
use crate::session::Session;

pub(crate) mod attachments;
pub(crate) mod messages;
mod theme;
pub(crate) mod worker;
pub mod gpui_ui;

pub use messages::{
    classify_oa_banner_state, compute_oa_banner_size, compute_oa_card_width,
    compute_video_thumb_size, cover_uv_for, extract_oa_card_view, image_file_preview_size,
    media_source_size, normalize_oa_card_copy, oa_card_has_banner, parse_inline_md_runs,
    parse_inline_md_runs_for_message, photo_display_size, resolve_oa_card_header,
    resolve_oa_card_primary_url, voice_duration_secs, InlineMdRun, OaBannerState,
};
pub use crate::ffmpeg::run_bounded_pipe_command;
pub use theme::{emoji_to_tex_key, REACTION_LIST};
pub use worker::WorkerCmd;
#[cfg(windows)]
pub use worker::{
    flush_app_settings_with, save_app_settings_with, start_settings_writer_with,
    write_app_settings, SettingsRequest,
};












/// Classifies a restored image fetch for the UI's existing retry policy.
pub enum BackupImageError {
    Stale,
    Transient,
    Permanent,
}

/// Request token tying an in-flight local SQLite page load to the selected account, conversation, and epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalHistoryRequest {
    account: String,
    thread_id: String,
    epoch: u64,
    sequence: u64,
}

impl LocalHistoryRequest {





}


/// 2D point/vector for layout math shared between the worker/messages and GPUI.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// 2D position for UV-rectangle math.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pos2 {
    pub x: f32,
    pub y: f32,
}

impl Pos2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Axis-aligned rectangle (min/max corners), used for texture UV cropping.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub min: Pos2,
    pub max: Pos2,
}

impl Rect {
    pub fn from_min_max(min: Pos2, max: Pos2) -> Self {
        Self { min, max }
    }
}

pub enum GuiEvent {
    QrReady {
        qr_login: QrLogin,
        qr_image: RgbaImage,
    },
    QrScanned {
        name: String,
    },
    QrFailed(String),
    LoginSuccess {
        name: String,
        uin: String,
        avatar: Option<String>,
    },
    LoginFailed(String),
    FriendsLoaded {
        account: String,
        epoch: u64,
        ids: HashSet<String>,
    },
    ThreadsUpdated {
        account: String,
        epoch: u64,
        threads: Vec<Thread>,
    },
    /// Account- and epoch-scoped thread update emitted by Phone Sync V1/V2 importers.
    SyncThreadsUpdated {
        account: String,
        epoch: u64,
        threads: Vec<Thread>,
    },
    StartupThreadsLoaded {
        account: String,
        epoch: u64,
        threads: Vec<Thread>,
    },
    /// A batch received directly from a live message transport.
    LiveThreadsUpdated {
        account: String,
        epoch: u64,
        threads: Vec<Thread>,
    },
    /// Hydrated historical messages loaded from SQLite/cloud; merged for display without firing live triggers.
    HistoryThreadsLoaded {
        threads: Vec<Thread>,
        account_uin: String,
        epoch: u64,
        /// From a "Tải thêm" click: draw the rows it adds above the open chat's window.
        user_initiated: bool,
        /// Trim the thread below this (`history_sync::history_window_edge`); `None` keeps all.
        window_edge_ts: Option<i64>,
    },
    /// The Windows settings worker completed the queued write.
    #[cfg(windows)]
    SettingsSaveFailed,
    /// The Windows settings worker finished processing queued writes before exit.
    #[cfg(windows)]
    SettingsFlushed,
    MessageSent {
        client_message_id: String,
        thread_id: String,
        text: String,
        msg_id: String,
    },
    AttachmentSent {
        thread_id: String,
        msg: ChatMessage,
    },
    VoicePlaybackStarted {
        handle: crate::audio::VoicePlaybackHandle,
    },
    VoicePlaybackFallback {
        msg_id: String,
        notice: String,
    },
    VoicePlaybackFailed {
        msg_id: String,
        error: String,
    },
    FileOpenFinished {
        file_name: String,
        error: String,
    },
    /// Files resolved by a picker, paste or drop, ready to join the composer queue.
    AttachmentsPrepared(attachments::PreparedBatch),
    StickerImageReady {
        key: String,
        image: RgbaImage,
    },
    StickerImageFailed {
        key: String,
        permanent: bool,
    },
    StickerSuggestKeywordsLoaded(Vec<String>),
    LinkPreviewReady(crate::chat::LinkMetadata),
    QuoteSent {
        client_message_id: String,
        thread_id: String,
        text: String,
        msg_id: String,
        quoted: ChatMessage,
    },
    Reacted {
        thread_id: String,
        msg_id: String,
        ts: i64,
        reaction: String,
    },
    ReactionEventsReceived(Vec<crate::reactions::ReactionEvent>),
    MessageDeleted {
        thread_id: String,
        msg_id: String,
        ts: i64,
    },
    /// Tin nhắn tự xoá đã hết hạn (worker sweep 2s) — apply text biến mất vào GUI.
    VanishExpired {
        thread_id: String,
        expired_ids: Vec<String>,
    },
    TypingEventsReceived(Vec<crate::chat::TypingEvent>),
    SeenEventsReceived(Vec<crate::chat::SeenEvent>),
    ReadPointsSynced {
        account: String,
        epoch: u64,
        points: Vec<crate::unread::ClearUnreadEvent>,
    },
    SendFailed {
        thread_id: String,
        text: String,
        error: String,
    },
    SessionExpired(String),
    /// The server could not be reached: the session is intact, show it and retry (#21).
    SessionUnreachable(String),
    StatusUpdate(String),
    /// Phone/OA lookup succeeded; `message` is the ready-to-show summary line.
    /// `friendship` is `Some` only for the phone lookup (OA lookups have none).
    UserLookupFinished {
        user_id: String,
        display_name: String,
        avatar: String,
        message: String,
        friendship: Option<crate::chat::FriendshipStatus>,
    },
    /// Fresh `/api/friend/reqstatus` answer for one user.
    FriendshipStatusLoaded {
        user_id: String,
        status: crate::chat::FriendshipStatus,
    },
    /// Server friend-request lists (incoming probe + proven outgoing list)
    /// plus batch-checked statuses for existing stranger threads.
    FriendRequestsLoaded {
        entries: Vec<crate::chat::FriendRequestEntry>,
        statuses: Vec<(String, crate::chat::FriendshipStatus)>,
    },
    /// A send/accept/reject/undo friend-request mutation finished.
    /// `status` is the re-checked state after a successful action (`None` on error).
    FriendRequestFinished {
        user_id: String,
        status: Option<crate::chat::FriendshipStatus>,
        message: String,
        is_error: bool,
    },
    RefreshFinished {
        threads: usize,
        messages: usize,
        errors: Vec<String>,
        manual: bool,
    },
    SyncFinished {
        added: usize,
        errors: Vec<String>,
        cancelled: bool,
    },
    MuteSnapshotSynced {
        account: String,
        epoch: u64,
        mute_map: HashMap<String, i64>,
    },
    PinnedSnapshotSynced {
        account: String,
        epoch: u64,
        pinned_ids: Vec<String>,
    },
    MuteEventsReceived {
        account: String,
        epoch: u64,
        events: Vec<crate::chat::MuteControlEvent>,
    },
    /// Server-synced `archived_chat_status` setting for the active account.
    ArchivedChatStatusSynced {
        uin: String,
        activation_gen: u64,
        enabled: bool,
    },
    /// Completion event for toggling `split_priority_inbox` (`archivedChatStatus`).
    ArchivedChatStatusUpdated {
        uin: String,
        activation_gen: u64,
        enabled: bool,
        previous: bool,
        op_seq: u64,
        error: Option<String>,
    },
    /// Server-synced archived conversation list snapshot (`/api/archivedchat/list`).
    ArchivedChatListSynced {
        uin: String,
        activation_gen: u64,
        items: Option<Vec<crate::chat::ArchivedChatItem>>,
        version: i64,
    },
    /// Completion event for moving a conversation between "Ưu tiên" and "Khác".
    ArchivedThreadUpdated {
        uin: String,
        activation_gen: u64,
        thread_id: String,
        is_group: bool,
        archived: bool,
        previous_archived: bool,
        op_seq: u64,
        version: i64,
        synced_snapshot: Option<(Vec<crate::chat::ArchivedChatItem>, i64)>,
        error: Option<String>,
    },
    PhoneSyncProgress {
        uin: String,
        progress: f32,
        status: String,
    },
    PhoneSyncFinished {
        uin: String,
        threads: Vec<Thread>,
        protocol: crate::history_sync::PhoneSyncProtocol,
        added: usize,
        phone_added: usize,
        cloud_added: usize,
        active_threads: usize,
        conversations_discovered: usize,
        cancelled: bool,
        failure_reason: Option<crate::sync_state::SyncFailureReason>,
        error: Option<String>,
        /// Why the phone (Sync V2) step could not start, captured by the worker for this run.
        phone_error: Option<String>,
        warnings: Vec<String>,
    },
    HistoryReachedStart {
        thread_id: String,
        account_uin: String,
    },
    /// Worker finished a `LoadGroupHistory` request; `completed` is false on retryable error/drop.
    HistoryLoadFinished {
        thread_id: String,
        account_uin: String,
        completed: bool,
    },
    /// Account-scoped status bar update emitted by history loading tasks.
    HistoryStatusUpdate {
        text: String,
        account_uin: String,
    },
    /// An account that is signed in but not shown received new messages.
    BackgroundAccountActivity(crate::background_accounts::BackgroundActivity),
    /// 1..n reminder tới giờ (worker tick claim) → toast + click nhảy tới tin (WaveA1).
    ReminderDue(Vec<crate::store::ReminderItem>),

}
















fn settings_default_true() -> bool {
    true
}

/// Rule lọc của 1 Chat Folder (WaveA3, Telegram-style).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct ChatFolder {
    /// Tên hiển thị (duy nhất, trim).
    pub name: String,
    /// Lọc theo nhãn phân loại (thread_labels). Rỗng = mọi nhãn.
    pub labels: Vec<String>,
    /// Chỉ thread 1-1 (cá nhân).
    pub only_direct: bool,
    /// Chỉ nhóm.
    pub only_groups: bool,
    /// Chỉ thread có tin chưa đọc.
    pub only_unread: bool,
    /// Gán tay theo thread id (chuột phải → thêm/bỏ).
    pub thread_ids: Vec<String>,
}

impl ChatFolder {
    /// `true` khi folder không có rule nào (hiện tất cả như tab Tất cả).
    pub fn is_empty_rule(&self) -> bool {
        self.labels.is_empty()
            && self.thread_ids.is_empty()
            && !self.only_direct
            && !self.only_groups
            && !self.only_unread
    }

    pub(crate) fn matches_label(
        &self,
        thread_id: &str,
        labels: &HashMap<String, String>,
    ) -> bool {
        if self.labels.is_empty() {
            return true;
        }
        labels
            .get(thread_id)
            .is_some_and(|l| self.labels.iter().any(|x| x == l))
    }
}

/// Display mode for the floating notification bubble near the system tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrayBubbleMode {
    /// Rich corner chat bubble with sender name, message preview, and quick reply.
    #[default]
    Full,
    /// Compact single-line count notice ("Có n tin nhắn mới") without message content.
    Simple,
    /// Disable the tray notification bubble completely so it never overlaps other windows.
    Off,
}

impl TrayBubbleMode {
    /// Vietnamese option title shown in the Notifications settings panel.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Full => "Bong bóng chat đầy đủ",
            Self::Simple => "Thông báo đơn giản (Có n tin nhắn mới)",
            Self::Off => "Tắt bong bóng ở khay hệ thống",
        }
    }

    /// Vietnamese description explaining how the mode behaves.
    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Full => {
                "Hiển thị bong bóng xem trước người gửi, nội dung tin nhắn và trả lời nhanh"
            }
            Self::Simple => {
                "Chỉ hiển thị thông báo gọn nhẹ dạng \"Có n tin nhắn mới\", ẩn nội dung tin nhắn"
            }
            Self::Off => {
                "Không hiển thị bong bóng nổi ở khay hệ thống để tránh đè lên các màn hình khác"
            }
        }
    }
}

/// Format the simple count-only tray notification text ("Có n tin nhắn mới").
pub(crate) fn format_simple_tray_notification(unread_total: usize) -> String {
    let count = unread_total.max(1);
    format!("Có {count} tin nhắn mới")
}

/// Compute the `(title, body)` pair for a Windows tray balloon respecting
/// `TrayBubbleMode` (`Off` / `Simple` / `Full`) and PIN/hidden masking.
pub fn format_windows_tray_notification(
    mode: TrayBubbleMode,
    mask_notifications: bool,
    unread_count: usize,
    latest_banner: Option<(&str, &str)>,
    fallback_body: &str,
) -> Option<(String, String)> {
    match mode {
        TrayBubbleMode::Off => None,
        TrayBubbleMode::Simple => Some((
            "olaz".to_string(),
            format_simple_tray_notification(unread_count),
        )),
        TrayBubbleMode::Full => {
            if mask_notifications {
                Some((
                    "olaz".to_string(),
                    tray_notification_body(true, fallback_body).to_string(),
                ))
            } else if let Some((title, body)) = latest_banner {
                let clean_title = if title.trim().is_empty() {
                    "olaz"
                } else {
                    title.trim()
                };
                let clean_body = if body.trim().is_empty() {
                    fallback_body
                } else {
                    body.trim()
                };
                Some((clean_title.to_string(), clean_body.to_string()))
            } else {
                Some(("olaz".to_string(), fallback_body.to_string()))
            }
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct AppSettings {
    show_all_contacts: bool,
    language: String,
    autostart_on_boot: bool,
    close_to_tray: bool,
    remember_login: bool,
    download_dir: String,
    #[serde(default)]
    pub(crate) storage_root: String,
    /// Mã ngôn ngữ đích cho dịch tin nhắn (vi/en/zh/ja/ko...). Mặc định vi.
    translate_target: String,
    show_birthday: String,
    show_online_status: bool,
    show_seen_status: bool,
    allow_message_from: String,
    block_typing: bool,
    block_delivered: bool,
    block_seen: bool,
    allow_call_from: String,
    allow_search_by_phone: bool,
    friend_src_qr: bool,
    friend_src_group: bool,
    friend_src_card: bool,
    pub(crate) theme_mode: String, // "system" or a named theme id
    pub(crate) use_avatar_as_wallpaper: bool,
    pub(crate) font_family: String,
    pub(crate) font_scale: f32,
    #[serde(default)]
    pub(crate) auto_switch_input_language: bool,
    #[serde(default = "default_scroll_speed")]
    pub(crate) scroll_speed: f32,
    #[serde(default = "settings_default_true")]
    pub(crate) animations_enabled: bool,
    #[serde(default = "settings_default_animation_speed")]
    pub(crate) animation_speed: f32,
    pub(crate) custom_primary_color: Option<String>,
    pub(crate) custom_accent_color: Option<String>,
    pub(crate) custom_bubble_out_bg: Option<String>,
    pub(crate) custom_bubble_in_bg: Option<String>,
    pub(crate) enable_notifications: bool,
    pub(crate) play_notification_sound: bool,
    #[serde(default)]
    pub(crate) tray_bubble_mode: TrayBubbleMode,
    quick_messages_enabled: bool,
    quick_reply_enabled: bool,
    quick_reply_items: Vec<String>,
    #[serde(skip)]
    quick_reply_draft: String,
    #[serde(default)]
    split_priority_inbox: bool,
    #[serde(default)]
    split_priority_inbox_by_uin: HashMap<String, bool>,
    excel_paste_mode: String, // "image" | "text" | "ask"
    #[serde(default = "settings_default_true")]
    render_markdown: bool,
    #[serde(default = "settings_default_true")]
    zalo_single_star_bold: bool,
    double_click_to_reply: bool,
    show_typing_indicator: bool,
    send_message_key: String, // "enter" | "cmd_enter"
    suggest_stickers_while_typing: bool,
    suggest_mentions: bool,
    enable_gif_search: bool,
    enable_sticker_keyword_search: bool,
    // 8. Quản lý hội thoại (Context menu: Ghim, Phân loại, Tắt thông báo, Ẩn)
    pinned_threads: Vec<String>,
    /// Conversations saved locally for later (not Zalo unread, not in the inbox queue).
    #[serde(default)]
    later_threads: Vec<String>,
    /// Saved composer presets (text, file or image) for quick reuse.
    #[serde(default)]
    pub(crate) message_presets: Vec<crate::gui::gpui_ui::MessagePreset>,
    muted_threads: HashMap<String, i64>,
    hidden_threads: HashSet<String>,
    /// Nhãn phân loại thread (WaveA3 gán tay chuột phải). Sibling đang dùng nhưng thiếu khai báo.
    #[serde(default)]
    thread_labels: HashMap<String, String>,
    #[serde(default)]
    chat_folders: Vec<ChatFolder>,
    /// Folder đang active ("" = Tất cả). Lưu cùng settings.
    #[serde(default)]
    active_chat_folder: String,
    #[serde(default)]
    pinned_threads_by_uin: HashMap<String, Vec<String>>,
    #[serde(default)]
    later_threads_by_uin: HashMap<String, Vec<String>>,
    #[serde(default)]
    muted_threads_by_uin: HashMap<String, HashMap<String, i64>>,
    #[serde(default)]
    hidden_threads_by_uin: HashMap<String, HashSet<String>>,
    #[serde(default)]
    thread_labels_by_uin: HashMap<String, HashMap<String, String>>,
    #[serde(default)]
    chat_folders_by_uin: HashMap<String, Vec<ChatFolder>>,
    #[serde(default)]
    active_chat_folder_by_uin: HashMap<String, String>,
    auto_check_updates: bool,
    #[serde(default)]
    skipped_update_version: String,
    proxy_url: String,
    multi_profile_name: String,
    /// LLM endpoint (OpenAI-compatible). Trống = resolve từ opencode.json / Ollama local.
    #[serde(default)]
    llm_base_url: String,
    info_drawer_open: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let default_dl = std::env::var("USERPROFILE")
            .ok()
            .map(|p| format!(r"{p}\Downloads\Zalo Received Files"))
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| format!("{h}/Downloads/Zalo Received Files"))
            })
            .unwrap_or_else(|| "Downloads/Zalo Received Files".into());
        Self {
            show_all_contacts: false,
            language: "Tiếng Việt".into(),
            autostart_on_boot: true,
            close_to_tray: true,
            remember_login: true,
            download_dir: default_dl,
            storage_root: String::new(),
            translate_target: "vi".into(),
            show_birthday: "Không hiện".into(),
            show_online_status: true,
            show_seen_status: true,
            block_typing: false,
            block_delivered: false,
            block_seen: false,
            allow_message_from: "Tất cả mọi người".into(),
            allow_call_from: "Bạn bè và người lạ từng liên hệ".into(),
            allow_search_by_phone: true,
            friend_src_qr: true,
            friend_src_group: true,
            friend_src_card: true,
            theme_mode: "dark".into(),
            use_avatar_as_wallpaper: false,
            font_family: "default".into(),
            font_scale: 1.0,
            auto_switch_input_language: true,
            scroll_speed: default_scroll_speed(),
            animations_enabled: true,
            animation_speed: 1.0,
            custom_primary_color: None,
            custom_accent_color: None,
            custom_bubble_out_bg: None,
            custom_bubble_in_bg: None,
            enable_notifications: true,
            play_notification_sound: true,
            tray_bubble_mode: TrayBubbleMode::Full,
            quick_messages_enabled: true,
            quick_reply_enabled: true,
            quick_reply_items: default_quick_reply_items(),
            quick_reply_draft: String::new(),
            split_priority_inbox: false,
            split_priority_inbox_by_uin: HashMap::new(),
            excel_paste_mode: "ask".into(),
            render_markdown: true,
            zalo_single_star_bold: true,
            double_click_to_reply: true,
            show_typing_indicator: true,
            send_message_key: "enter".into(),
            suggest_stickers_while_typing: true,
            suggest_mentions: true,
            enable_gif_search: true,
            enable_sticker_keyword_search: true,
            pinned_threads: Vec::new(),
            later_threads: Vec::new(),
            message_presets: Vec::new(),
            muted_threads: HashMap::new(),
            hidden_threads: HashSet::new(),
            thread_labels: HashMap::new(),
            chat_folders: Vec::new(),
            active_chat_folder: String::new(),
            pinned_threads_by_uin: HashMap::new(),
            later_threads_by_uin: HashMap::new(),
            muted_threads_by_uin: HashMap::new(),
            hidden_threads_by_uin: HashMap::new(),
            thread_labels_by_uin: HashMap::new(),
            chat_folders_by_uin: HashMap::new(),
            active_chat_folder_by_uin: HashMap::new(),
            auto_check_updates: true,
            skipped_update_version: String::new(),
            proxy_url: String::new(),
            multi_profile_name: "acc2".into(),
            llm_base_url: String::new(),
            info_drawer_open: false,
        }
    }
}

impl AppSettings {
    pub(crate) fn normalized_font_scale(&self) -> f32 {
        if self.font_scale.is_nan() || self.font_scale.is_infinite() || self.font_scale <= 0.0 {
            1.0
        } else {
            self.font_scale.clamp(0.5, 3.0)
        }
    }

    pub(crate) fn normalized_animation_speed(&self) -> f32 {
        if !self.animation_speed.is_finite() || self.animation_speed <= 0.0 {
            1.0
        } else {
            self.animation_speed.clamp(0.5, 2.0)
        }
    }

    pub(crate) fn normalized_scroll_speed(&self) -> f32 {
        if !self.scroll_speed.is_finite() || self.scroll_speed <= 0.0 {
            default_scroll_speed()
        } else {
            self.scroll_speed.clamp(0.5, 4.0)
        }
    }


    pub(crate) fn normalize_muted_threads_at(&mut self, now_unix: i64) {
        crate::unread::normalize_muted_threads(&mut self.muted_threads, now_unix);
    }

    fn load() -> Self {
        let mut settings = std::fs::read_to_string("app_settings.json")
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default();
        settings.pinned_threads =
            crate::chat::sanitize_pinned_thread_ids(&settings.pinned_threads);
        settings.later_threads =
            crate::chat::sanitize_pinned_thread_ids(&settings.later_threads);
        settings.normalize_muted_threads_at(crate::login::unix_now() as i64);
        crate::storage_manager::set_storage_root(&settings.storage_root);
        settings
    }


    pub(crate) fn save_account_preferences(&mut self, uin: &str) {
        if !crate::account_manager::is_safe_uin(uin) {
            return;
        }
        let uin_key = uin.to_owned();
        self.pinned_threads = crate::chat::sanitize_pinned_thread_ids(&self.pinned_threads);
        self.pinned_threads_by_uin
            .insert(uin_key.clone(), self.pinned_threads.clone());
        self.later_threads = crate::chat::sanitize_pinned_thread_ids(&self.later_threads);
        self.later_threads_by_uin
            .insert(uin_key.clone(), self.later_threads.clone());
        self.muted_threads_by_uin
            .insert(uin_key.clone(), self.muted_threads.clone());
        self.hidden_threads_by_uin
            .insert(uin_key.clone(), self.hidden_threads.clone());
        self.thread_labels_by_uin
            .insert(uin_key.clone(), self.thread_labels.clone());
        self.chat_folders_by_uin
            .insert(uin_key.clone(), self.chat_folders.clone());
        self.active_chat_folder_by_uin
            .insert(uin_key, self.active_chat_folder.clone());
    }

    pub(crate) fn switch_account_preferences(
        &mut self,
        prev_uin: Option<&str>,
        next_uin: &str,
        now_unix: i64,
    ) {
        if let Some(prev) = prev_uin.filter(|u| crate::account_manager::is_safe_uin(u) && *u != next_uin) {
            self.save_account_preferences(prev);
        }
        if crate::account_manager::is_safe_uin(next_uin) {
            let has_saved = self.pinned_threads_by_uin.contains_key(next_uin)
                || self.later_threads_by_uin.contains_key(next_uin)
                || self.muted_threads_by_uin.contains_key(next_uin)
                || self.hidden_threads_by_uin.contains_key(next_uin)
                || self.thread_labels_by_uin.contains_key(next_uin)
                || self.chat_folders_by_uin.contains_key(next_uin)
                || self.active_chat_folder_by_uin.contains_key(next_uin);
            let all_maps_empty = self.pinned_threads_by_uin.is_empty()
                && self.later_threads_by_uin.is_empty()
                && self.muted_threads_by_uin.is_empty()
                && self.hidden_threads_by_uin.is_empty()
                && self.thread_labels_by_uin.is_empty()
                && self.chat_folders_by_uin.is_empty()
                && self.active_chat_folder_by_uin.is_empty();
            if has_saved {
                self.pinned_threads = self
                    .pinned_threads_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.later_threads = self
                    .later_threads_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.muted_threads = self
                    .muted_threads_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.hidden_threads = self
                    .hidden_threads_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.thread_labels = self
                    .thread_labels_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.chat_folders = self
                    .chat_folders_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
                self.active_chat_folder = self
                    .active_chat_folder_by_uin
                    .get(next_uin)
                    .cloned()
                    .unwrap_or_default();
            } else if prev_uin.is_none() && all_maps_empty {
                self.save_account_preferences(next_uin);
            } else {
                self.pinned_threads.clear();
                self.later_threads.clear();
                self.muted_threads.clear();
                self.hidden_threads.clear();
                self.thread_labels.clear();
                self.chat_folders.clear();
                self.active_chat_folder.clear();
                self.save_account_preferences(next_uin);
            }
        } else {
            self.pinned_threads.clear();
            self.later_threads.clear();
            self.muted_threads.clear();
            self.hidden_threads.clear();
            self.thread_labels.clear();
            self.chat_folders.clear();
            self.active_chat_folder.clear();
        }
        self.pinned_threads = crate::chat::sanitize_pinned_thread_ids(&self.pinned_threads);
        self.later_threads = crate::chat::sanitize_pinned_thread_ids(&self.later_threads);
        self.normalize_muted_threads_at(now_unix);
    }

    fn save(&self) {
        let mut to_save = self.clone();
        let active_uin = crate::account_manager::active_uin();
        if crate::account_manager::is_safe_uin(&active_uin) {
            to_save.save_account_preferences(&active_uin);
        }
        if let Ok(json) = serde_json::to_string_pretty(&to_save) {
            #[cfg(windows)]
            worker::save_app_settings(json);
            #[cfg(not(windows))]
            let _ = std::fs::write("app_settings.json", json);
        }
    }
}

/// Apply an account preference switch on serialized `AppSettings` JSON and return the updated JSON.
pub fn switch_account_settings_json(
    settings_json: &str,
    prev_uin: Option<&str>,
    next_uin: &str,
    now_unix: i64,
) -> serde_json::Result<String> {
    let mut settings: AppSettings = serde_json::from_str(settings_json)?;
    settings.switch_account_preferences(prev_uin, next_uin, now_unix);
    serde_json::to_string(&settings)
}




/// Worker → GUI channel that wakes the UI on every send. The GUI no longer repaints on a
/// 1.2 s timer, so an event sent without a repaint would sit unseen until the next mouse move.
/// No-op repaint handle threaded through the worker for signature compatibility.
/// GPUI wakes via the event channel itself, so there is nothing to repaint.
#[derive(Clone, Default)]
pub struct WakeContext;

impl WakeContext {
    pub fn request_repaint(&self) {}
}

#[derive(Clone)]
pub struct GuiTx {
    tx: Sender<GuiEvent>,
}

impl GuiTx {
    pub fn new(tx: Sender<GuiEvent>) -> Self {
        Self { tx }
    }

    /// Same contract as `Sender::send` (callers already `let _ =` it).
    #[allow(clippy::result_large_err)]
    pub fn send(&self, ev: GuiEvent) -> Result<(), std::sync::mpsc::SendError<GuiEvent>> {
        self.tx.send(ev)
    }
}

































/// Canonical cache key for photo/link thumbnails so `.jxl` and `.jpg` variants share one texture and cache file.
pub fn thumb_cache_key(url: &str) -> String {
    let canonical = crate::store::jxl_to_jpg_url(url);
    media_texture_key("thumb_", &canonical)
}

/// Canonical cache key for full-resolution image viewer textures so `.jxl` and `.jpg` share one cache entry.
pub fn hd_cache_key(url: &str) -> String {
    let canonical = crate::store::jxl_to_jpg_url(url);
    media_texture_key("hd_", &canonical)
}

/// Canonical cache key (`avt_<md5>`) for HTTP(S) user/group avatar URLs, shared across
/// sidebar, chat header, group members, and notification popups.
pub fn avatar_cache_key(url: &str) -> Option<String> {
    let u = url.trim();
    if u.is_empty()
        || u.ends_with("/default")
        || u.contains("default_avatar")
        || u.contains("avatar_default")
        || !(u.starts_with("http://") || u.starts_with("https://"))
    {
        return None;
    }
    let file_or_base = crate::chat::avatar_file_key(Some(u))
        .unwrap_or_else(|| u.split('?').next().unwrap_or(u).to_string());
    let hash = crate::crypto::md5_hex(&file_or_base);
    Some(format!("avt_{hash}"))
}

/// Resolve an unmasked notification popup's avatar URL, falling back to the matching
/// thread's current avatar if `popup_avatar_url` is absent or empty.
pub fn resolve_popup_avatar_url(
    masked: bool,
    popup_avatar_url: Option<&str>,
    thread_id: &str,
    threads: &[Thread],
) -> Option<String> {
    if masked {
        return None;
    }
    popup_avatar_url
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            if thread_id.is_empty() {
                return None;
            }
            threads
                .iter()
                .find(|t| t.id == thread_id)
                .and_then(|t| t.avatar.as_deref())
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(str::to_owned)
        })
}

fn media_texture_key(prefix: &str, url: &str) -> String {
    let hash = crate::crypto::md5_hex(url);
    format!("{prefix}{hash}")
}













thread_local! {
    static FRAME_TOUCHED_TEXTURES: std::cell::RefCell<HashSet<String>> =
        std::cell::RefCell::new(HashSet::new());
}

















/// `file://` URI for an absolute path, percent-encoding everything outside the RFC 3986
/// unreserved set (and `'`, which would break the GVariant string literal).
#[cfg_attr(any(target_os = "windows", target_os = "macos"), allow(dead_code))]
fn file_uri(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

// Lightweight Background Session Worker (2-thread Tokio pool, off-UI disk I/O)






/// Visual lifecycle state of the login QR stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrVisualState {
    Loading,
    Ready,
    Scanned,
    ExpiredOrFailed,
}

/// Produces an optically blurred, camera-unscannable copy of a QR image using a 3-pass separable box blur.
/// Owned RGBA raster exchanged between the worker and the GPUI frontend
#[derive(Clone, Debug, Default)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn from_rgba_unmultiplied(size: [usize; 2], pixels: &[u8]) -> Self {
        Self {
            width: size[0] as u32,
            height: size[1] as u32,
            pixels: pixels.to_vec(),
        }
    }
}

pub fn blur_qr_color_image(src: &RgbaImage) -> RgbaImage {
    let w = src.width as usize;
    let h = src.height as usize;
    if w == 0 || h == 0 || src.pixels.len() != w.saturating_mul(h) * 4 {
        return RgbaImage::default();
    }
    let radius = ((w.min(h) as f32 * 0.085).round() as usize).max(3).min(18);
    let mut buf: Vec<[f32; 3]> = src
        .pixels
        .chunks_exact(4)
        .map(|px| [px[0] as f32, px[1] as f32, px[2] as f32])
        .collect();
    let mut tmp = vec![[0.0_f32; 3]; buf.len()];
    let r_i = radius as isize;
    let win = (radius * 2 + 1) as f32;

    for _ in 0..3 {
        let w_max = (w - 1) as isize;
        for y in 0..h {
            let row = y * w;
            let mut acc = [0.0_f32; 3];
            for k in -r_i..=r_i {
                let sx = k.max(0).min(w_max) as usize;
                let p = buf[row + sx];
                acc[0] += p[0];
                acc[1] += p[1];
                acc[2] += p[2];
            }
            for x in 0..w {
                tmp[row + x] = [acc[0] / win, acc[1] / win, acc[2] / win];
                let x_i = x as isize;
                let sub_x = (x_i - r_i).max(0).min(w_max) as usize;
                let add_x = (x_i + r_i + 1).max(0).min(w_max) as usize;
                let p_sub = buf[row + sub_x];
                let p_add = buf[row + add_x];
                acc[0] += p_add[0] - p_sub[0];
                acc[1] += p_add[1] - p_sub[1];
                acc[2] += p_add[2] - p_sub[2];
            }
        }

        let h_max = (h - 1) as isize;
        for x in 0..w {
            let mut acc = [0.0_f32; 3];
            for k in -r_i..=r_i {
                let sy = k.max(0).min(h_max) as usize;
                let p = tmp[sy * w + x];
                acc[0] += p[0];
                acc[1] += p[1];
                acc[2] += p[2];
            }
            for y in 0..h {
                buf[y * w + x] = [acc[0] / win, acc[1] / win, acc[2] / win];
                let y_i = y as isize;
                let sub_y = (y_i - r_i).max(0).min(h_max) as usize;
                let add_y = (y_i + r_i + 1).max(0).min(h_max) as usize;
                let p_sub = tmp[sub_y * w + x];
                let p_add = tmp[add_y * w + x];
                acc[0] += p_add[0] - p_sub[0];
                acc[1] += p_add[1] - p_sub[1];
                acc[2] += p_add[2] - p_sub[2];
            }
        }
    }

    let mut pixels = Vec::with_capacity(buf.len() * 4);
    for p in buf {
        let r = (p[0] * 0.72 + 248.0 * 0.28).round().max(0.0).min(255.0) as u8;
        let g = (p[1] * 0.72 + 250.0 * 0.28).round().max(0.0).min(255.0) as u8;
        let b = (p[2] * 0.72 + 252.0 * 0.28).round().max(0.0).min(255.0) as u8;
        pixels.extend_from_slice(&[r, g, b, 255]);
    }
    RgbaImage {
        width: w as u32,
        height: h as u32,
        pixels,
    }
}

/// Classifies a raw QR error into a calm overlay headline, subtitle, and clean detail line.
pub fn format_qr_error_summary(raw: &str) -> (&'static str, &'static str, String) {
    let stripped = raw.trim().trim_start_matches("⚠️").trim();
    let stripped = stripped
        .strip_prefix("Quét QR thất bại hoặc hết hạn:")
        .or_else(|| stripped.strip_prefix("Xác nhận đăng nhập QR thất bại:"))
        .unwrap_or(stripped)
        .trim();
    let detail = if stripped.is_empty() {
        "Mã QR không còn hiệu lực.".to_string()
    } else {
        let mut chars = stripped.chars();
        match chars.next() {
            Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
            None => "Mã QR không còn hiệu lực.".to_string(),
        }
    };
    let lower = detail.to_lowercase();
    if lower.contains("18012") || lower.contains("giới hạn") || lower.contains("quá nhiều") {
        ("Tạm giới hạn tạo mã", "Vui lòng đợi rồi thử lại", detail)
    } else if lower.contains("hết thời gian")
        || lower.contains("hết hạn")
        || lower.contains("hết hiệu lực")
        || lower.contains("timeout")
        || lower.contains("expired")
    {
        ("Mã QR đã hết hạn", "Tải mã mới để tiếp tục quét", detail)
    } else {
        ("Không thể quét mã QR", "Tải mã mới để thử lại", detail)
    }
}

/// Formats remaining QR validity seconds as `MM:SS`.
pub fn format_qr_remaining(secs: u64) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

/// Pure layout geometry for the login screen across desktop 2-column and narrow 1-column widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoginLayoutMetrics {
    pub two_column: bool,
    pub shell_w: f32,
    pub left_w: f32,
    pub right_w: f32,
    pub pane_pad_x: f32,
    pub pane_pad_y: f32,
    pub qr_img_side: f32,
    pub qr_box_side: f32,
    pub top_pad: f32,
}

/// Computes responsive geometry for the login split shell without unchecked dynamic clamps.
pub fn compute_login_layout(avail_w: f32, avail_h: f32) -> LoginLayoutMetrics {
    let w = if avail_w.is_finite() && avail_w > 0.0 {
        avail_w
    } else {
        480.0
    };
    let h = if avail_h.is_finite() && avail_h > 0.0 {
        avail_h
    } else {
        360.0
    };
    let two_column = w >= 740.0;
    if two_column {
        let max_shell = (w - 48.0).max(320.0);
        let shell_w = max_shell.min(820.0).max(660.0_f32.min(max_shell));
        let left_w = (shell_w * 0.45).round().max(260.0);
        let right_w = (shell_w - left_w - 1.0).max(280.0);
        let pane_pad_x = if shell_w < 740.0 { 22.0 } else { 28.0 };
        let pane_pad_y = 26.0;
        let right_inner_w = (right_w - pane_pad_x * 2.0).max(180.0);
        let qr_box_side = (right_inner_w - 16.0).min(244.0).max(176.0);
        let qr_img_side = (qr_box_side - 24.0).max(152.0);
        let top_pad = ((h - 470.0) * 0.42).max(18.0);
        LoginLayoutMetrics {
            two_column: true,
            shell_w,
            left_w,
            right_w,
            pane_pad_x,
            pane_pad_y,
            qr_img_side,
            qr_box_side,
            top_pad,
        }
    } else {
        let outer_margin = if w < 420.0 { 16.0 } else { 32.0 };
        let max_shell = (w - outer_margin).max(180.0);
        let shell_w = max_shell.min(420.0);
        let pane_pad_x = if shell_w < 340.0 { 16.0 } else { 24.0 };
        let pane_pad_y = 20.0;
        let inner_w = (shell_w - pane_pad_x * 2.0).max(140.0);
        let qr_box_side = (inner_w - 8.0).min(244.0).max(140.0);
        let qr_img_side = (qr_box_side - 24.0).max(116.0);
        let top_pad = ((h - 520.0) * 0.30).max(14.0);
        LoginLayoutMetrics {
            two_column: false,
            shell_w,
            left_w: shell_w,
            right_w: shell_w,
            pane_pad_x,
            pane_pad_y,
            qr_img_side,
            qr_box_side,
            top_pad,
        }
    }
}


fn settings_default_animation_speed() -> f32 {
    1.0
}

fn default_scroll_speed() -> f32 {
    2.2
}


#[cfg(target_os = "windows")]
fn detect_windows_os_dark_mode() -> Option<bool> {
    /// Query HKCU\...\Personalize\AppsUseLightTheme without extra crate deps (0 = dark, 1 = light).
    type Hkey = isize;
    const HKEY_CURRENT_USER: Hkey = -0x7FFF_FFFF_isize; // 0x80000001
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            hkey: Hkey,
            lpSubKey: *const u16,
            lpValue: *const u16,
            dwFlags: u32,
            pdwType: *mut u32,
            pvData: *mut core::ffi::c_void,
            pcbData: *mut u32,
        ) -> i32;
    }
    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let subkey = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let val_name = to_wide("AppsUseLightTheme");
    let mut val: u32 = 1;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: Stack pointers (`val`, `size`) and null-terminated UTF-16 buffers stay valid across synchronous Win32 API call.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            val_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut val as *mut u32).cast(),
            &mut size,
        )
    };
    if rc == 0 {
        Some(val == 0)
    } else {
        None
    }
}

/// Advance a thread's local read-point monotonically using visible numeric IDs,
/// falling back to the last non-empty message ID when no numeric ID exists.
pub(crate) fn advance_thread_read_point(thread: &mut Thread) -> Option<String> {
    let before = thread.unread.last_seen_id.clone();
    thread.unread.read_visible(&thread.messages);
    if thread.unread.last_seen_id.is_none() {
        if let Some(last_id) = thread
            .messages
            .iter()
            .rev()
            .find_map(|m| (!m.id.is_empty()).then(|| m.id.clone()))
        {
            thread.unread.last_seen_id = Some(last_id);
        }
    }
    if thread.unread.last_seen_id.is_some() {
        thread.unread.last_seen_id.clone()
    } else {
        before
    }
}







pub fn tray_notification_body(mask_notifications: bool, body: &str) -> &str {
    if mask_notifications {
        "Bạn có thông báo mới"
    } else {
        body
    }
}



#[cfg(any(windows, test))]
#[derive(Debug, PartialEq, Eq)]
pub enum WindowsCloseAction {
    Quit,
    Minimize,
    Park,
}

#[cfg(any(windows, test))]
pub fn windows_close_action(quit: bool, close_to_tray: bool, active_call: bool) -> WindowsCloseAction {
    if quit || !close_to_tray {
        WindowsCloseAction::Quit
    } else if active_call {
        WindowsCloseAction::Minimize
    } else {
        WindowsCloseAction::Park
    }
}


pub(super) const AMI_FAT_CAT_ITEMS: &[(u64, &str, &[u8], &[u8])] = &[
    (999001, "01. Múa bụng cười hả hê", include_bytes!("assets/ami_fat_cat/ami_fat_cat_01.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_01.gif")),
    (999002, "02. Cúi chào tạm biệt (Bye)", include_bytes!("assets/ami_fat_cat/ami_fat_cat_02.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_02.gif")),
    (999003, "03. Xoa tay cười gian xảo", include_bytes!("assets/ami_fat_cat/ami_fat_cat_03.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_03.gif")),
    (999004, "04. Cười tít mắt cute", include_bytes!("assets/ami_fat_cat/ami_fat_cat_04.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_04.gif")),
    (999005, "05. Dậm chân giận dỗi", include_bytes!("assets/ami_fat_cat/ami_fat_cat_05.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_05.gif")),
    (999006, "06. Bắn tim yêu thương", include_bytes!("assets/ami_fat_cat/ami_fat_cat_06.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_06.gif")),
    (999007, "07. Khóc nức nở dưới vòi sen", include_bytes!("assets/ami_fat_cat/ami_fat_cat_07.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_07.gif")),
    (999008, "08. Nằm bẹp thở dài", include_bytes!("assets/ami_fat_cat/ami_fat_cat_08.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_08.gif")),
    (999009, "09. Mắt lấp lánh cầu xin", include_bytes!("assets/ami_fat_cat/ami_fat_cat_09.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_09.gif")),
    (999010, "10. Chống cằm mắt long lanh", include_bytes!("assets/ami_fat_cat/ami_fat_cat_10.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_10.gif")),
    (999011, "11. Ngửa cổ cười nắc nẻ", include_bytes!("assets/ami_fat_cat/ami_fat_cat_11.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_11.gif")),
    (999012, "12. Liếc xéo khó chịu", include_bytes!("assets/ami_fat_cat/ami_fat_cat_12.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_12.gif")),
    (999013, "13. Bò lết lén lút", include_bytes!("assets/ami_fat_cat/ami_fat_cat_13.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_13.gif")),
    (999014, "14. Ngồi trước bát ăn mặt kiêu", include_bytes!("assets/ami_fat_cat/ami_fat_cat_14.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_14.gif")),
    (999015, "15. Nhảy lắc mông rung lắc", include_bytes!("assets/ami_fat_cat/ami_fat_cat_15.png"), include_bytes!("assets/ami_fat_cat/ami_fat_cat_15.gif")),
];

pub(super) fn get_ami_fat_cat_gif(sticker_id: u64) -> Option<(&'static str, &'static [u8], &'static [u8])> {
    AMI_FAT_CAT_ITEMS
        .iter()
        .find(|&&(sid, _, _, _)| sid == sticker_id)
        .map(|&(_, label, png, gif)| (label, png, gif))
}

pub(super) const AMI_FAT_CAT_CATE_ID: u64 = 99901;

pub fn clamp_progress_fraction(frac: f32) -> f32 {
    if frac.is_finite() {
        frac.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn sanitize_sidebar_preview_text(raw: &str) -> String {
    sanitize_sidebar_preview(raw).1
}

/// Sanitize Zalo internal shortcode tokens and raw bracket markers for sidebar previews.
fn sanitize_sidebar_preview(raw: &str) -> (Option<bool>, String) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (None, String::new());
    }
    let call_icon = if trimmed.starts_with("📹")
        || trimmed.starts_with("Cuộc gọi video")
        || trimmed.contains("Cuộc gọi video")
    {
        Some(true)
    } else if trimmed.starts_with("📞")
        || trimmed.starts_with("Cuộc gọi thoại")
        || trimmed.contains("Cuộc gọi thoại")
    {
        Some(false)
    } else {
        None
    };
    let stripped = trimmed
        .trim_start_matches('📞')
        .trim_start_matches('📹')
        .trim();
    let mut out = String::with_capacity(stripped.len());
    let mut rest = stripped;
    while let Some(start) = rest.find("[^") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("^]") {
            let token = &after[..end];
            if !token.is_empty()
                && token.bytes().all(|b| b.is_ascii_digit() || b == b',')
            {
                out.push_str("Nhãn dán");
                rest = &after[end + 2..];
                continue;
            }
        }
        out.push_str("[^");
        rest = after;
    }
    out.push_str(rest);
    let converted = crate::chat::text_emoticons_to_emoji(&out);
    let preview = converted.trim();
    let cleaned = if preview.contains("#ami_") {
        "Nhãn dán".to_string()
    } else if let Some(rest) = preview.strip_prefix("[Hình ảnh] ") {
        format!("Ảnh: {}", rest.trim())
    } else if let Some(rest) = preview.strip_prefix("[Tập tin] ") {
        format!("Tệp: {}", rest.trim())
    } else if let Some(rest) = preview
        .strip_prefix("[Link] ")
        .or_else(|| preview.strip_prefix("[Liên kết] "))
    {
        format!("Liên kết: {}", rest.trim())
    } else if preview.starts_with("[Nhãn dán] ") || preview == "[Nhãn dán]" {
        "Nhãn dán".to_string()
    } else {
        match preview {
            "/-" => "Biểu cảm".to_string(),
            "[Hình ảnh]" => "Hình ảnh".to_string(),
            "[Link]" | "[Liên kết]" => "Liên kết".to_string(),
            other => other.to_string(),
        }
    };
    (call_icon, cleaned)
}

pub(crate) fn merge_sent_message(thread: &mut Thread, message: ChatMessage) {
    crate::chat::merge_sent_message(thread, message);
}

pub(crate) fn default_quick_reply_items() -> Vec<String> {
    vec![
        "Anh/em đang bận chút, lát gọi lại nhé!".into(),
        "Đang trong cuộc họp, nhắn tin giúp mình nhé.".into(),
        "Hiện không tiện nghe máy, có việc gì gấp không ạ?".into(),
        "Đang ngoài đường ồn quá, lát về mình gọi lại nha.".into(),
    ]
}

pub fn sync_report_has_issue(report: Option<&crate::history_sync::PhoneSyncReport>) -> (bool, bool) {
    match report {
        Some(rep) if rep.failure_reason.is_some() || rep.error.is_some() => (true, false),
        Some(rep) if !rep.warnings.is_empty() => (false, true),
        _ => (false, false),
    }
}

/// Builds a concise, live hover tooltip for the sidebar Sync Center button.
pub fn sync_sidebar_tooltip(
    phone_busy: bool,
    history_busy: bool,
    phone_progress: f32,
    phone_status: &str,
    snapshot: Option<&crate::sync_state::SyncProgressSnapshot>,
    report: Option<&crate::history_sync::PhoneSyncReport>,
) -> String {
    if phone_busy {
        let safe_prog = clamp_progress_fraction(phone_progress);
        let pct = (safe_prog * 100.0).round() as u32;
        if let Some(snap) = snapshot {
            let batches = match snap.total_batches {
                Some(total) if total > 0 => format!("Gói {}/{}", snap.received_batches, total),
                _ if snap.received_batches > 0 => format!("{} gói", snap.received_batches),
                _ => "Đang chờ gói".to_string(),
            };
            let state = match &snap.step {
                crate::sync_state::SyncSessionStep::WaitingConfirm => {
                    "Đang chờ xác nhận trên điện thoại"
                }
                crate::sync_state::SyncSessionStep::Preparing => {
                    "Điện thoại đang chuẩn bị dữ liệu"
                }
                crate::sync_state::SyncSessionStep::ReceivingBackup => "Đang nhận dữ liệu",
                crate::sync_state::SyncSessionStep::Fulfilled => "Đang lưu vào cơ sở dữ liệu",
                crate::sync_state::SyncSessionStep::FallbackV1 => "Đang dùng Sync V1 dự phòng",
                _ => "Đang đồng bộ từ điện thoại",
            };
            if snap.imported_messages > 0 {
                return format!(
                    "Trung tâm đồng bộ · {pct}% · {state} ({batches} · +{} tin)",
                    snap.imported_messages
                );
            }
            return format!("Trung tâm đồng bộ · {pct}% · {state} ({batches})");
        }
        if !phone_status.trim().is_empty() {
            return format!("Trung tâm đồng bộ · {pct}% · {}", phone_status.trim());
        }
        return format!("Trung tâm đồng bộ · Đang đồng bộ điện thoại ({pct}%)");
    }
    if history_busy {
        return "Trung tâm đồng bộ · Đang đồng bộ lịch sử Nhóm & Cloud…".to_string();
    }
    let (has_err, has_warn) = sync_report_has_issue(report);
    if !phone_status.trim().is_empty() {
        let prefix = if has_err {
            "Đồng bộ gần nhất gặp lỗi"
        } else if has_warn {
            "Đồng bộ gần nhất có cảnh báo"
        } else {
            "Trung tâm đồng bộ"
        };
        return format!("{prefix} · {} (Bấm để mở)", phone_status.trim());
    }
    "Trung tâm đồng bộ (Điện thoại, Nhóm & Cloud)".to_string()
}

/// Select the most recent non-hidden conversation when startup loads sidebar summaries without message bodies.
pub fn startup_selected_thread_index(threads: &[Thread], hidden: &HashSet<String>) -> Option<usize> {
    let newest = |thread: &Thread| {
        crate::clock::normalize_ts_ms(
            thread
                .messages
                .last()
                .map_or(thread.presentation.last_message_ts, |m| m.ts),
        )
    };
    threads
        .iter()
        .enumerate()
        .filter(|(_, thread)| !thread.presentation.hidden && !hidden.contains(&thread.id))
        .max_by_key(|(_, thread)| newest(thread))
        .or_else(|| threads.iter().enumerate().max_by_key(|(_, thread)| newest(thread)))
        .map(|(index, _)| index)
}

impl LocalHistoryRequest {
    pub fn new(account: &str, thread_id: &str, epoch: u64, sequence: u64) -> Self {
        Self {
            account: account.into(),
            thread_id: thread_id.into(),
            epoch,
            sequence,
        }
    }

    pub fn is_current(
        &self,
        pending: Option<&Self>,
        account: &str,
        thread_id: &str,
        epoch: u64,
    ) -> bool {
        pending == Some(self) && self.targets(account, thread_id, epoch)
    }

    pub(super) fn targets(&self, account: &str, thread_id: &str, epoch: u64) -> bool {
        self.account == account && self.thread_id == thread_id && self.epoch == epoch
    }

    pub(super) fn account(&self) -> &str {
        &self.account
    }

    pub(super) fn thread_id(&self) -> &str {
        &self.thread_id
    }

    pub(super) fn epoch(&self) -> u64 {
        self.epoch
    }
}

/// Maps a typed [`crate::sync_state::SyncFailureReason`] to a concise Vietnamese diagnostic string.
pub fn sync_failure_reason_label(reason: &crate::sync_state::SyncFailureReason) -> String {
    use crate::sync_state::SyncFailureReason;
    match reason {
        SyncFailureReason::ConnectTimeout => {
            "Hết thời gian chờ điện thoại kết nối và xác nhận yêu cầu đồng bộ.".to_string()
        }
        SyncFailureReason::BatchTimeout => {
            "Hết thời gian chờ điện thoại gửi gói dữ liệu đồng bộ.".to_string()
        }
        SyncFailureReason::WakeupTimeout => {
            "Hết thời gian chờ điện thoại thức dậy và tiếp tục đồng bộ.".to_string()
        }
        SyncFailureReason::SessionRecordTimeout => {
            "Hết thời gian chờ khóa phiên giải mã từ điện thoại.".to_string()
        }
        SyncFailureReason::UserRejected => {
            "Điện thoại đã từ chối yêu cầu đồng bộ.".to_string()
        }
        SyncFailureReason::UserCancelled => {
            "Người dùng đã hủy yêu cầu đồng bộ.".to_string()
        }
        SyncFailureReason::MobileBusy => {
            "Điện thoại đang bận đồng bộ hoặc khôi phục dữ liệu.".to_string()
        }
        SyncFailureReason::MobileLowStorage => {
            "Điện thoại không đủ dung lượng trống để chuẩn bị dữ liệu đồng bộ.".to_string()
        }
        SyncFailureReason::MobileLogout => {
            "Zalo trên điện thoại đã đăng xuất.".to_string()
        }
        SyncFailureReason::SocketClosed => {
            "Kết nối WebSocket bị ngắt trong quá trình đồng bộ.".to_string()
        }
        SyncFailureReason::ProtocolError(code) => {
            format!("Lỗi giao thức đồng bộ từ máy chủ Zalo (mã {code}).")
        }
        SyncFailureReason::CryptoError => {
            "Lỗi giải mã hoặc xác thực gói dữ liệu đồng bộ.".to_string()
        }
    }
}

/// Formats an accurate Vietnamese completion summary for a finished phone sync run.
pub fn phone_sync_completion_message(
    report: &crate::history_sync::PhoneSyncReport,
    cancelled: bool,
    phone_error: Option<&str>,
) -> String {
    use crate::history_sync::PhoneSyncProtocol;
    use crate::sync_state::SyncFailureReason;

    let discover_note = if report.conversations_discovered > 0 {
        format!(", phát hiện {} hội thoại", report.conversations_discovered)
    } else {
        String::new()
    };
    let warning_note = report
        .warnings
        .first()
        .map(|first| {
            format!(
                " · {} cảnh báo (vd. {})",
                report.warnings.len(),
                crate::history_sync::sanitize_sync_warning(first)
            )
        })
        .unwrap_or_default();

    if cancelled || matches!(report.failure_reason, Some(SyncFailureReason::UserCancelled)) {
        if report.phone_added > 0 || report.cloud_added > 0 || report.added > 0 {
            let mut parts = Vec::new();
            if report.phone_added > 0 {
                parts.push(format!("{} tin từ điện thoại", report.phone_added));
            }
            if report.cloud_added > 0 {
                parts.push(format!("{} tin từ Cloud/Nhóm", report.cloud_added));
            }
            if parts.is_empty() {
                parts.push(format!("{} tin mới", report.added));
            }
            return format!(
                "Đã dừng đồng bộ (đã lưu {}; {} hội thoại{discover_note}).{warning_note}",
                parts.join(" và "),
                report.active_threads
            );
        }
        return "Đã hủy đồng bộ tin nhắn từ điện thoại.".to_string();
    }

    if let Some(reason) = report.failure_reason.as_ref() {
        let reason_text = sync_failure_reason_label(reason);
        if report.phone_added > 0 || report.cloud_added > 0 || report.added > 0 {
            let mut parts = Vec::new();
            if report.phone_added > 0 {
                parts.push(format!("{} tin từ điện thoại", report.phone_added));
            }
            if report.cloud_added > 0 {
                parts.push(format!("{} tin từ Cloud/Nhóm", report.cloud_added));
            }
            if parts.is_empty() {
                parts.push(format!("{} tin mới", report.added));
            }
            return format!(
                "⚠️ Đồng bộ chưa hoàn tất ({reason_text}) Đã lưu {} ({} hội thoại{discover_note}).{warning_note}",
                parts.join(" và "),
                report.active_threads
            );
        }
        return format!("⚠️ Đồng bộ điện thoại không thành công: {reason_text}{warning_note}");
    }

    match report.protocol {
        PhoneSyncProtocol::V2 | PhoneSyncProtocol::V1 => {
            let proto_label = match report.protocol {
                PhoneSyncProtocol::V2 => "Sync V2",
                PhoneSyncProtocol::V1 => "Sync V1",
                PhoneSyncProtocol::CloudOnly => "Cloud/Nhóm",
            };
            let prefix = if !report.warnings.is_empty() {
                "Đồng bộ chưa đầy đủ"
            } else {
                "Đã hoàn tất đồng bộ"
            };
            if report.phone_added > 0 {
                if report.cloud_added > 0 {
                    format!(
                        "{prefix} ({proto_label}): {} tin mới từ điện thoại và {} tin từ Cloud/Nhóm ({} hội thoại{discover_note}).{warning_note}",
                        report.phone_added, report.cloud_added, report.active_threads
                    )
                } else {
                    format!(
                        "{prefix} ({proto_label}): {} tin mới từ điện thoại ({} hội thoại{discover_note}).{warning_note}",
                        report.phone_added, report.active_threads
                    )
                }
            } else if report.cloud_added > 0 {
                format!(
                    "{prefix} ({proto_label}): điện thoại đã xác nhận, không có tin mới (đã cập nhật mới nhất) · {} tin mới từ Cloud/Nhóm ({} hội thoại{discover_note}).{warning_note}",
                    report.cloud_added, report.active_threads
                )
            } else {
                format!(
                    "{prefix} ({proto_label}): điện thoại đã xác nhận, không có tin nhắn mới (dữ liệu đã cập nhật mới nhất, {} hội thoại{discover_note}).{warning_note}",
                    report.active_threads
                )
            }
        }
        PhoneSyncProtocol::CloudOnly => {
            let err_detail = report.error.as_deref().or(phone_error);
            let cloud_count = report.cloud_added.max(report.added);
            if let Some(err) = err_detail {
                if cloud_count > 0 {
                    let prefix = if !report.warnings.is_empty() {
                        "Đồng bộ chưa đầy đủ"
                    } else {
                        "Đã hoàn tất Cloud/Nhóm"
                    };
                    format!(
                        "{prefix}: {cloud_count} tin mới từ Cloud/Nhóm ({} hội thoại{discover_note}). Không đồng bộ được từ điện thoại: {err}{warning_note}",
                        report.active_threads
                    )
                } else {
                    format!("⚠️ Đồng bộ thất bại: {err}{warning_note}")
                }
            } else {
                let prefix = if !report.warnings.is_empty() {
                    "Đồng bộ chưa đầy đủ"
                } else {
                    "Đã hoàn tất"
                };
                format!(
                    "{prefix} đồng bộ Cloud/Nhóm: {cloud_count} tin mới ({} hội thoại{discover_note}).{warning_note}",
                    report.active_threads
                )
            }
        }
    }
}
