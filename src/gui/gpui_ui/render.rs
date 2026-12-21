mod chat;
mod overlays;

use std::sync::{Arc, OnceLock};

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::h_flex;
use gpui_kit::component::input::Input;
use gpui_kit::component::v_flex;
use gpui_kit::component::{ActiveTheme, Sizable as _, TitleBar};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, img, px, AnimationExt as _, AnyElement, Context, ElementId, Focusable as _,
    FontWeight, Image as GpuiImage, ImageFormat, IntoElement, ObjectFit, SpringAnimation,
    SpringConfig, Window,
};

use super::super::messages;
use super::theme::{bright_fg, fs, palette_sel_bg, sender_color, strong_border};
use super::{
    thread_display_name, FocusTarget, LoginTab, Mode, Overlay, QrState, ZaloGpuiApp, APP_NAME,
};
use crate::chat::ChatMessage;

pub(super) fn app_icon() -> Arc<GpuiImage> {
    static ICON: OnceLock<Arc<GpuiImage>> = OnceLock::new();
    ICON.get_or_init(|| {
        Arc::new(GpuiImage::from_bytes(
            ImageFormat::Png,
            include_bytes!("../../assets/app_icon.png").to_vec(),
        ))
    })
    .clone()
}

pub(super) fn sticker_request(msg: &ChatMessage) -> Option<(String, String)> {
    let (sid, cid) = messages::is_sticker_message(msg)?;
    let key = msg
        .sticker_cache_key()
        .unwrap_or_else(|| format!("stk_{cid}_{sid}"));
    let url = msg.sticker_image_url()?;
    Some((key, url))
}

pub(super) fn photo_request(msg: &ChatMessage) -> Option<(String, String)> {
    let url = messages::photo_primary_url(msg)?;
    if url.starts_with("backup-media:") || url.trim().is_empty() {
        return None;
    }
    let key = super::super::thumb_cache_key(url);
    Some((key, url.to_string()))
}

fn direct_avatar_request(url: Option<&str>) -> Option<(String, String)> {
    let url = url.map(str::trim).filter(|u| !u.is_empty())?;
    let key = super::super::avatar_cache_key(url)?;
    Some((key, url.to_string()))
}

const TREE_SECTION_LIMITS: [usize; 4] = [16, 10, 10, 20];

impl ZaloGpuiApp {
    /// Capped tree buckets (shown indices + full counts) to keep rendering/avatar
    /// fetching bounded on large accounts; the palette still searches every thread.
    fn tree_buckets(&self) -> ([Vec<usize>; 4], [usize; 4]) {
        let mut all: [Vec<usize>; 4] = Default::default();
        for idx in self.visible_thread_indices() {
            let thread = &self.threads[idx];
            let section = super::tree_section_index(
                thread.unread.has_badge(),
                self.thread_is_pinned(thread),
                self.thread_is_later(thread),
            );
            all[section].push(idx);
        }
        let mut shown: [Vec<usize>; 4] = Default::default();
        let mut totals = [0usize; 4];
        for section in 0..4 {
            totals[section] = all[section].len();
            if self.tree_collapsed[section] {
                continue;
            }
            shown[section] = all[section]
                .iter()
                .take(TREE_SECTION_LIMITS[section])
                .copied()
                .collect();
        }
        (shown, totals)
    }
}

