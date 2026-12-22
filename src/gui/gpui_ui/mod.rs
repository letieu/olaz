mod render;
mod theme;
pub mod vim;
pub use theme::{canonical_theme_id, preferred_mono_font};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::assets::AllAssets;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::{ActiveTheme, Theme, TitleBar};
use gpui_kit::Focusable as _;
use gpui_kit::{
    actions, prelude::*, px, size, App, Bounds, Context, Entity, FocusHandle, Image as GpuiImage,
    ImageFormat, KeyBinding, Pixels, Render, Subscription, Task, Window, WindowBounds, WindowOptions,
};

use super::{messages, AppSettings, GuiEvent, GuiTx, WorkerCmd};
use crate::chat::{ChatMessage, Thread};

pub(super) const APP_NAME: &str = "Olaz";
pub(super) const MESSAGE_RENDER_WINDOW: usize = 240;

/// Frames a yank highlight stays visible (frame-counted, no timer). At 60fps
/// that is a ~400ms fade.
pub(super) const COPY_FLASH_FRAMES: u32 = 24;

/// A saved composer preset: text, a file path, or an image path (with optional caption).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MessagePreset {
    pub name: String,
    pub text: String,
    pub path: String,
    /// Backing file inside `presets/` for file-based presets (empty for legacy
    /// settings-only presets). Deleting the preset deletes this file.
    pub file: String,
}

impl MessagePreset {
    pub fn kind(&self) -> &'static str {
        let path = self.path.trim();
        if path.is_empty() {
            "text"
        } else if super::attachments::is_image_path(std::path::Path::new(path)) {
            "image"
        } else {
            "file"
        }
    }

    pub fn hint(&self) -> String {
        let path = self.path.trim();
        if path.is_empty() {
            let line = self.text.lines().next().unwrap_or("").trim();
            let preview: String = line.chars().take(40).collect();
            if line.is_empty() {
                "text".to_string()
            } else if line.chars().count() > 40 {
                format!("text · {preview}…")
            } else {
                format!("text · {preview}")
            }
        } else {
            let file = std::path::Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path);
            if self.text.trim().is_empty() {
                format!("{} · {file}", self.kind())
            } else {
                format!("{} · {file} + caption", self.kind())
            }
        }
    }
}

/// Replace an existing preset with the same (case-insensitive) name, else append.
/// Returns `true` when an existing preset was replaced.
pub fn upsert_preset(presets: &mut Vec<MessagePreset>, preset: MessagePreset) -> bool {
    let name = preset.name.trim().to_string();
    if name.is_empty() {
        return false;
    }
    if let Some(existing) = presets
        .iter_mut()
        .find(|p| p.name.trim().eq_ignore_ascii_case(&name))
    {
        *existing = preset;
        true
    } else {
        presets.push(preset);
        false
    }
}

/// Folder (relative to the data dir the app chdirs into) holding file-based
/// presets: one file per preset, filename = preset name. Edit with any editor.
pub fn preset_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("presets")
}

fn preset_is_text_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "txt" | "md" | "text" | "log")
}

/// Scan `dir` (non-recursive) into presets: text-like files become text
/// presets (content read now), everything else becomes a file/image preset
/// referencing the file. Hidden files are skipped; result sorted by name.
pub fn scan_preset_files(dir: &std::path::Path) -> Vec<MessagePreset> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<MessagePreset> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if file_name.starts_with('.') || file_name.trim().is_empty() {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(file_name)
            .to_string();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let file_str = path.to_string_lossy().into_owned();
        let text_like = preset_is_text_ext(ext)
            || (ext.is_empty()
                && std::fs::metadata(&path).map(|m| m.len() <= 1_048_576).unwrap_or(false)
                && std::fs::read_to_string(&path).is_ok_and(|s| !s.is_empty()));
        if text_like && ext.is_empty() {
            // Extensionless: text only when it actually reads as UTF-8 text.
            match std::fs::read_to_string(&path) {
                Ok(text) => out.push(MessagePreset { name, text, path: String::new(), file: file_str }),
                Err(_) => out.push(MessagePreset { name, text: String::new(), path: file_str.clone(), file: file_str }),
            }
        } else if text_like {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            out.push(MessagePreset { name, text, path: String::new(), file: file_str });
        } else {
            out.push(MessagePreset { name, text: String::new(), path: file_str.clone(), file: file_str });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// File presets first; legacy settings presets fill the rest by name.
/// A settings entry with both text and a path (caption combo) replaces the
/// same-named file preset so its caption is not lost.
pub fn merged_presets(file_presets: &[MessagePreset], saved: &[MessagePreset]) -> Vec<MessagePreset> {
    let mut out: Vec<MessagePreset> = file_presets.to_vec();
    for preset in saved {
        let key = preset.name.trim().to_lowercase();
        if let Some(existing) = out.iter_mut().find(|p| p.name.trim().to_lowercase() == key) {
            if !preset.text.trim().is_empty() && !preset.path.trim().is_empty() {
                let file = existing.file.clone();
                *existing = preset.clone();
                existing.file = file;
            }
        } else {
            out.push(preset.clone());
        }
    }
    out
}

/// Filename-safe preset name: path separators and control/Windows-illegal
/// chars become `-`, whitespace collapses to `-`, leading dots stripped.
pub fn sanitize_preset_name(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true; // also strips leading separators/dots
    for ch in name.trim().chars() {
        if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '.') {
            if !last_dash {
                out.push('-');
                last_dash = true;
            }
        } else if ch.is_whitespace() {
            if !last_dash {
                out.push('-');
                last_dash = true;
            }
        } else {
            out.push(ch);
            last_dash = false;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// Destination file for saving preset `name`: `<dir>/<sanitized-name>.<ext>`,
/// ext from the source file or `txt` for text presets.
pub fn preset_file_destination(
    dir: &std::path::Path,
    name: &str,
    source: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    let stem = sanitize_preset_name(name);
    if stem.is_empty() {
        return None;
    }
    let ext = source
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .filter(|e| !e.is_empty())
        .unwrap_or("txt");
    Some(dir.join(format!("{stem}.{ext}")))
}

/// `@name` token at the end of the composer text (preset quick-insert), like
/// `emoji_token_prefix` but for `@` and allowing `-` in names.
pub fn preset_token_prefix(input: &str) -> Option<String> {
    let token = input.rsplit(char::is_whitespace).next()?;
    let rest = token.strip_prefix('@')?;
    if rest.is_empty()
        || !rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return None;
    }
    Some(rest.to_string())
}

/// `@name` token ending at `cursor` (byte index) in `text`: returns
/// `(name-prefix, byte index of '@')`. The `@` must start the token
/// (preceded by whitespace/start) so emails like `me@x` don’t match.
pub fn preset_token_at_cursor(text: &str, cursor: usize) -> Option<(String, usize)> {
    let cursor = cursor.min(text.len());
    let head = &text[..cursor];
    // Bare `@` at the cursor opens the full list (empty prefix matches all).
    if let Some(at) = head.strip_suffix('@').map(|h| h.len()) {
        if at == 0 || head[..at].chars().next_back().is_some_and(char::is_whitespace) {
            return Some((String::new(), at));
        }
        return None;
    }
    let mut start = head.len();
    for (idx, ch) in head.char_indices().rev() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            start = idx;
        } else {
            break;
        }
    }
    if start == head.len() || start == 0 {
        return None;
    }
    let at = start - 1;
    if !head.is_char_boundary(at) || !head[at..].starts_with('@') {
        return None;
    }
    if at > 0 {
        let prev = head[..at].chars().next_back()?;
        if !prev.is_whitespace() {
            return None;
        }
    }
    Some((head[start..].to_string(), at))
}

/// Best accent-folded match score of a preset's name, text or file path.
pub fn preset_search_score(preset: &MessagePreset, query: &str) -> Option<i32> {
    let query = query.trim();
    if query.is_empty() {
        return Some(0);
    }
    palette_match_score(&preset.name, query)
        .map(|s| s + 120)
        .or_else(|| palette_match_score(&preset.text, query))
        .or_else(|| palette_match_score(&preset.path, query))
}

/// All presets matching `prefix`, best score first (name tie-break).
/// An empty prefix matches every preset, sorted by name.
pub fn preset_matches(presets: &[MessagePreset], prefix: &str) -> Vec<MessagePreset> {
    let mut scored: Vec<(i32, &MessagePreset)> = presets
        .iter()
        .filter_map(|p| preset_search_score(p, prefix).map(|s| (s, p)))
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()))
    });
    scored.into_iter().map(|(_, p)| p.clone()).collect()
}

actions!(
    zalo,
    [
        CommandPalette,
        OpenSettings,
        ShowShortcuts,
        FocusSearch,
        FocusComposer,
        NextThread,
        PrevThread,
        RefreshThreads,
        RefreshThreadsManual,
        SyncHistory,
        SyncPhone,
        ToggleInfo,
        ReplyLast,
        AttachFile,
        Quit,
        CloseWindow,
    ]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum FocusTarget {
    Keep,
    Chat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Normal,
    Insert,
    Visual,
    Search,
    Command,
}

impl Mode {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Insert => "INSERT",
            Self::Visual => "VISUAL",
            Self::Search => "SEARCH",
            Self::Command => "COMMAND",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Overlay {
    None,
    Palette,
    Settings,
    Shortcuts,
    Image,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LoginTab {
    Qr,
    Password,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SettingsTab {
    Appearance,
    Chat,
    Presets,
    Privacy,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum QrState {
    Loading,
    Ready,
    Scanned,
    Failed,
}

#[derive(Clone)]
pub(super) struct PaletteItem {
    pub(super) title: String,
    pub(super) hint: String,
    pub(super) action: PaletteAction,
    pub(super) avatar_url: Option<String>,
    pub(super) avatar_label: String,
    pub(super) avatar_key: String,
    pub(super) unread: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PaletteFolder {
    None,
    Pinned,
    Later,
    Messages,
    Presets,
    FindPhone,
    FindOa,
    FriendRequests,
}

#[derive(Clone)]
pub(super) enum PaletteAction {
    Thread(String),
    OpenPinnedFolder,
    OpenLaterFolder,
    OpenMessagesFolder,
    OpenPresetsFolder,
    OpenFindPhoneFolder,
    OpenFindOaFolder,
    OpenFriendRequestsFolder,
    FriendRequestThread(String),
    FriendRequestEntry(crate::chat::FriendRequestEntry),
    SearchByPhone(String),
    SearchByOa(String),
    SavePresetPrompt,
    UsePreset(String),
    Message {
        thread_id: String,
        message_id: String,
    },
    Command(PaletteCommand),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PaletteCommand {
    OpenSettings,
    ShowShortcuts,
    RefreshThreads,
    RefreshManual,
    SyncHistory,
    SyncPhone,
    ToggleTheme,
    ToggleInfo,
    ReplyLast,
    MarkUnread,
    TogglePin,
    ToggleMute,
    DeleteMessage,
    NextUnread,
    PrevUnread,
    DeferThread,
    HandleDone,
    AttachFile,
    InsertPreset,
    SaveComposerPreset,
    ExportCookie,
    SendFriendRequest,
    AcceptFriendRequest,
    RejectFriendRequest,
    CancelFriendRequest,
}

/// Incoming-request ids in this load that were not already surfaced.
/// Prunes `seen` to ids still pending (so a later re-request notifies again),
/// then inserts and returns the new ones (list entries first, then
/// batch-checked statuses).
pub fn detect_new_incoming_friend_requests(
    entries: &[crate::chat::FriendRequestEntry],
    statuses: &[(String, crate::chat::FriendshipStatus)],
    seen: &mut HashSet<String>,
) -> Vec<String> {
    use crate::chat::FriendshipStatus;
    let mut current: HashSet<String> = HashSet::new();
    for e in entries {
        if e.incoming {
            current.insert(e.user_id.clone());
        }
    }
    for (user_id, status) in statuses {
        if *status == FriendshipStatus::IncomingPending {
            current.insert(user_id.clone());
        }
    }
    seen.retain(|id| current.contains(id));
    let mut out: Vec<String> = Vec::new();
    for e in entries {
        if e.incoming && seen.insert(e.user_id.clone()) {
            out.push(e.user_id.clone());
        }
    }
    for (user_id, status) in statuses {
        if *status == FriendshipStatus::IncomingPending && seen.insert(user_id.clone()) {
            out.push(user_id.clone());
        }
    }
    out
}

/// English label for a friendship status (info panel + palette hints).
pub fn friendship_status_label(status: crate::chat::FriendshipStatus) -> &'static str {
    use crate::chat::FriendshipStatus::*;
    match status {
        Friend => "Friend",
        OutgoingPending => "Request sent",
        IncomingPending => "Incoming request",
        Stranger => "Not friends",
        Unknown => "Unknown",
    }
}

/// Normalized phone query for the find-by-phone palette folder, when the typed
/// text is phone-shaped (digits plus `+`, spaces, dashes, dots, parens) and long enough.
pub fn phone_search_query(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-' | '.' | '(' | ')'))
    {
        return None;
    }
    let normalized = crate::chat::normalize_phone_for_lookup(trimmed);
    (normalized.len() >= 9).then_some(normalized)
}

/// Normalized OA id for the find-by-OA palette folder, when the typed text is a numeric id.
pub fn oa_search_query(raw: &str) -> Option<String> {
    let normalized = crate::chat::normalize_oa_id(raw);
    crate::chat::is_valid_numeric_thread_id(&normalized).then_some(normalized)
}

pub fn step_index(current: usize, delta: isize, min: usize, max_exclusive: usize) -> Option<usize> {
    if max_exclusive == 0 || min >= max_exclusive {
        return None;
    }
    let next = current as isize + delta;
    if next < min as isize || next >= max_exclusive as isize {
        return None;
    }
    Some(next as usize)
}

/// Inclusive `(min, max)` message-index range covered by a visual selection.
pub fn visual_range(anchor: usize, cursor: usize) -> (usize, usize) {
    (anchor.min(cursor), anchor.max(cursor))
}

/// Clamp a char offset to the last char of `text` (0 for empty text).
pub fn clamp_char_offset(text: &str, offset: usize) -> usize {
    match text.chars().count() {
        0 => 0,
        count => offset.min(count - 1),
    }
}

/// Step the char cursor one char, wrapping across messages and skipping
/// system notices; stays put at the buffer ends.
pub fn step_char_cursor(
    messages: &[ChatMessage],
    current: usize,
    offset: usize,
    delta: isize,
) -> (usize, usize) {
    let Some(msg) = messages.get(current) else {
        return (current, offset);
    };
    let offset = clamp_char_offset(&msg.text, offset);
    let find = |from: usize, step: isize| {
        let mut ix = from as isize + step;
        while ix >= 0 && (ix as usize) < messages.len() {
            if !messages::is_system_notice_message(&messages[ix as usize]) {
                return Some(ix as usize);
            }
            ix += step;
        }
        None
    };
    if delta > 0 {
        if offset + 1 < msg.text.chars().count() {
            (current, offset + 1)
        } else if let Some(next) = find(current, 1) {
            (next, 0)
        } else {
            (current, offset)
        }
    } else if offset > 0 {
        (current, offset - 1)
    } else if let Some(prev) = find(current, -1) {
        (
            prev,
            clamp_char_offset(&messages[prev].text, usize::MAX),
        )
    } else {
        (current, offset)
    }
}

/// Word motion over all messages as one buffer (messages separated by a
/// virtual newline; system/empty messages skipped). `kind` is `w`/`b`/`e`;
/// `big` treats any non-whitespace run as one word (vim `W/B/E`).
pub fn word_step(
    messages: &[ChatMessage],
    pos: (usize, usize),
    kind: char,
    big: bool,
) -> (usize, usize) {
    enum Entry {
        Sep,
        Ch(usize, usize, char),
    }
    let mut entries: Vec<Entry> = Vec::new();
    for (index, msg) in messages.iter().enumerate() {
        if messages::is_system_notice_message(msg) || msg.text.is_empty() {
            continue;
        }
        if !entries.is_empty() {
            entries.push(Entry::Sep);
        }
        for (offset, ch) in msg.text.chars().enumerate() {
            entries.push(Entry::Ch(index, offset, ch));
        }
    }
    if entries.is_empty() {
        return pos;
    }
    let class = |entry: &Entry| match entry {
        Entry::Sep => 0,
        Entry::Ch(_, _, ch) => {
            if ch.is_whitespace() {
                0
            } else if big || ch.is_alphanumeric() || *ch == '_' {
                1
            } else {
                2
            }
        }
    };
    let len = entries.len();
    let mut i = entries
        .iter()
        .position(|e| matches!(e, Entry::Ch(m, o, _) if (*m, *o) >= pos))
        .unwrap_or(len - 1);
    match kind {
        'b' => {
            if i > 0 {
                i -= 1;
                while i > 0 && class(&entries[i]) == 0 {
                    i -= 1;
                }
                if class(&entries[i]) != 0 {
                    let c = class(&entries[i]);
                    while i > 0 && class(&entries[i - 1]) == c {
                        i -= 1;
                    }
                }
            }
        }
        'e' => {
            if i + 1 < len {
                i += 1;
                while i < len && class(&entries[i]) == 0 {
                    i += 1;
                }
                if i < len {
                    let c = class(&entries[i]);
                    while i + 1 < len && class(&entries[i + 1]) == c {
                        i += 1;
                    }
                }
            }
        }
        _ => {
            let c = class(&entries[i]);
            if c != 0 {
                while i < len && class(&entries[i]) == c {
                    i += 1;
                }
            }
            while i < len && class(&entries[i]) == 0 {
                i += 1;
            }
        }
    }
    while i < len {
        if let Entry::Ch(m, o, _) = entries[i] {
            return (m, o);
        }
        i += 1;
    }
    while i > 0 {
        i -= 1;
        if let Entry::Ch(m, o, _) = entries[i] {
            return (m, o);
        }
    }
    pos
}

/// Normalize an anchor/cursor `(message, char)` pair into reading order.
pub fn visual_order(
    anchor: (usize, usize),
    cursor: (usize, usize),
) -> ((usize, usize), (usize, usize)) {
    if anchor <= cursor {
        (anchor, cursor)
    } else {
        (cursor, anchor)
    }
}

/// Char range `(start, end)` a message at `index` contributes to a visual
/// selection; `linewise` takes the whole message. Offsets clamp at use.
pub fn visual_message_char_range(
    anchor: (usize, usize),
    cursor: (usize, usize),
    linewise: bool,
    index: usize,
) -> Option<(usize, usize)> {
    let ((start_msg, start_off), (end_msg, end_off)) = visual_order(anchor, cursor);
    if index < start_msg || index > end_msg {
        return None;
    }
    if linewise {
        return Some((0, usize::MAX));
    }
    let start = if index == start_msg { start_off } else { 0 };
    let end = if index == end_msg { end_off } else { usize::MAX };
    Some((start, end))
}

/// Byte range of the inclusive char range in `text`, clamped to its chars.
pub fn char_range_to_bytes(text: &str, start: usize, end: usize) -> Option<std::ops::Range<usize>> {
    let count = text.chars().count();
    if count == 0 {
        return None;
    }
    let start = start.min(count - 1);
    let end = end.min(count - 1).max(start);
    let mut start_byte = text.len();
    let mut end_byte = text.len();
    for (index, (byte, ch)) in text.char_indices().enumerate() {
        if index == start {
            start_byte = byte;
        }
        if index == end {
            end_byte = byte + ch.len_utf8();
            break;
        }
    }
    Some(start_byte..end_byte)
}

/// Text of the inclusive charwise `anchor`..`cursor` selection, plus how many
/// messages contributed. Whole-message selections join with a blank line;
/// selections that cut a message join with a single newline. System notices
/// and whitespace-only whole messages are skipped.
pub fn visual_selection_text(
    messages: &[ChatMessage],
    anchor: (usize, usize),
    cursor: (usize, usize),
    linewise: bool,
) -> (String, usize) {
    let ((lo, lo_off), (hi, hi_off)) = visual_order(anchor, cursor);
    let Some(range) = messages.get(lo..=hi) else {
        return (String::new(), 0);
    };
    let mut segments: Vec<(String, bool)> = Vec::new();
    for (offset, msg) in range.iter().enumerate() {
        if messages::is_system_notice_message(msg) {
            continue;
        }
        let index = lo + offset;
        let chars: Vec<char> = msg.text.chars().collect();
        if chars.is_empty() {
            continue;
        }
        let last = chars.len() - 1;
        let start = clamp_char_offset(&msg.text, if index == lo { lo_off } else { 0 });
        let end = clamp_char_offset(&msg.text, if index == hi { hi_off } else { last });
        let (start, end) = if linewise {
            (0, last)
        } else {
            (start, end.max(start))
        };
        let whole = start == 0 && end == last;
        let segment: String = chars[start..=end].iter().collect();
        let segment = if whole {
            segment.trim_end().to_string()
        } else {
            segment
        };
        if whole && segment.trim().is_empty() {
            continue;
        }
        segments.push((segment, whole));
    }
    let count = segments.len();
    let all_whole = segments.iter().all(|(_, whole)| *whole);
    let separator = if all_whole { "\n\n" } else { "\n" };
    let text = segments
        .into_iter()
        .map(|(segment, _)| segment)
        .collect::<Vec<_>>()
        .join(separator);
    (text, count)
}

/// Ease (smoothstep) of the yank highlight: 1 at copy time, 0 when expired.
pub fn copy_flash_strength(remaining: u32, total: u32) -> f32 {
    if total == 0 || remaining == 0 {
        return 0.0;
    }
    let t = remaining.min(total) as f32 / total as f32;
    t * t * (3.0 - 2.0 * t)
}

/// Spring `(stiffness, damping, mass)` for the gliding composer caret, matching ghostty cursor_glide.glsl's 140ms EaseOutCubic: critically damped (zeta=1, no overshoot) at omega=55/s, so a 60px word jump is ~95% caught up within 100ms and settled within ~250ms.
pub fn smooth_caret_spring() -> (f32, f32, f32) {
    let omega = 55.0;
    (omega * omega, 2.0 * omega, 1.0)
}

pub(super) fn message_key(msg: &ChatMessage) -> String {
    if msg.id.is_empty() {
        format!("ts-{}", msg.ts)
    } else {
        msg.id.clone()
    }
}

pub fn message_is_blank(msg: &ChatMessage) -> bool {
    if !msg.text.trim().is_empty() {
        return false;
    }
    if msg.sticker_id.is_some() || messages::is_sticker_message(msg).is_some() {
        return false;
    }
    if messages::classify_attachment(msg).is_some() {
        return false;
    }
    if msg
        .reply_to_id
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty())
        || msg
            .reply_to_text
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
    {
        return false;
    }
    if msg.location.is_some() || msg.resolved_location().is_some() {
        return false;
    }
    if !msg.reactions.is_empty() || !msg.reaction_summaries.is_empty() {
        return false;
    }
    if msg.oa_card.as_ref().is_some_and(|c| !c.is_empty()) || msg.effective_oa_card().is_some() {
        return false;
    }
    let has = |v: Option<&str>| v.is_some_and(|s| !s.trim().is_empty());
    !(has(msg.link_url.as_deref())
        || has(msg.link_title.as_deref())
        || has(msg.link_desc.as_deref())
        || has(msg.link_thumb.as_deref())
        || has(msg.photo_original_url.as_deref())
        || has(msg.backup_media_ref.as_deref())
        || msg.media_group.is_some())
}

#[derive(Clone)]
struct JumpPos {
    thread_id: String,
    cursor: Option<String>,
}

/// Right-sidebar tree bucket order: unread, pin, later, rest.
pub fn tree_section_index(is_unread: bool, is_pinned: bool, is_later: bool) -> usize {
    if is_unread {
        0
    } else if is_pinned {
        1
    } else if is_later {
        2
    } else {
        3
    }
}

/// (title, body) for a new-message OS notification banner.
pub fn chat_notification_banner(name: &str, preview: &str, count: usize) -> (String, String) {
    let title = crate::os_notify::compact_text(name, 80);
    let title = if title.is_empty() {
        APP_NAME.to_string()
    } else {
        title
    };
    let body = crate::os_notify::compact_text(preview, 120);
    let body = if count > 1 {
        if body.is_empty() {
            format!("{count} new messages")
        } else {
            format!("{count} new messages: {body}")
        }
    } else if body.is_empty() {
        "New message".to_string()
    } else {
        body
    };
    (title, body)
}

pub fn thread_display_name(is_group: bool, name: &str) -> String {
    if is_group {
        format!("# {name}")
    } else {
        name.to_string()
    }
}

pub fn sender_prompt(outgoing: bool, name: &str) -> String {
    if outgoing {
        "You".to_string()
    } else if name.trim().is_empty() {
        "?".to_string()
    } else {
        name.to_string()
    }
}

pub fn attachment_file_request(msg: &ChatMessage) -> Option<(String, String)> {
    let kind = messages::classify_attachment(msg)?;
    if matches!(
        kind,
        messages::AttachmentKind::Voice | messages::AttachmentKind::Image
    ) {
        return None;
    }
    let url = msg
        .link_url
        .as_deref()
        .map(str::trim)
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))?;
    let name = crate::chat::resolve_attachment_file_name(
        msg.link_title.as_deref(),
        msg.text.trim(),
        url,
    );
    Some((url.to_string(), name))
}

pub fn message_text_matches(text: &str, query: &str) -> bool {
    let query = fold_text(query.trim());
    if query.is_empty() {
        return false;
    }
    fold_text(text).contains(&query)
}

pub fn fresh_unread_ids(
    messages: &[ChatMessage],
    seen: &str,
    old_ids: &HashSet<String>,
    old_max_ts: i64,
    was_empty: bool,
) -> Vec<String> {
    messages
        .iter()
        .filter(|msg| {
            if msg.is_outgoing
                || msg.kind == crate::message_model::MessageKind::System
                || !msg.unread_policy.counts_unread()
            {
                return false;
            }
            if msg.id.is_empty() || old_ids.contains(&msg.id) {
                return false;
            }
            // A known seen cursor wins even for summary threads with no loaded
            // messages (startup): without this, was_empty marked every
            // replayed message fresh — unread flash + notification flood
            // until the next poll's cursor pruned them.
            if !seen.trim().is_empty() {
                return crate::unread::compare_ids(&msg.id, seen)
                    == Some(std::cmp::Ordering::Greater);
            }
            if was_empty && old_max_ts == 0 {
                return true;
            }
            old_max_ts > 0 && msg.ts > old_max_ts
        })
        .map(|msg| msg.id.clone())
        .collect()
}

fn normalize_later_id(thread_id: &str, is_group: bool) -> String {
    if is_group {
        crate::chat::group_wire_id(thread_id)
    } else {
        thread_id
            .trim_start_matches("oneone/")
            .trim_start_matches("oneone_")
            .trim_start_matches('u')
            .trim_start_matches('U')
            .trim()
            .to_string()
    }
}

/// Add or remove a conversation from the local "saved for later" list.
pub fn set_later_thread(
    ids: &mut Vec<String>,
    thread_id: &str,
    is_group: bool,
    later: bool,
) {
    let canonical = normalize_later_id(thread_id, is_group);
    if later {
        if !canonical.is_empty()
            && !ids
                .iter()
                .any(|id| normalize_later_id(id, is_group) == canonical)
        {
            ids.push(canonical);
        }
    } else {
        ids.retain(|id| normalize_later_id(id, is_group) != canonical);
    }
    let mut normalized = Vec::new();
    for id in ids.iter() {
        let trimmed = id.trim();
        let group = trimmed.starts_with("group")
            || trimmed.starts_with('g')
            || trimmed.starts_with('G');
        let clean = normalize_later_id(trimmed, group);
        if !clean.is_empty() && !normalized.contains(&clean) {
            normalized.push(clean);
        }
    }
    *ids = normalized;
}

pub fn nearest_visible_message(
    map: &[Option<usize>],
    anchor: usize,
    backward: bool,
) -> Option<usize> {
    if map.is_empty() {
        return None;
    }
    let anchor = anchor.min(map.len() - 1);
    if backward {
        (0..=anchor)
            .rev()
            .find_map(|ci| map.get(ci).copied().flatten())
            .or_else(|| (anchor..map.len()).find_map(|ci| map.get(ci).copied().flatten()))
    } else {
        (anchor..map.len())
            .find_map(|ci| map.get(ci).copied().flatten())
            .or_else(|| {
                (0..=anchor)
                    .rev()
                    .find_map(|ci| map.get(ci).copied().flatten())
            })
    }
}

pub fn phone_sync_progress_label(status: &str, progress: f32) -> String {
    let lower = status.to_lowercase();
    let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
    if lower.contains("xác nhận")
        || lower.contains("đồng bộ ngay")
        || lower.contains("chờ xác nhận")
    {
        "Waiting for approval on your phone…".to_string()
    } else if lower.contains("gửi yêu cầu") {
        "Sending sync request to your phone…".to_string()
    } else if lower.contains("giải mã") {
        "Decrypting messages…".to_string()
    } else if lower.contains("lưu") {
        "Saving messages…".to_string()
    } else if lower.contains("nhận") || lower.contains("gói") {
        format!("Receiving messages from phone… {pct}%")
    } else if lower.contains("cloud") || lower.contains("nhóm") {
        "Syncing Cloud / group history…".to_string()
    } else if progress >= 1.0 {
        "Finishing sync…".to_string()
    } else {
        format!("Syncing from phone… {pct}%")
    }
}

fn sync_failure_label(reason: &crate::sync_state::SyncFailureReason) -> &'static str {
    use crate::sync_state::SyncFailureReason as R;
    match reason {
        R::ConnectTimeout => "phone did not respond",
        R::BatchTimeout => "timed out waiting for messages",
        R::WakeupTimeout => "phone did not wake up",
        R::SessionRecordTimeout => "session metadata timed out",
        R::UserRejected => "declined on phone",
        R::UserCancelled => "cancelled",
        R::MobileBusy => "phone is busy",
        R::MobileLowStorage => "phone storage is full",
        R::MobileLogout => "phone is logged out",
        R::SocketClosed => "connection closed",
        R::ProtocolError(_) => "protocol error",
        R::CryptoError => "decryption error",
    }
}

const EMOJI_SHORTCODES: &[(&str, &str)] = &[
    ("ship", "🚢"),
    ("shipit", "🐿️"),
    ("smile", "😊"),
    ("laugh", "😂"),
    ("joy", "😂"),
    ("heart", "❤️"),
    ("fire", "🔥"),
    ("rocket", "🚀"),
    ("tada", "🎉"),
    ("thumbsup", "👍"),
    ("+1", "👍"),
    ("thumbsdown", "👎"),
    ("-1", "👎"),
    ("ok", "👌"),
    ("pray", "🙏"),
    ("clap", "👏"),
    ("eyes", "👀"),
    ("thinking", "🤔"),
    ("coffee", "☕"),
    ("bug", "🐛"),
    ("sparkles", "✨"),
    ("check", "✅"),
    ("white_check_mark", "✅"),
    ("x", "❌"),
    ("warning", "⚠️"),
    ("cry", "😭"),
    ("sob", "😭"),
    ("angry", "😠"),
    ("heart_eyes", "😍"),
    ("100", "💯"),
    ("wave", "👋"),
    ("muscle", "💪"),
    ("party", "🥳"),
    ("sweat_smile", "😅"),
    ("wink", "😉"),
];

pub fn emoji_token_prefix(input: &str) -> Option<String> {
    let token = input.rsplit(char::is_whitespace).next()?;
    let rest = token.strip_prefix(':')?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some(rest.to_string())
}

pub fn emoji_completions(prefix: &str) -> Vec<(&'static str, &'static str)> {
    EMOJI_SHORTCODES
        .iter()
        .copied()
        .filter(|(code, _)| code.starts_with(prefix))
        .take(2)
        .collect()
}

/// Emojis offered by the inline reaction prompt (`R`), in key order (`1`..`6`).
/// Prompt indices `0..6` are these emojis; index `6` is the `0 remove` chip.
pub const REACTION_CHOICES: [&str; 6] = ["👍", "❤️", "😆", "😮", "😢", "😠"];

/// Prompt chip preselected when the prompt opens: my current reaction's chip
/// when it is one of the choices, else 👍 (index 0) so `↵` is a one-key like toggle.
pub fn reaction_prompt_default_index(msg: &ChatMessage, user_uin: &str) -> usize {
    match message_user_reaction(msg, user_uin) {
        Some(mine) => REACTION_CHOICES
            .iter()
            .position(|choice| *choice == mine)
            .unwrap_or(0),
        None => 0,
    }
}

/// Emoji bound to a reaction-prompt key (`1`..=`6`), if any.
pub fn reaction_emoji_for_key(key: &str) -> Option<&'static str> {
    let index = key.parse::<usize>().ok()?.checked_sub(1)?;
    REACTION_CHOICES.get(index).copied()
}

/// True when `user_uin` appears among the reactors for `emoji` on `msg`.
pub fn message_has_user_reaction(msg: &ChatMessage, user_uin: &str, emoji: &str) -> bool {
    !user_uin.is_empty()
        && msg
            .reaction_summaries
            .iter()
            .any(|summary| {
                summary.emoji == emoji
                    && summary
                        .reactor_ids
                        .iter()
                        .any(|reactor| reactor == user_uin)
            })
}

/// Reaction code to send for `emoji`: remove when it is already mine, else `emoji`.
pub fn reaction_toggle_code(msg: &ChatMessage, user_uin: &str, emoji: &str) -> &'static str {
    // The clear code is a constant; emoji choices are constants too, so a
    // static fallback keeps this allocation-free without leaking anyone's UIN.
    if message_has_user_reaction(msg, user_uin, emoji) {
        crate::chat::CLEAR_REACTION_CODE
    } else {
        REACTION_CHOICES
            .iter()
            .copied()
            .find(|choice| *choice == emoji)
            .unwrap_or("👍")
    }
}

