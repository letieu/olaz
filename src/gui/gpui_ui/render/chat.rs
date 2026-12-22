use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::h_flex;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::v_flex;
use gpui_kit::component::{ActiveTheme, Disableable as _, Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    deferred, div, img, px, AnyElement, ClickEvent, ClipboardItem, Context, ElementId,
    FontWeight, HighlightStyle, IntoElement, ObjectFit, StyledText, Window,
};

use super::super::theme::{
    attachment_color, blend_over, bright_fg, chip_bg, fs, palette_sel_bg, sender_color,
    strong_border, TEXTAREA_MAX_H,
};
use super::super::{
    char_range_to_bytes, copy_flash_strength, emoji_completions, emoji_token_prefix,
    highlight_ranges, message_key, message_user_reaction, sender_prompt, thread_display_name,
    visual_message_char_range, Mode, ZaloGpuiApp, COPY_FLASH_FRAMES, REACTION_CHOICES,
};
use super::photo_request;
use crate::chat::{ChatMessage, Thread};
use crate::gui::messages;
use crate::gui::WorkerCmd;

fn info_action(
    theme: &gpui_kit::component::Theme,
    id: &'static str,
    icon: IconName,
    label: &'static str,
    hint: &'static str,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    h_flex()
        .id(id)
        .w_full()
        .items_center()
        .gap_2()
        .px_2()
        .py_1p5()
        .rounded(px(4.))
        .cursor_pointer()
        .hover(|s| s.bg(theme.list_hover))
        .child(Icon::new(icon).small().text_color(theme.muted_foreground))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(fs(12.))
                .text_color(theme.foreground)
                .child(label),
        )
        .when(!hint.is_empty(), |this| {
            this.child(
                div()
                    .flex_none()
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child(hint),
            )
        })
}

pub(super) fn is_double_click(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(mouse) => mouse.down.click_count >= 2 || mouse.up.click_count >= 2,
        ClickEvent::Touch(touch) => touch.tap_count >= 2,
        ClickEvent::Keyboard(_) => false,
    }
}

fn format_duration(seconds: u64) -> String {
    let minutes = seconds / 60;
    let secs = seconds % 60;
    format!("{minutes}:{secs:02}")
}

fn resolve_sender(thread: &Thread, msg: &ChatMessage) -> (String, String) {
    if msg.is_outgoing {
        return ("You".to_string(), "you".to_string());
    }
    if let Some(member) = thread
        .presentation
        .members
        .iter()
        .find(|m| !m.name.is_empty() && m.id == msg.sender)
    {
        return (member.name.clone(), member.id.clone());
    }
    if !msg.sender.trim().is_empty() && msg.sender != "0" {
        return (msg.sender.clone(), msg.sender.clone());
    }
    (thread.name.clone(), thread.id.clone())
}

fn delivery_label(msg: &ChatMessage) -> &'static str {
    if !msg.is_outgoing {
        return "";
    }
    match msg.delivery {
        crate::message_model::DeliveryState::Delivered => "✓✓",
        crate::message_model::DeliveryState::Read => "✓✓",
        crate::message_model::DeliveryState::ServerAccepted => "✓",
        crate::message_model::DeliveryState::Pending => "…",
        crate::message_model::DeliveryState::Failed => "!",
        _ => "",
    }
}

struct RowVisual {
    in_range: bool,
    bytes: Option<std::ops::Range<usize>>,
    cursor_char: bool,
    flash: f32,
}