impl ZaloGpuiApp {
    pub(super) fn prepare_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_active = window.is_window_active();
        if !self.notification_response_registered {
            self.notification_response_registered = true;
            let weak = cx.weak_entity();
            cx.on_system_notification_response(move |response, app| {
                let _ = weak.update(app, |this, cx| {
                    if let Some(route) = this.notification_routes.remove(response.tag.as_ref()) {
                        this.pending_notification_route = Some(route);
                        cx.notify();
                    }
                });
            });
        }
        if let Some((thread_id, key)) = self.pending_notification_route.take() {
            window.activate_window();
            if let Some(idx) = self.threads.iter().position(|t| t.id == thread_id) {
                if self.selected_thread_id.as_deref() != Some(thread_id.as_str()) {
                    self.select_thread(idx, window, cx, FocusTarget::Keep, false);
                }
                let target = if key.is_empty() {
                    self.threads[idx].messages.len().checked_sub(1)
                } else {
                    self.threads[idx]
                        .messages
                        .iter()
                        .position(|m| super::message_key(m) == key)
                };
                if let Some(target) = target {
                    self.cursor_message_id =
                        Some(super::message_key(&self.threads[idx].messages[target]));
                    self.scroll_to_message_child(idx, target, window, cx);
                }
            }
        }
        if let Some(thread_id) = self.pending_open_thread.take() {
            let focus = self.pending_open_focus;
            self.pending_open_focus = FocusTarget::Keep;
            if let Some(idx) = self.threads.iter().position(|t| t.id == thread_id) {
                self.select_thread(idx, window, cx, focus, false);
            }
        }
        if self.pending_composer_sync {
            self.pending_composer_sync = false;
            let text = self.composer_text.clone();
            self.composer_input.update(cx, |state, cx| {
                state.set_value(text, window, cx);
            });
        }
        if self.pending_attachment_tokens.len() != self.pending_attachments.len()
            || self.pending_attachment_tokens.iter().any(|t| t.is_empty())
        {
            self.ensure_attachment_labels();
        }
        if self.pending_focus_composer {
            self.pending_focus_composer = false;
            if self.is_logged_in {
                self.focus_composer_input(window, cx);
            }
        }
        if self.initial_focus_pending {
            self.initial_focus_pending = false;
            if self.is_logged_in {
                self.chat_focus.focus(window, cx);
            } else {
                self.root_focus.focus(window, cx);
            }
        }
        if self.frame_tick.is_multiple_of(15) {
            let next = super::current_input_source_name();
            if next != self.input_source {
                self.input_source = next;
            }
        }
        self.frame_tick = self.frame_tick.wrapping_add(1);
        self.chat_has_focus = self.chat_focus.is_focused(window);
        self.composer_has_focus = self
            .composer_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        if !self.composer_has_focus {
            self.composer_vim.set_insert();
            self.pending_double_esc = false;
        }
        self.sync_input_language(
            self.composer_has_focus
                && self.composer_vim.mode() == super::vim::VimMode::Insert
                && window.is_window_active(),
        );
        self.advance_smooth_scroll(window);
        self.advance_copy_flash(window);
        self.sync_smooth_caret(window, cx);

        let total_unread: usize = self
            .threads
            .iter()
            .filter(|t| !t.presentation.hidden && !self.thread_is_muted(t))
            .map(|t| {
                if t.unread.marked_unread {
                    t.unread.count().max(1)
                } else {
                    t.unread.count()
                }
            })
            .sum();
        let title = if total_unread > 0 {
            format!("({total_unread}) {APP_NAME}")
        } else {
            APP_NAME.to_string()
        };
        if self.last_window_title != title {
            window.set_window_title(&title);
            self.last_window_title = title;
        }