/// Reaction code for a prompt key: `0` always clears, `1`..=`6` toggle.
/// Remove is never gated on detecting my reaction in the summaries: server
/// summaries often carry counts without `reactor_ids`, so detection misses
/// silently — and clearing when I have no reaction is a server no-op (the
/// legacy remove button also sends it unconditionally).
pub fn reaction_code_for_prompt_key(
    msg: &ChatMessage,
    user_uin: &str,
    key: &str,
) -> Option<&'static str> {
    if key == "0" {
        return Some(crate::chat::CLEAR_REACTION_CODE);
    }
    reaction_emoji_for_key(key).map(|emoji| reaction_toggle_code(msg, user_uin, emoji))
}

/// My current reaction emoji on `msg`, if any (used to preselect the prompt chip).
pub fn message_user_reaction(msg: &ChatMessage, user_uin: &str) -> Option<String> {
    if user_uin.is_empty() {
        return None;
    }
    msg.reaction_summaries
        .iter()
        .find(|summary| {
            summary
                .reactor_ids
                .iter()
                .any(|reactor| reactor == user_uin)
        })
        .map(|summary| summary.emoji.clone())
}

pub(super) enum UiEvent {
    Gui(Box<GuiEvent>),
    Show,
}

struct InitialState {
    settings: AppSettings,
    is_logged_in: bool,
    user_name: String,
    user_uin: String,
    user_avatar: Option<String>,
    active_account_epoch: u64,
    drafts: HashMap<String, (String, String)>,
    event_rx: Option<tokio::sync::mpsc::UnboundedReceiver<UiEvent>>,
}

pub struct ZaloGpuiApp {
    settings: AppSettings,
    is_logged_in: bool,
    user_name: String,
    user_uin: String,
    user_avatar: Option<String>,
    user_avatar_image: Option<Arc<GpuiImage>>,
    active_account_epoch: u64,
    threads: Vec<Thread>,
    selected_thread_id: Option<String>,
    composer_text: String,
    pending_double_esc: bool,
    smooth_caret_from: Option<Bounds<Pixels>>,
    smooth_caret_to: Option<Bounds<Pixels>>,
    last_caret_offset: Option<usize>,
    smooth_scroll_target_y: Option<f32>,
    image_view: Option<(String, String)>,
    pending_startup_threads: Option<(String, u64, Vec<Thread>)>,
    drafts: HashMap<String, (String, String)>,
    _draft_save_task: Option<Task<()>>,
    reply_target: Option<ChatMessage>,
    pending_attachments: Vec<std::path::PathBuf>,
    pending_attachment_tokens: Vec<String>,
    pending_focus_composer: bool,
    overlay: Overlay,
    settings_tab: SettingsTab,
    login_tab: LoginTab,
    info_open: bool,
    tree_open: bool,
    input_source: Option<String>,
    input_source_restore_id: Option<String>,
    frame_tick: u32,
    palette_query: String,
    palette_selected: usize,
    palette_prefix: char,
    palette_folder: PaletteFolder,
    palette_save_preset: bool,
    tree_collapsed: [bool; 4],
    status_msg: String,
    toast: Option<String>,
    toast_error: bool,
    qr_image: Option<Arc<GpuiImage>>,
    qr_state: QrState,
    qr_scanned_name: String,
    login_status: String,
    login_in_progress: bool,
    login_phone: Entity<InputState>,
    login_password: Entity<InputState>,
    composer_input: Entity<TextareaState>,
    composer_vim: vim::VimInput,
    palette_input: Entity<InputState>,
    /// Snapshot of the message the inline reaction prompt (`R`) targets.
    reaction_prompt: Option<ChatMessage>,
    /// Selected prompt chip (`0..=6`; `6` is remove), moved with `h/j/k/l`/arrows.
    reaction_prompt_index: usize,
    message_search_input: Entity<InputState>,
    message_search_open: bool,
    message_search_query: String,
    message_search_matches: Vec<usize>,
    message_search_current: usize,
    sync_running: bool,
    /// Last known `/api/friend/reqstatus` per user id (drives info-panel actions).
    friend_status: HashMap<String, crate::chat::FriendshipStatus>,
    /// Server friend-request list entries (incoming probe + outgoing), for the folder.
    friend_request_entries: Vec<crate::chat::FriendRequestEntry>,
    /// Incoming-request user ids already surfaced as unread + notified this session.
    friend_request_seen: HashSet<String>,
    /// File-based presets scanned from `presets/` (refreshed on folder open/save).
    file_presets: Vec<MessagePreset>,
    /// `@preset` popup: prefix the selection belongs to (stale = reset to 0).
    preset_popup_prefix: String,
    preset_popup_selected: usize,
    phone_sync_running: bool,
    phone_sync_progress: f32,
    phone_sync_status: String,
    chat_focus: FocusHandle,
    root_focus: FocusHandle,
    prev_focus: Option<FocusHandle>,
    cursor_message_id: Option<String>,
    visual_anchor: Option<(String, usize)>,
    visual_linewise: bool,
    cursor_char_offset: usize,
    copy_flash: Option<((String, usize), (String, usize))>,
    copy_flash_frames: u32,
    pending_g: bool,
    pending_space: bool,
    jump_back: Vec<JumpPos>,
    jump_forward: Vec<JumpPos>,
    chat_has_focus: bool,
    composer_has_focus: bool,
    chat_scroll: gpui_kit::ScrollHandle,
    palette_scroll: gpui_kit::ScrollHandle,
    images: HashMap<String, Arc<GpuiImage>>,
    loading_images: HashSet<String>,
    failed_images: HashSet<String>,
    hydrating: HashSet<String>,
    hydrated: HashSet<String>,
    sent_seen: HashSet<String>,
    reaction_inbox: crate::reactions::ReactionInbox,
    _voice_player: Option<crate::audio::VoicePlaybackHandle>,
    pending_open_thread: Option<String>,
    pending_open_focus: FocusTarget,
    startup_settled: bool,
    window_active: bool,
    notification_response_registered: bool,
    notification_seq: u64,
    notification_routes: HashMap<String, (String, String)>,
    pending_notification_route: Option<(String, String)>,
    pending_composer_sync: bool,
    initial_focus_pending: bool,
    last_window_title: String,
    _event_task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

pub fn run(
    mut session: crate::session::Session,
    _dev_mode: bool,
    instance_guard: Option<&mut crate::single_instance::InstanceGuard>,
) -> anyhow::Result<()> {
    let _ = std::fs::create_dir_all(preset_dir());
    let settings = AppSettings::load();
    if session.proxy_url.is_none() && !settings.proxy_url.trim().is_empty() {
        let _ = session.set_proxy(Some(&settings.proxy_url));
    }
    crate::session::set_privacy_blocker(
        settings.block_typing,
        settings.block_delivered,
        settings.block_seen,
    );

    let is_logged_in = session.login.is_some() && !session.is_expired_marked();
    let (user_name, user_uin, user_avatar) = session
        .login
        .as_ref()
        .map(|login| {
            (
                login.display_name.clone(),
                login.uin.clone(),
                if login.avatar.is_empty() {
                    None
                } else {
                    Some(login.avatar.clone())
                },
            )
        })
        .unwrap_or_default();

    crate::account_manager::set_active_uin(&user_uin);
    if !user_uin.is_empty() {
        let _ = crate::account_manager::save_current_account_snapshot(&user_uin);
    }
    let active_account_epoch = crate::account_manager::account_epoch();
    let mut settings = settings;
    settings.switch_account_preferences(None, &user_uin, crate::login::unix_now());
    let drafts = load_drafts(&user_uin);

    let (tx, rx) = std::sync::mpsc::channel::<GuiEvent>();
    let (ui_tx, ui_rx) = tokio::sync::mpsc::unbounded_channel::<UiEvent>();
    let forward_tx = ui_tx.clone();
    if let Err(err) = std::thread::Builder::new()
        .name("olaz-gpui-events".into())
        .spawn(move || {
            while let Ok(event) = rx.recv() {
                if forward_tx.send(UiEvent::Gui(Box::new(event))).is_err() {
                    break;
                }
            }
        })
    {
        crate::logger::log_error("gpui_ui::event_forwarder", &err.to_string());
    }
    if let Some(guard) = instance_guard {
        let show_tx = ui_tx.clone();
        guard.spawn_show_listener(move || {
            let _ = show_tx.send(UiEvent::Show);
        });
    }
    drop(ui_tx);

    let wake_ctx = super::WakeContext::default();
    let gui_tx = GuiTx::new(tx);
    #[cfg(windows)]
    super::worker::start_settings_writer(&gui_tx);
    super::worker::spawn_session_worker(session, gui_tx, wake_ctx);
    if let Some(worker_tx) = super::worker::WORKER_TX.get() {
        if is_logged_in {
            let _ = worker_tx.send(WorkerCmd::RefreshThreads);
        } else {
            let _ = worker_tx.send(WorkerCmd::RequestQr);
        }
    }

    let initial = InitialState {
        settings,
        is_logged_in,
        user_name,
        user_uin,
        user_avatar,
        active_account_epoch,
        drafts,
        event_rx: Some(ui_rx),
    };

    gpui_kit::application()
        .with_assets(AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            bind_keys(cx);
            let theme_id =
                theme::resolve_theme_name(&initial.settings.theme_mode, cx.window_appearance());
            theme::apply_theme(theme_id, initial.settings.normalized_font_scale(), cx);
            cx.activate(true);

            let mut options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1160.), px(760.)),
                    cx,
                ))),
                window_min_size: Some(size(px(840.), px(560.))),
                titlebar: Some(TitleBar::title_bar_options()),
                app_owns_titlebar_drag: true,
                show: true,
                ..Default::default()
            };
            #[cfg(target_os = "macos")]
            {
                options.show = false;
            }

            let opened = gpui_kit::open_window(options, cx, |window, cx| {
                window.on_window_should_close(cx, |_window, cx| {
                    cx.quit();
                    true
                });
                #[cfg(target_os = "macos")]
                window.on_next_frame(|window, _cx| window.activate_window());
                cx.new(|cx| ZaloGpuiApp::new(window, initial, cx))
            });
            if let Err(err) = opened {
                crate::logger::log_error("gpui_ui::open_window", &err.to_string());
                eprintln!("Failed to open GPUI window: {err}");
                cx.quit();
            }
        });
    Ok(())
}

fn bind_keys(cx: &mut App) {
    let mut keys = Vec::new();
    let mut add = |stroke: &str, action: Box<dyn gpui_kit::Action>| {
        if let Ok(binding) = KeyBinding::load(stroke, action, None, false, None, cx) {
            keys.push(binding);
        }
    };
    add("secondary-k", Box::new(CommandPalette));
    add("secondary-,", Box::new(OpenSettings));
    add("secondary-/", Box::new(ShowShortcuts));
    add("secondary-f", Box::new(FocusSearch));
    add("secondary-r", Box::new(RefreshThreads));
    add("secondary-shift-s", Box::new(SyncPhone));
    add("secondary-shift-r", Box::new(ReplyLast));
    add("secondary-shift-a", Box::new(AttachFile));
    add("secondary-i", Box::new(ToggleInfo));
    add("secondary-]", Box::new(NextThread));
    add("secondary-[", Box::new(PrevThread));
    add("ctrl-tab", Box::new(NextThread));
    add("ctrl-shift-tab", Box::new(PrevThread));
    add("secondary-q", Box::new(Quit));
    add("secondary-w", Box::new(CloseWindow));
    cx.bind_keys(keys);
}

fn load_drafts(uin: &str) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    if !crate::account_manager::is_safe_uin(uin) {
        return out;
    }
    let db = crate::store::db_path_for_account(uin);
    let Ok(store) = crate::store::MessageStore::open(&db) else {
        return out;
    };
    for thread_id in store.list_draft_threads() {
        if let Some(entry) = store.get_draft(&thread_id) {
            if !entry.text.trim().is_empty() || !entry.reply_ref.trim().is_empty() {
                out.insert(thread_id, (entry.text, entry.reply_ref));
            }
        }
    }
    out
}

fn fold_char(ch: char) -> char {
    match ch {
        'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ' | 'ặ'
        | 'ẳ' | 'ẵ' => 'a',
        'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => 'e',
        'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
        'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ' | 'ợ'
        | 'ở' | 'ỡ' => 'o',
        'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => 'u',
        'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
        'đ' => 'd',
        _ => ch,
    }
}

fn fold_text(input: &str) -> String {
    input
        .chars()
        .flat_map(char::to_lowercase)
        .map(fold_char)
        .collect()
}

/// Merge search-match ranges with an optional cursor/selection range into
/// the sorted, non-overlapping form GPUI `StyledText::with_highlights`
/// requires (out-of-order or overlapping ranges corrupt its run lengths and
/// panic during text shaping). Search ranges overlapping the selection are
/// dropped — the selection style wins. Returns `(range, is_selection)`.
pub fn merge_highlight_ranges(
    search_ranges: Vec<std::ops::Range<usize>>,
    selection: Option<std::ops::Range<usize>>,
) -> Vec<(std::ops::Range<usize>, bool)> {
    let mut out: Vec<(std::ops::Range<usize>, bool)> = search_ranges
        .into_iter()
        .filter(|r| match &selection {
            Some(sel) => r.end <= sel.start || r.start >= sel.end,
            None => true,
        })
        .map(|r| (r, false))
        .collect();
    if let Some(sel) = selection {
        out.push((sel, true));
    }
    out.sort_by_key(|(range, _)| range.start);
    out
}

pub fn highlight_ranges(text: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    let query = fold_text(query.trim());
    if query.is_empty() || text.is_empty() {
        return Vec::new();
    }
    let mut folded = String::with_capacity(text.len());
    let mut folded_starts: Vec<usize> = Vec::new();
    let mut orig_starts: Vec<usize> = Vec::new();
    for (orig_idx, ch) in text.char_indices() {
        folded_starts.push(folded.len());
        orig_starts.push(orig_idx);
        for lower in ch.to_lowercase() {
            folded.push(fold_char(lower));
        }
    }
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    for (match_start, _) in folded.match_indices(&query) {
        let match_end = match_start + query.len();
        let first = folded_starts
            .partition_point(|&start| start <= match_start)
            .saturating_sub(1);
        let last = folded_starts
            .partition_point(|&start| start < match_end)
            .saturating_sub(1);
        let (Some(&orig_start), Some(&last_orig_start)) =
            (orig_starts.get(first), orig_starts.get(last))
        else {
            continue;
        };
        let orig_end = orig_starts.get(last + 1).copied().unwrap_or(text.len());
        if orig_start >= orig_end || orig_end <= last_orig_start {
            continue;
        }
        if let Some(previous) = ranges.last_mut() {
            if orig_start <= previous.end {
                previous.end = previous.end.max(orig_end);
                continue;
            }
        }
        ranges.push(orig_start..orig_end);
    }
    ranges
}