impl ZaloGpuiApp {
    pub(super) fn render_chat(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(idx) = self.selected_thread_index() else {
            return self.render_empty_chat(window, cx);
        };
        let thread = &self.threads[idx];
        let thread_avatar = thread.avatar.clone();
        let thread_name = thread.name.clone();
        let thread_tint = sender_color(&theme, &thread.id, false);
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(theme.background)
            .child(self.render_messages(thread, cx))
            .child(self.render_composer(window, thread, cx))
            .child(
                h_flex()
                    .id("floating-conversation-avatar")
                    .absolute()
                    .top(px(12.))
                    .right(px(18.))
                    .size(px(42.))
                    .items_center()
                    .justify_center()
                    .rounded(px(9.))
                    .bg(theme.sidebar)
                    .border_1()
                    .border_color(strong_border(&theme))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_info(cx)))
                    .child(self.render_avatar_shaped(
                        &theme,
                        thread_avatar.as_deref(),
                        &thread_name,
                        thread_tint,
                        36.,
                        7.,
                    )),
            )
            .into_any_element()
    }

    /// In-conversation friend-request card: one message-like row at the bottom
    /// of the buffer with Accept/Reject (incoming) or Cancel (outgoing) buttons.
    fn render_friend_request_card(
        &self,
        thread: &Thread,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        use crate::chat::{FriendRequestAction, FriendshipStatus};
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let status = self.friend_card_status(thread)?;
        let note = self
            .friend_request_entries
            .iter()
            .find(|e| e.user_id == thread.id)
            .map(|e| e.message.clone())
            .unwrap_or_default();
        let display = thread_display_name(thread.is_group, &thread.name);
        let (headline, body) = match status {
            FriendshipStatus::IncomingPending => (
                format!("{display} sent you a friend request"),
                if note.is_empty() {
                    "Accept to become friends, or reject this request.".to_string()
                } else {
                    format!("“{note}”")
                },
            ),
            _ => (
                format!("You sent a friend request to {display}"),
                if note.is_empty() {
                    "Waiting for them to accept.".to_string()
                } else {
                    format!("“{note}”")
                },
            ),
        };
        let mut buttons = h_flex().flex_none().items_center().gap_2();
        if status == FriendshipStatus::IncomingPending {
            buttons = buttons.child(
                Button::new("friend-request-accept")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Check)
                    .label("Accept")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.friend_request_selected(FriendRequestAction::Accept, cx)
                    })),
            );
            buttons = buttons.child(
                Button::new("friend-request-reject")
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .label("Reject")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.friend_request_selected(FriendRequestAction::Reject, cx)
                    })),
            );
        } else {
            buttons = buttons.child(
                Button::new("friend-request-cancel")
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .label("Cancel request")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.friend_request_selected(FriendRequestAction::Undo, cx)
                    })),
            );
        }
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .items_center()
                .gap_3()
                .px_3p5()
                .py_2()
                .bg(chip_bg(theme))
                .font_family(mono)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(fs(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(bright_fg(theme))
                                .child(headline),
                        )
                        .child(
                            div()
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(body),
                        ),
                )
                .child(buttons)
                .into_any_element(),
        )
    }

    fn render_messages(&self, thread: &Thread, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let mono = theme.mono_font_family.clone();
        let thread_id = thread.id.clone();
        let is_group = thread.is_group;
        let have = thread.messages.len();
        let cursor_index = self.cursor_message_index(thread);
        let visual_range = self.visual_active_range(thread);
        let flash_range = self.copy_flash_range(thread);
        let flash_strength = copy_flash_strength(self.copy_flash_frames, COPY_FLASH_FRAMES);
        let mut list = v_flex()
            .id("messages")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&self.chat_scroll)
            .track_focus(&self.chat_focus);
        if thread.messages.is_empty() {
            let hydrating = self.hydrating.contains(&thread.id);
            list = list.child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .p_6()
                    .font_family(mono)
                    .child(div().text_size(fs(13.)).text_color(theme.foreground).child(
                        if hydrating {
                            "Loading history…"
                        } else {
                            "No messages yet"
                        },
                    ))
                    .when(!hydrating, |this| {
                        this.child(
                            div()
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child("press i to write the first one"),
                        )
                    }),
            );
            if let Some(card) = self.render_friend_request_card(thread, cx) {
                list = list.child(card);
            }
            return list.into_any_element();
        }

        list = list.child(div().flex_1().min_h_0().w_full());

        let (start, end) = self.rendered_message_range(thread);
        if start > 0 {
            let button = Button::new("show-older-messages")
                .ghost()
                .xsmall()
                .icon(IconName::Clock)
                .label("older messages")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.show_older_window(window, cx);
                }));
            list = list.child(h_flex().w_full().justify_center().py_1().child(button));
        } else if !self.hydrated.contains(&thread.id) {
            let loading = self.hydrating.contains(&thread.id);
            let button = Button::new("load-older-messages")
                .ghost()
                .xsmall()
                .icon(IconName::Clock)
                .label(if loading {
                    "loading older messages…"
                } else {
                    "load older messages"
                })
                .loading(loading)
                .disabled(loading)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.hydrating.insert(thread_id.clone()) {
                        ZaloGpuiApp::send_cmd(WorkerCmd::LoadGroupHistory {
                            group_id: thread_id.clone(),
                            is_group,
                            have,
                            user_initiated: true,
                        });
                        this.status_msg = "Loading older messages…".into();
                        cx.notify();
                    }
                }));
            list = list.child(h_flex().w_full().justify_center().py_1().child(button));
        }
        let mut previous: Option<&ChatMessage> = None;
        for (offset, msg) in thread.messages[start..end].iter().enumerate() {
            let absolute = start + offset;
            let prev_for_divider = if absolute == 0 {
                None
            } else if offset == 0 {
                thread.messages.get(absolute.saturating_sub(1))
            } else {
                previous
            };
            if messages::should_show_time_divider(prev_for_divider, msg) {
                let label = messages::format_time_divider_label(msg)
                    .replace("Hôm nay", "Today")
                    .replace("Hôm qua", "Yesterday")
                    .replace("Cuộc trò chuyện", "Conversation");
                list = list.child(
                    h_flex()
                        .w_full()
                        .flex_none()
                        .justify_center()
                        .px_3p5()
                        .py_2()
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(label.to_uppercase()),
                        ),
                );
            }
            if messages::is_system_notice_message(msg) {
                list = list.child(
                    h_flex()
                        .w_full()
                        .flex_none()
                        .justify_center()
                        .px_3p5()
                        .py_1()
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(msg.text.clone()),
                        ),
                );
            } else {
                let cursor = cursor_index == Some(absolute);
                let char_range = visual_range.and_then(|(anchor, cursor)| {
                    visual_message_char_range(anchor, cursor, self.visual_linewise, absolute)
                });
                // The yank flash owns the highlight while it runs (visual is
                // already cleared by then): only the copied span pulses.
                let flash_char_range = flash_range.and_then(|(anchor, cursor)| {
                    visual_message_char_range(anchor, cursor, false, absolute)
                });
                let flash = if flash_char_range.is_some() {
                    flash_strength
                } else {
                    0.0
                };
                // In NORMAL the cursor char itself is blocked; in VISUAL the
                // selected span (which includes it) is tinted instead.
                let (selected, selection, cursor_char) = if let Some((start, end)) =
                    flash_char_range.filter(|_| flash_strength > 0.0)
                {
                    (
                        char_range.is_some(),
                        char_range_to_bytes(&msg.text, start, end),
                        false,
                    )
                } else if let Some((start, end)) = char_range {
                    (
                        true,
                        char_range_to_bytes(&msg.text, start, end),
                        false,
                    )
                } else if cursor {
                    (
                        false,
                        char_range_to_bytes(
                            &msg.text,
                            self.cursor_char_offset,
                            self.cursor_char_offset,
                        ),
                        true,
                    )
                } else {
                    (false, None, false)
                };
                list = list.child(self.render_message_row(
                    thread,
                    msg,
                    cursor,
                    RowVisual {
                        in_range: selected,
                        bytes: selection,
                        cursor_char,
                        flash,
                    },
                    cx,
                ));
            }
            previous = Some(msg);
        }
        if let Some(card) = self.render_friend_request_card(thread, cx) {
            list = list.child(card);
        }
        if !self.composer_has_focus {
            list = list.child(self.render_help_comment(&theme));
        }
        list.pb_2().into_any_element()
    }

    fn highlighted_text(
        &self,
        text: &str,
        theme: &gpui_kit::component::Theme,
        query: &str,
        selection: Option<std::ops::Range<usize>>,
        cursor_char: bool,
        flash: f32,
    ) -> AnyElement {
        // The range was computed on the raw message text; this string may be
        // trimmed/emoji-converted, so clamp it onto char boundaries here.
        let selection = selection
            .filter(|range| range.start < text.len())
            .map(|range| {
                let mut start = range.start;
                while start < text.len() && !text.is_char_boundary(start) {
                    start += 1;
                }
                let mut end = range.end.min(text.len());
                while end > start && !text.is_char_boundary(end) {
                    end -= 1;
                }
                start..end
            })
            .filter(|range| !range.is_empty());
        let ranges = if query.trim().is_empty() {
            Vec::new()
        } else {
            highlight_ranges(text, query)
        };
        if ranges.is_empty() && selection.is_none() {
            return div()
                .whitespace_normal()
                .child(text.to_string())
                .into_any_element();
        }
        let highlight = HighlightStyle {
            color: Some(bright_fg(theme)),
            background_color: Some(theme.warning.opacity(0.32)),
            font_weight: Some(FontWeight::SEMIBOLD),
            ..Default::default()
        };
        // GPUI requires sorted, non-overlapping highlight ranges; merge the
        // selection in (dropping overlapped search ranges) instead of appending.
        let merged = super::super::merge_highlight_ranges(ranges, selection.clone());
        let selection_style = selection.as_ref().map(|_| {
            if cursor_char {
                HighlightStyle {
                    color: Some(theme.background),
                    background_color: Some(blend_over(
                        theme.ring.opacity(0.9),
                        bright_fg(theme).opacity(0.8 * flash),
                    )),
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                }
            } else if flash > 0.0 {
                HighlightStyle {
                    color: Some(bright_fg(theme)),
                    background_color: Some(blend_over(
                        theme.ring.opacity(0.45),
                        bright_fg(theme).opacity(0.7 * flash),
                    )),
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                }
            } else {
                HighlightStyle {
                    color: Some(bright_fg(theme)),
                    background_color: Some(theme.ring.opacity(0.45)),
                    ..Default::default()
                }
            }
        });
        let highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = merged
            .into_iter()
            .map(|(range, is_selection)| {
                let style = if is_selection {
                    selection_style.unwrap_or(highlight)
                } else {
                    highlight
                };
                (range, style)
            })
            .collect();
        div()
            .whitespace_normal()
            .child(StyledText::new(text.to_string()).with_highlights(highlights))
            .into_any_element()
    }

    fn render_message_row(
        &self,
        thread: &Thread,
        msg: &ChatMessage,
        cursor: bool,
        visual: RowVisual,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let search_query = self.message_search_query.as_str();
        let mono = theme.mono_font_family.clone();
        let outgoing = msg.is_outgoing;
        let message_id = message_key(msg);
        let group_name = format!("msg-{message_id}");
        let muted = theme.muted_foreground;
        let text_color = theme.foreground;
        let bright = bright_fg(theme);
        let (sender_name, sender_key) = resolve_sender(thread, msg);
        let sender_label = sender_prompt(outgoing, &sender_name);
        let sender_tint = if outgoing {
            muted
        } else {
            sender_color(theme, &sender_key, false)
        };
        let unread = !msg.id.is_empty() && thread.unread.unread_ids.contains(&msg.id);

        let msg_for_reply = msg.clone();
        let msg_for_react = msg.clone();
        let msg_for_copy = msg.text.clone();
        let msg_key_for_copy = message_id.clone();
        let msg_for_click = msg.clone();
        let actions = h_flex()
            .id(ElementId::Name(
                format!("msg-actions-{}", message_id).into(),
            ))
            .invisible()
            .group_hover(group_name.clone(), |style| style.visible())
            .items_center()
            .gap_0p5()
            .flex_none()
            .child(
                Button::new(ElementId::Name(format!("reply-{}", message_id).into()))
                    .ghost()
                    .xsmall()
                    .icon(IconName::CornerUpLeft)
                    .tooltip("Reply (r / double-click)")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.set_reply_target(msg_for_reply.clone(), window, cx)
                    })),
            )
            .child(
                Button::new(ElementId::Name(format!("react-{}", message_id).into()))
                    .ghost()
                    .xsmall()
                    // gpui-kit 0.9.1 has no SmilePlus; FaceSlightlySmilingPlus is its equivalent.
                    .icon(IconName::FaceSlightlySmilingPlus)
                    .tooltip("React (R)")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.open_reaction_prompt(msg_for_react.clone(), window, cx)
                    })),
            )
            .child(
                Button::new(ElementId::Name(format!("copy-{}", message_id).into()))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Copy)
                    .tooltip("Copy (y)")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(msg_for_copy.clone()));
                        if !msg_for_copy.trim().is_empty() {
                            this.start_copy_flash(
                                (msg_key_for_copy.clone(), 0),
                                (msg_key_for_copy.clone(), usize::MAX),
                            );
                        }
                        cx.stop_propagation();
                    })),
            );

        let delivery = delivery_label(msg);
        let delivery_color = match msg.delivery {
            crate::message_model::DeliveryState::Read
            | crate::message_model::DeliveryState::Delivered => theme.ring,
            _ => muted,
        };
        let mut meta_col = v_flex().flex_none().items_end().gap_0p5().pt_0p5();
        if !delivery.is_empty() {
            meta_col = meta_col.child(
                div()
                    .font_family(mono.clone())
                    .text_size(fs(12.))
                    .text_color(delivery_color)
                    .child(delivery),
            );
        }
        if msg.edited {
            meta_col = meta_col.child(
                div()
                    .font_family(mono.clone())
                    .text_size(fs(12.))
                    .text_color(muted)
                    .child("edited"),
            );
        }

        let mut body = v_flex()
            .flex_1()
            .min_w_0()
            .gap_1()
            .font_family(mono.clone())
            .text_size(fs(13.))
            .line_height(px(20.))
            .text_color(text_color);
        if let Some((sid, cid)) = messages::is_sticker_message(msg) {
            let key = msg
                .sticker_cache_key()
                .unwrap_or_else(|| format!("stk_{cid}_{sid}"));
            let sticker = if let Some(image) = self.images.get(&key) {
                img(image.clone())
                    .w(px(96.))
                    .h(px(96.))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .text_size(fs(12.))
                    .text_color(muted)
                    .child("[sticker]")
                    .into_any_element()
            };
            body = body.child(sticker);
        } else {
            if msg.reply_to_id.is_some() || msg.reply_to_text.is_some() {
                let reply_sender = msg
                    .reply_to_sender
                    .clone()
                    .filter(|s| !s.trim().is_empty() && s != "0")
                    .unwrap_or_else(|| "Reply".to_string());
                let reply_text = msg
                    .reply_to_text
                    .clone()
                    .or_else(|| msg.reply_to_id.clone())
                    .unwrap_or_else(|| "Message".to_string());
                body = body.child(
                    h_flex()
                        .items_start()
                        .gap_2()
                        .child(div().text_size(fs(13.)).text_color(theme.ring).child("↳"))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(fs(12.))
                                        .text_color(theme.ring)
                                        .truncate()
                                        .child(reply_sender),
                                )
                                .child(
                                    div()
                                        .text_size(fs(12.))
                                        .text_color(muted)
                                        .truncate()
                                        .child(reply_text),
                                ),
                        ),
                );
            }

            let trimmed = msg.text.trim();
            if trimmed == "[Tin nhắn đã thu hồi]"
                || trimmed == "[Đã thu hồi]"
                || (msg.is_outgoing && trimmed.starts_with("[Đã thu hồi]"))
            {
                body = body.child(div().text_color(muted).child("Message recalled"));
            } else if let Some(attachment_kind) = messages::classify_attachment(msg) {
                let file_name = crate::chat::resolve_attachment_file_name(
                    msg.link_title.as_deref(),
                    trimmed,
                    msg.link_url.as_deref().unwrap_or_default(),
                );
                match attachment_kind {
                    messages::AttachmentKind::Voice => {
                        let duration = messages::voice_duration_secs(msg).unwrap_or(0);
                        let url = msg.link_url.clone().unwrap_or_default();
                        let file_name_for_voice = file_name.clone();
                        let msg_id = msg.id.clone();
                        body = body.child(
                            Button::new(ElementId::Name(format!("voice-{}", message_id).into()))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Play)
                                .label(format!("voice {}", format_duration(duration)))
                                .on_click(move |_, _, cx| {
                                    let _ = ZaloGpuiApp::send_cmd(WorkerCmd::PlayVoice {
                                        url: url.clone(),
                                        file_name: file_name_for_voice.clone(),
                                        msg_id: msg_id.clone(),
                                    });
                                    cx.stop_propagation();
                                }),
                        );
                    }
                    messages::AttachmentKind::Image => {
                        if let Some((key, _)) = photo_request(msg) {
                            if let Some(image) = self.images.get(&key) {
                                body = body.child(
                                    div().overflow_hidden().rounded(px(4.)).child(
                                        img(image.clone())
                                            .w(px(280.))
                                            .max_h(px(300.))
                                            .object_fit(ObjectFit::Cover),
                                    ),
                                );
                            } else {
                                body = body
                                    .child(self.render_image_placeholder(theme, "loading image…"));
                            }
                        } else if !trimmed.is_empty() {
                            body = body.child(self.highlighted_text(trimmed, theme, search_query, visual.bytes.clone(), visual.cursor_char, visual.flash));
                        }
                    }
                    kind => {
                        let open_name = file_name.clone();
                        let icon = match kind {
                            messages::AttachmentKind::Video => IconName::Play,
                            messages::AttachmentKind::Pdf => IconName::FileText,
                            messages::AttachmentKind::Word => IconName::FileText,
                            messages::AttachmentKind::Excel => IconName::FileSpreadsheet,
                            messages::AttachmentKind::PowerPoint => IconName::Presentation,
                            messages::AttachmentKind::Archive => IconName::FileArchive,
                            messages::AttachmentKind::Text => IconName::FileText,
                            _ => IconName::File,
                        };
                        let title = if file_name.trim().is_empty() {
                            match kind {
                                messages::AttachmentKind::Video => "Video".to_string(),
                                _ => "Attachment".to_string(),
                            }
                        } else {
                            file_name
                        };
                        let url = msg.link_url.clone().unwrap_or_default();
                        let can_open = url.starts_with("http://") || url.starts_with("https://");
                        let download_dir = self.settings.download_dir.clone();
                        body = body.child(
                            h_flex()
                                .id(ElementId::Name(format!("file-{}", message_id).into()))
                                .gap_2()
                                .items_center()
                                .when(can_open, |this| {
                                    this.cursor_pointer().on_click(move |_, _, cx| {
                                        let _ = ZaloGpuiApp::send_cmd(
                                            WorkerCmd::OpenAttachmentFile {
                                                url: url.clone(),
                                                file_name: open_name.clone(),
                                                download_dir: download_dir.clone(),
                                            },
                                        );
                                        cx.stop_propagation();
                                    })
                                })
                                .child(Icon::new(icon).small().text_color(muted))
                                .child(
                                    div()
                                        .text_color(text_color)
                                        .truncate()
                                        .max_w(px(360.))
                                        .child(title),
                                ),
                        );
                    }
                }
                let caption = if messages::is_zalo_file_or_video_message(msg) {
                    trimmed
                } else {
                    ""
                };
                if !caption.is_empty()
                    && caption != "[Hình ảnh]"
                    && caption != "[Video]"
                    && caption != "[Tập tin]"
                    && !caption.starts_with("[Tập tin] ")
                    && !caption.starts_with("[Video] ")
                {
                    body = body.child(self.highlighted_text(caption, theme, search_query, visual.bytes.clone(), visual.cursor_char, visual.flash));
                }
            } else if messages::is_zalo_photo_message(msg) {
                if let Some((key, _)) = photo_request(msg) {
                    if let Some(image) = self.images.get(&key) {
                        body = body.child(
                            div().overflow_hidden().rounded(px(4.)).child(
                                img(image.clone())
                                    .w(px(280.))
                                    .max_h(px(320.))
                                    .object_fit(ObjectFit::Cover),
                            ),
                        );
                    } else {
                        body = body.child(self.render_image_placeholder(theme, "loading image…"));
                    }
                }
                if !trimmed.is_empty()
                    && trimmed != "[Hình ảnh]"
                    && !trimmed.starts_with("[Hình ảnh] ")
                {
                    body = body.child(self.highlighted_text(trimmed, theme, search_query, visual.bytes.clone(), visual.cursor_char, visual.flash));
                }
            } else if let Some(location) = msg.resolved_location() {
                body = body.child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(Icon::new(IconName::MapPin).xsmall().text_color(muted))
                        .child(div().child(location.summary_text())),
                );
            } else {
                let shown = crate::chat::text_emoticons_to_emoji(trimmed).into_owned();
                if !shown.trim().is_empty() {
                    body = body.child(self.highlighted_text(&shown, theme, search_query, visual.bytes.clone(), visual.cursor_char, visual.flash));
                }
                if let Some(link_title) = msg
                    .link_title
                    .clone()
                    .filter(|t| !t.trim().is_empty() && t != trimmed)
                {
                    let link_url = msg.link_url.clone().unwrap_or_default();
                    if link_url.starts_with("http://") || link_url.starts_with("https://") {
                        body = body.child(
                            h_flex()
                                .id(ElementId::Name(format!("link-{}", message_id).into()))
                                .gap_1()
                                .items_center()
                                .cursor_pointer()
                                .on_click(move |_, _, cx| {
                                    cx.open_url(&link_url);
                                    cx.stop_propagation();
                                })
                                .child(Icon::new(IconName::ExternalLink).xsmall().text_color(muted))
                                .child(
                                    div()
                                        .text_size(fs(12.))
                                        .text_color(muted)
                                        .truncate()
                                        .max_w(px(340.))
                                        .child(link_title),
                                ),
                        );
                    }
                }
            }

            if !msg.reaction_summaries.is_empty() {
                let mut reactions = h_flex().flex_wrap().gap_1p5().pt_1();
                for summary in msg.reaction_summaries.iter().filter(|s| s.count > 0) {
                    reactions = reactions.child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded(px(4.))
                            .bg(chip_bg(theme))
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(bright)
                            .child(format!("{} {}", summary.emoji, summary.count)),
                    );
                }
                body = body.child(reactions);
            }
        }

        let is_prompt_target = self
            .reaction_prompt
            .as_ref()
            .is_some_and(|m| message_key(m) == message_id);
        let reaction_panel = if is_prompt_target {
            Some(self.render_reaction_panel(theme, &cx.weak_entity()))
        } else {
            None
        };

        h_flex()
            .id(ElementId::Name(format!("msg-row-{}", message_id).into()))
            .relative()
            .w_full()
            .flex_none()
            .group(group_name)
            .items_start()
            .gap_3p5()
            .pl_3p5()
            .pr_4()
            .py_1p5()
            .border_l_2()
            .border_color(if unread {
                theme.ring
            } else {
                theme.border.opacity(0.0)
            })
            // Cursor and unread must stay distinguishable in all four combos:
            // list_active (#2f343e) vs the unread tint were near-identical.
            .bg(if cursor && unread {
                theme
                    .ring
                    .opacity(if theme.is_dark() { 0.22 } else { 0.15 })
            } else if cursor {
                chip_bg(theme)
            } else if visual.in_range {
                theme.ring.opacity(if theme.is_dark() { 0.14 } else { 0.10 })
            } else if unread {
                theme
                    .ring
                    .opacity(if theme.is_dark() { 0.08 } else { 0.05 })
            } else {
                theme.ring.opacity(0.0)
            })
            .on_click(cx.listener(move |this, event, window, cx| {
                if is_double_click(event) {
                    this.set_reply_target(msg_for_click.clone(), window, cx);
                } else {
                    this.focus_message(&msg_for_click, window, cx);
                }
            }))
            .child(
                div()
                    .w(px(58.))
                    .flex_none()
                    .truncate()
                    .font_family(mono.clone())
                    .text_size(fs(13.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(sender_tint)
                    .child(sender_label),
            )
            .child(body)
            .child(meta_col)
            .child(actions)
            .when_some(reaction_panel, |this, panel| this.child(deferred(panel)))
            .into_any_element()
    }

    /// Floating reaction picker anchored over the prompt target's row, near its
    /// hover react button. Navigation-first: `hjkl`/arrows move, `↵` picks.
    fn render_reaction_panel(
        &self,
        theme: &gpui_kit::component::Theme,
        owner: &gpui_kit::WeakEntity<ZaloGpuiApp>,
    ) -> AnyElement {
        let Some(prompt_msg) = self.reaction_prompt.as_ref() else {
            return div().into_any_element();
        };
        let mine = message_user_reaction(prompt_msg, &self.user_uin);
        let mut chips = h_flex().items_center().gap_1();
        for (index, emoji) in REACTION_CHOICES.iter().enumerate() {
            let selected = index == self.reaction_prompt_index;
            let is_mine = mine.as_deref() == Some(*emoji);
            chips = chips.child(
                h_flex()
                    .id(ElementId::Name(format!("react-panel-chip-{index}").into()))
                    .w(px(38.))
                    .h(px(36.))
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.list_hover))
                    // Not palette_sel_bg: it equals chip_bg in dark theme, so the
                    // active chip would be indistinguishable from the others.
                    .when(selected, |s| {
                        s.bg(theme.ring).border_2().border_color(bright_fg(theme))
                    })
                    .when(!selected, |s| s.bg(chip_bg(theme)))
                    .when(is_mine && !selected, |s| s.border_1().border_color(theme.ring))
                    .text_size(fs(13.))
                    .on_click({
                        let owner = owner.clone();
                        move |_, _, cx| {
                            let _ = owner.update(cx, |app, cx| {
                                app.apply_reaction_prompt_index(index, cx);
                            });
                        }
                    })
                    .child(*emoji),
            );
        }
        let remove_selected = self.reaction_prompt_index == REACTION_CHOICES.len();
        chips = chips.child(
            h_flex()
                .id("react-panel-remove")
                .w(px(38.))
                .h(px(36.))
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|s| s.bg(theme.list_hover))
                .when(remove_selected, |s| {
                    s.bg(theme.ring).border_2().border_color(bright_fg(theme))
                })
                .when(!remove_selected, |s| s.bg(chip_bg(theme)))
                .on_click({
                    let owner = owner.clone();
                    move |_, _, cx| {
                        let _ = owner.update(cx, |app, cx| {
                            app.apply_reaction_prompt_index(REACTION_CHOICES.len(), cx);
                        });
                    }
                })
                .child(Icon::new(IconName::X).small().text_color(theme.muted_foreground)),
        );
        v_flex()
            .absolute()
            .top(px(26.))
            .right(px(10.))
            .gap_1()
            .p_1p5()
            .rounded(px(8.))
            .bg(theme.popover)
            .border_1()
            .border_color(strong_border(theme))
            .font_family(theme.mono_font_family.clone())
            .child(chips)
            .child(
                div()
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child("hjkl move · ↵ react · esc"),
            )
            .into_any_element()
    }

    fn render_image_placeholder(
        &self,
        theme: &gpui_kit::component::Theme,
        label: &str,
    ) -> AnyElement {
        h_flex()
            .items_center()
            .gap_2()
            .py_1()
            .child(
                Icon::new(IconName::Image)
                    .small()
                    .text_color(theme.muted_foreground),
            )
            .child(
                div()
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child(label.to_string()),
            )
            .into_any_element()
    }

    fn render_help_comment(&self, theme: &gpui_kit::component::Theme) -> AnyElement {
        let hint = if self.message_search_open {
            "Type to search, ↑↓ match, enter search, esc cancel"
        } else if self.visual_anchor.is_some() {
            "Visual: hjkl extend, y copy, o swap, v/esc exit"
        } else if !self.composer_text.trim().is_empty() {
            "Press i to edit the draft, r to reply to the selected line"
        } else {
            "Press i to write, r to reply to the selected line"
        };
        h_flex()
            .w_full()
            .flex_none()
            .items_center()
            .pl_3p5()
            .pr_4()
            .py_1p5()
            .font_family(theme.mono_font_family.clone())
            .text_size(fs(13.))
            .text_color(theme.muted_foreground)
            .child(format!("// {hint}"))
            .into_any_element()
    }

    fn render_composer(
        &self,
        window: &Window,
        thread: &Thread,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let mono = theme.mono_font_family.clone();
        let mode = self.current_mode(window, cx);
        let show_composer = mode == Mode::Insert || self.composer_has_focus;
        if !show_composer {
            return div().into_any_element();
        }

        let mut composer = v_flex()
            .relative()
            .w_full()
            .flex_none()
            .px_3p5()
            .py_2()
            .bg(theme.title_bar)
            .border_t_1()
            .border_b_1()
            .border_color(theme.border)
            .font_family(mono.clone())
            .text_size(fs(13.));

        if let Some(reply) = self.reply_target.clone() {
            let (sender_name, sender_key) = resolve_sender(thread, &reply);
            let text = format!("replying to {sender_name}");
            composer = composer.child(
                div()
                    .pb_1()
                    .text_size(fs(13.))
                    .text_color(sender_color(&theme, &sender_key, reply.is_outgoing))
                    .child(text),
            );
        }

        if !self.pending_attachments.is_empty() {
            let mut chips = h_flex().flex_wrap().gap_2().pb_1();
            for (index, path) in self.pending_attachments.iter().enumerate() {
                let file_name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("file")
                    .to_string();
                let token_label = self
                    .pending_attachment_tokens
                    .get(index)
                    .cloned()
                    .unwrap_or_default();
                let number = token_label
                    .strip_prefix('#')
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(index + 1);
                let color = attachment_color(&theme, number.saturating_sub(1));
                chips = chips.child(
                    h_flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py_0p5()
                        .rounded(px(4.))
                        .bg(color.opacity(0.16))
                        .border_1()
                        .border_color(color.opacity(0.5))
                        .when(!token_label.is_empty(), |this| {
                            this.child(
                                div()
                                    .text_size(fs(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(color)
                                    .child(token_label),
                            )
                        })
                        .child(
                            div()
                                .text_size(fs(12.))
                                .text_color(bright_fg(&theme))
                                .max_w(px(220.))
                                .truncate()
                                .child(file_name),
                        )
                        .child(
                            Button::new(ElementId::Name(
                                format!("remove-attachment-{}", index).into(),
                            ))
                            .ghost()
                            .xsmall()
                            .icon(IconName::X)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_pending_attachment(index, cx);
                            })),
                        ),
                );
            }
            composer = composer.child(chips);
        }

        // Mouse entry point to the presets folder (files in `presets/`).
        composer = composer.child(
            h_flex().pb_1().child(
                Button::new("open-presets")
                    .ghost()
                    .xsmall()
                    .icon(IconName::FileText)
                    .label("Presets")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_presets_folder(false, window, cx)
                    })),
            ),
        );

        let paste_owner = cx.weak_entity();
        composer = composer.child(
            Textarea::new(&self.composer_input)
                .appearance(false)
                .font_family(mono.clone())
                .text_size(fs(13.))
                .text_color(bright_fg(&theme))
                .flex_1()
                .min_w_0()
                .max_h(TEXTAREA_MAX_H)
                .on_paste(move |item, _window, cx| {
                    let mut paths = Vec::new();
                    let mut has_text = false;
                    for entry in item.entries() {
                        match entry {
                            gpui_kit::ClipboardEntry::ExternalPaths(ext) => {
                                paths.extend(ext.paths().iter().cloned());
                            }
                            gpui_kit::ClipboardEntry::Image(_) => {
                                if let Some((path, _, _, _)) =
                                    crate::gui::messages::read_clipboard_image_to_png()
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
                    if paths.is_empty() && !has_text {
                        if let Some((path, _, _, _)) =
                            crate::gui::messages::read_clipboard_image_to_png()
                        {
                            paths.push(path);
                        }
                    }
                    if paths.is_empty() {
                        return false;
                    }
                    let _ = paste_owner.update(cx, |app, cx| {
                        app.queue_attachment_paths(paths, cx);
                        app.ensure_attachment_labels();
                    });
                    true
                }),
        );

        if let Some(prefix) = emoji_token_prefix(&self.composer_text) {
            let matches = emoji_completions(&prefix);
            if !matches.is_empty() {
                let mut text = matches
                    .iter()
                    .map(|(code, glyph)| format!(":{code}: {glyph}"))
                    .collect::<Vec<_>>()
                    .join("  ");
                text.push_str("   tab to accept");
                composer = composer.child(
                    h_flex().pt_1().child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded(px(4.))
                            .bg(chip_bg(&theme))
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(bright_fg(&theme))
                            .child(text),
                    ),
                );
            }
        }

        let preset_token = {
            let state = self.composer_input.read(cx);
            super::super::preset_token_at_cursor(&state.value().to_string(), state.cursor())
        };
        if let Some((prefix, _token_start)) = preset_token {
            let matches = super::super::preset_matches(&self.merged_presets(), &prefix);
            if !matches.is_empty() {
                let selected = self.preset_popup_selected_index(&prefix, matches.len());
                let mut popup = v_flex()
                    .id("preset-popup")
                    .w_full()
                    .max_h(px(200.))
                    .overflow_y_scroll()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(strong_border(&theme))
                    .bg(theme.popover)
                    .py_1();
                for (index, preset) in matches.iter().take(8).enumerate() {
                    let is_selected = index == selected;
                    let name = preset.name.clone();
                    popup = popup.child(
                        h_flex()
                            .id(ElementId::Name(format!("preset-row-{index}").into()))
                            .w_full()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .py_0p5()
                            .cursor_pointer()
                            .when(is_selected, |this| this.bg(palette_sel_bg(&theme)))
                            .when(!is_selected, |this| this.hover(|s| s.bg(theme.list_hover)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let (value, cursor) = {
                                    let state = this.composer_input.read(cx);
                                    (state.value().to_string(), state.cursor())
                                };
                                if let Some((live_prefix, live_start)) =
                                    super::super::preset_token_at_cursor(&value, cursor)
                                {
                                    let picked = super::super::preset_matches(
                                        &this.merged_presets(),
                                        &live_prefix,
                                    )
                                    .into_iter()
                                    .find(|p| p.name == name);
                                    if let Some(picked) = picked {
                                        this.complete_preset_token(picked, live_start, cursor, window, cx);
                                    }
                                }
                            }))
                            .child(
                                div()
                                    .flex_none()
                                    .font_family(mono.clone())
                                    .text_size(fs(12.))
                                    .font_weight(if is_selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_selected {
                                        bright_fg(&theme)
                                    } else {
                                        theme.muted_foreground
                                    })
                                    .child(format!("@{}", preset.name)),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .font_family(mono.clone())
                                    .text_size(fs(12.))
                                    .text_color(theme.muted_foreground)
                                    .child(preset.kind().to_string()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(mono.clone())
                                    .text_size(fs(12.))
                                    .text_color(theme.muted_foreground)
                                    .child(preset.hint()),
                            ),
                    );
                }
                popup = popup.child(
                    div()
                        .px_2()
                        .pt_1()
                        .font_family(mono.clone())
                        .text_size(fs(12.))
                        .text_color(theme.muted_foreground)
                        .child("↑↓ / ctrl-n/p move · tab insert"),
                );
                composer = composer.child(h_flex().pt_1().w_full().child(popup));
            }
        }

        composer.into_any_element()
    }

    pub(super) fn render_info_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let Some(idx) = self.selected_thread_index() else {
            return div().into_any_element();
        };
        let thread = &self.threads[idx];
        let pinned = self.thread_is_pinned(thread);
        let later = self.thread_is_later(thread);
        let muted = self.thread_is_muted(thread);
        let unread = thread.unread.has_badge();
        let can_friend = Self::can_manage_friendship(thread);
        let friend_status = if can_friend {
            self.friend_status.get(&thread.id).copied()
        } else {
            None
        };
        let member_count = thread
            .presentation
            .member_count
            .map(|n| n as usize)
            .unwrap_or(thread.presentation.members.len());
        let info_row = |label: &str, value: String| {
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_3()
                .py_1p5()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .text_size(fs(12.))
                        .text_color(theme.muted_foreground)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(fs(12.))
                        .text_color(theme.foreground)
                        .truncate()
                        .max_w(px(120.))
                        .child(value),
                )
                .into_any_element()
        };
        let mut friend_action_elements: Vec<AnyElement> = Vec::new();
        if can_friend {
            use crate::chat::{FriendRequestAction, FriendshipStatus};
            let push_action = |id: &'static str,
                                   icon: IconName,
                                   label: &'static str,
                                   action: FriendRequestAction,
                                   elements: &mut Vec<AnyElement>| {
                elements.push(
                    info_action(theme, id, icon, label, "")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.friend_request_selected(action, cx)
                        }))
                        .into_any_element(),
                );
            };
            match friend_status {
                Some(FriendshipStatus::Stranger) => push_action(
                    "info-friend-send",
                    IconName::Mail,
                    "Send friend request",
                    FriendRequestAction::Send,
                    &mut friend_action_elements,
                ),
                Some(FriendshipStatus::IncomingPending) => {
                    push_action(
                        "info-friend-accept",
                        IconName::Check,
                        "Accept friend request",
                        FriendRequestAction::Accept,
                        &mut friend_action_elements,
                    );
                    push_action(
                        "info-friend-reject",
                        IconName::X,
                        "Reject friend request",
                        FriendRequestAction::Reject,
                        &mut friend_action_elements,
                    );
                }
                Some(FriendshipStatus::OutgoingPending) => push_action(
                    "info-friend-undo",
                    IconName::X,
                    "Cancel sent friend request",
                    FriendRequestAction::Undo,
                    &mut friend_action_elements,
                ),
                _ => {
                    let user_id = thread.id.clone();
                    friend_action_elements.push(
                        info_action(
                            theme,
                            "info-friend-check",
                            IconName::RefreshCw,
                            "Check friendship status",
                            "",
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.check_friendship(&user_id, cx)
                        }))
                        .into_any_element(),
                    );
                }
            }
        }
        v_flex()
            .id("info-panel")
            .w(px(236.))
            .flex_none()
            .h_full()
            .bg(theme.sidebar)
            .font_family(mono.clone())
            .border_l_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .w_full()
                    .h(px(40.))
                    .px_3p5()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("INFO"),
                    )
                    .child(
                        Button::new("close-info")
                            .ghost()
                            .xsmall()
                            .icon(IconName::X)
                            .tooltip("Close (⌘I)")
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_info(cx))),
                    ),
            )
            .child(
                v_flex()
                    .id("info-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_3p5()
                    .gap_3()
                    .child(
                        v_flex()
                            .w_full()
                            .gap_1()
                            .pb_2()
                            .child(
                                div()
                                    .text_size(fs(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(bright_fg(theme))
                                    .child(thread_display_name(thread.is_group, &thread.name)),
                            )
                            .child(
                                div()
                                    .text_size(fs(12.))
                                    .text_color(theme.muted_foreground)
                                    .truncate()
                                    .child(thread.id.clone()),
                            ),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .when(thread.is_group, |this| {
                                this.child(info_row("Members", member_count.to_string()))
                            })
                            .child(info_row("Messages", thread.messages.len().to_string()))
                            .child(info_row(
                                "Status",
                                if unread {
                                    "Unread".into()
                                } else {
                                    "Read".into()
                                },
                            ))
                            .child(info_row(
                                "Pinned",
                                if pinned { "Yes".into() } else { "No".into() },
                            ))
                            .child(info_row(
                                "Later",
                                if later { "Saved".into() } else { "No".into() },
                            ))
                            .child(info_row(
                                "Notifications",
                                if muted { "Muted".into() } else { "On".into() },
                            ))
                            .when(can_friend, |this| {
                                this.child(info_row(
                                    "Friendship",
                                    match friend_status {
                                        Some(status) => {
                                            super::super::friendship_status_label(status).into()
                                        }
                                        None => "Unknown".into(),
                                    },
                                ))
                            }),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .gap_0p5()
                            .pt_1()
                            .border_t_1()
                            .border_color(theme.border)
                            .child(
                                info_action(theme, "info-mark-unread", IconName::Mail, "Mark unread", "u")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.mark_selected_unread(cx)),
                                    ),
                            )
                            .child(
                                info_action(theme, "info-mark-read", IconName::Check, "Mark read", "")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.mark_selected_read(cx)),
                                    ),
                            )
                            .child(
                                info_action(
                                    theme,
                                    "info-pin",
                                    IconName::Pin,
                                    if pinned { "Unpin" } else { "Pin conversation" },
                                    "",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_selected_pin(cx))),
                            )
                            .child(
                                info_action(
                                    theme,
                                    "info-later",
                                    IconName::Clock,
                                    if later { "Remove from later" } else { "Save for later" },
                                    "s",
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.defer_selected_thread(window, cx)
                                })),
                            )
                            .child(
                                info_action(
                                    theme,
                                    "info-mute",
                                    if muted { IconName::Bell } else { IconName::BellOff },
                                    if muted { "Unmute" } else { "Mute" },
                                    "",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_selected_mute(cx))),
                            )
                            .children(friend_action_elements),
                    ),
            )
            .into_any_element()
    }
}