        self.prime_images();
    }

    fn prime_images(&mut self) {
        let mut requests: Vec<(String, String)> = Vec::new();
        for idx in self.inbox_queue_indices().into_iter().take(8) {
            if let Some(req) = direct_avatar_request(self.threads[idx].avatar.as_deref()) {
                requests.push(req);
            }
        }
        let (tree_rows, _) = self.tree_buckets();
        for bucket in tree_rows {
            for idx in bucket {
                if let Some(req) = direct_avatar_request(self.threads[idx].avatar.as_deref()) {
                    requests.push(req);
                }
            }
        }
        if self.overlay == Overlay::Palette {
            for item in self.palette_items() {
                if let Some(req) = direct_avatar_request(item.avatar_url.as_deref()) {
                    requests.push(req);
                }
            }
        }
        if let Some(idx) = self.selected_thread_index() {
            let thread = &self.threads[idx];
            if let Some(req) = direct_avatar_request(thread.avatar.as_deref()) {
                requests.push(req);
            }
            let (start, end) = self.rendered_message_range(thread);
            for msg in thread.messages[start..end].iter() {
                if let Some(req) = sticker_request(msg) {
                    requests.push(req);
                } else if let Some(req) = photo_request(msg) {
                    requests.push(req);
                }
            }
        }
        for (key, url) in requests {
            self.ensure_image(key, url);
        }
    }

    pub(super) fn avatar_image_for_url(&self, url: Option<&str>) -> Option<Arc<GpuiImage>> {
        let url = url.map(str::trim).filter(|u| !u.is_empty())?;
        let key = super::super::avatar_cache_key(url)?;
        self.images.get(&key).cloned()
    }

    pub(super) fn render_avatar(
        &self,
        theme: &gpui_kit::component::Theme,
        url: Option<&str>,
        label: &str,
        color: gpui_kit::Hsla,
        size: f32,
    ) -> AnyElement {
        self.render_avatar_shaped(theme, url, label, color, size, size / 2.)
    }

    pub(super) fn render_avatar_shaped(
        &self,
        theme: &gpui_kit::component::Theme,
        url: Option<&str>,
        label: &str,
        color: gpui_kit::Hsla,
        size: f32,
        radius: f32,
    ) -> AnyElement {
        let size_px = px(size);
        if let Some(image) = self.avatar_image_for_url(url) {
            return div()
                .size(size_px)
                .flex_none()
                .overflow_hidden()
                .rounded(px(radius))
                .child(img(image).size(size_px).object_fit(ObjectFit::Cover))
                .into_any_element();
        }
        let initial = label
            .trim()
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string());
        h_flex()
            .size(size_px)
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(radius))
            .bg(super::theme::chip_bg(theme))
            .child(
                div()
                    .text_size(px(size * 0.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(initial),
            )
            .into_any_element()
    }

    fn render_titlebar(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let queue = self.inbox_queue_indices();
        let shown = 4usize;
        let mut row = h_flex()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .items_center()
            .gap_2()
            .font_family(mono.clone())
            .text_size(fs(12.))
            .child(
                div()
                    .flex_none()
                    .text_size(fs(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(bright_fg(theme))
                    .child(APP_NAME),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(1.))
                    .h(px(14.))
                    .bg(strong_border(theme).opacity(0.5)),
            );
        if queue.is_empty() {
            row = row.child(
                h_flex()
                    .flex_none()
                    .items_center()
                    .gap_1p5()
                    .text_color(theme.muted_foreground)
                    .child("inbox 0")
                    .child("clear"),
            );
        } else {
            row = row.child(
                h_flex()
                    .flex_none()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .flex_none()
                            .size(px(6.))
                            .rounded(px(999.))
                            .bg(theme.danger),
                    )
                    .child(div().text_color(theme.foreground).child("inbox"))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.danger)
                            .child(queue.len().to_string()),
                    ),
            );
            for &idx in queue.iter().take(shown) {
                let thread = &self.threads[idx];
                let selected = self.selected_thread_id.as_deref() == Some(thread.id.as_str());
                let count = thread.unread.badge(thread.is_group).unwrap_or_default();
                let label = thread_display_name(thread.is_group, &thread.name);
                let thread_id = thread.id.clone();
                let thread_avatar = thread.avatar.clone();
                let thread_name = thread.name.clone();
                let thread_tint = sender_color(theme, &thread.id, false);
                row = row.child(
                    h_flex()
                        .id(ElementId::Name(format!("queue-{}", thread.id).into()))
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .px_1()
                        .rounded(px(4.))
                        .when(selected, |this| this.bg(palette_sel_bg(theme)))
                        .when(!selected, |this| this.hover(|s| s.bg(theme.list_hover)))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.record_jump();
                            this.select_thread_by_id(
                                &thread_id,
                                window,
                                cx,
                                FocusTarget::Chat,
                                false,
                            );
                        }))
                        .child(self.render_avatar(
                            theme,
                            thread_avatar.as_deref(),
                            &thread_name,
                            thread_tint,
                            16.,
                        ))
                        .child(
                            div()
                                .max_w(px(120.))
                                .truncate()
                                .text_color(if selected {
                                    bright_fg(theme)
                                } else {
                                    theme.foreground
                                })
                                .child(label),
                        )
                        .when(!count.is_empty(), |this| {
                            this.child(
                                div()
                                    .flex_none()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.danger)
                                    .child(count),
                            )
                        }),
                );
            }
            if queue.len() > shown {
                row = row.child(
                    div()
                        .flex_none()
                        .text_color(theme.muted_foreground)
                        .child(format!("+{} more", queue.len() - shown)),
                );
            }
        }
        TitleBar::new().child(row).into_any_element()
    }

    fn render_command_bar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let count = if self.message_search_matches.is_empty() {
            "0/0".to_string()
        } else {
            format!(
                "{}/{}",
                self.message_search_current + 1,
                self.message_search_matches.len()
            )
        };
        let mut bar = h_flex()
            .id("command-bar")
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_1()
            .px_2()
            .font_family(mono.clone())
            .text_size(fs(13.));
        if self.message_search_open {
            bar = bar
                .child(
                    div()
                        .flex_none()
                        .font_family(mono.clone())
                        .text_color(theme.ring)
                        .child("/"),
                )
                .child(
                    Input::new(&self.message_search_input)
                        .appearance(false)
                        .small()
                        .font_family(mono.clone())
                        .text_size(fs(13.))
                        .text_color(bright_fg(theme))
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    div()
                        .flex_none()
                        .font_family(mono)
                        .text_size(fs(12.))
                        .text_color(theme.muted_foreground)
                        .child(count),
                );
        } else if self.overlay == Overlay::Palette {
            bar = bar
                .child(
                    div()
                        .flex_none()
                        .font_family(mono.clone())
                        .text_color(theme.ring)
                        .child(self.palette_prefix.to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(mono)
                        .text_color(bright_fg(theme))
                        .child(self.palette_query.clone()),
                );
        } else if !self.message_search_query.trim().is_empty() {
            bar = bar
                .child(
                    div()
                        .flex_none()
                        .font_family(mono.clone())
                        .text_color(theme.muted_foreground)
                        .child("/"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(mono.clone())
                        .text_color(theme.foreground)
                        .child(self.message_search_query.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .font_family(mono)
                        .text_size(fs(12.))
                        .text_color(theme.muted_foreground)
                        .child(count),
                );
        } else if let Some(message) = self.toast.clone() {
            let color = if self.toast_error {
                theme.danger
            } else {
                bright_fg(theme)
            };
            bar = bar.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(mono)
                    .text_color(color)
                    .child(message),
            );
        } else {
            let mode = self.current_mode(window, cx);
            let color = if mode == Mode::Normal {
                theme.muted_foreground
            } else {
                bright_fg(theme)
            };
            bar = bar.child(
                div()
                    .flex_none()
                    .font_family(mono)
                    .text_size(fs(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(format!("-- {} --", mode.label())),
            );
        }
        bar.into_any_element()
    }

    fn render_status_bar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let command_bar = self.render_command_bar(window, cx);
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let error_text = if self.status_msg.starts_with('⚠')
            || self.status_msg.contains("failed")
            || self.status_msg.starts_with("Error")
            || self.status_msg.contains("Could not")
        {
            Some(self.status_msg.clone())
        } else {
            None
        };
        let conversation = self.selected_thread_index().map(|idx| {
            let thread = &self.threads[idx];
            let meta = if thread.is_group {
                let count = thread
                    .presentation
                    .member_count
                    .map(|n| n as usize)
                    .unwrap_or(thread.presentation.members.len());
                if count > 0 {
                    format!("group · {count} members")
                } else {
                    "group".to_string()
                }
            } else if self.thread_is_muted(thread) {
                "direct · muted".to_string()
            } else {
                "direct".to_string()
            };
            let mut meta = meta;
            if thread.unread.has_badge() {
                meta.push_str(&format!(" · {} unread", thread.unread.count().max(1)));
            }
            (thread_display_name(thread.is_group, &thread.name), meta)
        });
        let has_conversation = conversation.is_some();
        let user_label = if self.user_name.trim().is_empty() {
            "Account".to_string()
        } else {
            self.user_name.clone()
        };
        h_flex()
            .id("status-bar")
            .w_full()
            .flex_none()
            .h(px(30.))
            .items_center()
            .bg(theme.title_bar)
            .border_t_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .overflow_hidden()
                    .when_some(conversation, |this, (title, meta)| {
                        this.child(
                            div()
                                .flex_none()
                                .max_w(px(260.))
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(bright_fg(theme))
                                .child(title),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(meta),
                        )
                    })
                    .when(!has_conversation, |this| {
                        this.child(
                            div()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child("No conversation"),
                        )
                    })
                    .when(self.sync_running || self.phone_sync_running, |this| {
                        let label = if self.phone_sync_running {
                            super::phone_sync_progress_label(
                                &self.phone_sync_status,
                                self.phone_sync_progress,
                            )
                        } else {
                            let raw = self.status_msg.trim();
                            if let Some(rest) = raw.strip_prefix("Đang đồng bộ ") {
                                format!("Syncing {rest}")
                            } else if raw.is_empty() {
                                "Syncing history…".to_string()
                            } else {
                                raw.to_string()
                            }
                        };
                        this.child(
                            div()
                                .flex_none()
                                .max_w(px(360.))
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.warning)
                                .child(format!("⟳ {label}")),
                        )
                    })
                    .child(div().flex_1())
                    .when_some(error_text, |this, text| {
                        this.child(
                            div()
                                .flex_none()
                                .max_w(px(280.))
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.danger)
                                .child(text),
                        )
                    }),
            )
            .child(command_bar)
            .child(
                h_flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .pr_3p5()
                    .when_some(self.input_source.clone(), |this, label| {
                        this.child(
                            div()
                                .flex_none()
                                .max_w(px(150.))
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(label),
                        )
                    })
                    .child(
                        div()
                            .max_w(px(160.))
                            .truncate()
                            .font_family(mono)
                            .text_size(fs(12.))
                            .text_color(theme.foreground)
                            .child(user_label),
                    )
                    .child(
                        Button::new("toggle-tree")
                            .ghost()
                            .xsmall()
                            .icon(if self.tree_open {
                                IconName::PanelLeftClose
                            } else {
                                IconName::PanelLeftOpen
                            })
                            .tooltip(if self.tree_open {
                                "Hide sidebar"
                            } else {
                                "Show sidebar"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.tree_open = !this.tree_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("toggle-info-panel")
                            .ghost()
                            .xsmall()
                            .icon(if self.info_open {
                                IconName::PanelRightClose
                            } else {
                                IconName::PanelRightOpen
                            })
                            .tooltip("Toggle info panel (⌘I)")
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_info(cx))),
                    ),
            )
            .into_any_element()
    }

    fn render_empty_chat(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        v_flex()
            .flex_1()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .gap_2()
            .font_family(theme.mono_font_family.clone())
            .child(
                div()
                    .text_size(fs(13.))
                    .text_color(theme.foreground)
                    .child("Select a conversation"),
            )
            .child(
                div()
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child("space space jump to a conversation"),
            )
            .into_any_element()
    }

    fn render_workspace(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let background = cx.theme().background;
        let mut main_row = h_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(self.tree_open, |this| this.child(self.render_thread_tree(cx)))
            .child(self.render_chat(window, cx));
        if self.info_open {
            main_row = main_row.child(self.render_info_panel(cx));
        }
        let bottom_bar = self.render_status_bar(window, cx);
        h_flex()
            .size_full()
            .min_h_0()
            .bg(background)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(main_row)
                    .child(bottom_bar),
            )
            .into_any_element()
    }

    fn render_thread_tree(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let mono = theme.mono_font_family.clone();
        let (buckets, totals) = self.tree_buckets();
        let sections = [
            ("unread", theme.danger),
            ("pin", theme.ring),
            ("later", theme.warning),
            ("rest", theme.muted_foreground),
        ];
        let mut list = v_flex()
            .id("thread-tree-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_1();
        for (section_index, (label, color)) in sections.iter().enumerate() {
            let bucket = &buckets[section_index];
            let collapsed = self.tree_collapsed[section_index];
            list = list.child(
                h_flex()
                    .id(ElementId::Name(format!("tree-section-{section_index}").into()))
                    .w_full()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_0p5()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.list_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tree_collapsed[section_index] = !this.tree_collapsed[section_index];
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex_none()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child(if collapsed { "▸" } else { "▾" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(*color)
                            .child(*label),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child(totals[section_index].to_string()),
                    ),
            );
            if collapsed {
                continue;
            }
            for &idx in bucket {
                let thread = &self.threads[idx];
                let selected = self.selected_thread_id.as_deref() == Some(thread.id.as_str());
                let thread_id = thread.id.clone();
                let unread = thread.unread.badge(thread.is_group).unwrap_or_default();
                let title = thread_display_name(thread.is_group, &thread.name);
                let tint = if selected {
                    bright_fg(&theme)
                } else {
                    sender_color(&theme, &thread.id, false)
                };
                list = list.child(
                    h_flex()
                        .id(ElementId::Name(format!("tree-row-{}", thread.id).into()))
                        .w_full()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .pl(px(12.))
                        .pr(px(2.))
                        .py_0p5()
                        .cursor_pointer()
                        .when(selected, |this| this.bg(palette_sel_bg(&theme)))
                        .when(!selected, |this| this.hover(|s| s.bg(theme.list_hover)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.record_jump();
                            this.select_thread_by_id(
                                &thread_id,
                                window,
                                cx,
                                FocusTarget::Chat,
                                false,
                            );
                        }))
                        .child(self.render_avatar(
                            &theme,
                            thread.avatar.as_deref(),
                            &thread.name,
                            tint,
                            16.,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(tint)
                                .child(title),
                        )
                        .when(!unread.is_empty(), |this| {
                            this.child(
                                div()
                                    .flex_none()
                                    .font_family(mono.clone())
                                    .text_size(fs(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.danger)
                                    .child(unread),
                            )
                        }),
                );
            }
            if totals[section_index] > bucket.len() {
                list = list.child(
                    div()
                        .w_full()
                        .pl(px(18.))
                        .pr(px(8.))
                        .py_0p5()
                        .font_family(mono.clone())
                        .text_size(fs(12.))
                        .text_color(theme.muted_foreground)
                        .child(format!(
                            "… {} more",
                            totals[section_index] - bucket.len()
                        )),
                );
            }
        }
        v_flex()
            .id("thread-tree")
            .w(px(230.))
            .flex_none()
            .h_full()
            .bg(theme.sidebar)
            .font_family(mono.clone())
            .border_r_1()
            .border_color(theme.border)
            .child(list)
            .into_any_element()
    }

    fn render_login(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let mono = theme.mono_font_family.clone();
        let tab = |label: &'static str, selected: bool| {
            div()
                .pb_1()
                .border_b_1()
                .border_color(if selected {
                    theme.ring
                } else {
                    theme.border.opacity(0.0)
                })
                .font_family(mono.clone())
                .text_size(fs(13.))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected {
                    theme.foreground
                } else {
                    theme.muted_foreground
                })
                .child(label)
        };
        let tabs = h_flex()
            .gap_5()
            .border_b_1()
            .border_color(strong_border(&theme).opacity(0.5))
            .child(
                div()
                    .id("login-tab-qr")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.login_tab = LoginTab::Qr;
                        cx.notify();
                    }))
                    .child(tab("QR code", self.login_tab == LoginTab::Qr)),
            )
            .child(
                div()
                    .id("login-tab-password")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.login_tab = LoginTab::Password;
                        cx.notify();
                    }))
                    .child(tab("Phone number", self.login_tab == LoginTab::Password)),
            );
        let mut auth = v_flex().w_full().gap_4().child(tabs);
        match self.login_tab {
            LoginTab::Qr => {
                auth = auth
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("Scan the code with the Zalo app on your phone."),
                    )
                    .child(
                        v_flex()
                            .w_full()
                            .items_center()
                            .gap_3()
                            .child(
                                h_flex()
                                    .size(px(216.))
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(strong_border(&theme))
                                    .bg(theme.sidebar)
                                    .when_some(self.qr_image.clone(), |this, image| {
                                        this.child(
                                            img(image)
                                                .size(px(200.))
                                                .object_fit(ObjectFit::Contain),
                                        )
                                    })
                                    .when(self.qr_image.is_none(), |this| {
                                        this.child(
                                            div()
                                                .font_family(mono.clone())
                                                .text_size(fs(12.))
                                                .text_color(if self.qr_state == QrState::Failed {
                                                    theme.danger
                                                } else {
                                                    theme.muted_foreground
                                                })
                                                .child(match self.qr_state {
                                                    QrState::Failed => "Could not create QR code",
                                                    _ => "Generating QR code…",
                                                }),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .font_family(mono.clone())
                                    .text_size(fs(12.))
                                    .text_color(if self.qr_state == QrState::Failed {
                                        theme.danger
                                    } else if self.qr_state == QrState::Scanned {
                                        theme.success
                                    } else {
                                        theme.muted_foreground
                                    })
                                    .child(self.login_status.clone()),
                            )
                            .when(!self.qr_scanned_name.is_empty(), |this| {
                                this.child(
                                    div()
                                        .font_family(mono.clone())
                                        .text_size(fs(13.))
                                        .text_color(bright_fg(&theme))
                                        .child(format!("Account: {}", self.qr_scanned_name)),
                                )
                            })
                            .child(
                                Button::new("refresh-qr")
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::RefreshCw)
                                    .label("New code")
                                    .loading(self.login_in_progress)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.request_new_qr(cx)),
                                    ),
                            ),
                    );
            }
            LoginTab::Password => {
                auth = auth
                    .child(v_labelled_input(
                        "Phone number",
                        Input::new(&self.login_phone),
                        &theme,
                    ))
                    .child(v_labelled_input(
                        "Password",
                        Input::new(&self.login_password).mask_toggle(),
                        &theme,
                    ))
                    .child(
                        Button::new("password-login")
                            .outline()
                            .small()
                            .icon(IconName::LogIn)
                            .label("Sign in")
                            .loading(self.login_in_progress)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit_password_login(window, cx)
                            })),
                    )
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(if self.login_status.starts_with("Sign-in error") {
                                theme.danger
                            } else {
                                theme.muted_foreground
                            })
                            .child(self.login_status.clone()),
                    );
            }
        }
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .child(
                v_flex()
                    .w(px(340.))
                    .gap_5()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(img(app_icon()).size(px(18.)))
                            .child(
                                div()
                                    .text_size(fs(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(bright_fg(&theme))
                                    .child(APP_NAME),
                            ),
                    )
                    .child(auth)
                    .child(
                        div()
                            .font_family(mono)
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("⌘, settings   ⌘/ shortcuts"),
                    ),
            )
            .into_any_element()
    }

    fn render_smooth_cursor(&self, theme: &gpui_kit::component::Theme) -> Option<AnyElement> {
        let to = self.smooth_caret_to?;
        let from = self.smooth_caret_from.unwrap_or(to);
        let mode = self.composer_vim.mode();
        let color = theme.ring;
        let height = to.size.height;
        let head_w = if mode == super::vim::VimMode::Insert { px(2.) } else { px(8.) };
        let make_base = |bg| {
            let d = div().absolute().h(height).bg(bg);
            if mode == super::vim::VimMode::Insert {
                d
            } else {
                d.border_1().border_color(color)
            }
        };
        // Head caret snaps straight to the target (no perceived delay); the trail springs behind it and stretches between its position and the head, like terminal cursor trails (kitty/ghostty). Constant spring ids keep trail position+velocity across retargets.
        let head_bg = if mode == super::vim::VimMode::Insert { color } else { color.opacity(0.15) };
        let (stiffness, damping, mass) = super::smooth_caret_spring();
        let config = SpringConfig::new(stiffness, damping, mass);
        // Single gliding caret like ghostty cursor_glide.glsl (140ms EaseOutCubic prev->current rect): GPUI spring at omega=55 traces a near-identical step profile and additionally carries velocity across retargets. Constant ids keep spring state alive between moves.
        Some(
            make_base(head_bg)
                .w(head_w)
                .with_spring(
                    "smooth-caret-x",
                    SpringAnimation::new(config).to(to.origin.x).from(from.origin.x).with_epsilon(0.01),
                    |el, x| el.left(x),
                )
                .with_spring(
                    "smooth-caret-y",
                    SpringAnimation::new(config).to(to.origin.y).from(from.origin.y).with_epsilon(0.01),
                    |el, y| el.map_element(move |d| d.top(y)),
                )
                .into_any_element(),
        )
    }
}