#[cfg(target_os = "macos")]
mod mac_input_source {
    use std::ffi::{c_void, CStr};
    type CFRef = *const c_void;
    type CFArrayRef = *const c_void;
    const UTF8: u32 = 0x0800_0100;
    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> CFRef;
        fn TISCreateInputSourceList(props: CFRef, include_all_installed: u8) -> CFArrayRef;
        fn TISGetInputSourceProperty(source: CFRef, key: CFRef) -> CFRef;
        fn TISSelectInputSource(source: CFRef) -> i32;
        static kTISPropertyLocalizedName: CFRef;
        static kTISPropertyInputSourceID: CFRef;
        static kTISPropertyInputSourceLanguages: CFRef;
        static kTISPropertyInputSourceIsSelectCapable: CFRef;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringGetCString(s: CFRef, buf: *mut i8, size: isize, encoding: u32) -> bool;
        fn CFArrayGetCount(a: CFArrayRef) -> isize;
        fn CFArrayGetValueAtIndex(a: CFArrayRef, i: isize) -> CFRef;
        fn CFRelease(cf: CFRef);
        fn CFGetTypeID(x: CFRef) -> usize;
        fn CFBooleanGetTypeID() -> usize;
        fn CFBooleanGetValue(b: CFRef) -> u8;
    }

    unsafe fn cf_string(value: CFRef) -> Option<String> {
        if value.is_null() {
            return None;
        }
        let mut buf = [0i8; 256];
        if !CFStringGetCString(value, buf.as_mut_ptr(), buf.len() as isize, UTF8) {
            return None;
        }
        Some(CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned())
    }

    unsafe fn source_languages(source: CFRef) -> Vec<String> {
        let list = TISGetInputSourceProperty(source, kTISPropertyInputSourceLanguages);
        if list.is_null() {
            return Vec::new();
        }
        let count = CFArrayGetCount(list);
        (0..count)
            .filter_map(|i| cf_string(CFArrayGetValueAtIndex(list, i)))
            .collect()
    }

    unsafe fn is_selectable(source: CFRef) -> bool {
        let value = TISGetInputSourceProperty(source, kTISPropertyInputSourceIsSelectCapable);
        !value.is_null()
            && CFGetTypeID(value) == CFBooleanGetTypeID()
            && CFBooleanGetValue(value) != 0
    }

    pub(super) fn localized_name() -> Option<String> {
        // SAFETY: TIS/CF calls read process-local Carbon state; the copied source is released once.
        unsafe {
            let source = TISCopyCurrentKeyboardInputSource();
            if source.is_null() {
                return None;
            }
            let name = cf_string(TISGetInputSourceProperty(source, kTISPropertyLocalizedName));
            CFRelease(source);
            name
        }
    }

    pub(super) fn current_id() -> Option<String> {
        // SAFETY: same contract as `localized_name`.
        unsafe {
            let source = TISCopyCurrentKeyboardInputSource();
            if source.is_null() {
                return None;
            }
            let id = cf_string(TISGetInputSourceProperty(source, kTISPropertyInputSourceID));
            CFRelease(source);
            id
        }
    }

    pub(super) fn current_languages() -> Vec<String> {
        // SAFETY: same contract as `localized_name`.
        unsafe {
            let source = TISCopyCurrentKeyboardInputSource();
            if source.is_null() {
                return Vec::new();
            }
            let langs = source_languages(source);
            CFRelease(source);
            langs
        }
    }

    pub(super) fn select(id: Option<&str>, lang: Option<&str>) -> Option<String> {
        // SAFETY: input source refs come from the owned list and are selected before it is released.
        unsafe {
            let list = TISCreateInputSourceList(std::ptr::null(), 0);
            if list.is_null() {
                return None;
            }
            let count = CFArrayGetCount(list);
            let mut chosen = None;
            for i in 0..count {
                let source = CFArrayGetValueAtIndex(list, i);
                if source.is_null() || !is_selectable(source) {
                    continue;
                }
                let sid = cf_string(TISGetInputSourceProperty(source, kTISPropertyInputSourceID))
                    .unwrap_or_default();
                let matches = match id {
                    Some(want) => sid == want,
                    None => lang.is_some_and(|l| source_languages(source).iter().any(|s| s == l)),
                };
                if matches {
                    chosen = Some((source, sid));
                    break;
                }
            }
            let selected = match chosen {
                Some((source, sid)) => (TISSelectInputSource(source) == 0).then_some(sid),
                None => None,
            };
            CFRelease(list);
            selected
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) fn current_input_source_name() -> Option<String> {
    mac_input_source::localized_name()
}

#[cfg(not(target_os = "macos"))]
pub(super) fn current_input_source_name() -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn current_input_source_id() -> Option<String> {
    mac_input_source::current_id()
}

#[cfg(not(target_os = "macos"))]
fn current_input_source_id() -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn current_input_source_languages() -> Vec<String> {
    mac_input_source::current_languages()
}

#[cfg(not(target_os = "macos"))]
fn current_input_source_languages() -> Vec<String> {
    Vec::new()
}

#[cfg(target_os = "macos")]
fn select_input_source(id: Option<&str>, lang: Option<&str>) -> Option<String> {
    mac_input_source::select(id, lang)
}

#[cfg(not(target_os = "macos"))]
fn select_input_source(_id: Option<&str>, _lang: Option<&str>) -> Option<String> {
    None
}

pub fn palette_match_score(haystack: &str, needle: &str) -> Option<i32> {
    let hay = fold_text(haystack);
    let needle = fold_text(needle.trim());
    if needle.is_empty() {
        return Some(0);
    }
    if let Some(pos) = hay.find(&needle) {
        return Some(2000 - pos.min(500) as i32);
    }
    let mut chars = needle.chars().peekable();
    let mut score = 0i32;
    let mut streak = 0i32;
    let mut last = 0usize;
    for (idx, ch) in hay.chars().enumerate() {
        if chars.peek().copied() == Some(ch) {
            chars.next();
            streak += 1;
            score += 20 + streak * 8 - idx.saturating_sub(last).min(20) as i32;
            last = idx;
            if chars.peek().is_none() {
                return Some(score.max(1));
            }
        }
    }
    None
}

impl ZaloGpuiApp {
    fn new(window: &mut Window, initial: InitialState, cx: &mut Context<Self>) -> Self {
        let InitialState {
            settings,
            is_logged_in,
            user_name,
            user_uin,
            user_avatar,
            active_account_epoch,
            drafts,
            event_rx,
        } = initial;

        let login_phone = cx.new(|cx| InputState::new(window, cx).placeholder("Phone number"));
        let login_password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Password")
        });
        let composer_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 6)
                .placeholder("Message…")
                .submit_on_enter(settings.send_message_key != "cmd_enter")
        });
        let palette_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Jump to anything…"));
        let message_search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search in conversation…"));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &composer_input,
            window,
            |this, state, event, window, cx| match event {
                InputEvent::Change => {
                    this.composer_text = state.read(cx).value().to_string();
                    this.schedule_draft_save(cx);
                    window.on_next_frame(|_, cx| cx.refresh_windows());
                    cx.notify();
                }
                InputEvent::PressEnter { secondary, shift } => {
                    let cmd_enter = this.settings.send_message_key == "cmd_enter";
                    let should_send = if cmd_enter {
                        *secondary && !*shift
                    } else {
                        !*shift
                    };
                    if should_send {
                        this.send_composer(window, cx);
                    }
                }
                InputEvent::Blur => {
                    this.flush_draft_now();
                    cx.notify();
                }
                _ => {}
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &palette_input,
            window,
            |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let mut value = state.read(cx).value().to_string();
                    if this.palette_prefix == '>' && !this.palette_save_preset {
                        if let Some(first) = value.chars().next() {
                            if matches!(first, '/' | ':' | '>') {
                                this.palette_prefix = first;
                                value = value[first.len_utf8()..].to_string();
                                state.update(cx, |state, cx| {
                                    state.set_value(value.clone(), window, cx);
                                });
                            }
                        }
                    }
                    this.palette_query = value;
                    this.palette_selected = 0;
                    this.palette_scroll.scroll_to_item(0);
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &message_search_input,
            window,
            |this, state, event, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.message_search_query = state.read(cx).value().to_string();
                    this.message_search_current = 0;
                    this.refresh_message_search(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &login_password,
            window,
            |this, _state, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit_password_login(window, cx);
                }
            },
        ));

        let settings_info_open = settings.info_drawer_open;
        let mut app = Self {
            settings,
            is_logged_in,
            user_name,
            user_uin,
            user_avatar,
            user_avatar_image: None,
            active_account_epoch,
            threads: Vec::new(),
            selected_thread_id: None,
            composer_text: String::new(),
            pending_double_esc: false,
            smooth_caret_from: None,
            smooth_caret_to: None,
            last_caret_offset: None,
            smooth_scroll_target_y: None,
            image_view: None,
            pending_startup_threads: None,
            drafts,
            _draft_save_task: None,
            reply_target: None,
            pending_attachments: Vec::new(),
            pending_attachment_tokens: Vec::new(),
            pending_focus_composer: false,
            overlay: Overlay::None,
            settings_tab: SettingsTab::Appearance,
            login_tab: LoginTab::Qr,
            info_open: settings_info_open,
            tree_open: true,
            input_source: None,
            input_source_restore_id: None,
            frame_tick: 0,
            palette_query: String::new(),
            palette_selected: 0,
            palette_prefix: '>',
            palette_folder: PaletteFolder::None,
            palette_save_preset: false,
            tree_collapsed: [false, false, false, true],
            status_msg: if is_logged_in {
                "Online · Real-time sync".into()
            } else {
                "Generating login QR…".into()
            },
            toast: None,
            toast_error: false,
            qr_image: None,
            qr_state: QrState::Loading,
            qr_scanned_name: String::new(),
            login_status: "Generating login QR…".into(),
            login_in_progress: false,
            login_phone,
            login_password,
            composer_input,
            composer_vim: vim::VimInput::new(),
            palette_input,
            reaction_prompt: None,
            reaction_prompt_index: 0,
            message_search_input,
            preset_popup_prefix: String::new(),
            preset_popup_selected: 0,
            message_search_open: false,
            message_search_query: String::new(),
            message_search_matches: Vec::new(),
            message_search_current: 0,
            sync_running: false,
            friend_status: HashMap::new(),
            friend_request_entries: Vec::new(),
            friend_request_seen: HashSet::new(),
            file_presets: scan_preset_files(&preset_dir()),
            phone_sync_running: false,
            phone_sync_progress: 0.0,
            phone_sync_status: String::new(),
            chat_focus: cx.focus_handle(),
            root_focus: cx.focus_handle(),
            prev_focus: None,
            cursor_message_id: None,
            visual_anchor: None,
            visual_linewise: false,
            cursor_char_offset: 0,
            copy_flash: None,
            copy_flash_frames: 0,
            pending_g: false,
            pending_space: false,
            jump_back: Vec::new(),
            jump_forward: Vec::new(),
            chat_has_focus: false,
            composer_has_focus: false,
            chat_scroll: gpui_kit::ScrollHandle::new(),
            palette_scroll: gpui_kit::ScrollHandle::new(),
            images: HashMap::new(),
            loading_images: HashSet::new(),
            failed_images: HashSet::new(),
            hydrating: HashSet::new(),
            hydrated: HashSet::new(),
            sent_seen: HashSet::new(),
            reaction_inbox: crate::reactions::ReactionInbox::default(),
            _voice_player: None,
            pending_open_thread: None,
            pending_open_focus: FocusTarget::Keep,
            startup_settled: false,
            window_active: false,
            notification_response_registered: false,
            notification_seq: 0,
            notification_routes: HashMap::new(),
            pending_notification_route: None,
            pending_composer_sync: false,
            initial_focus_pending: true,
            last_window_title: String::new(),
            _event_task: None,
            _subscriptions: subscriptions,
        };

        let appearance_sub = cx.observe_window_appearance(window, |this, _window, cx| {
            if theme::canonical_theme_id(&this.settings.theme_mode) == "system" {
                let theme_id = theme::resolve_theme_name("system", cx.window_appearance());
                theme::apply_theme(theme_id, this.settings.normalized_font_scale(), cx);
                cx.notify();
            }
        });
        app._subscriptions.push(appearance_sub);

        let interceptor_owner = cx.weak_entity();
        let key_interceptor = cx.intercept_keystrokes(move |event, window, cx| {
            let _ = interceptor_owner.update(cx, |this, cx| {
                this.intercept_preset_tab(event, window, cx);
                this.intercept_empty_backspace(event, window, cx);
            });
        });
        app._subscriptions.push(key_interceptor);

        if let Some(mut rx) = event_rx {
            let task = cx.spawn(async move |this, cx| {
                while let Some(event) = rx.recv().await {
                    match event {
                        UiEvent::Gui(event) => {
                            if this
                                .update(cx, |app, cx| {
                                    app.handle_gui_event(*event, cx);
                                    cx.notify();
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                        UiEvent::Show => {
                            cx.update(|cx| {
                                cx.activate(true);
                                if let Some(window) = cx.active_window() {
                                    let _ = window.update(cx, |_, window, _| {
                                        window.activate_window();
                                    });
                                }
                            });
                        }
                    }
                }
            });
            app._event_task = Some(task);
        }

        app
    }

    pub(super) fn send_cmd(cmd: WorkerCmd) -> bool {
        super::worker::WORKER_TX
            .get()
            .is_some_and(|tx| tx.send(cmd).is_ok())
    }

    fn publish_known_threads(&self) {
        if let Ok(mut known) = super::worker::KNOWN_THREADS.lock() {
            *known = (
                self.user_uin.clone(),
                self.active_account_epoch,
                self.threads
                    .iter()
                    .filter(|t| !t.id.is_empty())
                    .map(|t| (t.id.clone(), t.name.clone(), t.is_group))
                    .collect(),
            );
        }
    }

    fn persist_threads(&self) {
        if !crate::account_manager::is_safe_uin(&self.user_uin) {
            return;
        }
        let snapshot = self.threads.clone();
        Self::send_cmd(WorkerCmd::PersistThreads {
            uin: self.user_uin.clone(),
            epoch: self.active_account_epoch,
            threads: snapshot,
        });
    }

    fn thread_is_pinned(&self, thread: &Thread) -> bool {
        thread.presentation.pinned
            || self.settings.pinned_threads.contains(&thread.id)
            || crate::chat::is_pinned_in_list(
                &thread.id,
                thread.is_group,
                &self.settings.pinned_threads,
            )
    }

    fn thread_is_later(&self, thread: &Thread) -> bool {
        let canonical = normalize_later_id(&thread.id, thread.is_group);
        !canonical.is_empty()
            && self
                .settings
                .later_threads
                .iter()
                .any(|id| normalize_later_id(id, thread.is_group) == canonical)
    }

    fn thread_is_muted(&self, thread: &Thread) -> bool {
        thread.unread.is_muted_at(crate::login::unix_now())
            || crate::unread::is_thread_muted(
                &self.settings.muted_threads,
                thread,
                crate::login::unix_now(),
            )
    }

    pub(super) fn thread_preview(&self, thread: &Thread) -> String {
        if let Some((text, _)) = self.drafts.get(&thread.id) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let single_line = trimmed.replace('\n', " ");
                return format!("Draft: {single_line}");
            }
        }
        thread.sidebar_preview()
    }

    pub(super) fn visible_thread_indices(&self) -> Vec<usize> {
        let now_ms = crate::login::unix_now() * 1000;
        let mut indices: Vec<usize> = self
            .threads
            .iter()
            .enumerate()
            .filter(|(_, thread)| {
                if thread.id.is_empty() || thread.id == "0" {
                    return false;
                }
                !(thread.presentation.hidden || self.settings.hidden_threads.contains(&thread.id))
            })
            .map(|(idx, _)| idx)
            .collect();
        indices.sort_by(|&a, &b| {
            let ta = &self.threads[a];
            let tb = &self.threads[b];
            let pin_a = self.thread_is_pinned(ta);
            let pin_b = self.thread_is_pinned(tb);
            pin_b.cmp(&pin_a).then_with(|| {
                let ts_a = ta.sidebar_activity_ts();
                let ts_b = tb.sidebar_activity_ts();
                ts_b.cmp(&ts_a).then_with(|| {
                    let ta_time = ta.sidebar_timestamp(now_ms);
                    let tb_time = tb.sidebar_timestamp(now_ms);
                    tb_time.cmp(&ta_time)
                })
            })
        });
        indices
    }

    pub(super) fn inbox_queue_indices(&self) -> Vec<usize> {
        self.visible_thread_indices()
            .into_iter()
            .filter(|&idx| {
                let thread = &self.threads[idx];
                thread.unread.has_badge() && !self.thread_is_muted(thread)
            })
            .collect()
    }

    fn pinned_thread_indices(&self) -> Vec<usize> {
        self.visible_thread_indices()
            .into_iter()
            .filter(|&idx| self.thread_is_pinned(&self.threads[idx]))
            .collect()
    }

    fn later_thread_indices(&self) -> Vec<usize> {
        self.visible_thread_indices()
            .into_iter()
            .filter(|&idx| self.thread_is_later(&self.threads[idx]))
            .collect()
    }

    fn record_jump(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.jump_back.push(JumpPos {
            thread_id,
            cursor: self.cursor_message_id.clone(),
        });
        if self.jump_back.len() > 64 {
            self.jump_back.remove(0);
        }
        self.jump_forward.clear();
    }

    fn jump_history(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let target = if back {
            self.jump_back.pop()
        } else {
            self.jump_forward.pop()
        };
        let Some(target) = target else {
            return;
        };
        if let Some(thread_id) = self.selected_thread_id.clone() {
            let current = JumpPos {
                thread_id,
                cursor: self.cursor_message_id.clone(),
            };
            if back {
                self.jump_forward.push(current);
            } else {
                self.jump_back.push(current);
            }
        }
        if !self.threads.iter().any(|t| t.id == target.thread_id) {
            return;
        }
        self.select_thread_by_id(&target.thread_id, window, cx, FocusTarget::Chat, false);
        self.cursor_message_id = target.cursor;
        self.scroll_to_cursor(window, cx);
    }

    fn jump_unread(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let visible = self.visible_thread_indices();
        if visible.is_empty() {
            return false;
        }
        let current_pos = self
            .selected_thread_id
            .as_ref()
            .and_then(|id| visible.iter().position(|&idx| &self.threads[idx].id == id));
        let len = visible.len();
        let mut found = None;
        for offset in 1..=len {
            let pos = match current_pos {
                Some(current) if forward => (current + offset) % len,
                Some(current) => (current + len - (offset % len)) % len,
                None if forward => offset - 1,
                None => len - offset,
            };
            if Some(pos) == current_pos && len > 1 {
                continue;
            }
            let idx = visible[pos];
            if Some(idx) == self.selected_thread_index() {
                continue;
            }
            if self.threads[idx].unread.has_badge() {
                found = Some(idx);
                break;
            }
        }
        let Some(idx) = found else {
            return false;
        };
        self.record_jump();
        self.select_thread(idx, window, cx, FocusTarget::Chat, false);
        true
    }

    fn set_selected_later(&mut self, later: bool, cx: &mut Context<Self>) -> bool {
        let Some(idx) = self.selected_thread_index() else {
            return false;
        };
        let (thread_id, is_group) = {
            let thread = &self.threads[idx];
            (thread.id.clone(), thread.is_group)
        };
        set_later_thread(&mut self.settings.later_threads, &thread_id, is_group, later);
        self.settings.save();
        cx.notify();
        later
    }

    pub(super) fn defer_selected_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (was_unread, was_later) = {
            let thread = &self.threads[idx];
            (thread.unread.has_badge(), self.thread_is_later(thread))
        };
        if was_later && !was_unread {
            self.set_selected_later(false, cx);
            self.show_toast("Removed from saved for later", false, cx);
            return;
        }
        if was_unread {
            self.mark_current_thread_read(cx);
        }
        self.set_selected_later(true, cx);
        if !was_unread {
            self.show_toast("Saved for later", false, cx);
            return;
        }
        if self.jump_unread(true, window, cx) {
            self.show_toast("Saved for later", false, cx);
        } else {
            self.show_toast("Saved for later. No other unread conversations.", false, cx);
        }
    }

    fn select_pinned_thread(&mut self, number: usize, window: &mut Window, cx: &mut Context<Self>) {
        let pinned = self.pinned_thread_indices();
        let Some(&idx) = pinned.get(number.saturating_sub(1)) else {
            return;
        };
        self.record_jump();
        self.pending_g = false;
        self.pending_space = false;
        self.select_thread(idx, window, cx, FocusTarget::Chat, false);
    }

    fn handle_selected_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_thread_index().is_none() {
            return;
        }
        self.mark_current_thread_read(cx);
        if self.jump_unread(true, window, cx) {
            self.show_toast("Marked handled", false, cx);
        } else {
            self.show_toast("Marked handled. No unread conversations left.", false, cx);
        }
    }

    fn selected_thread_index(&self) -> Option<usize> {
        let id = self.selected_thread_id.as_ref()?;
        self.threads.iter().position(|t| &t.id == id)
    }

    fn select_thread(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
        focus: FocusTarget,
        mark_read: bool,
    ) {
        let Some(new_id) = self.threads.get(idx).map(|t| t.id.clone()) else {
            return;
        };
        let old_id = self.selected_thread_id.clone();
        let switched = old_id.as_deref() != Some(new_id.as_str());
        if switched {
            if let Some(old) = old_id {
                let text = self.composer_text.clone();
                let reply_ref = self
                    .reply_target
                    .as_ref()
                    .map(|m| m.id.clone())
                    .unwrap_or_default();
                if text.trim().is_empty() && reply_ref.trim().is_empty() {
                    self.drafts.remove(&old);
                } else {
                    self.drafts
                        .insert(old.clone(), (text.clone(), reply_ref.clone()));
                }
                self.write_draft_async(old, text, reply_ref);
            }
            self.selected_thread_id = Some(new_id.clone());
            let (text, reply_ref) = self.drafts.get(&new_id).cloned().unwrap_or_default();
            let reply = self.threads[idx]
                .messages
                .iter()
                .find(|m| !reply_ref.is_empty() && m.id == reply_ref)
                .cloned();
            if reply.is_none() && !reply_ref.is_empty() {
                if let Some((text2, _)) = self.drafts.get(&new_id).cloned() {
                    self.drafts.insert(new_id.clone(), (text2, String::new()));
                }
            }
            self.reply_target = reply;
            self.composer_text = text.clone();
            self.composer_input.update(cx, |state, cx| {
                state.set_value(text, window, cx);
            });
            self.pending_attachments.clear();
            self.pending_attachment_tokens.clear();
            self.cursor_message_id = self.threads[idx].messages.last().map(message_key);
            self.message_search_open = false;
            self.message_search_query.clear();
            self.message_search_matches.clear();
            self.message_search_current = 0;
            self.reaction_prompt = None;
            self.reaction_prompt_index = 0;
            self.clear_visual();
            self.pending_double_esc = false;
            self.smooth_scroll_target_y = None;
            self.composer_vim.set_insert();
        }

        if mark_read {
            self.mark_thread_read(idx, cx);
        }

        let (thread_id, is_group, have, should_hydrate) = {
            let thread = &self.threads[idx];
            (
                thread.id.clone(),
                thread.is_group,
                thread.messages.len(),
                !self.hydrated.contains(&thread.id) && !self.hydrating.contains(&thread.id),
            )
        };
        if should_hydrate
            && Self::send_cmd(WorkerCmd::LoadGroupHistory {
                group_id: thread_id.clone(),
                is_group,
                have,
                user_initiated: false,
            })
        {
            self.hydrating.insert(thread_id);
        }

        if switched || mark_read {
            self.chat_scroll.scroll_to_bottom();
        }
        self.pending_g = false;
        match focus {
            FocusTarget::Chat => {
                self.chat_focus.focus(window, cx);
            }
            FocusTarget::Keep => {}
        }
        cx.notify();
    }

    fn cursor_message_index(&self, thread: &Thread) -> Option<usize> {
        if let Some(key) = &self.cursor_message_id {
            if let Some(ix) = thread.messages.iter().position(|m| &message_key(m) == key) {
                return Some(ix);
            }
        }
        (!thread.messages.is_empty()).then(|| thread.messages.len() - 1)
    }

    fn clear_visual(&mut self) {
        self.visual_anchor = None;
        self.visual_linewise = false;
    }

    fn visual_anchor_index(&self, thread: &Thread) -> Option<(usize, usize)> {
        let (key, offset) = self.visual_anchor.as_ref()?;
        thread
            .messages
            .iter()
            .position(|m| &message_key(m) == key)
            .map(|index| (index, *offset))
    }

    /// Normalized `((start_msg, start_char), (end_msg, end_char))` selection.
    pub(super) fn visual_active_range(
        &self,
        thread: &Thread,
    ) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.visual_anchor_index(thread)?;
        let cursor = self.cursor_message_index(thread)?;
        let cursor_text = thread.messages.get(cursor).map(|m| m.text.as_str())?;
        let cursor = (cursor, clamp_char_offset(cursor_text, self.cursor_char_offset));
        Some(visual_order(anchor, cursor))
    }

    fn toggle_visual(&mut self, window: &mut Window, cx: &mut Context<Self>, linewise: bool) {
        if self.visual_anchor.is_some() {
            if self.visual_linewise == linewise {
                self.clear_visual();
            } else {
                self.visual_linewise = linewise;
            }
        } else {
            // Anchor at the NORMAL-mode char cursor, wherever the user put it.
            self.clamp_cursor_offset();
            let Some(idx) = self.selected_thread_index() else {
                return;
            };
            let thread = &self.threads[idx];
            let Some(cursor) = self.cursor_message_index(thread) else {
                return;
            };
            let offset = self.cursor_char_offset;
            self.visual_anchor = thread
                .messages
                .get(cursor)
                .map(|msg| (message_key(msg), offset));
            self.visual_linewise = linewise;
        }
        self.pending_g = false;
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn clamp_cursor_offset(&mut self) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let thread = &self.threads[idx];
        if let Some(cursor) = self
            .cursor_message_index(thread)
            .and_then(|ix| thread.messages.get(ix))
        {
            self.cursor_char_offset = clamp_char_offset(&cursor.text, self.cursor_char_offset);
        }
    }

    fn move_visual_message(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        self.move_message_cursor(delta, window, cx);
        self.clamp_cursor_offset();
    }

    fn set_char_cursor(
        &mut self,
        idx: usize,
        pos: (usize, usize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(msg) = self.threads[idx].messages.get(pos.0) {
            let key = message_key(msg);
            self.cursor_message_id = Some(key);
        }
        self.cursor_char_offset = pos.1;
        self.scroll_to_message_child(idx, pos.0, window, cx);
    }

    /// `h`/`l`: step the char cursor, wrapping across messages.
    fn move_cursor_chars(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.visual_linewise {
            return;
        }
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let next = {
            let thread = &self.threads[idx];
            let Some(current) = self.cursor_message_index(thread) else {
                return;
            };
            step_char_cursor(
                &thread.messages,
                current,
                self.cursor_char_offset,
                delta,
            )
        };
        self.set_char_cursor(idx, next, window, cx);
    }

    /// `w`/`b`/`e` (and `W/B/E`): word motions over the whole thread buffer.
    fn move_cursor_word(
        &mut self,
        kind: char,
        big: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.visual_linewise {
            return;
        }
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let next = {
            let thread = &self.threads[idx];
            let Some(current) = self.cursor_message_index(thread) else {
                return;
            };
            let offset = clamp_char_offset(
                &thread.messages[current].text,
                self.cursor_char_offset,
            );
            word_step(&thread.messages, (current, offset), kind, big)
        };
        self.set_char_cursor(idx, next, window, cx);
    }

    /// `o`: exchange the visual anchor and cursor ends.
    fn swap_visual_ends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(anchor_offset) = self.visual_anchor.as_ref().map(|(_, offset)| *offset) else {
            return;
        };
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let Some(cursor) = self.cursor_message_index(&self.threads[idx]) else {
            return;
        };
        let Some(cursor_msg) = self.threads[idx].messages.get(cursor) else {
            return;
        };
        let cursor_key = message_key(cursor_msg);
        self.clamp_cursor_offset();
        self.visual_anchor = Some((cursor_key, self.cursor_char_offset));
        self.cursor_char_offset = anchor_offset;
        self.clamp_cursor_offset();
        self.scroll_to_message_child(idx, cursor, window, cx);
    }

    fn start_copy_flash(&mut self, anchor: (String, usize), cursor: (String, usize)) {
        self.copy_flash = Some((anchor, cursor));
        self.copy_flash_frames = COPY_FLASH_FRAMES;
    }

    fn copy_flash_range(&self, thread: &Thread) -> Option<((usize, usize), (usize, usize))> {
        let ((anchor_key, anchor_off), (cursor_key, cursor_off)) = self.copy_flash.as_ref()?;
        let anchor = thread
            .messages
            .iter()
            .position(|m| &message_key(m) == anchor_key)
            .map(|index| (index, *anchor_off))?;
        let cursor = thread
            .messages
            .iter()
            .position(|m| &message_key(m) == cursor_key)
            .map(|index| (index, *cursor_off))?;
        Some(visual_order(anchor, cursor))
    }

    fn advance_copy_flash(&mut self, window: &mut Window) {
        if self.copy_flash_frames > 0 {
            self.copy_flash_frames -= 1;
            window.on_next_frame(|_, cx| cx.refresh_windows());
        }
    }

    fn copy_visual_selection(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (text, count, flash) = {
            let thread = &self.threads[idx];
            match self.visual_active_range(thread) {
                Some((anchor, cursor)) => {
                    let flash = thread
                        .messages
                        .get(anchor.0)
                        .zip(thread.messages.get(cursor.0))
                        .map(|(first, last)| {
                            let first_off = if self.visual_linewise { 0 } else { anchor.1 };
                            let last_off = if self.visual_linewise {
                                usize::MAX
                            } else {
                                cursor.1
                            };
                            (
                                (message_key(first), first_off),
                                (message_key(last), last_off),
                            )
                        });
                    let (text, count) = visual_selection_text(
                        &thread.messages,
                        anchor,
                        cursor,
                        self.visual_linewise,
                    );
                    (text, count, flash)
                }
                None => (String::new(), 0, None),
            }
        };
        self.clear_visual();
        if text.trim().is_empty() {
            self.show_toast("Nothing to copy in selection", true, cx);
            return;
        }
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        if let Some((anchor, cursor)) = flash {
            self.start_copy_flash(anchor, cursor);
        }
        self.show_toast(
            format!("Copied {count} message{}", if count == 1 { "" } else { "s" }),
            false,
            cx,
        );
    }

    pub(super) fn rendered_message_range(&self, thread: &Thread) -> (usize, usize) {
        let len = thread.messages.len();
        let tail_start = len.saturating_sub(MESSAGE_RENDER_WINDOW);
        let start = match self.cursor_message_index(thread) {
            Some(cursor) if cursor < tail_start => cursor.saturating_sub(40),
            _ => tail_start,
        };
        let end = (start + MESSAGE_RENDER_WINDOW).min(len);
        (start, end)
    }

    pub(super) fn message_child_index(&self, thread: &Thread, target: usize) -> usize {
        let (start, end) = self.rendered_message_range(thread);
        if target < start || target >= end {
            return 0;
        }
        let mut child = 1 + usize::from(!self.hydrated.contains(&thread.id));
        let mut previous = if start == 0 {
            None
        } else {
            thread.messages.get(start - 1)
        };
        for (offset, msg) in thread.messages[start..end].iter().enumerate() {
            let absolute = start + offset;
            if messages::should_show_time_divider(previous, msg) {
                child += 1;
            }
            if !messages::is_system_notice_message(msg) {
                if absolute == target {
                    return child;
                }
                child += 1;
            }
            previous = Some(msg);
        }
        child
    }

    fn half_page_rows(window: &Window, row_height: f32) -> isize {
        let rows = window.viewport_size().height.as_f32() / row_height / 2.0;
        (rows.round() as isize).clamp(3, 40)
    }

    fn scroll_messages_page(
        &mut self,
        direction: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let delta = Self::half_page_rows(window, 32.0) * direction;
        let next = {
            let thread = &self.threads[idx];
            let len = thread.messages.len();
            let (start, end) = self.rendered_message_range(thread);
            if start >= end {
                return;
            }
            let current = self
                .cursor_message_index(thread)
                .unwrap_or_else(|| len.saturating_sub(1));
            let mut next = step_index(current, delta, start, end).unwrap_or_else(|| {
                if delta > 0 {
                    end.saturating_sub(1).max(start)
                } else {
                    start
                }
            });
            let unit = if delta < 0 { -1 } else { 1 };
            while messages::is_system_notice_message(&thread.messages[next])
                || message_is_blank(&thread.messages[next])
            {
                let Some(candidate) = step_index(next, unit, start, end) else {
                    break;
                };
                next = candidate;
            }
            next
        };
        let key = message_key(&self.threads[idx].messages[next]);
        self.cursor_message_id = Some(key);
        self.clamp_cursor_offset();
        let child = self.message_child_index(&self.threads[idx], next);
        let current = self.chat_scroll.offset();
        let viewport = self.chat_scroll.bounds();
        let target_y = if viewport.size.height > px(0.) {
            if let Some(bounds) = self.chat_scroll.bounds_for_item(child) {
                let mut y = current.y;
                if bounds.bottom() + current.y > viewport.bottom() {
                    y = viewport.bottom() - bounds.bottom();
                } else if bounds.top() + current.y < viewport.top() {
                    y = viewport.top() - bounds.top();
                }
                y.as_f32()
            } else {
                current.y.as_f32()
            }
        } else {
            current.y.as_f32()
        };
        let min_y = -self.chat_scroll.max_offset().y.as_f32();
        self.smooth_scroll_target_y = Some(target_y.min(0.0).max(min_y.min(0.0)));
        self.chat_focus.focus(window, cx);
        window.on_next_frame(|_, cx| cx.refresh_windows());
        cx.notify();
    }

    fn advance_smooth_scroll(&mut self, window: &mut Window) {
        let Some(target) = self.smooth_scroll_target_y else {
            return;
        };
        let offset = self.chat_scroll.offset();
        let current = offset.y.as_f32();
        let diff = target - current;
        if diff.abs() < 0.6 {
            self.chat_scroll.set_offset(gpui_kit::point(offset.x, px(target)));
            self.smooth_scroll_target_y = None;
            return;
        }
        let next = current + diff * 0.32;
        self.chat_scroll
            .set_offset(gpui_kit::point(offset.x, px(next)));
        window.on_next_frame(|_, cx| cx.refresh_windows());
    }

    fn follow_quoted_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            let Some(current) = self.cursor_message_index(thread) else {
                return;
            };
            let Some(quote_id) = thread
                .messages
                .get(current)
                .and_then(|m| m.reply_to_id.as_deref())
                .map(str::trim)
                .filter(|id| !id.is_empty())
            else {
                self.show_toast("No quoted message on this line", false, cx);
                return;
            };
            thread.messages.iter().position(|m| {
                m.id == quote_id
                    || (!m.client_message_id.is_empty() && m.client_message_id == quote_id)
                    || m.storage_message_id() == quote_id
            })
        };
        let Some(target) = target else {
            self.show_toast("Quoted message is not loaded yet", true, cx);
            return;
        };
        let key = message_key(&self.threads[idx].messages[target]);
        self.record_jump();
        self.cursor_message_id = Some(key);
        self.smooth_scroll_target_y = None;
        self.scroll_to_cursor(window, cx);
    }

    fn view_cursor_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (request, file) = {
            let thread = &self.threads[idx];
            let Some(current) = self.cursor_message_index(thread) else {
                return;
            };
            let msg = &thread.messages[current];
            (
                render::sticker_request(msg).or_else(|| render::photo_request(msg)),
                attachment_file_request(msg),
            )
        };
        match request {
            Some((key, url)) => {
                self.ensure_image(key.clone(), url.clone());
                self.image_view = Some((key, url));
                self.open_overlay(Overlay::Image, window, cx);
            }
            None => {
                if let Some((url, file_name)) = file {
                    self.show_toast(format!("Saving {file_name}…"), false, cx);
                    let _ = Self::send_cmd(WorkerCmd::OpenAttachmentFile {
                        url,
                        file_name,
                        download_dir: self.settings.download_dir.clone(),
                    });
                } else {
                    self.show_toast("No image or file on this line", false, cx);
                }
            }
        }
    }

    fn copy_viewed_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((key, _)) = self.image_view.as_ref() else {
            return;
        };
        let Some(image) = self.images.get(key) else {
            self.show_toast("Image is still loading", true, cx);
            return;
        };
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_image(image));
        self.close_overlay(window, cx);
        self.show_toast("Image copied to clipboard", false, cx);
    }

    fn open_viewed_image_external(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((key, _)) = self.image_view.as_ref() else {
            return;
        };
        let Some(image) = self.images.get(key).cloned() else {
            self.show_toast("Image is still loading", true, cx);
            return;
        };
        // Cached images are re-encoded PNGs (see color_image_to_gpui), so the
        // temp file can always use the .png extension.
        let path = std::env::temp_dir().join(format!("olaz-image-{}.png", image.id()));
        if std::fs::write(&path, image.bytes()).is_err() {
            self.show_toast("Could not save image to a temporary file", true, cx);
            return;
        }
        #[cfg(target_os = "windows")]
        let spawned = std::process::Command::new("explorer").arg(&path).spawn();
        #[cfg(target_os = "macos")]
        let spawned = std::process::Command::new("open").arg(&path).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let spawned = std::process::Command::new("xdg-open").arg(&path).spawn();
        match spawned {
            Ok(_) => {
                self.close_overlay(window, cx);
                self.show_toast("Opening image externally…", false, cx);
            }
            Err(_) => self.show_toast("Could not open image externally", true, cx),
        }
    }

    /// Backspace/Delete with an empty composer removes the last pending attachment.
    /// Tab/↑↓/ctrl-n/p in INSERT drive the `@preset` popup. This must live in
    /// the interceptor: the input's own Tab binding (IndentInline) swallows
    /// Tab before the root capture-key handler ever sees it.
    fn intercept_preset_tab(
        &mut self,
        event: &gpui_kit::KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_logged_in
            || self.overlay != Overlay::None
            || self.composer_vim.mode() != vim::VimMode::Insert
        {
            return;
        }
        let key = event.keystroke.key.to_ascii_lowercase();
        let mods = event.keystroke.modifiers;
        let nav_delta = if key == "down" || (mods.control && key == "n") {
            Some(1)
        } else if key == "up" || (mods.control && key == "p") {
            Some(-1)
        } else {
            None
        };
        if nav_delta.is_none() && key != "tab" {
            return;
        }
        let composer_focused = self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        if !composer_focused {
            return;
        }
        let (live_value, live_cursor) = {
            let state = self.composer_input.read(cx);
            (state.value().to_string(), state.cursor())
        };
        let Some((prefix, token_start)) = preset_token_at_cursor(&live_value, live_cursor) else {
            return;
        };
        if let Some(delta) = nav_delta {
            if !self.preset_popup_matches(&prefix).is_empty() {
                self.move_preset_popup(&prefix, delta, cx);
                cx.stop_propagation();
            }
            return;
        }
        match self.selected_preset_match(&prefix) {
            Some(preset) => {
                self.complete_preset_token(preset, token_start, live_cursor, window, cx);
            }
            None => {
                self.show_toast(format!("No preset @{prefix}"), true, cx);
            }
        }
        cx.stop_propagation();
    }

    fn intercept_empty_backspace(
        &mut self,
        event: &gpui_kit::KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_logged_in
            || self.pending_attachments.is_empty()
            || self.composer_vim.mode() != vim::VimMode::Insert
        {
            return;
        }
        let key = event.keystroke.key.to_ascii_lowercase();
        if key != "backspace" && key != "delete" {
            return;
        }
        let composer_focused = self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        if !composer_focused || !self.composer_text.is_empty() {
            return;
        }
        let last = self.pending_attachments.len() - 1;
        self.remove_pending_attachment(last, cx);
        self.status_msg = "Removed attachment".into();
        cx.notify();
        cx.stop_propagation();
    }

    fn next_attachment_number(&self) -> usize {
        self.pending_attachment_tokens
            .iter()
            .filter_map(|t| t.strip_prefix('#')?.parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Assign `#N` labels to attachments that don't have one (chips only; no text tokens).
    fn ensure_attachment_labels(&mut self) {
        while self.pending_attachment_tokens.len() < self.pending_attachments.len() {
            self.pending_attachment_tokens.push(String::new());
        }
        self.pending_attachment_tokens
            .truncate(self.pending_attachments.len());
        for i in 0..self.pending_attachment_tokens.len() {
            if self.pending_attachment_tokens[i].is_empty() {
                let n = self.next_attachment_number();
                self.pending_attachment_tokens[i] = format!("#{n}");
            }
        }
    }

    fn remove_pending_attachment(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.pending_attachments.len() {
            return;
        }
        self.pending_attachments.remove(index);
        if index < self.pending_attachment_tokens.len() {
            self.pending_attachment_tokens.remove(index);
        }
        cx.notify();
    }

    fn queue_attachment_paths(&mut self, paths: Vec<std::path::PathBuf>, cx: &mut Context<Self>) -> usize {
        let max = super::attachments::MAX_PENDING_ATTACHMENTS;
        let room = max.saturating_sub(self.pending_attachments.len());
        let total = paths.len();
        let added = total.min(room);
        self.pending_attachments
            .extend(paths.into_iter().take(added));
        self.pending_attachment_tokens
            .extend(std::iter::repeat_n(String::new(), added));
        if total > added {
            self.show_toast(
                format!("Skipped {} files over the attachment limit", total - added),
                true,
                cx,
            );
        }
        if added > 0 {
            self.status_msg = format!("Pasted {added} attachment(s)");
            cx.notify();
        }
        added
    }

    fn try_paste_clipboard_attachment(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let item = cx.read_from_clipboard();
        let mut paths = Vec::new();
        let mut has_text = false;
        if let Some(ref item) = item {
            for entry in item.entries() {
                match entry {
                    gpui_kit::ClipboardEntry::ExternalPaths(ext) => {
                        paths.extend(ext.paths().iter().cloned());
                    }
                    gpui_kit::ClipboardEntry::Image(_) => {
                        if let Some((path, _, _, _)) =
                            super::messages::read_clipboard_image_to_png()
                        {
                            paths.push(path);
                        }
                    }
                    gpui_kit::ClipboardEntry::String(s) if !s.text.trim().is_empty() => {
                        has_text = true;
                    }
                    _ => {}
                }
            }
        }
        if paths.is_empty() && !has_text {
            if let Some((path, _, _, _)) = super::messages::read_clipboard_image_to_png() {
                paths.push(path);
            }
        }
        if paths.is_empty() {
            return false;
        }
        let added = self.queue_attachment_paths(paths, cx);
        if added > 0 {
            self.focus_composer_input(window, cx);
            self.ensure_attachment_labels();
        }
        added > 0
    }

    fn sync_input_language(&mut self, want_vietnamese: bool) {
        if !self.settings.auto_switch_input_language {
            if let Some(previous) = self.input_source_restore_id.take() {
                if select_input_source(Some(&previous), None).is_none() {
                    select_input_source(None, Some("en"));
                }
                self.frame_tick = 0;
            }
            return;
        }
        if want_vietnamese {
            if self.input_source_restore_id.is_some() {
                return;
            }
            if current_input_source_languages().iter().any(|l| l == "vi") {
                return;
            }
            let Some(previous) = current_input_source_id() else {
                return;
            };
            if select_input_source(None, Some("vi")).is_some() {
                self.input_source_restore_id = Some(previous);
                self.frame_tick = 0;
            }
        } else if let Some(previous) = self.input_source_restore_id.take() {
            if select_input_source(Some(&previous), None).is_none() {
                select_input_source(None, Some("en"));
            }
            self.frame_tick = 0;
        }
    }

    fn sync_smooth_caret(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.composer_has_focus {
            self.composer_input
                .read(cx)
                .prepaint_caret_geometry()
                .map(|g| {
                    let mut bounds = g.cursor_bounds();
                    // cursor_bounds() x already carries horizontal scroll; y is content-space, so add the vertical scroll offset paint uses.
                    bounds.origin.y += g.scroll_offset().y;
                    bounds
                })
        } else {
            None
        };
        let changed = match (self.smooth_caret_to, target) {
            (Some(a), Some(b)) => {
                a.origin.x != b.origin.x
                    || a.origin.y != b.origin.y
                    || a.size.width != b.size.width
                    || a.size.height != b.size.height
            }
            (None, None) => false,
            _ => true,
        };
        if changed {
            match (self.smooth_caret_to, target) {
                (Some(prev), Some(next)) => {
                    self.smooth_caret_from = Some(prev);
                    self.smooth_caret_to = Some(next);
                }
                (_, Some(next)) => {
                    self.smooth_caret_from = Some(next);
                    self.smooth_caret_to = Some(next);
                }
                (_, None) => {
                    self.smooth_caret_from = None;
                    self.smooth_caret_to = None;
                }
            }
        }
        if self.composer_has_focus {
            let cursor = self.composer_input.read(cx).cursor();
            if self.last_caret_offset != Some(cursor) {
                self.last_caret_offset = Some(cursor);
                // Caret geometry is stashed during prepaint, one frame behind this render; schedule the follow-up frame that picks up new bounds. Cursor-only moves (arrows, clicks) emit no Change event to do this.
                window.on_next_frame(|_, cx| cx.refresh_windows());
            }
        }
        if self.composer_has_focus && self.smooth_caret_to.is_none() {
            window.on_next_frame(|_, cx| cx.refresh_windows());
        }
        let desired = if self.composer_has_focus {
            // gpui-base treats a==0 caret as unset and substitutes foreground, so native caret stays visible over the smooth overlay; epsilon alpha survives its resolver and still paints nothing.
            cx.theme().ring.opacity(0.001)
        } else {
            cx.theme().ring
        };
        if cx.theme().colors.caret != desired {
            Theme::update(cx, |theme| {
                theme.colors.caret = desired;
            });
        }
    }

    /// Scroll a message into view; when it is the newest rendered message scroll to the very
    /// bottom so the trailing help comment row stays visible instead of being clipped below.
    fn scroll_to_message_child(
        &mut self,
        idx: usize,
        target: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (child, at_tail) = {
            let thread = &self.threads[idx];
            let (_, end) = self.rendered_message_range(thread);
            let at_tail = target + 1 >= end && end >= thread.messages.len();
            (self.message_child_index(thread, target), at_tail)
        };
        if at_tail {
            self.chat_scroll.scroll_to_bottom();
        } else {
            self.chat_scroll.scroll_to_item(child);
        }
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn move_message_cursor(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let next = {
            let thread = &self.threads[idx];
            let len = thread.messages.len();
            let (start, end) = self.rendered_message_range(thread);
            if start >= end {
                return;
            }
            let current = self
                .cursor_message_index(thread)
                .unwrap_or_else(|| len.saturating_sub(1));
            let mut next = step_index(current, delta, start, end).unwrap_or_else(|| {
                if delta > 0 {
                    end.saturating_sub(1).max(start)
                } else {
                    start
                }
            });
            let unit = if delta < 0 { -1 } else { 1 };
            while messages::is_system_notice_message(&thread.messages[next]) {
                let Some(candidate) = step_index(next, unit, start, end) else {
                    break;
                };
                next = candidate;
            }
            next
        };
        let key = message_key(&self.threads[idx].messages[next]);
        self.cursor_message_id = Some(key);
        self.clamp_cursor_offset();
        self.scroll_to_message_child(idx, next, window, cx);
    }

    fn show_older_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            let (start, _) = self.rendered_message_range(thread);
            if start == 0 {
                return;
            }
            let anchor = start.saturating_sub(200);
            (anchor..start)
                .find(|&ix| !messages::is_system_notice_message(&thread.messages[ix]))
                .or_else(|| {
                    (0..anchor)
                        .rev()
                        .find(|&ix| !messages::is_system_notice_message(&thread.messages[ix]))
                })
        };
        let Some(target) = target else {
            return;
        };
        let key = message_key(&self.threads[idx].messages[target]);
        self.cursor_message_id = Some(key);
        let child = self.message_child_index(&self.threads[idx], target);
        self.chat_scroll.scroll_to_top_of_item(child);
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn message_child_map(&self, thread: &Thread) -> Vec<Option<usize>> {
        let (start, end) = self.rendered_message_range(thread);
        let mut map: Vec<Option<usize>> = vec![None];
        if start > 0 || !self.hydrated.contains(&thread.id) {
            map.push(None);
        }
        let mut previous = if start == 0 {
            None
        } else {
            thread.messages.get(start - 1)
        };
        for (offset, msg) in thread.messages[start..end].iter().enumerate() {
            let absolute = start + offset;
            if messages::should_show_time_divider(previous, msg) {
                map.push(None);
            }
            if messages::is_system_notice_message(msg) {
                map.push(None);
            } else {
                map.push(Some(absolute));
            }
            previous = Some(msg);
        }
        // Trailing friend-request card child (not a message) — keep map aligned
        // with the rendered children so viewport jumps clamp correctly.
        if self.friend_card_status(thread).is_some() {
            map.push(None);
        }
        map
    }

    fn jump_viewport_message(&mut self, position: i8, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            let (start, end) = self.rendered_message_range(thread);
            if start >= end {
                return;
            }
            let map = self.message_child_map(thread);
            let current = self
                .cursor_message_index(thread)
                .unwrap_or(end - 1)
                .clamp(start, end - 1);
            let (top, bottom) = if self.chat_scroll.bounds().size.height > px(0.) {
                let top = self.chat_scroll.top_item().min(map.len().saturating_sub(1));
                let bottom = self
                    .chat_scroll
                    .bottom_item()
                    .clamp(top, map.len().saturating_sub(1));
                (top, bottom)
            } else {
                let page = Self::half_page_rows(window, 32.0).max(1) as usize;
                let top_idx = current.saturating_sub(page).max(start);
                let bottom_idx = (current + page).min(end - 1);
                let top = map
                    .iter()
                    .position(|entry| *entry == Some(top_idx))
                    .unwrap_or(0);
                let bottom = map
                    .iter()
                    .position(|entry| *entry == Some(bottom_idx))
                    .unwrap_or_else(|| map.len().saturating_sub(1));
                (top, bottom.max(top))
            };
            let anchor = match position {
                p if p < 0 => top,
                0 => (top + bottom) / 2,
                _ => bottom,
            };
            nearest_visible_message(&map, anchor, position >= 1)
        };
        let Some(target) = target else {
            return;
        };
        let key = message_key(&self.threads[idx].messages[target]);
        self.cursor_message_id = Some(key);
        self.clamp_cursor_offset();
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn jump_message_cursor(&mut self, to_end: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            let len = thread.messages.len();
            if len == 0 {
                return;
            }
            if to_end {
                (0..len)
                    .rev()
                    .find(|&ix| !messages::is_system_notice_message(&thread.messages[ix]))
            } else {
                (0..len).find(|&ix| !messages::is_system_notice_message(&thread.messages[ix]))
            }
        };
        let Some(target) = target else {
            return;
        };
        let key = message_key(&self.threads[idx].messages[target]);
        self.cursor_message_id = Some(key);
        self.cursor_char_offset = if to_end { usize::MAX } else { 0 };
        self.clamp_cursor_offset();
        self.scroll_to_message_child(idx, target, window, cx);
    }

    fn focus_message(&mut self, msg: &ChatMessage, window: &mut Window, cx: &mut Context<Self>) {
        self.cursor_message_id = Some(message_key(msg));
        // Clicking another message dismisses a prompt opened for a different one.
        let key = message_key(msg);
        if self
            .reaction_prompt
            .as_ref()
            .is_some_and(|target| message_key(target) != key)
        {
            self.reaction_prompt = None;
            self.reaction_prompt_index = 0;
        }
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn scroll_to_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let thread = &self.threads[idx];
        let target = self.cursor_message_index(thread);
        let Some(target) = target else {
            return;
        };
        self.scroll_to_message_child(idx, target, window, cx);
    }

    fn reply_to_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            self.cursor_message_index(thread)
                .and_then(|ix| thread.messages.get(ix))
                .cloned()
        };
        match target {
            Some(msg) if !messages::is_system_notice_message(&msg) => {
                self.set_reply_target(msg, window, cx);
            }
            _ => self.show_toast("No message to reply to.", false, cx),
        }
    }

    fn copy_cursor(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (text, flash, image_request) = {
            let thread = &self.threads[idx];
            match self
                .cursor_message_index(thread)
                .and_then(|ix| thread.messages.get(ix))
            {
                Some(msg) => {
                    let offset = clamp_char_offset(&msg.text, self.cursor_char_offset);
                    (
                        msg.text.clone(),
                        Some(((message_key(msg), offset), (message_key(msg), offset))),
                        render::sticker_request(msg).or_else(|| render::photo_request(msg)),
                    )
                }
                None => (String::new(), None, None),
            }
        };
        // Image messages have no text to yank: copy the image itself instead.
        if let Some((key, url)) = image_request {
            if let Some(image) = self.images.get(&key).cloned() {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_image(&image));
                if let Some((anchor, cursor)) = flash {
                    self.start_copy_flash(anchor, cursor);
                }
                self.show_toast("Image copied to clipboard", false, cx);
                return;
            }
            if text.trim().is_empty() {
                self.ensure_image(key, url);
                self.show_toast("Image is still loading — press y again", false, cx);
                return;
            }
        }
        if text.trim().is_empty() {
            return;
        }
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
        if let Some((anchor, cursor)) = flash {
            self.start_copy_flash(anchor, cursor);
        }
        self.show_toast("Message copied", false, cx);
    }

    fn delete_cursor_message(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (thread_id, is_group, target) = {
            let thread = &self.threads[idx];
            let target = self
                .cursor_message_index(thread)
                .and_then(|ix| thread.messages.get(ix))
                .cloned();
            (thread.id.clone(), thread.is_group, target)
        };
        let Some(msg) = target.filter(|m| !messages::is_system_notice_message(m)) else {
            self.show_toast("No message to delete.", false, cx);
            return;
        };
        if Self::send_cmd(WorkerCmd::DeleteForMe {
            to_id: thread_id,
            is_group,
            msg,
        }) {
            self.status_msg = "Deleting message…".into();
            cx.notify();
        } else {
            self.show_toast("Could not delete message right now.", true, cx);
        }
    }

    /// Send `reaction` for `snapshot`, preferring the freshest copy in the selected thread.
    fn send_reaction(&mut self, snapshot: &ChatMessage, reaction: &str, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (thread_id, is_group, msg) = {
            let thread = &self.threads[idx];
            let key = message_key(snapshot);
            let msg = thread
                .messages
                .iter()
                .find(|m| message_key(m) == key)
                .cloned()
                .unwrap_or_else(|| snapshot.clone());
            (thread.id.clone(), thread.is_group, msg)
        };
        if Self::send_cmd(WorkerCmd::React {
            to_id: thread_id,
            is_group,
            msg,
            reaction: reaction.into(),
        }) {
            self.status_msg = if reaction == crate::chat::CLEAR_REACTION_CODE {
                "Removing reaction…".into()
            } else {
                "Reacting…".into()
            };
            cx.notify();
        } else {
            self.show_toast("Could not react right now.", true, cx);
        }
    }

    /// Open the inline reaction prompt for `msg` (snapshot kept in app state).
    pub(super) fn open_reaction_prompt(
        &mut self,
        msg: ChatMessage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if messages::is_system_notice_message(&msg) {
            self.show_toast("No message to react to.", false, cx);
            return;
        }
        self.focus_message(&msg, window, cx);
        self.reaction_prompt_index = reaction_prompt_default_index(&msg, &self.user_uin);
        self.reaction_prompt = Some(msg);
        cx.notify();
    }

    fn open_reaction_prompt_for_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = {
            let thread = &self.threads[idx];
            self.cursor_message_index(thread)
                .and_then(|ix| thread.messages.get(ix))
                .cloned()
        };
        match target {
            Some(msg) if !messages::is_system_notice_message(&msg) => {
                self.open_reaction_prompt(msg, window, cx)
            }
            _ => self.show_toast("No message to react to.", false, cx),
        }
    }

    /// Take the prompt target, preferring the freshest copy in the selected
    /// thread so toggles reflect reactions received while the prompt was open.
    fn take_reaction_prompt_target(&mut self) -> Option<ChatMessage> {
        let snapshot = self.reaction_prompt.take()?;
        let fresh = self.selected_thread_index().and_then(|idx| {
            let thread = &self.threads[idx];
            let key = message_key(&snapshot);
            thread.messages.iter().find(|m| message_key(m) == key)
        });
        Some(fresh.cloned().unwrap_or(snapshot))
    }

    fn remove_my_reaction(&mut self, fresh: &ChatMessage, cx: &mut Context<Self>) {
        // Unconditional: summaries may not list reactors, so gating on
        // `message_user_reaction` made `0` silently do nothing (see helper).
        self.send_reaction(fresh, crate::chat::CLEAR_REACTION_CODE, cx);
    }

    /// Apply a prompt choice by chip index (`0..6` toggle, `6` removes mine); closes the prompt.
    pub(super) fn apply_reaction_prompt_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(fresh) = self.take_reaction_prompt_target() else {
            return;
        };
        match REACTION_CHOICES.get(index) {
            Some(emoji) => {
                let code = reaction_toggle_code(&fresh, &self.user_uin, emoji);
                self.send_reaction(&fresh, code, cx);
            }
            None => self.remove_my_reaction(&fresh, cx),
        }
    }

    /// Apply a prompt choice by key (`1`..=`6` toggles, `0` removes mine); closes the prompt.
    pub(super) fn apply_reaction_prompt_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(fresh) = self.take_reaction_prompt_target() else {
            return;
        };
        if let Some(code) = reaction_code_for_prompt_key(&fresh, &self.user_uin, key) {
            self.send_reaction(&fresh, code, cx);
        }
    }

    fn open_selected_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.selected_thread_index() {
            self.select_thread(idx, window, cx, FocusTarget::Chat, false);
        }
    }

    fn follow_new_tail(&mut self, thread_id: &str) {
        if self.selected_thread_id.as_deref() == Some(thread_id) {
            if let Some(idx) = self.selected_thread_index() {
                self.cursor_message_id = self.threads[idx].messages.last().map(message_key);
            }
        }
    }

    fn mark_thread_read(&mut self, idx: usize, cx: &mut Context<Self>) {
        let uin = self.user_uin.clone();
        let block_seen = self.settings.block_seen;
        let Some(thread) = self.threads.get_mut(idx) else {
            return;
        };
        let had_unread = thread.unread.has_badge();
        let last_id = if had_unread {
            let last = super::advance_thread_read_point(thread);
            thread.unread.unread_ids.clear();
            thread.unread.mention_ids.clear();
            thread.unread.marked_unread = false;
            last
        } else {
            None
        };
        let target = if !block_seen {
            crate::chat::seen_receipt_target_for_thread(thread, &uin)
        } else {
            None
        };
        let thread_id = thread.id.clone();

        if let Some(mid) = last_id {
            if crate::account_manager::is_safe_uin(&uin) {
                std::thread::spawn(move || {
                    let db = crate::store::db_path_for_account(&uin);
                    if let Ok(mut store) = crate::store::MessageStore::open(&db) {
                        let _ = store.set_thread_read(&thread_id, &mid);
                    }
                });
            }
        }
        if let Some(target) = target {
            let key = format!("{}:{}", target.thread_id, target.gmi);
            if self.sent_seen.len() > 2048 {
                self.sent_seen.clear();
            }
            if !target.gmi.is_empty() && self.sent_seen.insert(key) {
                Self::send_cmd(WorkerCmd::SendSeen { target });
            }
        }
        cx.notify();
    }

    fn write_draft_async(&self, thread_id: String, text: String, reply_ref: String) {
        if !crate::account_manager::is_safe_uin(&self.user_uin) {
            return;
        }
        let uin = self.user_uin.clone();
        std::thread::spawn(move || {
            let db = crate::store::db_path_for_account(&uin);
            if let Ok(mut store) = crate::store::MessageStore::open(&db) {
                if text.trim().is_empty() && reply_ref.trim().is_empty() {
                    let _ = store.delete_draft(&thread_id);
                } else {
                    let _ =
                        store.set_draft(&thread_id, &text, &reply_ref, crate::login::unix_now());
                }
            }
        });
    }

    fn schedule_draft_save(&mut self, cx: &mut Context<Self>) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let text = self.composer_text.clone();
        let reply_ref = self
            .reply_target
            .as_ref()
            .map(|m| m.id.clone())
            .unwrap_or_default();
        if text.trim().is_empty() && reply_ref.is_empty() {
            self.drafts.remove(&thread_id);
        } else {
            self.drafts
                .insert(thread_id.clone(), (text.clone(), reply_ref.clone()));
        }
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            let _ = this.update(cx, |this, _cx| {
                this.write_draft_async(thread_id, text, reply_ref);
            });
        });
        self._draft_save_task = Some(task);
    }

    fn flush_draft_now(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let text = self.composer_text.clone();
        let reply_ref = self
            .reply_target
            .as_ref()
            .map(|m| m.id.clone())
            .unwrap_or_default();
        if text.trim().is_empty() && reply_ref.is_empty() {
            self.drafts.remove(&thread_id);
        } else {
            self.drafts
                .insert(thread_id.clone(), (text.clone(), reply_ref.clone()));
        }
        self.write_draft_async(thread_id, text, reply_ref);
    }

    fn delete_draft_now(&mut self, thread_id: &str) {
        self.drafts.remove(thread_id);
        self.write_draft_async(thread_id.to_string(), String::new(), String::new());
    }

    fn send_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let Some(thread_idx) = self.selected_thread_index() else {
            return;
        };
        let is_group = self.threads[thread_idx].is_group;
        let text = self.composer_text.clone();
        if text.trim().is_empty() && self.pending_attachments.is_empty() {
            return;
        }
        if !self.pending_attachments.is_empty() {
            let paths = std::mem::take(&mut self.pending_attachments);
            self.pending_attachment_tokens.clear();
            let caption = text.trim().to_string();
            let sent = Self::send_cmd(WorkerCmd::SendAttachments {
                to_id: thread_id.clone(),
                is_group,
                paths,
                caption,
                original_hd: true,
            });
            if sent {
                self.mark_current_thread_read(cx);
                self.clear_composer(window, cx);
                self.status_msg = "Uploading files…".into();
                cx.notify();
            } else {
                self.show_toast("Could not start file upload.", true, cx);
            }
            return;
        }
        let sent = if let Some(quoted) = self.reply_target.clone() {
            Self::send_cmd(WorkerCmd::SendQuote {
                to_id: thread_id,
                text: text.clone(),
                quoted,
                is_group,
            })
        } else {
            Self::send_cmd(WorkerCmd::SendMessage {
                to_id: thread_id,
                text: text.clone(),
                is_group,
            })
        };
        if sent {
            self.mark_current_thread_read(cx);
            self.clear_composer(window, cx);
            self.status_msg = "Sending message…".into();
            cx.notify();
        } else {
            self.show_toast("Could not send message right now.", true, cx);
        }
    }

    fn clear_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer_text.clear();
        self.reply_target = None;
        self.pending_double_esc = false;
        self.composer_vim.set_insert();
        self.composer_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        if let Some(thread_id) = self.selected_thread_id.clone() {
            self.delete_draft_now(&thread_id);
        }
        self.composer_input
            .update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    fn submit_password_login(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.login_in_progress {
            return;
        }
        let phone = self.login_phone.read(cx).value().trim().to_string();
        let password = self.login_password.read(cx).value().to_string();
        if phone.is_empty() || password.is_empty() {
            self.login_status = "Enter your phone number and password to sign in.".into();
            cx.notify();
            return;
        }
        self.login_in_progress = true;
        self.login_status = "Signing in…".into();
        if Self::send_cmd(WorkerCmd::LoginPassword {
            phone,
            pass: password,
        }) {
            window.focus(&self.root_focus, cx);
        } else {
            self.login_in_progress = false;
            self.login_status = "Could not start sign-in.".into();
        }
        cx.notify();
    }

    fn request_new_qr(&mut self, cx: &mut Context<Self>) {
        if self.login_in_progress {
            return;
        }
        self.login_in_progress = true;
        self.qr_state = QrState::Loading;
        self.qr_image = None;
        self.qr_scanned_name.clear();
        self.login_status = "Requesting a new QR code…".into();
        Self::send_cmd(WorkerCmd::RequestQr);
        cx.notify();
    }

    fn ensure_image(&mut self, key: String, url: String) {
        if key.is_empty()
            || url.trim().is_empty()
            || url.starts_with("backup-media:")
            || self.images.contains_key(&key)
            || self.failed_images.contains(&key)
            || self.loading_images.contains(&key)
        {
            return;
        }
        if Self::send_cmd(WorkerCmd::FetchStickerImage {
            key: key.clone(),
            url,
        }) {
            self.loading_images.insert(key);
        }
    }

    fn handle_gui_event(&mut self, event: GuiEvent, cx: &mut Context<Self>) {
        match event {
            GuiEvent::StatusUpdate(message) => {
                self.status_msg = message;
            }
            GuiEvent::UserLookupFinished {
                user_id,
                display_name,
                avatar,
                message,
                friendship,
            } => {
                let phone_lookup = friendship.is_some();
                if let Some(status) = friendship {
                    self.friend_status.insert(user_id.clone(), status);
                }
                self.show_toast(message, false, cx);
                // Open the conversation when this contact already has one, or
                // materialize a local stub for a phone lookup so the user can
                // chat / send a friend request right away.
                let oa_id = format!("oa_{user_id}");
                let existing = self
                    .threads
                    .iter()
                    .find(|t| t.id == user_id || t.id == oa_id)
                    .map(|t| t.id.clone());
                let target = match existing {
                    Some(id) => Some(id),
                    None if phone_lookup => {
                        self.ensure_user_thread_stub(&user_id, &display_name, &avatar);
                        Some(user_id.clone())
                    }
                    None => None,
                };
                if let Some(thread_id) = target {
                    if phone_lookup {
                        self.record_jump();
                        self.pending_open_focus = FocusTarget::Chat;
                        if !self.info_open {
                            self.info_open = true;
                            self.settings.info_drawer_open = true;
                            self.settings.save();
                        }
                    }
                    self.pending_open_thread = Some(thread_id);
                }
            }
            GuiEvent::FriendshipStatusLoaded { user_id, status } => {
                self.friend_status.insert(user_id, status);
            }
            GuiEvent::FriendRequestsLoaded { entries, statuses } => {
                use crate::chat::FriendshipStatus;
                let new_ids = detect_new_incoming_friend_requests(
                    &entries,
                    &statuses,
                    &mut self.friend_request_seen,
                );
                let mut new_names: Vec<String> = Vec::new();
                let mut banners: Vec<(String, String, String)> = Vec::new();
                for user_id in &new_ids {
                    let entry = entries.iter().find(|e| &e.user_id == user_id);
                    let synthetic = format!("friend-request:{user_id}");
                    let (name, preview) = match entry {
                        Some(entry) => {
                            let idx = self.ensure_friend_thread_stub(entry);
                            let preview = if entry.message.is_empty() {
                                "sent you a friend request".to_string()
                            } else {
                                format!("Friend request · {}", entry.message)
                            };
                            let thread = &mut self.threads[idx];
                            if thread.messages.is_empty() {
                                thread.preview = preview.clone();
                            }
                            thread.unread.unread_ids.insert(synthetic);
                            thread.unread.marked_unread = true;
                            thread.presentation.is_friend = Some(false);
                            (entry.display_name.clone(), preview)
                        }
                        None => {
                            let Some(thread) =
                                self.threads.iter_mut().find(|t| &t.id == user_id)
                            else {
                                continue;
                            };
                            thread.unread.unread_ids.insert(synthetic);
                            thread.unread.marked_unread = true;
                            (thread.name.clone(), "sent you a friend request".to_string())
                        }
                    };
                    self.friend_status
                        .insert(user_id.clone(), FriendshipStatus::IncomingPending);
                    new_names.push(name.clone());
                    banners.push((user_id.clone(), name, preview));
                }
                self.friend_request_entries = entries;
                for (user_id, status) in statuses {
                    self.friend_status.insert(user_id, status);
                }
                if !new_names.is_empty() {
                    let label = if new_names.len() == 1 {
                        format!("New friend request from {}", new_names[0])
                    } else {
                        format!("{} new friend requests", new_names.len())
                    };
                    self.show_toast(label, false, cx);
                    if self.settings.enable_notifications {
                        let mut posted = false;
                        for (tid, name, preview) in banners.iter().take(3) {
                            let viewing = self.window_active
                                && self.selected_thread_id.as_deref() == Some(tid.as_str());
                            if viewing {
                                continue;
                            }
                            let (title, body) = chat_notification_banner(name, preview, 1);
                            self.post_chat_notification(cx, tid, "", &title, &body);
                            posted = true;
                        }
                        #[cfg(not(target_os = "windows"))]
                        if posted && self.settings.play_notification_sound {
                            crate::os_notify::play_notification_sound();
                        }
                    }
                    cx.notify();
                }
            }
            GuiEvent::FriendRequestFinished {
                user_id,
                status,
                message,
                is_error,
            } => {
                if let Some(status) = status {
                    self.friend_status.insert(user_id.clone(), status);
                }
                if !is_error {
                    self.friend_request_entries.retain(|e| e.user_id != user_id);
                    self.friend_request_seen.remove(&user_id);
                    if let Some(thread) = self.threads.iter_mut().find(|t| t.id == user_id) {
                        thread
                            .unread
                            .unread_ids
                            .retain(|id| *id != format!("friend-request:{user_id}"));
                        if thread.unread.unread_ids.is_empty() {
                            thread.unread.marked_unread = false;
                        }
                    }
                }
                self.show_toast(message, is_error, cx);
            }
            GuiEvent::QrReady {
                qr_login: _,
                qr_image,
            } => {
                self.qr_image = color_image_to_gpui(&qr_image).map(Arc::new);
                self.qr_state = QrState::Ready;
                self.qr_scanned_name.clear();
                self.login_in_progress = false;
                self.login_status =
                    "Open Zalo on your phone and scan the QR code to sign in".into();
                self.status_msg = "Ready to sign in with QR".into();
            }
            GuiEvent::QrScanned { name } => {
                self.qr_state = QrState::Scanned;
                self.qr_scanned_name = name.clone();
                self.login_status = format!("Scanned by {name} — confirm sign-in on your phone");
            }
            GuiEvent::QrFailed(message) => {
                self.login_in_progress = false;
                self.qr_state = QrState::Failed;
                self.qr_image = None;
                self.login_status = message.clone();
                self.status_msg = message;
            }
            GuiEvent::LoginSuccess { name, uin, avatar } => {
                let switching = self.user_uin != uin;
                if switching {
                    self.threads.clear();
                    self.selected_thread_id = None;
                    self.sent_seen.clear();
                    self.hydrating.clear();
                    self.hydrated.clear();
                    self.images.clear();
                    self.loading_images.clear();
                    self.failed_images.clear();
                    self.reaction_inbox = crate::reactions::ReactionInbox::default();
                    self.drafts = load_drafts(&uin);
                    self.user_avatar_image = None;
                }
                self.is_logged_in = true;
                self.initial_focus_pending = true;
                self.user_name = name;
                self.user_uin = uin.clone();
                if avatar.is_some() {
                    self.user_avatar = avatar;
                }
                crate::account_manager::set_active_uin(&self.user_uin);
                self.active_account_epoch = crate::account_manager::account_epoch();
                self.qr_image = None;
                self.qr_state = QrState::Loading;
                self.login_in_progress = false;
                self.login_status.clear();
                self.status_msg = "Online · Real-time sync".into();
                self.drafts = load_drafts(&self.user_uin);
                self.pending_open_thread = None;
                self.pending_open_focus = FocusTarget::Keep;
                self.pending_startup_threads = None;
                self.startup_settled = false;
                self.publish_known_threads();
                self.show_toast("Signed in", false, cx);
            }
            GuiEvent::LoginFailed(message) => {
                self.login_in_progress = false;
                self.login_status = format!("Sign-in error: {message}");
                self.status_msg = self.login_status.clone();
            }
            GuiEvent::StartupThreadsLoaded {
                account,
                epoch,
                threads,
            } => {
                if self.account_event_current(&account, epoch) && self.threads.is_empty() {
                    self.pending_startup_threads = Some((account, epoch, threads));
                }
            }
            GuiEvent::SyncThreadsUpdated {
                account,
                epoch,
                threads,
            }
            | GuiEvent::ThreadsUpdated {
                account,
                epoch,
                threads,
            } => {
                if self.account_event_current(&account, epoch) {
                    self.pending_startup_threads = None;
                    self.startup_settled = true;
                    self.merge_thread_updates(threads, false, cx);
                }
            }
            GuiEvent::LiveThreadsUpdated {
                account,
                epoch,
                threads,
            } => {
                if self.account_event_current(&account, epoch) {
                    self.pending_startup_threads = None;
                    // Until the first authoritative list merge settles
                    // startup, a live merge may beat the startup summaries:
                    // threads look brand-new and replayed history would be
                    // marked fresh wholesale (unread flash + banner flood).
                    let detect_new = self.startup_settled;
                    self.merge_thread_updates(threads, detect_new, cx);
                }
            }
            GuiEvent::HistoryThreadsLoaded {
                threads,
                account_uin,
                epoch,
                ..
            } => {
                if self.account_event_current(&account_uin, epoch) {
                    self.merge_thread_updates(threads, false, cx);
                }
            }
            GuiEvent::FriendsLoaded { .. } => {}
            GuiEvent::HistoryLoadFinished {
                thread_id,
                completed,
                ..
            } => {
                self.hydrating.remove(&thread_id);
                if completed {
                    self.hydrated.insert(thread_id);
                }
            }
            GuiEvent::HistoryReachedStart { thread_id, .. } => {
                self.hydrating.remove(&thread_id);
                self.hydrated.insert(thread_id);
            }
            GuiEvent::MessageSent {
                client_message_id,
                thread_id,
                text,
                msg_id,
            } => {
                let now = crate::clock::now_clock();
                if let Some(thread) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    thread.preview = text.clone();
                    thread.time = now.clone();
                    let final_id = if msg_id.is_empty() {
                        format!("out_{client_message_id}")
                    } else {
                        msg_id
                    };
                    super::merge_sent_message(
                        thread,
                        ChatMessage {
                            id: final_id,
                            client_message_id,
                            sender: "Tôi".into(),
                            text,
                            time: now,
                            is_outgoing: true,
                            ts: crate::login::unix_now() * 1000,
                            ..Default::default()
                        },
                    );
                }
                self.delete_draft_now(&thread_id);
                self.status_msg = format!("Message sent at {}", crate::clock::now_clock());
                self.follow_new_tail(&thread_id);
                self.chat_scroll.scroll_to_bottom();
                self.publish_known_threads();
                self.persist_threads();
            }
            GuiEvent::QuoteSent {
                client_message_id,
                thread_id,
                text,
                msg_id,
                quoted,
            } => {
                let now = crate::clock::now_clock();
                if let Some(thread) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    thread.preview = text.clone();
                    thread.time = now.clone();
                    let final_id = if msg_id.is_empty() {
                        format!("out_{client_message_id}")
                    } else {
                        msg_id
                    };
                    let reply_to_thumb = quoted
                        .link_thumb
                        .clone()
                        .filter(|u| !u.is_empty())
                        .or_else(|| {
                            quoted
                                .link_url
                                .clone()
                                .filter(|u| crate::chat::is_zalo_photo_cdn_url(u))
                        });
                    let preview = crate::chat::quote_preview_text(&quoted);
                    let reply_to_text = if preview.trim().is_empty() {
                        Some(quoted.text.clone())
                    } else {
                        Some(preview)
                    };
                    super::merge_sent_message(
                        thread,
                        ChatMessage {
                            id: final_id,
                            client_message_id,
                            sender: "Tôi".into(),
                            text,
                            time: now,
                            is_outgoing: true,
                            ts: crate::login::unix_now() * 1000,
                            reply_to_id: Some(quoted.id.clone()),
                            reply_to_sender: Some(quoted.sender.clone()),
                            reply_to_text,
                            reply_to_thumb,
                            ..Default::default()
                        },
                    );
                }
                self.delete_draft_now(&thread_id);
                self.status_msg = format!("Reply sent at {}", crate::clock::now_clock());
                self.follow_new_tail(&thread_id);
                self.chat_scroll.scroll_to_bottom();
                self.publish_known_threads();
                self.persist_threads();
            }
            GuiEvent::AttachmentSent { thread_id, msg } => {
                let now = msg.time.clone();
                if let Some(thread) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    thread.preview = msg.text.clone();
                    thread.time = now;
                    super::merge_sent_message(thread, msg);
                }
                self.status_msg = format!("Attachment sent at {}", crate::clock::now_clock());
                self.follow_new_tail(&thread_id);
                self.chat_scroll.scroll_to_bottom();
                self.publish_known_threads();
                self.persist_threads();
            }
            GuiEvent::AttachmentsPrepared(batch) => {
                if !batch.items.is_empty() {
                    self.pending_focus_composer = true;
                }
                for item in batch.items {
                    self.pending_attachments.push(item.path);
                    self.pending_attachment_tokens.push(String::new());
                }
                if batch.truncated > 0 {
                    self.show_toast(
                        format!("Skipped {} files over the limit.", batch.truncated),
                        true,
                        cx,
                    );
                }
            }
            GuiEvent::SendFailed {
                thread_id,
                text,
                error,
            } => {
                if self.selected_thread_id.as_deref() == Some(thread_id.as_str())
                    && self.composer_text.trim().is_empty()
                    && !text.trim().is_empty()
                {
                    self.composer_text = text;
                    self.pending_composer_sync = true;
                }
                self.status_msg = format!("Send failed: {error}");
                self.show_toast("Could not send message. Your text was kept.", true, cx);
            }
            GuiEvent::Reacted {
                thread_id,
                msg_id,
                ts,
                reaction,
            } => {
                if crate::chat::is_clear_reaction(&reaction) {
                    let now_ms = crate::login::unix_now();
                    let mut target_client_id = String::new();
                    let mut changed = false;
                    if let Some(thread) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                        if let Some(msg) = thread.messages.iter().find(|m| {
                            (!msg_id.is_empty() && m.id == msg_id) || (ts > 0 && m.ts == ts)
                        }) {
                            target_client_id = msg.client_message_id.clone();
                        }
                        let mut events = vec![crate::reactions::ReactionEvent {
                            message_id: msg_id.clone(),
                            client_message_id: target_client_id.clone(),
                            thread_id: thread_id.clone(),
                            sender_id: "0".into(),
                            r_type: -1,
                            ts: now_ms,
                            ..Default::default()
                        }];
                        events.push(crate::reactions::ReactionEvent {
                            message_id: msg_id.clone(),
                            client_message_id: target_client_id,
                            thread_id: thread_id.clone(),
                            sender_id: self.user_uin.clone(),
                            r_type: -1,
                            ts: now_ms,
                            ..Default::default()
                        });
                        for msg in thread.messages.iter_mut() {
                            if (!msg_id.is_empty() && msg.id == msg_id) || (ts > 0 && msg.ts == ts)
                            {
                                for event in &events {
                                    changed |= msg.apply_reaction(event);
                                }
                            }
                        }
                    }
                    if changed {
                        self.persist_threads();
                    }
                    self.status_msg = "Reaction removed".into();
                } else {
                    self.status_msg = "Reaction added".into();
                }
            }
            GuiEvent::ReactionEventsReceived(events) => {
                let _ = self.reaction_inbox.record_new(&events);
                let mut changed = false;
                for thread in &mut self.threads {
                    changed |= self.reaction_inbox.apply_to(&mut thread.messages);
                }
                if changed {
                    self.persist_threads();
                }
            }
            GuiEvent::MessageDeleted {
                thread_id,
                msg_id,
                ts,
            } => {
                if let Some(thread) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    let removed_ix = thread.messages.iter().position(|m| {
                        (!msg_id.is_empty()
                            && (m.id == msg_id || m.storage_message_id() == msg_id))
                            || (msg_id.is_empty() && m.ts == ts)
                    });
                    thread.messages.retain(|m| {
                        !((!msg_id.is_empty()
                            && (m.id == msg_id || m.storage_message_id() == msg_id))
                            || (msg_id.is_empty() && m.ts == ts))
                    });
                    if let Some(ix) = removed_ix {
                        let next = ix.min(thread.messages.len().saturating_sub(1));
                        if let Some(msg) = thread.messages.get(next) {
                            self.cursor_message_id = Some(message_key(msg));
                        } else {
                            self.cursor_message_id = None;
                        }
                    }
                    if let Some(last) = thread.messages.last() {
                        thread.preview = last.text.clone();
                    }
                }
                if self.reply_target.as_ref().is_some_and(|m| {
                    (!msg_id.is_empty()
                        && (m.id == msg_id || m.storage_message_id() == msg_id))
                        || (msg_id.is_empty() && m.ts == ts)
                }) {
                    self.reply_target = None;
                }
                if self.message_search_open {
                    self.refresh_message_search(cx);
                }
                self.status_msg = "Message deleted for you".into();
                self.persist_threads();
            }
            GuiEvent::VoicePlaybackStarted { handle } => {
                self._voice_player = Some(handle);
                self.status_msg = "Playing voice message".into();
            }
            GuiEvent::VoicePlaybackFallback { notice, .. } => {
                self.show_toast(notice, false, cx);
            }
            GuiEvent::VoicePlaybackFailed { error, .. } => {
                self.status_msg = format!("Could not play voice message: {error}");
                self.show_toast("Could not play voice message.", true, cx);
            }
            #[cfg(windows)]
            GuiEvent::SettingsSaveFailed => {
                self.show_toast("Could not save settings.", true, cx);
            }
            GuiEvent::StickerImageReady { key, image } => {
                self.loading_images.remove(&key);
                self.failed_images.remove(&key);
                if let Some(img) = color_image_to_gpui(&image) {
                    if self.images.len() > 600 {
                        self.images.clear();
                    }
                    self.images.insert(key, Arc::new(img));
                }
            }
            GuiEvent::StickerImageFailed { key, permanent: _ } => {
                self.loading_images.remove(&key);
                self.failed_images.insert(key);
            }
            GuiEvent::FileOpenFinished { file_name, error } => {
                if error.is_empty() {
                    self.show_toast(format!("Opened {file_name}"), false, cx);
                } else {
                    self.show_toast(error, true, cx);
                }
            }
            GuiEvent::SessionExpired(reason) => {
                self.pending_startup_threads = None;
                self.startup_settled = false;
                self.is_logged_in = false;
                self.sync_running = false;
                self.phone_sync_running = false;
                self.threads.clear();
                self.selected_thread_id = None;
                self.hydrated.clear();
                self.hydrating.clear();
                self.qr_image = None;
                self.qr_state = QrState::Loading;
                self.login_status = reason.clone();
                self.status_msg = format!("{reason} (message history is preserved)");
            }
            GuiEvent::SessionUnreachable(reason) => {
                self.apply_pending_startup_threads(cx);
                self.status_msg = format!("⚠️ {reason} — retrying…");
            }
            GuiEvent::RefreshFinished {
                threads,
                messages,
                errors,
                manual,
            } => {
                self.startup_settled = true;
                if self.threads.is_empty() {
                    self.apply_pending_startup_threads(cx);
                }
                self.status_msg = if errors.is_empty() {
                    format!("Refreshed {threads} conversations · {messages} messages")
                } else {
                    format!("Refresh finished with {} errors", errors.len())
                };
                if manual {
                    self.show_toast(self.status_msg.clone(), !errors.is_empty(), cx);
                }
            }
            GuiEvent::SyncFinished {
                added,
                errors,
                cancelled,
            } => {
                self.sync_running = false;
                self.status_msg = if cancelled {
                    "Sync cancelled".into()
                } else if errors.is_empty() && added == 0 {
                    "Sync finished".into()
                } else if errors.is_empty() {
                    format!("Synced {added} more messages")
                } else {
                    format!("Sync finished with {} errors", errors.len())
                };
                let failed = !errors.is_empty() && !cancelled;
                self.show_toast(self.status_msg.clone(), failed, cx);
            }
            GuiEvent::PhoneSyncProgress {
                uin,
                progress,
                status,
            } => {
                if uin.is_empty() || uin == self.user_uin {
                    self.phone_sync_running = true;
                    self.phone_sync_progress = progress;
                    self.phone_sync_status = status;
                }
            }
            GuiEvent::PhoneSyncFinished {
                uin,
                threads,
                added,
                phone_added,
                cloud_added,
                cancelled,
                failure_reason,
                error,
                phone_error,
                warnings,
                ..
            } => {
                if uin.is_empty() || uin == self.user_uin {
                    let was_tracked = self.phone_sync_running;
                    self.phone_sync_running = false;
                    self.phone_sync_progress = 0.0;
                    self.phone_sync_status.clear();
                    if !threads.is_empty() {
                        self.merge_thread_updates(threads, false, cx);
                    }
                    if was_tracked {
                        let (message, failed) = if cancelled {
                            (format!("Sync cancelled · +{added} messages"), false)
                        } else if let Some(reason) = failure_reason {
                            (
                                format!("Sync incomplete: {}", sync_failure_label(&reason)),
                                true,
                            )
                        } else if let Some(err) = error.or(phone_error) {
                            (format!("Sync failed: {err}"), true)
                        } else if added == 0 {
                            ("Sync finished".to_string(), false)
                        } else {
                            (
                                format!(
                                    "Synced {added} messages ({phone_added} from phone, {cloud_added} from Cloud)"
                                ),
                                !warnings.is_empty(),
                            )
                        };
                        self.status_msg = message.clone();
                        self.show_toast(message, failed, cx);
                    }
                }
            }
            GuiEvent::ReadPointsSynced {
                account,
                epoch,
                points,
            } => {
                if self.account_event_current(&account, epoch) {
                    for point in points {
                        if let Some(thread) = self.threads.iter_mut().find(|t| {
                            t.id == point.thread_id
                                || (point.is_group
                                    && t.is_group
                                    && crate::chat::canonical_group_id(&t.id) == point.thread_id)
                        }) {
                            thread.unread.advance_seen(&point.last_msg_id);
                        }
                    }
                }
            }
            GuiEvent::SeenEventsReceived(events) => {
                for event in events {
                    if let Some(thread) = self.threads.iter_mut().find(|t| {
                        t.id == event.thread_id
                            || (t.is_group
                                && crate::chat::canonical_group_id(&t.id) == event.thread_id)
                    }) {
                        let seen_ms = if event.seen_ts >= 1_000_000_000_000 {
                            event.seen_ts
                        } else {
                            event.seen_ts.saturating_mul(1000)
                        };
                        for msg in thread.messages.iter_mut().filter(|m| m.is_outgoing) {
                            if event.seen_ts == 0 || msg.ts <= seen_ms.saturating_add(5000) {
                                msg.delivery = crate::message_model::DeliveryState::Read;
                            }
                        }
                    }
                }
            }
            GuiEvent::BackgroundAccountActivity(activity)
                if self.settings.enable_notifications && !activity.banners.is_empty() =>
            {
                    for banner in activity.banners.iter().take(3) {
                        self.post_chat_notification(
                            cx,
                            &banner.thread_id,
                            "",
                            &banner.title,
                            &banner.body,
                        );
                    }
                    if activity.banners.len() > 3 {
                        let first = &activity.banners[0];
                        self.post_chat_notification(
                            cx,
                            &first.thread_id,
                            "",
                            APP_NAME,
                            &format!(
                                "{} other conversations have new messages",
                                activity.banners.len() - 3
                            ),
                        );
                    }
                    #[cfg(not(target_os = "windows"))]
                    if self.settings.play_notification_sound {
                        crate::os_notify::play_notification_sound();
                    }
            }
            _ => {}
        }
    }

    fn account_event_current(&self, account: &str, epoch: u64) -> bool {
        let account_ok = account.is_empty() || self.user_uin.is_empty() || account == self.user_uin;
        let epoch_ok =
            epoch == 0 || self.active_account_epoch == 0 || epoch == self.active_account_epoch;
        account_ok && epoch_ok
    }

    fn apply_pending_startup_threads(&mut self, cx: &mut Context<Self>) {
        let Some((account, epoch, threads)) = self.pending_startup_threads.take() else {
            return;
        };
        if self.account_event_current(&account, epoch) && self.threads.is_empty() {
            self.merge_thread_updates(threads, false, cx);
        }
    }

    /// Post one OS banner and remember where its click should route
    /// (empty message_key = latest message in the thread).
    fn post_chat_notification(
        &mut self,
        cx: &mut Context<Self>,
        thread_id: &str,
        message_key: &str,
        title: &str,
        body: &str,
    ) {
        if self.notification_routes.len() > 32 {
            self.notification_routes.clear();
        }
        self.notification_seq += 1;
        let tag = format!("olaz-chat-{}", self.notification_seq);
        self.notification_routes.insert(
            tag.clone(),
            (thread_id.to_string(), message_key.to_string()),
        );
        cx.show_system_notification(gpui_kit::SystemNotification {
            tag: tag.into(),
            title: title.into(),
            body: body.into(),
            actions: Vec::new(),
        });
    }

    fn merge_thread_updates(
        &mut self,
        updates: Vec<Thread>,
        detect_new: bool,
        cx: &mut Context<Self>,
    ) {
        if updates.is_empty() {
            return;
        }
        let old_tail = self
            .selected_thread_index()
            .and_then(|idx| self.threads[idx].messages.last().map(message_key));
        let cursor_was_tail =
            self.cursor_message_id.is_none() || self.cursor_message_id == old_tail;
        let mut notice: Option<(String, String, usize, bool)> = None;
        // (thread_id, message_key, name, preview, count, muted) per thread with fresh mail.
        let mut banners: Vec<(String, String, String, String, usize, bool)> = Vec::new();
        // Diagnostic counters for the startup unread/banner flood (sync_debug.log).
        let threads_before = self.threads.len();
        let batch_len = updates.len();
        let mut existing_fresh = 0usize;
        let mut new_thread_fresh = 0usize;
        let mut summary_skips = 0usize;
        let mut banners_eligible = 0usize;
        for mut incoming in updates {
            incoming.messages.retain(|m| !message_is_blank(m));
            if let Some(idx) = self.threads.iter().position(|t| t.id == incoming.id) {
                // Summary-only threads (startup, never opened) have no
                // baseline to detect freshness against: guessing from the
                // stale stored cursor re-marks phone-read history unread
                // (flash + banner flood) until an authoritative merge
                // prunes it. Skip guessing there; messages still merge in
                // as history and authoritative merges set real badges.
                let summary_only = self.threads[idx].messages.is_empty();
                if detect_new && summary_only {
                    summary_skips += 1;
                }
                let (fresh, name, preview, muted, fresh_key) =
                    if detect_new && !summary_only {
                    let existing = &self.threads[idx];
                    let old_ids: HashSet<String> = existing
                        .messages
                        .iter()
                        .filter(|m| !m.id.is_empty())
                        .map(|m| m.id.clone())
                        .collect();
                    // Summary threads (startup) have no messages loaded; fall
                    // back to their stored last-message marker as the seen
                    // cursor / max ts so replayed history isn't "fresh".
                    let old_max_ts = existing
                        .messages
                        .iter()
                        .map(|m| m.ts)
                        .max()
                        .unwrap_or(0)
                        .max(existing.presentation.last_message_ts);
                    let mut seen = match &existing.unread.last_seen_id {
                        Some(s) if !s.trim().is_empty() => s.clone(),
                        _ => existing.presentation.last_message_id.clone(),
                    };
                    // The incoming thread's server seen cursor (sync merges)
                    // is authoritative over the stale local one.
                    if let Some(point) = &incoming.unread.last_seen_id {
                        if seen.is_empty()
                            || crate::unread::compare_ids(point, &seen)
                                == Some(std::cmp::Ordering::Greater)
                        {
                            seen = point.clone();
                        }
                    }
                    let fresh = fresh_unread_ids(
                        &incoming.messages,
                        &seen,
                        &old_ids,
                        old_max_ts,
                        false,
                    );
                    let latest_fresh = incoming
                        .messages
                        .iter()
                        .rev()
                        .find(|m| fresh.contains(&m.id));
                    let preview = latest_fresh.map(|m| m.text.clone()).unwrap_or_default();
                    let fresh_key = latest_fresh.map(message_key).unwrap_or_default();
                    (
                        fresh,
                        existing.name.clone(),
                        preview,
                        self.thread_is_muted(existing),
                        fresh_key,
                    )
                } else {
                    (Vec::new(), String::new(), String::new(), false, String::new())
                };
                crate::chat::merge_thread_into(&mut self.threads[idx], incoming, false);
                if !fresh.is_empty() {
                    let thread_id = self.threads[idx].id.clone();
                    let thread = &mut self.threads[idx];
                    for id in &fresh {
                        thread.unread.unread_ids.insert(id.clone());
                    }
                    thread.unread.fresh = true;
                    existing_fresh += fresh.len();
                    banners.push((
                        thread_id,
                        fresh_key,
                        name.clone(),
                        preview.clone(),
                        fresh.len(),
                        muted,
                    ));
                    notice = Some((name, preview, fresh.len(), muted));
                }
            } else {
                let fresh = if detect_new {
                    // Respect the incoming server seen cursor when present so
                    // an already-read thread isn't re-marked unread wholesale.
                    let seen = incoming.unread.last_seen_id.clone().unwrap_or_default();
                    if seen.is_empty() {
                        // No baseline and no server cursor: GPUI's thread list
                        // fills in from many small live batches at startup, so
                        // most "new" threads here are replayed history. Only
                        // just-arrived messages (live socket frames) are fresh.
                        let cutoff = crate::clock::normalize_ts_ms(
                            crate::login::unix_now().saturating_sub(120),
                        );
                        let recent: Vec<ChatMessage> = incoming
                            .messages
                            .iter()
                            .filter(|m| crate::clock::normalize_ts_ms(m.ts) >= cutoff)
                            .cloned()
                            .collect();
                        fresh_unread_ids(&recent, &seen, &HashSet::new(), 0, true)
                    } else {
                        fresh_unread_ids(&incoming.messages, &seen, &HashSet::new(), 0, true)
                    }
                } else {
                    Vec::new()
                };
                let name = incoming.name.clone();
                let latest_fresh = incoming
                    .messages
                    .iter()
                    .rev()
                    .find(|m| fresh.contains(&m.id));
                let preview = latest_fresh.map(|m| m.text.clone()).unwrap_or_default();
                let fresh_key = latest_fresh.map(message_key).unwrap_or_default();
                let incoming_thread_id = incoming.id.clone();
                for id in &fresh {
                    incoming.unread.unread_ids.insert(id.clone());
                }
                if !fresh.is_empty() {
                    incoming.unread.fresh = true;
                }
                let muted = self.thread_is_muted(&incoming);
                self.threads.push(incoming);
                if !fresh.is_empty() {
                    new_thread_fresh += fresh.len();
                    banners.push((
                        incoming_thread_id,
                        fresh_key,
                        name.clone(),
                        preview.clone(),
                        fresh.len(),
                        muted,
                    ));
                    notice = Some((name, preview, fresh.len(), muted));
                }
            }
        }
        if cursor_was_tail {
            if let Some(idx) = self.selected_thread_index() {
                self.cursor_message_id = self.threads[idx].messages.last().map(message_key);
                self.chat_scroll.scroll_to_bottom();
            }
        }
        self.publish_known_threads();
        self.persist_threads();
        if let Some((name, text, count, muted)) = notice {
            let single = text.replace('\n', " ");
            let mut preview: String = single.chars().take(80).collect();
            if single.chars().count() > 80 {
                preview.push('…');
            }
            self.status_msg = format!("New message · {name}");
            if !muted {
                let label = if count == 1 {
                    format!("New message · {name}: {preview}")
                } else {
                    format!("{count} new messages · {name}: {preview}")
                };
                self.show_toast(label, false, cx);
            }
        }
        // OS banners mirror the toast, except for the conversation already on
        // screen in an active window (the toast suffices there). Clicking a
        // banner routes back via pending_notification_route (prepare_frame).
        if self.settings.enable_notifications && !banners.is_empty() {
            let eligible: Vec<&(String, String, String, String, usize, bool)> = banners
                .iter()
                .filter(|(tid, _, _, _, _, muted)| {
                    !*muted
                        && !(self.window_active
                            && self.selected_thread_id.as_deref() == Some(tid.as_str()))
                })
                .collect();
            banners_eligible = eligible.len();
            for (tid, key, name, preview, count, _) in eligible.iter().take(3) {
                let (title, body) = chat_notification_banner(name, preview, *count);
                self.post_chat_notification(cx, tid, key, &title, &body);
            }
            if eligible.len() > 3 {
                let first = eligible[0];
                self.post_chat_notification(
                    cx,
                    &first.0,
                    &first.1,
                    APP_NAME,
                    &format!(
                        "{} other conversations have new messages",
                        eligible.len() - 3
                    ),
                );
            }
            #[cfg(not(target_os = "windows"))]
            if !eligible.is_empty() && self.settings.play_notification_sound {
                crate::os_notify::play_notification_sound();
            }
        }
        if self.selected_thread_id.is_none() {
            let visible = self.visible_thread_indices();
            let pick = visible
                .iter()
                .copied()
                .find(|&idx| self.threads[idx].unread.has_badge())
                .or_else(|| visible.first().copied());
            if let Some(idx) = pick {
                self.pending_open_thread = Some(self.threads[idx].id.clone());
            }
        }
        if detect_new || existing_fresh > 0 || new_thread_fresh > 0 || threads_before == 0 {
            let settled = self.startup_settled;
            let after = self.threads.len();
            crate::logger::log_sync(&format!(
                "merge_diag detect={detect_new} settled={settled} before={threads_before} after={after} batch={batch_len} existing_fresh={existing_fresh} new_thread_fresh={new_thread_fresh} summary_skips={summary_skips} banners_eligible={banners_eligible}"
            ));
        }
    }

    fn move_selection(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_thread_indices();
        if visible.is_empty() {
            return;
        }
        let current = self
            .selected_thread_id
            .as_ref()
            .and_then(|id| visible.iter().position(|&idx| &self.threads[idx].id == id))
            .unwrap_or(0) as isize;
        let len = visible.len() as isize;
        let next = (current + delta).rem_euclid(len) as usize;
        let idx = visible[next];
        self.pending_g = false;
        self.pending_space = false;
        self.record_jump();
        self.select_thread(idx, window, cx, FocusTarget::Keep, false);
        cx.notify();
    }

    fn select_thread_by_id(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        focus: FocusTarget,
        mark_read: bool,
    ) {
        if let Some(idx) = self.threads.iter().position(|t| t.id == id) {
            self.select_thread(idx, window, cx, focus, mark_read);
        }
    }

    fn jump_to_message(
        &mut self,
        thread_id: &str,
        message_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_jump();
        self.select_thread_by_id(thread_id, window, cx, FocusTarget::Chat, false);
        self.cursor_message_id = Some(message_id.to_string());
        self.scroll_to_cursor(window, cx);
    }

    fn open_palette(&mut self, prefix: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay != Overlay::Palette {
            if self.overlay == Overlay::None {
                self.prev_focus = window.focused(cx);
            }
            self.overlay = Overlay::Palette;
        }
        self.palette_prefix = prefix
            .chars()
            .next()
            .filter(|c| matches!(c, '/' | ':' | '>'))
            .unwrap_or('>');
        self.palette_folder = PaletteFolder::None;
        self.palette_save_preset = false;
        let text = "";
        self.palette_query = text.to_string();
        self.palette_selected = 0;
        self.palette_scroll.scroll_to_item(0);
        self.palette_input.update(cx, |state, cx| {
            state.set_value(text, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn open_message_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_thread_id.is_none() {
            return;
        }
        self.message_search_open = true;
        self.message_search_query.clear();
        self.message_search_matches.clear();
        self.message_search_current = 0;
        self.message_search_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn close_message_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.message_search_open {
            return;
        }
        self.message_search_open = false;
        self.message_search_query.clear();
        self.message_search_matches.clear();
        self.message_search_current = 0;
        self.message_search_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    fn submit_message_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.message_search_open {
            return;
        }
        self.message_search_open = false;
        self.chat_focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn has_active_search(&self) -> bool {
        !self.message_search_query.trim().is_empty()
    }

    fn clear_message_search(&mut self, cx: &mut Context<Self>) {
        self.message_search_open = false;
        self.message_search_query.clear();
        self.message_search_matches.clear();
        self.message_search_current = 0;
        cx.notify();
    }

    fn refresh_message_search(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            self.message_search_matches.clear();
            cx.notify();
            return;
        };
        let query = self.message_search_query.clone();
        let matches: Vec<usize> = self.threads[idx]
            .messages
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, msg)| {
                !messages::is_system_notice_message(msg) && message_text_matches(&msg.text, &query)
            })
            .map(|(ix, _)| ix)
            .collect();
        self.message_search_matches = matches;
        if self.message_search_matches.is_empty() {
            cx.notify();
            return;
        }
        let last = self.message_search_matches.len() - 1;
        if self.message_search_current > last {
            self.message_search_current = last;
        }
        self.apply_message_search_selection(cx);
    }

    fn apply_message_search_selection(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let Some(&message_idx) = self.message_search_matches.get(self.message_search_current)
        else {
            return;
        };
        let Some(key) = self.threads[idx].messages.get(message_idx).map(message_key) else {
            return;
        };
        self.cursor_message_id = Some(key);
        let child = self.message_child_index(&self.threads[idx], message_idx);
        self.chat_scroll.scroll_to_item(child);
        cx.notify();
    }

    fn advance_message_search(&mut self, direction: isize, cx: &mut Context<Self>) {
        let len = self.message_search_matches.len();
        if len == 0 {
            return;
        }
        let next = (self.message_search_current as isize + direction).rem_euclid(len as isize);
        self.message_search_current = next as usize;
        self.apply_message_search_selection(cx);
    }

    fn open_overlay(&mut self, overlay: Overlay, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay == overlay {
            self.close_overlay(window, cx);
            return;
        }
        if overlay == Overlay::Palette {
            self.open_palette("", window, cx);
            return;
        }
        if self.overlay == Overlay::None {
            self.prev_focus = window.focused(cx);
        }
        self.overlay = overlay;
        if overlay == Overlay::Settings {
            self.refresh_file_presets();
        }
        cx.notify();
    }

    fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay == Overlay::None {
            return;
        }
        let was_image = self.overlay == Overlay::Image;
        self.overlay = Overlay::None;
        self.palette_folder = PaletteFolder::None;
        self.palette_save_preset = false;
        if was_image {
            self.image_view = None;
        }
        if let Some(handle) = self.prev_focus.take() {
            handle.focus(window, cx);
        } else if self.is_logged_in {
            self.chat_focus.focus(window, cx);
        } else {
            self.root_focus.focus(window, cx);
        }
        cx.notify();
    }

    fn refresh_file_presets(&mut self) {
        self.file_presets = scan_preset_files(&preset_dir());
    }

    fn merged_presets(&self) -> Vec<MessagePreset> {
        merged_presets(&self.file_presets, &self.settings.message_presets)
    }

    fn open_presets_folder(
        &mut self,
        save_mode: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_file_presets();
        if self.overlay != Overlay::Palette {
            if self.overlay == Overlay::None {
                self.prev_focus = window.focused(cx);
            }
            self.overlay = Overlay::Palette;
        }
        self.palette_prefix = '>';
        self.palette_folder = PaletteFolder::Presets;
        self.palette_save_preset = save_mode;
        self.palette_query.clear();
        self.palette_selected = 0;
        self.palette_scroll.scroll_to_item(0);
        self.palette_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn insert_composer_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let composer_focused = self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let cursor = self.composer_input.read(cx).cursor();
        let value = self.composer_input.read(cx).value().to_string();
        let pos = if composer_focused {
            cursor.min(value.len())
        } else {
            value.len()
        };
        let next = self.composer_input.update(cx, |state, cx| {
            state.set_selected_range(pos..pos, cx);
            state.replace(text.to_string(), window, cx);
            state.value().to_string()
        });
        self.composer_text = next;
        self.focus_composer_input(window, cx);
        self.schedule_draft_save(cx);
        cx.notify();
    }

    fn use_preset(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_file_presets();
        let Some(preset) = self
            .merged_presets()
            .into_iter()
            .find(|p| p.name.trim().eq_ignore_ascii_case(name.trim()))
        else {
            return;
        };
        let path = preset.path.trim().to_string();
        if !path.is_empty() {
            let file = std::path::PathBuf::from(&path);
            if !file.exists() {
                self.show_toast(format!("Preset file not found: {path}"), true, cx);
                return;
            }
            if self.queue_attachment_paths(vec![file], cx) > 0 {
                self.ensure_attachment_labels();
            }
        }
        if !preset.text.is_empty() {
            self.insert_composer_text(&preset.text, window, cx);
        } else {
            self.focus_composer_input(window, cx);
        }
        self.status_msg = format!("Preset: {}", preset.name);
        cx.notify();
    }

    /// Popup selection for `prefix`: the stored index only applies while the
    /// prefix is unchanged, otherwise the top match is preselected.
    fn preset_popup_selected_index(&self, prefix: &str, len: usize) -> usize {
        if len == 0 {
            0
        } else if self.preset_popup_prefix == prefix {
            self.preset_popup_selected.min(len - 1)
        } else {
            0
        }
    }

    fn preset_popup_matches(&mut self, prefix: &str) -> Vec<MessagePreset> {
        self.refresh_file_presets();
        preset_matches(&self.merged_presets(), prefix)
    }

    fn move_preset_popup(&mut self, prefix: &str, delta: isize, cx: &mut Context<Self>) {
        let matches = self.preset_popup_matches(prefix);
        if matches.is_empty() {
            return;
        }
        let current = self.preset_popup_selected_index(prefix, matches.len());
        self.preset_popup_prefix = prefix.to_string();
        self.preset_popup_selected =
            step_index(current, delta, 0, matches.len()).unwrap_or(current);
        cx.notify();
    }

    /// The popup-selected preset for `prefix` (Tab acceptance).
    fn selected_preset_match(&mut self, prefix: &str) -> Option<MessagePreset> {
        let matches = self.preset_popup_matches(prefix);
        let index = self.preset_popup_selected_index(prefix, matches.len());
        matches.into_iter().nth(index)
    }

    /// Open the `presets/` folder in the OS file manager (Settings → Presets).
    fn open_preset_dir(&mut self, cx: &mut Context<Self>) {
        let dir = preset_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = std::env::current_dir()
            .unwrap_or_default()
            .join(&dir);
        #[cfg(target_os = "windows")]
        let spawned = std::process::Command::new("explorer").arg(&path).spawn();
        #[cfg(target_os = "macos")]
        let spawned = std::process::Command::new("open").arg(&path).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let spawned = std::process::Command::new("xdg-open").arg(&path).spawn();
        match spawned {
            Ok(_) => self.show_toast("Opening presets folder…", false, cx),
            Err(_) => {
                self.show_toast(format!("Could not open presets folder: {}", path.display()), true, cx)
            }
        }
    }

    /// Complete an `@prefix` token (byte range `start..cursor` in the live
    /// composer value): text presets expand in place; file/image presets
    /// queue as an attachment and the token is removed (their caption text,
    /// if any, replaces it).
    fn complete_preset_token(
        &mut self,
        preset: MessagePreset,
        start: usize,
        cursor: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = start.min(cursor);
        let end = cursor;
        let path = preset.path.trim().to_string();
        let replacement = if path.is_empty() {
            preset.text.clone()
        } else {
            let file = std::path::PathBuf::from(&path);
            if file.exists() && self.queue_attachment_paths(vec![file], cx) > 0 {
                self.ensure_attachment_labels();
            }
            preset.text.clone()
        };
        let next = self.composer_input.update(cx, |state, cx| {
            state.set_selected_range(start..end, cx);
            state.replace(replacement, window, cx);
            state.value().to_string()
        });
        self.composer_text = next;
        self.preset_popup_prefix.clear();
        self.preset_popup_selected = 0;
        self.focus_composer_input(window, cx);
        self.schedule_draft_save(cx);
        self.status_msg = format!("Preset: {}", preset.name);
        cx.notify();
    }

    fn save_composer_preset(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let name = name.trim();
        if name.is_empty() {
            self.show_toast("Enter a preset name", false, cx);
            return false;
        }
        if self.pending_attachments.len() > 1 {
            self.show_toast(
                "Remove extra attachments before saving a preset",
                true,
                cx,
            );
            return false;
        }
        let path = self
            .pending_attachments
            .first()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = self.composer_text.trim().to_string();
        if text.is_empty() && path.is_empty() {
            self.show_toast(
                "Composer is empty — nothing to save as a preset",
                false,
                cx,
            );
            return false;
        }
        let preset = MessagePreset {
            name: name.to_string(),
            text: text.clone(),
            path: path.clone(),
            file: String::new(),
        };
        let replaced = upsert_preset(&mut self.settings.message_presets, preset);
        self.settings.save();
        // Also persist as a file under presets/ so it can be edited with any editor.
        let file_saved = self.write_preset_file(name, &text, &path);
        self.refresh_file_presets();
        let _ = file_saved;
        self.palette_save_preset = false;
        self.palette_folder = PaletteFolder::Presets;
        self.palette_query.clear();
        self.palette_selected = 0;
        self.palette_scroll.scroll_to_item(0);
        self.palette_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        self.status_msg = if replaced {
            format!("Updated preset \"{name}\"")
        } else {
            format!("Saved preset \"{name}\"")
        };
        cx.notify();
        true
    }

    /// Write the preset content as a file in `presets/` (copy for attachments,
    /// text bytes for text presets). Returns true on success.
    fn write_preset_file(&mut self, name: &str, text: &str, path: &str) -> bool {
        let dir = preset_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            return false;
        }
        let source = (!path.trim().is_empty()).then(|| std::path::PathBuf::from(path.trim()));
        let Some(dest) = preset_file_destination(&dir, name, source.as_deref()) else {
            return false;
        };
        let result = match &source {
            Some(src) => {
                if dest == *src {
                    true
                } else {
                    std::fs::copy(src, &dest).is_ok()
                }
            }
            None => std::fs::write(&dest, text).is_ok(),
        };
        result
    }

    fn delete_preset(&mut self, name: &str, cx: &mut Context<Self>) {
        self.refresh_file_presets();
        let merged = self.merged_presets();
        let Some(removed) = merged
            .into_iter()
            .find(|p| p.name.trim().eq_ignore_ascii_case(name.trim()))
        else {
            return;
        };
        if !removed.file.trim().is_empty() {
            let _ = std::fs::remove_file(removed.file.trim());
        }
        if let Some(pos) = self
            .settings
            .message_presets
            .iter()
            .position(|p| p.name.trim().eq_ignore_ascii_case(name.trim()))
        {
            self.settings.message_presets.remove(pos);
        }
        self.settings.save();
        self.refresh_file_presets();
        let count = self.palette_items().len();
        if count == 0 {
            self.palette_selected = 0;
        } else {
            self.palette_selected = self.palette_selected.min(count - 1);
        }
        self.status_msg = format!("Deleted preset \"{}\"", removed.name);
        cx.notify();
    }

    fn focus_composer_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_logged_in {
            return;
        }
        if self.selected_thread_id.is_none() {
            self.open_selected_thread(window, cx);
        }
        self.composer_vim.set_insert();
        self.pending_double_esc = false;
        self.clear_visual();
        self.composer_input
            .update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    pub(super) fn current_mode(&self, window: &Window, cx: &App) -> Mode {
        if self.overlay == Overlay::Palette {
            return Mode::Command;
        }
        if !self.is_logged_in {
            return Mode::Normal;
        }
        if self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
        {
            return match self.composer_vim.mode() {
                vim::VimMode::Insert => Mode::Insert,
                vim::VimMode::Visual => Mode::Visual,
                vim::VimMode::Normal => Mode::Normal,
            };
        }
        if self.message_search_open
            && self
                .message_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        {
            return Mode::Search;
        }
        if let Some(idx) = self.selected_thread_index() {
            if self.visual_active_range(&self.threads[idx]).is_some() {
                return Mode::Visual;
            }
        }
        Mode::Normal
    }

    fn toggle_info(&mut self, cx: &mut Context<Self>) {
        self.info_open = !self.info_open;
        self.settings.info_drawer_open = self.info_open;
        self.settings.save();
        if self.info_open {
            if let Some(idx) = self.selected_thread_index() {
                let thread = &self.threads[idx];
                if Self::can_manage_friendship(thread)
                    && !self.friend_status.contains_key(&thread.id)
                {
                    let user_id = thread.id.clone();
                    self.check_friendship(&user_id, cx);
                }
            }
        }
        cx.notify();
    }

    /// Pending status worth showing as an in-conversation card (incoming/outgoing).
    fn friend_card_status(&self, thread: &Thread) -> Option<crate::chat::FriendshipStatus> {
        if !Self::can_manage_friendship(thread) {
            return None;
        }
        match self.friend_status.get(&thread.id) {
            Some(s @ (crate::chat::FriendshipStatus::IncomingPending | crate::chat::FriendshipStatus::OutgoingPending)) => Some(*s),
            _ => None,
        }
    }

    /// Friend requests only apply to a 1-1 thread with a regular user (never groups/OA/system).
    fn can_manage_friendship(thread: &Thread) -> bool {
        !thread.is_group
            && !thread.id.is_empty()
            && !crate::chat::is_system_or_oa_thread(&thread.id, &thread.name)
    }

    fn check_friendship(&mut self, user_id: &str, cx: &mut Context<Self>) {
        if self.is_logged_in {
            let _ = Self::send_cmd(WorkerCmd::CheckFriendship {
                user_id: user_id.to_string(),
            });
        }
        let _ = cx;
    }

    /// Threads worth reviewing for a friend request: known pending ones first,
    /// then any 1-1 non-friend conversation (status is checked on open).
    fn friend_request_candidate_indices(&self) -> Vec<usize> {
        let mut pending: Vec<usize> = Vec::new();
        let mut others: Vec<usize> = Vec::new();
        for idx in self.visible_thread_indices() {
            let thread = &self.threads[idx];
            if !Self::can_manage_friendship(thread) {
                continue;
            }
            match self.friend_status.get(&thread.id) {
                Some(
                    crate::chat::FriendshipStatus::IncomingPending
                    | crate::chat::FriendshipStatus::OutgoingPending,
                ) => pending.push(idx),
                Some(crate::chat::FriendshipStatus::Friend) => {}
                _ if thread.presentation.is_friend == Some(true) => {}
                _ => others.push(idx),
            }
        }
        pending.extend(others);
        pending
    }

    /// Return the index of a local 1-1 stub thread for `user_id`, materializing
    /// it when no conversation exists yet.
    fn ensure_user_thread_stub(&mut self, user_id: &str, name: &str, avatar: &str) -> usize {
        if let Some(idx) = self.threads.iter().position(|t| t.id == user_id) {
            return idx;
        }
        self.threads.push(Thread {
            id: user_id.to_string(),
            name: if name.trim().is_empty() {
                user_id.to_string()
            } else {
                name.to_string()
            },
            avatar: (!avatar.trim().is_empty()).then(|| avatar.to_string()),
            ..Default::default()
        });
        self.threads.len() - 1
    }

    /// Return the index of `entry`'s thread, materializing a local stub
    /// conversation when the requester has none yet.
    fn ensure_friend_thread_stub(&mut self, entry: &crate::chat::FriendRequestEntry) -> usize {
        self.ensure_user_thread_stub(&entry.user_id, &entry.display_name, &entry.avatar)
    }

    fn friend_request_selected(
        &mut self,
        action: crate::chat::FriendRequestAction,
        cx: &mut Context<Self>,
    ) {
        use crate::chat::FriendRequestAction::*;
        let Some(idx) = self.selected_thread_index() else {
            self.show_toast("No conversation selected", true, cx);
            return;
        };
        let thread = &self.threads[idx];
        if !Self::can_manage_friendship(thread) {
            self.show_toast("Friend requests are only for individual contacts", true, cx);
            return;
        }
        let label = match action {
            Send => "Sending friend request…",
            Accept => "Accepting friend request…",
            Reject => "Rejecting friend request…",
            Undo => "Cancelling friend request…",
        };
        if Self::send_cmd(WorkerCmd::FriendRequest {
            action,
            user_id: thread.id.clone(),
            msg: String::new(),
        }) {
            self.show_toast(label, false, cx);
        } else {
            self.show_toast("Could not start the friend request", true, cx);
        }
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let next = if dark { "light" } else { "dark" };
        self.set_theme_mode(next, cx);
    }

    fn set_auto_switch_input(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.settings.auto_switch_input_language = enabled;
        self.settings.save();
        if !enabled {
            self.sync_input_language(false);
        }
        self.status_msg = if enabled {
            "Auto input language: Vietnamese in Insert, English in Normal".into()
        } else {
            "Auto input language off".into()
        };
        cx.notify();
    }

    fn set_font_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        self.settings.font_scale = scale;
        self.settings.save();
        theme::set_font_scale(scale, cx);
        self.status_msg = format!("Font size {}%", (scale * 100.0).round() as i32);
        cx.notify();
    }

    fn set_theme_mode(&mut self, mode: &str, cx: &mut Context<Self>) {
        self.settings.theme_mode = mode.to_string();
        self.settings.save();
        let appearance = cx.window_appearance();
        let resolved = theme::resolve_theme_name(mode, appearance);
        theme::apply_theme(resolved, self.settings.normalized_font_scale(), cx);
        self.status_msg = if theme::canonical_theme_id(mode) == "system" {
            "System theme".into()
        } else {
            format!("Theme: {}", theme::theme_label(resolved))
        };
        cx.notify();
    }

    fn apply_privacy_from_settings(&mut self, cx: &mut Context<Self>) {
        crate::session::set_privacy_blocker(
            self.settings.block_typing,
            self.settings.block_delivered,
            self.settings.block_seen,
        );
        self.settings.save();
        cx.notify();
    }

    fn mark_thread_unread_quiet(&mut self, idx: usize, cx: &mut Context<Self>) {
        let (thread_id, is_group) = {
            let Some(thread) = self.threads.get_mut(idx) else {
                return;
            };
            thread.unread.marked_unread = true;
            thread.unread.settings_fresh = true;
            thread.unread.fresh = true;
            (thread.id.clone(), thread.is_group)
        };
        self.persist_threads();
        Self::send_cmd(WorkerCmd::MarkThreadUnread {
            thread_id,
            is_group,
            unread: true,
        });
        cx.notify();
    }

    fn mark_selected_unread(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let name = self.threads[idx].name.clone();
        self.mark_thread_unread_quiet(idx, cx);
        self.status_msg = format!("Marked unread: {name}");
        self.show_toast("Conversation marked unread", false, cx);
        cx.notify();
    }

    fn mark_current_thread_read(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (thread_id, is_group, was_later) = {
            let thread = &self.threads[idx];
            (thread.id.clone(), thread.is_group, self.thread_is_later(thread))
        };
        if was_later {
            set_later_thread(&mut self.settings.later_threads, &thread_id, is_group, false);
            self.settings.save();
        }
        self.mark_thread_read(idx, cx);
        Self::send_cmd(WorkerCmd::MarkThreadUnread {
            thread_id,
            is_group,
            unread: false,
        });
        cx.notify();
    }

    fn mark_selected_read(&mut self, cx: &mut Context<Self>) {
        self.mark_current_thread_read(cx);
    }

    fn toggle_selected_pin(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (thread_id, is_group, pinned_now) = {
            let thread = &self.threads[idx];
            (
                thread.id.clone(),
                thread.is_group,
                self.thread_is_pinned(thread),
            )
        };
        let pin = !pinned_now;
        if pin {
            if !self.settings.pinned_threads.contains(&thread_id) {
                self.settings.pinned_threads.push(thread_id.clone());
            }
        } else {
            self.settings.pinned_threads.retain(|id| id != &thread_id);
        }
        if let Some(thread) = self.threads.get_mut(idx) {
            thread.presentation.pinned = pin;
        }
        self.settings.save();
        self.persist_threads();
        Self::send_cmd(WorkerCmd::PinThread {
            thread_id,
            is_group,
            pin,
        });
        self.show_toast(
            if pin {
                "Conversation pinned"
            } else {
                "Conversation unpinned"
            },
            false,
            cx,
        );
        cx.notify();
    }

    fn toggle_selected_mute(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let (thread_id, is_group, muted_now) = {
            let thread = &self.threads[idx];
            (
                thread.id.clone(),
                thread.is_group,
                self.thread_is_muted(thread),
            )
        };
        let mute = !muted_now;
        if mute {
            crate::unread::set_muted_thread(
                &mut self.settings.muted_threads,
                &thread_id,
                is_group,
                -1,
            );
        } else {
            crate::unread::clear_muted_thread(
                &mut self.settings.muted_threads,
                &thread_id,
                is_group,
            );
        }
        for thread in self.threads.iter_mut().filter(|t| {
            t.is_group == is_group && crate::unread::mute_key_matches(&thread_id, &t.id, is_group)
        }) {
            thread.presentation.muted = mute;
            thread.unread.muted = mute;
            thread.unread.muted_until = None;
            thread.unread.settings_fresh = true;
            thread.unread.fresh = true;
        }
        self.settings.save();
        self.persist_threads();
        Self::send_cmd(WorkerCmd::MuteThread {
            thread_id,
            is_group,
            duration_sec: -1,
            mute,
        });
        self.show_toast(
            if mute {
                "Notifications muted"
            } else {
                "Notifications unmuted"
            },
            false,
            cx,
        );
        cx.notify();
    }

    fn reply_to_last_incoming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.selected_thread_index() else {
            return;
        };
        let target = self.threads[idx]
            .messages
            .iter()
            .rev()
            .find(|m| !m.is_outgoing && !m.id.is_empty())
            .cloned();
        match target {
            Some(msg) => {
                self.reply_target = Some(msg);
                self.pending_double_esc = false;
                self.composer_vim.set_insert();
                self.composer_input
                    .update(cx, |state, cx| state.focus(window, cx));
                self.schedule_draft_save(cx);
            }
            None => self.show_toast("No message to reply to.", false, cx),
        }
        cx.notify();
    }

    fn set_reply_target(&mut self, msg: ChatMessage, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_visual();
        self.reply_target = Some(msg);
        self.pending_double_esc = false;
        self.composer_vim.set_insert();
        self.composer_input
            .update(cx, |state, cx| state.focus(window, cx));
        self.schedule_draft_save(cx);
        cx.notify();
    }

    fn clear_reply_target(&mut self, cx: &mut Context<Self>) {
        self.reply_target = None;
        self.schedule_draft_save(cx);
        cx.notify();
    }

    fn pick_attachments(&mut self, cx: &mut Context<Self>) {
        if Self::send_cmd(WorkerCmd::PickAttachments {
            mode: super::attachments::PickMode::Files,
        }) {
            self.status_msg = "Choose files to send…".into();
        } else {
            self.show_toast("Could not open file picker.", true, cx);
        }
        cx.notify();
    }

    fn apply_composer_effect(
        &mut self,
        effect: vim::VimEffect,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match effect {
            vim::VimEffect::None => {}
            vim::VimEffect::Move { cursor, selection } => {
                self.composer_input.update(cx, |state, cx| {
                    if let Some(sel) = selection {
                        state.set_selected_range_with_direction(sel.range, sel.reversed, cx);
                    } else {
                        state.set_selected_range(cursor..cursor, cx);
                    }
                });
                window.on_next_frame(|_, cx| cx.refresh_windows());
                cx.notify();
            }
            vim::VimEffect::Edit { range, text, cursor } => {
                let new_value = self.composer_input.update(cx, |state, cx| {
                    state.set_selected_range(range, cx);
                    state.replace(text, window, cx);
                    state.set_selected_range_with_direction(cursor..cursor, false, cx);
                    state.value().to_string()
                });
                self.composer_text = new_value;
                self.schedule_draft_save(cx);
                if self.composer_vim.mode() == vim::VimMode::Insert {
                    self.composer_input
                        .update(cx, |state, cx| state.focus(window, cx));
                }
                window.on_next_frame(|_, cx| cx.refresh_windows());
                cx.notify();
            }
            vim::VimEffect::Undo => {
                window.dispatch_action(Box::new(gpui_kit::component::input::Undo), cx);
            }
            vim::VimEffect::Redo => {
                window.dispatch_action(Box::new(gpui_kit::component::input::Redo), cx);
            }
        }
    }

    fn export_cookie(&mut self, cx: &mut Context<Self>) {
        let out = std::env::current_dir()
            .map(|d| d.join("cookie.json"))
            .unwrap_or_else(|_| std::path::PathBuf::from("cookie.json"));
        match crate::session::export_zca_cookie(std::path::Path::new("session.json"), &out) {
            Ok(()) => self.show_toast(format!("Cookie exported: {}", out.display()), false, cx),
            Err(err) => self.show_toast(format!("Cookie export failed: {err}"), true, cx),
        }
        cx.notify();
    }

    fn show_toast(&mut self, message: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        let message = message.into();
        self.toast = Some(message.clone());
        self.toast_error = error;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(4200))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_deref() == Some(message.as_str()) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn thread_palette_item(&self, idx: usize, number: Option<usize>) -> PaletteItem {
        let thread = &self.threads[idx];
        let preview_raw = self.thread_preview(thread).replace('\n', " ");
        let preview = preview_raw.trim();
        let (unread, hint) = if thread.unread.has_badge() {
            let count = thread.unread.count().max(1);
            (
                Some(format!("{count} unread")),
                if preview.is_empty() {
                    String::new()
                } else {
                    preview.to_string()
                },
            )
        } else if let Some(draft) = preview.strip_prefix("Draft:") {
            (None, format!("draft · {}", draft.trim()))
        } else if preview.is_empty() {
            (
                None,
                if thread.is_group {
                    "group".to_string()
                } else {
                    "direct".to_string()
                },
            )
        } else {
            (None, preview.to_string())
        };
        let prefix = number.map(|n| format!("{n}  ")).unwrap_or_default();
        PaletteItem {
            title: format!("{prefix}{}", thread_display_name(thread.is_group, &thread.name)),
            hint,
            action: PaletteAction::Thread(thread.id.clone()),
            avatar_url: thread.avatar.clone(),
            avatar_label: thread.name.clone(),
            avatar_key: thread.id.clone(),
            unread,
        }
    }

    fn message_palette_items(&self, query: &str, limit: usize) -> Vec<(i32, PaletteItem)> {
        let mut hits: Vec<(i32, PaletteItem)> = Vec::new();
        let mut budget = 3000usize;
        'threads: for thread in &self.threads {
            if thread.id.is_empty()
                || thread.id == "0"
                || thread.presentation.hidden
                || self.settings.hidden_threads.contains(&thread.id)
            {
                continue;
            }
            for msg in thread.messages.iter().rev().take(60) {
                if budget == 0 {
                    break 'threads;
                }
                budget -= 1;
                if messages::is_system_notice_message(msg) || msg.text.trim().is_empty() {
                    continue;
                }
                let Some(score) = palette_match_score(&msg.text, query) else {
                    continue;
                };
                let title = format!(
                    "{} “{}”",
                    thread_display_name(thread.is_group, &thread.name),
                    msg.text.replace('\n', " ")
                );
                let hint = if msg.time.trim().is_empty() {
                    "message".to_string()
                } else {
                    msg.time.clone()
                };
                hits.push((
                    score,
                    PaletteItem {
                        title,
                        hint,
                        action: PaletteAction::Message {
                            thread_id: thread.id.clone(),
                            message_id: message_key(msg),
                        },
                        avatar_url: thread.avatar.clone(),
                        avatar_label: thread.name.clone(),
                        avatar_key: thread.id.clone(),
                        unread: None,
                    },
                ));
            }
        }
        hits.sort_by_key(|a| std::cmp::Reverse(a.0));
        hits.into_iter().take(limit).collect()
    }

    fn palette_items(&self) -> Vec<PaletteItem> {
        let raw = self.palette_query.trim();
        let commands_only = self.palette_prefix != '>';
        let query = raw;
        let mut items: Vec<(i32, PaletteItem)> = Vec::new();

        if self.palette_folder == PaletteFolder::Presets && !commands_only {
            if self.palette_save_preset {
                return Vec::new();
            }
            for preset in self.merged_presets().iter() {
                let Some(score) = preset_search_score(preset, query) else {
                    continue;
                };
                let hint = if preset.file.is_empty() {
                    preset.hint()
                } else {
                    format!("{} · @{}", preset.hint(), preset.name)
                };
                items.push((
                    if query.is_empty() { 1200 } else { score },
                    PaletteItem {
                        title: preset.name.clone(),
                        hint,
                        action: PaletteAction::UsePreset(preset.name.clone()),
                        avatar_url: None,
                        avatar_label: String::new(),
                        avatar_key: String::new(),
                        unread: None,
                    },
                ));
            }
            if query.is_empty()
                || palette_match_score("save composer as preset", query).is_some()
            {
                items.push((
                    500,
                    PaletteItem {
                        title: "＋ Save composer as preset…".to_string(),
                        hint: "ctrl-s".to_string(),
                        action: PaletteAction::SavePresetPrompt,
                        avatar_url: None,
                        avatar_label: String::new(),
                        avatar_key: String::new(),
                        unread: None,
                    },
                ));
            }
            items.sort_by_key(|a| std::cmp::Reverse(a.0));
            return items.into_iter().map(|(_, item)| item).take(60).collect();
        }

        if matches!(
            self.palette_folder,
            PaletteFolder::FindPhone | PaletteFolder::FindOa
        ) && !commands_only
        {
            let found = match self.palette_folder {
                PaletteFolder::FindPhone => phone_search_query(query).map(|q| {
                    (
                        format!("Search by phone {q}"),
                        "look up Zalo user".to_string(),
                        PaletteAction::SearchByPhone(q),
                    )
                }),
                _ => oa_search_query(query).map(|q| {
                    (
                        format!("Search OA id {q}"),
                        "look up Official Account".to_string(),
                        PaletteAction::SearchByOa(q),
                    )
                }),
            };
            return found
                .map(|(title, hint, action)| PaletteItem {
                    title,
                    hint,
                    action,
                    avatar_url: None,
                    avatar_label: String::new(),
                    avatar_key: String::new(),
                    unread: None,
                })
                .into_iter()
                .collect();
        }

        if self.palette_folder == PaletteFolder::Messages && !commands_only {
            if query.is_empty() {
                return Vec::new();
            }
            return self
                .message_palette_items(query, 60)
                .into_iter()
                .map(|(_, item)| item)
                .collect();
        }
        if self.palette_folder == PaletteFolder::FriendRequests && !commands_only {
            // Server list entries first (incoming, then outgoing as fetched).
            for entry in &self.friend_request_entries {
                let score = if query.is_empty() {
                    Some(1300)
                } else {
                    palette_match_score(&entry.display_name, query).map(|s| s + 120)
                };
                let Some(score) = score else { continue };
                let direction = if entry.incoming {
                    "Incoming request"
                } else {
                    "Request sent"
                };
                let hint = if entry.message.is_empty() {
                    direction.to_string()
                } else {
                    format!("{direction} · {}", entry.message)
                };
                items.push((
                    score,
                    PaletteItem {
                        title: thread_display_name(false, &entry.display_name),
                        hint,
                        action: PaletteAction::FriendRequestEntry(entry.clone()),
                        avatar_url: (!entry.avatar.is_empty()).then(|| entry.avatar.clone()),
                        avatar_label: entry.display_name.clone(),
                        avatar_key: entry.user_id.clone(),
                        unread: None,
                    },
                ));
            }
            for idx in self.friend_request_candidate_indices() {
                let thread = &self.threads[idx];
                let hint = match self.friend_status.get(&thread.id) {
                    Some(status) => friendship_status_label(*status).to_string(),
                    None => "check / manage friend request".to_string(),
                };
                let score = if query.is_empty() {
                    Some(1200)
                } else {
                    palette_match_score(&thread.name, query).map(|s| s + 120)
                };
                let Some(score) = score else { continue };
                items.push((
                    score,
                    PaletteItem {
                        title: thread_display_name(thread.is_group, &thread.name),
                        hint,
                        action: PaletteAction::FriendRequestThread(thread.id.clone()),
                        avatar_url: thread.avatar.clone(),
                        avatar_label: thread.name.clone(),
                        avatar_key: thread.id.clone(),
                        unread: None,
                    },
                ));
            }
            items.sort_by_key(|a| std::cmp::Reverse(a.0));
            return items.into_iter().map(|(_, item)| item).take(60).collect();
        }

        if self.palette_folder != PaletteFolder::None && !commands_only {
            let indices = match self.palette_folder {
                PaletteFolder::Pinned => self.pinned_thread_indices(),
                PaletteFolder::Later => self.later_thread_indices(),
                PaletteFolder::None
                | PaletteFolder::Messages
                | PaletteFolder::Presets
                | PaletteFolder::FindPhone
                | PaletteFolder::FindOa
                | PaletteFolder::FriendRequests => Vec::new(),
            };
            let numbered = self.palette_folder == PaletteFolder::Pinned;
            for (pos, idx) in indices.into_iter().enumerate() {
                let thread = &self.threads[idx];
                let preview = self.thread_preview(thread);
                let score = if query.is_empty() {
                    Some(1200)
                } else {
                    palette_match_score(&thread.name, query)
                        .map(|s| s + 120)
                        .or_else(|| palette_match_score(&preview, query))
                };
                let Some(score) = score else {
                    continue;
                };
                let number = if numbered { Some(pos + 1) } else { None };
                items.push((score, self.thread_palette_item(idx, number)));
            }
            items.sort_by_key(|a| std::cmp::Reverse(a.0));
            return items.into_iter().map(|(_, item)| item).take(60).collect();
        }

        if !commands_only {
            let pinned = self.pinned_thread_indices();
            let later = self.later_thread_indices();
            if query.is_empty() {
                let visible = self.visible_thread_indices();
                for &idx in &visible {
                    if !self.threads[idx].unread.has_badge() {
                        continue;
                    }
                    let number = pinned.iter().position(|&p| p == idx).map(|p| p + 1);
                    items.push((1200, self.thread_palette_item(idx, number)));
                }
                for (pos, idx) in pinned.iter().copied().enumerate() {
                    if self.threads[idx].unread.has_badge() {
                        continue;
                    }
                    items.push((1100, self.thread_palette_item(idx, Some(pos + 1))));
                }
                for &idx in &later {
                    if pinned.contains(&idx) || self.threads[idx].unread.has_badge() {
                        continue;
                    }
                    items.push((1050, self.thread_palette_item(idx, None)));
                }
                let mut recent = 0usize;
                for &idx in &visible {
                    if recent >= 40 {
                        break;
                    }
                    if pinned.contains(&idx)
                        || later.contains(&idx)
                        || self.threads[idx].unread.has_badge()
                    {
                        continue;
                    }
                    items.push((1000, self.thread_palette_item(idx, None)));
                    recent += 1;
                }
            } else {
                for idx in self.visible_thread_indices() {
                    let thread = &self.threads[idx];
                    let preview = self.thread_preview(thread);
                    let Some(score) = palette_match_score(&thread.name, query)
                        .map(|s| s + 120)
                        .or_else(|| palette_match_score(&preview, query))
                    else {
                        continue;
                    };
                    let number = pinned.iter().position(|&p| p == idx).map(|p| p + 1);
                    items.push((score, self.thread_palette_item(idx, number)));
                }
            }
        }

        if !commands_only {
            items.sort_by_key(|a| std::cmp::Reverse(a.0));
            return items.into_iter().map(|(_, item)| item).take(60).collect();
        }

        let pinned = self.pinned_thread_indices();
        let later = self.later_thread_indices();
        let folders = [
            (
                PaletteAction::OpenPinnedFolder,
                "▸ pin",
                format!("{} pinned", pinned.len()),
            ),
            (
                PaletteAction::OpenLaterFolder,
                "▸ later",
                format!("{} saved", later.len()),
            ),
            (
                PaletteAction::OpenMessagesFolder,
                "▸ messages",
                "search message text".to_string(),
            ),
            (
                PaletteAction::OpenPresetsFolder,
                "▸ presets",
                format!("{} saved", self.merged_presets().len()),
            ),
            (
                PaletteAction::OpenFindPhoneFolder,
                "▸ find by phone",
                "look up a Zalo user".to_string(),
            ),
            (
                PaletteAction::OpenFindOaFolder,
                "▸ find OA",
                "look up by OA id".to_string(),
            ),
            (
                PaletteAction::OpenFriendRequestsFolder,
                "▸ friend requests",
                format!("{} to review", self.friend_request_candidate_indices().len()),
            ),
        ];
        for (action, title, hint) in folders {
            let score = if query.is_empty() {
                Some(110)
            } else {
                palette_match_score(title, query)
            };
            if let Some(score) = score {
                items.push((
                    score,
                    PaletteItem {
                        title: title.to_string(),
                        hint,
                        action,
                        avatar_url: None,
                        avatar_label: String::new(),
                        avatar_key: String::new(),
                        unread: None,
                    },
                ));
            }
        }

        let commands = [
            (
                PaletteCommand::ReplyLast,
                "Reply to latest message".to_string(),
                "⇧⌘R",
            ),
            (
                PaletteCommand::AttachFile,
                "Attach files".to_string(),
                "⇧⌘A",
            ),
            (
                PaletteCommand::InsertPreset,
                "Insert preset message".to_string(),
                "P",
            ),
            (
                PaletteCommand::SaveComposerPreset,
                "Save composer as preset".to_string(),
                "ctrl-s",
            ),
            (
                PaletteCommand::MarkUnread,
                "Mark conversation unread".to_string(),
                "u",
            ),
            (
                PaletteCommand::TogglePin,
                "Pin / unpin conversation".to_string(),
                "",
            ),
            (
                PaletteCommand::ToggleMute,
                "Mute / unmute conversation".to_string(),
                "",
            ),
            (
                PaletteCommand::DeleteMessage,
                "Delete message for me".to_string(),
                "",
            ),
            (
                PaletteCommand::NextUnread,
                "Next unread conversation".to_string(),
                ".",
            ),
            (
                PaletteCommand::PrevUnread,
                "Previous unread conversation".to_string(),
                ",",
            ),
            (
                PaletteCommand::DeferThread,
                "Save for later".to_string(),
                "s",
            ),
            (
                PaletteCommand::HandleDone,
                "Mark handled & next unread".to_string(),
                "x",
            ),
            (
                PaletteCommand::RefreshThreads,
                "Refresh conversations".to_string(),
                "⌘R",
            ),
            (
                PaletteCommand::RefreshManual,
                "Deep refresh from Zalo server".to_string(),
                "",
            ),
            (
                PaletteCommand::SyncPhone,
                "Sync all messages from phone".to_string(),
                "⇧⌘S",
            ),
            (
                PaletteCommand::SyncHistory,
                "Sync group & Cloud history".to_string(),
                "",
            ),
            (
                PaletteCommand::ToggleInfo,
                "Toggle info panel".to_string(),
                "⌘I",
            ),
            (
                PaletteCommand::ToggleTheme,
                "Toggle light / dark theme".to_string(),
                "",
            ),
            (
                PaletteCommand::OpenSettings,
                "Open Settings".to_string(),
                "⌘,",
            ),
            (
                PaletteCommand::ShowShortcuts,
                "Show keyboard shortcuts".to_string(),
                "?",
            ),
            (
                PaletteCommand::ExportCookie,
                "Export cookie JSON for zca-js".to_string(),
                "",
            ),
            (
                PaletteCommand::SendFriendRequest,
                "Send friend request to this conversation".to_string(),
                "",
            ),
            (
                PaletteCommand::AcceptFriendRequest,
                "Accept friend request from this conversation".to_string(),
                "",
            ),
            (
                PaletteCommand::RejectFriendRequest,
                "Reject friend request from this conversation".to_string(),
                "",
            ),
            (
                PaletteCommand::CancelFriendRequest,
                "Cancel sent friend request to this conversation".to_string(),
                "",
            ),
        ];
        for (command, title, hint) in commands {
            let score = if query.is_empty() {
                Some(100)
            } else {
                palette_match_score(&title, query)
            };
            if let Some(score) = score {
                items.push((
                    score - 10,
                    PaletteItem {
                        title,
                        hint: hint.to_string(),
                        action: PaletteAction::Command(command),
                        avatar_url: None,
                        avatar_label: String::new(),
                        avatar_key: String::new(),
                        unread: None,
                    },
                ));
            }
        }
        items.sort_by_key(|a| std::cmp::Reverse(a.0));
        items.into_iter().map(|(_, item)| item).take(60).collect()
    }

    fn activate_palette_action(
        &mut self,
        action: PaletteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let PaletteAction::OpenPinnedFolder
        | PaletteAction::OpenLaterFolder
        | PaletteAction::OpenMessagesFolder
        | PaletteAction::OpenPresetsFolder
        | PaletteAction::OpenFindPhoneFolder
        | PaletteAction::OpenFindOaFolder
        | PaletteAction::OpenFriendRequestsFolder = action
        {
            let opening_friend_requests =
                matches!(action, PaletteAction::OpenFriendRequestsFolder);
            self.palette_folder = match action {
                PaletteAction::OpenPinnedFolder => PaletteFolder::Pinned,
                PaletteAction::OpenLaterFolder => PaletteFolder::Later,
                PaletteAction::OpenPresetsFolder => PaletteFolder::Presets,
                PaletteAction::OpenFindPhoneFolder => PaletteFolder::FindPhone,
                PaletteAction::OpenFindOaFolder => PaletteFolder::FindOa,
                PaletteAction::OpenFriendRequestsFolder => PaletteFolder::FriendRequests,
                _ => PaletteFolder::Messages,
            };
            self.palette_save_preset = false;
            self.palette_prefix = '>';
            self.palette_query.clear();
            self.palette_selected = 0;
            self.palette_scroll.scroll_to_item(0);
            self.palette_input.update(cx, |state, cx| {
                state.set_value("", window, cx);
                state.focus(window, cx);
            });
            if opening_friend_requests && self.is_logged_in {
                let candidate_ids: Vec<String> = self
                    .friend_request_candidate_indices()
                    .iter()
                    .take(30)
                    .map(|&idx| self.threads[idx].id.clone())
                    .collect();
                let _ = Self::send_cmd(WorkerCmd::LoadFriendRequests { candidate_ids });
            }
            cx.notify();
            return;
        }
        if let PaletteAction::SavePresetPrompt = action {
            self.palette_save_preset = true;
            self.palette_query.clear();
            self.palette_selected = 0;
            self.palette_scroll.scroll_to_item(0);
            self.palette_input.update(cx, |state, cx| {
                state.set_value("", window, cx);
                state.focus(window, cx);
            });
            cx.notify();
            return;
        }
        self.close_overlay(window, cx);
        self.execute_palette_action(action, window, cx);
    }

    fn leave_palette_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_folder = PaletteFolder::None;
        self.palette_save_preset = false;
        self.palette_prefix = '>';
        self.palette_query.clear();
        self.palette_selected = 0;
        self.palette_scroll.scroll_to_item(0);
        self.palette_input.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    fn execute_palette_action(
        &mut self,
        action: PaletteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PaletteAction::OpenPinnedFolder
            | PaletteAction::OpenLaterFolder
            | PaletteAction::OpenMessagesFolder
            | PaletteAction::OpenPresetsFolder
            | PaletteAction::OpenFindPhoneFolder
            | PaletteAction::OpenFindOaFolder
            | PaletteAction::OpenFriendRequestsFolder
            | PaletteAction::SavePresetPrompt => {}
            PaletteAction::FriendRequestThread(id) => {
                self.record_jump();
                self.select_thread_by_id(&id, window, cx, FocusTarget::Chat, false);
                if !self.info_open {
                    self.info_open = true;
                    self.settings.info_drawer_open = true;
                    self.settings.save();
                }
                self.check_friendship(&id, cx);
            }
            PaletteAction::FriendRequestEntry(entry) => {
                self.record_jump();
                // No conversation yet: materialize a local stub thread so the
                // info panel (status + accept/reject/cancel) works for this peer.
                self.ensure_friend_thread_stub(&entry);
                self.friend_status.insert(
                    entry.user_id.clone(),
                    if entry.incoming {
                        crate::chat::FriendshipStatus::IncomingPending
                    } else {
                        crate::chat::FriendshipStatus::OutgoingPending
                    },
                );
                self.select_thread_by_id(&entry.user_id, window, cx, FocusTarget::Chat, false);
                if !self.info_open {
                    self.info_open = true;
                    self.settings.info_drawer_open = true;
                    self.settings.save();
                }
                self.check_friendship(&entry.user_id.clone(), cx);
            }
            PaletteAction::SearchByPhone(phone) => {
                self.start_user_search(WorkerCmd::SearchByPhone { phone }, cx)
            }
            PaletteAction::SearchByOa(oa_id) => {
                self.start_user_search(WorkerCmd::SearchByOa { oa_id }, cx)
            }
            PaletteAction::UsePreset(name) => self.use_preset(&name, window, cx),
            PaletteAction::Thread(id) => {
                self.record_jump();
                self.select_thread_by_id(&id, window, cx, FocusTarget::Chat, false)
            }
            PaletteAction::Message {
                thread_id,
                message_id,
            } => self.jump_to_message(&thread_id, &message_id, window, cx),
            PaletteAction::Command(command) => match command {
                PaletteCommand::OpenSettings => self.open_overlay(Overlay::Settings, window, cx),
                PaletteCommand::ShowShortcuts => self.open_overlay(Overlay::Shortcuts, window, cx),
                PaletteCommand::RefreshThreads => self.refresh_threads(false, cx),
                PaletteCommand::RefreshManual => self.refresh_threads(true, cx),
                PaletteCommand::SyncHistory => self.sync_history(cx),
                PaletteCommand::SyncPhone => self.sync_phone(cx),
                PaletteCommand::ToggleTheme => self.toggle_theme(cx),
                PaletteCommand::ToggleInfo => self.toggle_info(cx),
                PaletteCommand::ReplyLast => self.reply_to_last_incoming(window, cx),
                PaletteCommand::MarkUnread => self.mark_selected_unread(cx),
                PaletteCommand::TogglePin => self.toggle_selected_pin(cx),
                PaletteCommand::ToggleMute => self.toggle_selected_mute(cx),
                PaletteCommand::DeleteMessage => self.delete_cursor_message(cx),
                PaletteCommand::NextUnread => {
                    if !self.jump_unread(true, window, cx) {
                        self.show_toast("No unread conversations", false, cx);
                    }
                }
                PaletteCommand::PrevUnread => {
                    if !self.jump_unread(false, window, cx) {
                        self.show_toast("No unread conversations", false, cx);
                    }
                }
                PaletteCommand::DeferThread => self.defer_selected_thread(window, cx),
                PaletteCommand::HandleDone => self.handle_selected_thread(window, cx),
                PaletteCommand::AttachFile => self.pick_attachments(cx),
                PaletteCommand::InsertPreset => {
                    self.open_presets_folder(false, window, cx);
                }
                PaletteCommand::SaveComposerPreset => {
                    self.open_presets_folder(true, window, cx);
                }
                PaletteCommand::ExportCookie => self.export_cookie(cx),
                PaletteCommand::SendFriendRequest => self.friend_request_selected(
                    crate::chat::FriendRequestAction::Send,
                    cx,
                ),
                PaletteCommand::AcceptFriendRequest => self.friend_request_selected(
                    crate::chat::FriendRequestAction::Accept,
                    cx,
                ),
                PaletteCommand::RejectFriendRequest => self.friend_request_selected(
                    crate::chat::FriendRequestAction::Reject,
                    cx,
                ),
                PaletteCommand::CancelFriendRequest => self.friend_request_selected(
                    crate::chat::FriendRequestAction::Undo,
                    cx,
                ),
            },
        }
    }

    fn start_user_search(&mut self, cmd: WorkerCmd, cx: &mut Context<Self>) {
        if !self.is_logged_in {
            self.show_toast("Not logged in", true, cx);
            return;
        }
        if Self::send_cmd(cmd) {
            self.show_toast("Searching Zalo…", false, cx);
        } else {
            self.show_toast("Could not start the search", true, cx);
        }
    }

    fn sync_phone(&mut self, cx: &mut Context<Self>) {
        if !self.is_logged_in {
            return;
        }
        if self.phone_sync_running
            || crate::history_sync::PHONE_SYNC_RUNNING.load(std::sync::atomic::Ordering::Relaxed)
        {
            self.show_toast("Phone sync is already running", false, cx);
            return;
        }
        let threads = self.threads.clone();
        if Self::send_cmd(WorkerCmd::SyncPhoneMessages {
            threads,
            send_phone_prompt: true,
        }) {
            self.phone_sync_running = true;
            self.phone_sync_progress = 0.05;
            self.phone_sync_status = "Waiting for approval on your phone…".into();
            self.status_msg = "Requesting message sync from your phone…".into();
            self.show_toast("Approve the sync request on your phone", false, cx);
        } else {
            self.show_toast("Could not start phone sync right now.", true, cx);
        }
        cx.notify();
    }

    fn sync_history(&mut self, cx: &mut Context<Self>) {
        if !self.is_logged_in {
            return;
        }
        if self.sync_running
            || crate::history_sync::RUNNING.load(std::sync::atomic::Ordering::Relaxed)
        {
            self.show_toast("History sync is already running", false, cx);
            return;
        }
        let threads: Vec<(String, String, bool)> = self
            .threads
            .iter()
            .filter(|t| {
                !t.id.is_empty()
                    && t.id != "0"
                    && (t.is_group || t.name.to_lowercase().contains("cloud"))
            })
            .map(|t| (t.id.clone(), t.name.clone(), t.is_group))
            .collect();
        if threads.is_empty() {
            self.show_toast("No group or Cloud conversations to sync", false, cx);
            return;
        }
        let count = threads.len();
        if Self::send_cmd(WorkerCmd::SyncHistory { threads }) {
            self.sync_running = true;
            self.status_msg = format!("Syncing history for {count} group / Cloud conversations…");
            self.show_toast(
                format!("Syncing history for {count} conversations…"),
                false,
                cx,
            );
        } else {
            self.show_toast("Could not start history sync right now.", true, cx);
        }
        cx.notify();
    }

    fn refresh_threads(&mut self, manual: bool, cx: &mut Context<Self>) {
        if !self.is_logged_in {
            return;
        }
        let cmd = if manual {
            WorkerCmd::RefreshThreadsManual
        } else {
            WorkerCmd::RefreshThreads
        };
        if Self::send_cmd(cmd) {
            self.status_msg = if manual {
                "Deep refreshing from Zalo server…".into()
            } else {
                "Refreshing conversations…".into()
            };
            cx.notify();
        } else {
            self.show_toast("Could not refresh right now.", true, cx);
        }
    }

    fn on_capture_key_down(
        &mut self,
        event: &gpui_kit::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let raw_key = event.keystroke.key.as_str();
        let key_lower = raw_key.to_ascii_lowercase();
        let key = key_lower.as_str();
        let mods = event.keystroke.modifiers;
        let shifted = mods.shift || raw_key.chars().any(|c| c.is_ascii_uppercase());
        let typed = event.keystroke.key_char.as_deref();
        match self.overlay {
            Overlay::Palette => {
                let handled = match key {
                    "escape" => {
                        if self.palette_save_preset {
                            self.palette_save_preset = false;
                            self.palette_query.clear();
                            self.palette_selected = 0;
                            self.palette_input.update(cx, |state, cx| {
                                state.set_value("", window, cx);
                                state.focus(window, cx);
                            });
                            cx.notify();
                        } else if self.palette_folder != PaletteFolder::None {
                            self.leave_palette_folder(window, cx);
                        } else {
                            self.close_overlay(window, cx);
                        }
                        true
                    }
                    key if mods.control
                        && key == "d"
                        && self.palette_folder == PaletteFolder::Presets
                        && !self.palette_save_preset =>
                    {
                        let items = self.palette_items();
                        if let Some(PaletteAction::UsePreset(name)) =
                            items.get(self.palette_selected).map(|item| item.action.clone())
                        {
                            self.delete_preset(&name, cx);
                        } else {
                            self.show_toast("Select a preset to delete", false, cx);
                        }
                        true
                    }
                    "backspace"
                        if self.palette_folder != PaletteFolder::None
                            && self.palette_query.trim().is_empty() =>
                    {
                        self.leave_palette_folder(window, cx);
                        true
                    }
                    "backspace"
                        if self.palette_folder == PaletteFolder::None
                            && self.palette_prefix != '>'
                            && self.palette_query.trim().is_empty() =>
                    {
                        self.palette_prefix = '>';
                        cx.notify();
                        true
                    }
                    key if key == "down" || (mods.control && key == "n") => {
                        let count = self.palette_items().len();
                        if count > 0 {
                            self.palette_selected = (self.palette_selected + 1).min(count - 1);
                            self.palette_scroll.scroll_to_item(self.palette_selected);
                            cx.notify();
                        }
                        true
                    }
                    key if key == "up" || (mods.control && key == "p") => {
                        self.palette_selected = self.palette_selected.saturating_sub(1);
                        self.palette_scroll.scroll_to_item(self.palette_selected);
                        cx.notify();
                        true
                    }
                    "enter" => {
                        if self.palette_save_preset {
                            let name = self.palette_query.clone();
                            let _ = self.save_composer_preset(&name, window, cx);
                        } else {
                            let items = self.palette_items();
                            if let Some(item) = items.get(self.palette_selected).cloned() {
                                self.activate_palette_action(item.action, window, cx);
                            }
                        }
                        true
                    }
                    _ => false,
                };
                if handled {
                    cx.stop_propagation();
                }
                return;
            }
            Overlay::Settings => {
                let handled = match key {
                    "escape" => {
                        self.close_overlay(window, cx);
                        true
                    }
                    "1" => {
                        self.settings_tab = SettingsTab::Appearance;
                        cx.notify();
                        true
                    }
                    "2" => {
                        self.settings_tab = SettingsTab::Chat;
                        cx.notify();
                        true
                    }
                    "3" => {
                        self.settings_tab = SettingsTab::Presets;
                        self.refresh_file_presets();
                        cx.notify();
                        true
                    }
                    "4" => {
                        self.settings_tab = SettingsTab::Privacy;
                        cx.notify();
                        true
                    }
                    "5" => {
                        self.settings_tab = SettingsTab::About;
                        cx.notify();
                        true
                    }
                    _ => false,
                };
                if handled {
                    cx.stop_propagation();
                }
                return;
            }
            Overlay::Shortcuts => {
                if key == "escape" {
                    self.close_overlay(window, cx);
                    cx.stop_propagation();
                }
                return;
            }
            Overlay::Image => {
                match key {
                    "escape" | "q" => self.close_overlay(window, cx),
                    "y" => self.copy_viewed_image(window, cx),
                    "o" => self.open_viewed_image_external(window, cx),
                    "c" if mods.platform || mods.control => self.copy_viewed_image(window, cx),
                    _ => {}
                }
                cx.stop_propagation();
                return;
            }
            Overlay::None => {}
        }
        if !self.is_logged_in {
            return;
        }
        if key == "v" && (mods.platform || mods.control) && self.try_paste_clipboard_attachment(window, cx) {
            cx.stop_propagation();
            return;
        }
        if mods.platform || mods.alt {
            return;
        }

        let chat_focused = self.chat_focus.is_focused(window);
        let composer_focused = self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let message_search_focused = self.message_search_open
            && self
                .message_search_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);

        if message_search_focused {
            match key {
                "escape" => {
                    self.close_message_search(window, cx);
                    cx.stop_propagation();
                }
                "enter" => {
                    self.submit_message_search(window, cx);
                    cx.stop_propagation();
                }
                key if key == "down" || (mods.control && key == "n") => {
                    self.advance_message_search(1, cx);
                    cx.stop_propagation();
                }
                key if key == "up" || (mods.control && key == "p") => {
                    self.advance_message_search(-1, cx);
                    cx.stop_propagation();
                }
                _ => {}
            }
            return;
        }

        if self.reaction_prompt.is_some() && !composer_focused && !mods.control && !mods.alt {
            match key {
                "escape" => {
                    self.reaction_prompt = None;
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "0" | "1" | "2" | "3" | "4" | "5" | "6" => {
                    self.apply_reaction_prompt_key(key, cx);
                    cx.stop_propagation();
                    return;
                }
                "enter" | "space" => {
                    let index = self.reaction_prompt_index;
                    self.apply_reaction_prompt_index(index, cx);
                    cx.stop_propagation();
                    return;
                }
                "tab" if shifted => {
                    if let Some(next) = step_index(self.reaction_prompt_index, -1, 0, 7) {
                        self.reaction_prompt_index = next;
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "tab" | "right" | "l" | "j" | "down" => {
                    if let Some(next) = step_index(self.reaction_prompt_index, 1, 0, 7) {
                        self.reaction_prompt_index = next;
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "left" | "h" | "k" | "up" => {
                    if let Some(next) = step_index(self.reaction_prompt_index, -1, 0, 7) {
                        self.reaction_prompt_index = next;
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        if mods.control {
            let composer_insert = composer_focused && self.composer_vim.mode() == vim::VimMode::Insert;
            if key == "p" && !composer_insert {
                self.open_presets_folder(false, window, cx);
                cx.stop_propagation();
                return;
            }
            if key == "s" && composer_focused && !shifted {
                self.open_presets_folder(true, window, cx);
                cx.stop_propagation();
                return;
            }
            if composer_focused && self.composer_vim.mode() != vim::VimMode::Insert {
                if key == "r" {
                    window.dispatch_action(Box::new(gpui_kit::component::input::Redo), cx);
                }
                cx.stop_propagation();
                return;
            }
            if !composer_focused {
                if key == "d" || key == "u" {
                    let direction = if key == "d" { 1 } else { -1 };
                    self.scroll_messages_page(direction, window, cx);
                    if self.visual_anchor.is_some() {
                        self.clamp_cursor_offset();
                    }
                    cx.stop_propagation();
                } else if key == "o" {
                    self.jump_history(true, window, cx);
                    cx.stop_propagation();
                } else if key == "i" {
                    self.jump_history(false, window, cx);
                    cx.stop_propagation();
                }
            }
            return;
        }

        if composer_focused {
            if self.composer_vim.mode() == vim::VimMode::Insert {
                if key != "escape" {
                    self.pending_double_esc = false;
                }
                let nav_delta = if key == "down" || (mods.control && key == "n") {
                    Some(1)
                } else if key == "up" || (mods.control && key == "p") {
                    Some(-1)
                } else {
                    None
                };
                if key == "tab" || nav_delta.is_some() {
                    // Read the live textarea value/cursor (not the mirrored
                    // composer_text, which can lag the actual input state).
                    let (live_value, live_cursor) = {
                        let state = self.composer_input.read(cx);
                        (state.value().to_string(), state.cursor())
                    };
                    if let Some((prefix, token_start)) =
                        preset_token_at_cursor(&live_value, live_cursor)
                    {
                        if let Some(delta) = nav_delta {
                            if !self.preset_popup_matches(&prefix).is_empty() {
                                self.move_preset_popup(&prefix, delta, cx);
                                cx.stop_propagation();
                            }
                            return;
                        }
                        if let Some(preset) = self.selected_preset_match(&prefix) {
                            self.complete_preset_token(preset, token_start, live_cursor, window, cx);
                        }
                        cx.stop_propagation();
                        return;
                    }
                    if let Some(prefix) = emoji_token_prefix(&self.composer_text) {
                        let matches = emoji_completions(&prefix);
                        if let Some((code, glyph)) = matches.first().copied() {
                            let tail = prefix.len() + 1;
                            if self.composer_text.len() >= tail {
                                let start = self.composer_text.len() - tail;
                                let end = self.composer_text.len();
                                let replacement = format!(":{code}: {glyph} ");
                                let next = self.composer_input.update(cx, |state, cx| {
                                    state.set_selected_range(start..end, cx);
                                    state.replace(replacement, window, cx);
                                    state.value().to_string()
                                });
                                self.composer_text = next;
                                self.schedule_draft_save(cx);
                                cx.notify();
                            }
                        }
                        cx.stop_propagation();
                        return;
                    }
                }
                if key == "escape" {
                    let text = self.composer_input.read(cx).value().to_string();
                    let cursor = self.composer_input.read(cx).cursor();
                    let new_cursor = self.composer_vim.enter_normal(&text, cursor);
                    self.composer_input.update(cx, |state, cx| {
                        state.set_selected_range(new_cursor..new_cursor, cx);
                    });
                    self.pending_double_esc = true;
                    cx.notify();
                    cx.stop_propagation();
                }
                return;
            }
            cx.stop_propagation();
            if key == "escape" {
                if self.pending_double_esc {
                    self.pending_double_esc = false;
                    self.composer_vim.set_insert();
                    if self.reply_target.is_some() {
                        self.clear_reply_target(cx);
                    }
                    self.chat_focus.focus(window, cx);
                    cx.notify();
                    return;
                }
                if self.composer_vim.has_pending() {
                    let text = self.composer_input.read(cx).value().to_string();
                    let cursor = self.composer_input.read(cx).cursor();
                    let effect = self.composer_vim.feed(&text, cursor, vim::VimKey::Esc);
                    self.apply_composer_effect(effect, window, cx);
                } else if self.reply_target.is_some() {
                    self.clear_reply_target(cx);
                } else {
                    self.composer_vim.set_insert();
                    self.chat_focus.focus(window, cx);
                    cx.notify();
                }
                return;
            }
            self.pending_double_esc = false;
            if key == "enter" {
                if self.composer_text.trim().is_empty() && self.pending_attachments.is_empty() {
                    self.composer_vim.set_insert();
                    self.composer_input
                        .update(cx, |state, cx| state.focus(window, cx));
                    cx.notify();
                } else {
                    self.send_composer(window, cx);
                }
                return;
            }
            if let Some(vim_key) = vim_key_from_event(raw_key, key, shifted, typed) {
                let text = self.composer_input.read(cx).value().to_string();
                let cursor = self.composer_input.read(cx).cursor();
                let effect = self.composer_vim.feed(&text, cursor, vim_key);
                self.apply_composer_effect(effect, window, cx);
            }
            return;
        }

        let is_colon = (key == ";" && shifted) || typed == Some(":") || key == ":";
        let is_help = (key == "/" && shifted) || typed == Some("?") || key == "?";
        let was_space = self.pending_space;

        if key == "escape" {
            self.pending_g = false;
            self.pending_space = false;
            if self.visual_anchor.is_some() {
                self.clear_visual();
                cx.notify();
                cx.stop_propagation();
            } else if self.reply_target.is_some() {
                self.clear_reply_target(cx);
                cx.stop_propagation();
            } else if self.has_active_search() {
                self.clear_message_search(cx);
                cx.stop_propagation();
            }
            return;
        }

        if is_colon {
            self.pending_g = false;
            self.pending_space = false;
            self.open_palette(":", window, cx);
            cx.stop_propagation();
            return;
        }
        if is_help {
            self.pending_g = false;
            self.pending_space = false;
            self.open_overlay(Overlay::Shortcuts, window, cx);
            cx.stop_propagation();
            return;
        }
        if key == "space" && !shifted {
            self.pending_g = false;
            if was_space {
                self.pending_space = false;
                self.open_palette("", window, cx);
            } else {
                self.pending_space = true;
            }
            cx.stop_propagation();
            return;
        }
        self.pending_space = false;

        if chat_focused || self.selected_thread_id.is_some() {
            let was_g = self.pending_g;
            self.pending_g = false;
            if self.visual_anchor.is_some() {
                let is_dollar = (key == "4" && shifted) || typed == Some("$");
                match key {
                    "j" | "down" => self.move_visual_message(1, window, cx),
                    "k" | "up" if !shifted => self.move_visual_message(-1, window, cx),
                    "h" | "left" if !shifted => self.move_cursor_chars(-1, window, cx),
                    "l" | "right" if !shifted => self.move_cursor_chars(1, window, cx),
                    "0" => self.cursor_char_offset = 0,
                    _ if is_dollar => self.cursor_char_offset = usize::MAX,
                    "g" if !shifted => {
                        if was_g {
                            self.jump_message_cursor(false, window, cx);
                            self.cursor_char_offset = 0;
                        } else {
                            self.pending_g = true;
                        }
                    }
                    "g" if shifted => {
                        self.jump_message_cursor(true, window, cx);
                        self.cursor_char_offset = usize::MAX;
                    }
                    "h" if shifted => {
                        self.jump_viewport_message(-1, window, cx);
                        self.clamp_cursor_offset();
                    }
                    "m" if shifted => {
                        self.jump_viewport_message(0, window, cx);
                        self.clamp_cursor_offset();
                    }
                    "l" if shifted => {
                        self.jump_viewport_message(1, window, cx);
                        self.clamp_cursor_offset();
                    }
                    "w" if !shifted => self.move_cursor_word('w', false, window, cx),
                    "w" if shifted => self.move_cursor_word('w', true, window, cx),
                    "b" if !shifted => self.move_cursor_word('b', false, window, cx),
                    "b" if shifted => self.move_cursor_word('b', true, window, cx),
                    "e" if !shifted => self.move_cursor_word('e', false, window, cx),
                    "e" if shifted => self.move_cursor_word('e', true, window, cx),
                    "o" if !shifted => self.swap_visual_ends(window, cx),
                    "v" if shifted => self.toggle_visual(window, cx, true),
                    "v" => self.toggle_visual(window, cx, false),
                    "y" => self.copy_visual_selection(cx),
                    "n" if !self.message_search_matches.is_empty() => {
                        let direction = if shifted { -1 } else { 1 };
                        self.advance_message_search(direction, cx);
                        self.clamp_cursor_offset();
                    }
                    _ => {}
                }
                cx.stop_propagation();
                return;
            }
            match key {
                "j" | "down" => {
                    self.move_message_cursor(1, window, cx);
                    cx.stop_propagation();
                }
                "k" if shifted => {
                    self.view_cursor_image(window, cx);
                    cx.stop_propagation();
                }
                "k" | "up" => {
                    self.move_message_cursor(-1, window, cx);
                    cx.stop_propagation();
                }
                // Char cursor: `h`/`l` place where a later `v` anchors.
                "h" | "left" if !shifted => {
                    self.move_cursor_chars(-1, window, cx);
                    cx.stop_propagation();
                }
                "l" | "right" if !shifted => {
                    self.move_cursor_chars(1, window, cx);
                    cx.stop_propagation();
                }
                "0" => {
                    self.cursor_char_offset = 0;
                    cx.notify();
                    cx.stop_propagation();
                }
                "$" | "4" if shifted || typed == Some("$") => {
                    self.cursor_char_offset = usize::MAX;
                    self.clamp_cursor_offset();
                    cx.notify();
                    cx.stop_propagation();
                }
                "w" if !shifted => {
                    self.move_cursor_word('w', false, window, cx);
                    cx.stop_propagation();
                }
                "w" if shifted => {
                    self.move_cursor_word('w', true, window, cx);
                    cx.stop_propagation();
                }
                "b" if !shifted => {
                    self.move_cursor_word('b', false, window, cx);
                    cx.stop_propagation();
                }
                "b" if shifted => {
                    self.move_cursor_word('b', true, window, cx);
                    cx.stop_propagation();
                }
                "e" if !shifted => {
                    self.move_cursor_word('e', false, window, cx);
                    cx.stop_propagation();
                }
                "e" if shifted => {
                    self.move_cursor_word('e', true, window, cx);
                    cx.stop_propagation();
                }
                "," | "comma" => {
                    if !self.jump_unread(false, window, cx) {
                        self.show_toast("No unread conversations", false, cx);
                    }
                    cx.stop_propagation();
                }
                "." | "period" => {
                    if !self.jump_unread(true, window, cx) {
                        self.show_toast("No unread conversations", false, cx);
                    }
                    cx.stop_propagation();
                }
                "g" if !shifted => {
                    if was_g {
                        self.jump_message_cursor(false, window, cx);
                    } else {
                        self.pending_g = true;
                    }
                    cx.stop_propagation();
                }
                "g" if shifted => {
                    self.jump_message_cursor(true, window, cx);
                    cx.stop_propagation();
                }
                "i" | "a" | "enter" => {
                    self.focus_composer_input(window, cx);
                    cx.stop_propagation();
                }
                // `R` (shift+r, paired with `r` reply) opens the reaction prompt;
                // `gr` is kept as an alias. Plain `l` stays a Vim motion, not like.
                "r" if shifted || was_g => {
                    self.open_reaction_prompt_for_cursor(window, cx);
                    cx.stop_propagation();
                }
                "r" => {
                    self.reply_to_cursor(window, cx);
                    cx.stop_propagation();
                }
                "v" if shifted => {
                    self.toggle_visual(window, cx, true);
                    cx.stop_propagation();
                }
                "v" => {
                    self.toggle_visual(window, cx, false);
                    cx.stop_propagation();
                }
                "y" => {
                    self.copy_cursor(cx);
                    cx.stop_propagation();
                }
                "d" if was_g => {
                    self.follow_quoted_message(window, cx);
                    cx.stop_propagation();
                }
                "n" if !self.message_search_matches.is_empty() => {
                    let direction = if shifted { -1 } else { 1 };
                    self.advance_message_search(direction, cx);
                    cx.stop_propagation();
                }
                "h" if shifted => {
                    self.jump_viewport_message(-1, window, cx);
                    cx.stop_propagation();
                }
                "m" if shifted => {
                    self.jump_viewport_message(0, window, cx);
                    cx.stop_propagation();
                }
                "l" if shifted => {
                    self.jump_viewport_message(1, window, cx);
                    cx.stop_propagation();
                }
                "u" => {
                    self.mark_selected_unread(cx);
                    cx.stop_propagation();
                }
                "p" if shifted => {
                    self.open_presets_folder(false, window, cx);
                    cx.stop_propagation();
                }
                "s" => {
                    self.defer_selected_thread(window, cx);
                    cx.stop_propagation();
                }
                "x" => {
                    self.handle_selected_thread(window, cx);
                    cx.stop_propagation();
                }
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    if let Some(number) = key.chars().next().and_then(|c| c.to_digit(10)) {
                        self.select_pinned_thread(number as usize, window, cx);
                    }
                    cx.stop_propagation();
                }
                "/" => {
                    self.open_message_search(window, cx);
                    cx.stop_propagation();
                }
                _ => {}
            }
        }
    }
}

fn vim_key_from_event(
    raw_key: &str,
    key: &str,
    shifted: bool,
    typed: Option<&str>,
) -> Option<vim::VimKey> {
    match key {
        "escape" => return Some(vim::VimKey::Esc),
        "enter" => return Some(vim::VimKey::Enter),
        "backspace" => return Some(vim::VimKey::Backspace),
        "delete" => return Some(vim::VimKey::Delete),
        "left" => return Some(vim::VimKey::Left),
        "right" => return Some(vim::VimKey::Right),
        "up" => return Some(vim::VimKey::Up),
        "down" => return Some(vim::VimKey::Down),
        _ => {}
    }
    if let Some(text) = typed {
        if let Some(ch) = text.chars().next() {
            if !ch.is_control() {
                return Some(vim::VimKey::Char(ch));
            }
        }
    }
    let named = match key {
        "comma" => Some(','),
        "period" => Some('.'),
        "semicolon" => Some(';'),
        "slash" => Some('/'),
        "space" => Some(' '),
        "minus" => Some('-'),
        "equal" => Some('='),
        "bracketleft" => Some('['),
        "bracketright" => Some(']'),
        "backslash" => Some('\\'),
        _ => None,
    };
    if let Some(ch) = named {
        return Some(vim::VimKey::Char(ch));
    }
    let mut chars = raw_key.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) if ch.is_ascii() && !ch.is_control() => {
            let ch = if shifted {
                ch.to_ascii_uppercase()
            } else {
                ch
            };
            Some(vim::VimKey::Char(ch))
        }
        _ => None,
    }
}

fn color_image_to_gpui(image: &super::RgbaImage) -> Option<GpuiImage> {
    let width = image.width;
    let height = image.height;
    if width == 0 || height == 0 || image.pixels.len() != (width as usize) * (height as usize) * 4 {
        return None;
    }
    let raw = image::RgbaImage::from_raw(width, height, image.pixels.clone())?;
    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    image::DynamicImage::ImageRgba8(raw)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .ok()?;
    Some(GpuiImage::from_bytes(ImageFormat::Png, bytes))
}

impl Render for ZaloGpuiApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.prepare_frame(window, cx);
        let app: &ZaloGpuiApp = self;
        render::render_app(app, window, cx)
    }
}