fn v_labelled_input(
    label: &'static str,
    input: Input,
    theme: &gpui_kit::component::Theme,
) -> AnyElement {
    v_flex()
        .w_full()
        .gap_1()
        .pb_1()
        .border_b_1()
        .border_color(strong_border(theme).opacity(0.5))
        .child(
            div()
                .font_family(theme.mono_font_family.clone())
                .text_size(fs(12.))
                .text_color(theme.muted_foreground)
                .child(label),
        )
        .child(input.appearance(false).w_full())
        .into_any_element()
}

pub(super) fn render_app(
    app: &ZaloGpuiApp,
    window: &mut Window,
    cx: &mut Context<ZaloGpuiApp>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let body = if app.is_logged_in {
        app.render_workspace(window, cx)
    } else {
        app.render_login(window, cx)
    };
    let mut root = v_flex()
        .id("app-root")
        .size_full()
        .bg(theme.background)
        .text_color(theme.foreground)
        .track_focus(&app.root_focus)
        .capture_key_down(
            cx.listener(|this, event, window, cx| this.on_capture_key_down(event, window, cx)),
        )
        .child(app.render_titlebar(window, cx))
        .child(div().flex_1().min_h_0().w_full().child(body));
    if app.composer_has_focus {
        if let Some(cursor) = app.render_smooth_cursor(&theme) {
            root = root.child(cursor);
        }
    }
    if app.overlay != Overlay::None {
        root = root.child(app.render_overlay(window, cx));
    }
    root.on_action(cx.listener(|this, _: &super::CommandPalette, window, cx| {
        this.open_overlay(Overlay::Palette, window, cx)
    }))
    .on_action(cx.listener(|this, _: &super::OpenSettings, window, cx| {
        this.open_overlay(Overlay::Settings, window, cx)
    }))
    .on_action(cx.listener(|this, _: &super::ShowShortcuts, window, cx| {
        this.open_overlay(Overlay::Shortcuts, window, cx)
    }))
    .on_action(cx.listener(|this, _: &super::FocusSearch, window, cx| {
        if this.overlay != Overlay::None {
            this.close_overlay(window, cx);
        }
        this.open_palette("", window, cx);
    }))
    .on_action(cx.listener(|this, _: &super::FocusComposer, window, cx| {
        this.focus_composer_input(window, cx)
    }))
    .on_action(
        cx.listener(|this, _: &super::NextThread, window, cx| this.move_selection(1, window, cx)),
    )
    .on_action(
        cx.listener(|this, _: &super::PrevThread, window, cx| this.move_selection(-1, window, cx)),
    )
    .on_action(
        cx.listener(|this, _: &super::RefreshThreads, _, cx| this.refresh_threads(false, cx)),
    )
    .on_action(
        cx.listener(|this, _: &super::RefreshThreadsManual, _, cx| this.refresh_threads(true, cx)),
    )
    .on_action(cx.listener(|this, _: &super::SyncHistory, _, cx| this.sync_history(cx)))
    .on_action(cx.listener(|this, _: &super::SyncPhone, _, cx| this.sync_phone(cx)))
    .on_action(cx.listener(|this, _: &super::ToggleInfo, _, cx| this.toggle_info(cx)))
    .on_action(
        cx.listener(|this, _: &super::ReplyLast, window, cx| {
            this.reply_to_last_incoming(window, cx)
        }),
    )
    .on_action(cx.listener(|this, _: &super::AttachFile, _, cx| this.pick_attachments(cx)))
    .on_action(cx.listener(|this, _: &super::Quit, _, cx| {
        this.flush_draft_now();
        cx.quit();
    }))
    .on_action(cx.listener(|this, _: &super::CloseWindow, _, cx| {
        this.flush_draft_now();
        cx.quit();
    }))
}
