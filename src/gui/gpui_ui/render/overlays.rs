use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::h_flex;
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::v_flex;
use gpui_kit::component::{ActiveTheme, Sizable as _, Theme};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, img, px, rgb, AnyElement, Context, ElementId, FontWeight, IntoElement, MouseButton,
    ObjectFit, Window,
};

use super::super::theme::{
    bright_fg, canonical_theme_id, chip_bg, fs, named_palettes, palette_sel_bg, sender_color,
    strong_border,
};
use super::super::{theme, Overlay, PaletteFolder, SettingsTab, ZaloGpuiApp};

impl ZaloGpuiApp {
    fn chip(&self, theme: &Theme, text: impl Into<String>) -> AnyElement {
        div()
            .px_2()
            .py_0p5()
            .rounded(px(4.))
            .bg(chip_bg(theme))
            .font_family(theme.mono_font_family.clone())
            .text_size(fs(12.))
            .text_color(bright_fg(theme))
            .child(text.into())
            .into_any_element()
    }

    fn render_palette_panel(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let items = self.palette_items();
        let folder_label = if self.palette_save_preset {
            "save preset"
        } else {
            match self.palette_folder {
                PaletteFolder::Pinned => "pin",
                PaletteFolder::Later => "later",
                PaletteFolder::Messages => "messages",
                PaletteFolder::Presets => "presets",
                PaletteFolder::FindPhone => "find by phone",
                PaletteFolder::FindOa => "find OA",
                PaletteFolder::FriendRequests => "friend requests",
                PaletteFolder::None => "",
            }
        };
        let mut list = v_flex()
            .id("palette-list")
            .w_full()
            .max_h(px(360.))
            .overflow_y_scroll()
            .track_scroll(&self.palette_scroll)
            .py_1();
        if items.is_empty() {
            list = list.child(
                div()
                    .px_3p5()
                    .py_3()
                    .font_family(mono.clone())
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child(if self.palette_save_preset {
                        "Type a name, then enter to save · esc cancel"
                    } else if self.palette_folder == PaletteFolder::FindPhone {
                        "Type a phone number, then enter to search · esc back"
                    } else if self.palette_folder == PaletteFolder::FindOa {
                        "Type an OA id, then enter to search · esc back"
                    } else if self.palette_folder == PaletteFolder::Presets {
                        "enter insert · ctrl-d delete · @name in composer · files live in presets/"
                    } else if self.palette_folder == PaletteFolder::FriendRequests {
                        "Select a conversation to check / manage its friend request · esc back"
                    } else {
                        "No results"
                    }),
            );
        } else {
            for (index, item) in items.iter().enumerate() {
                let selected = index == self.palette_selected;
                let action = item.action.clone();
                let row = h_flex()
                    .id(ElementId::Name(format!("palette-row-{}", index).into()))
                    .w_full()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_3p5()
                    .py_1p5()
                    .cursor_pointer()
                    .when(selected, |this| this.bg(palette_sel_bg(theme)))
                    .when(!selected, |this| this.hover(|s| s.bg(theme.list_hover)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_palette_action(action.clone(), window, cx);
                    }))
                    .child(if item.avatar_url.is_some() {
                        self.render_avatar(
                            theme,
                            item.avatar_url.as_deref(),
                            &item.avatar_label,
                            sender_color(theme, &item.avatar_key, false),
                            20.,
                        )
                    } else {
                        div().w(px(20.)).flex_none().into_any_element()
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(mono.clone())
                            .text_size(fs(13.))
                            .text_color(theme.foreground)
                            .child(item.title.clone()),
                    )
                    .when_some(item.unread.clone(), |this, unread| {
                        this.child(
                            div()
                                .flex_none()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.danger)
                                .child(unread),
                        )
                    })
                    .when(!item.hint.is_empty(), |this| {
                        this.child(
                            div()
                                .flex_none()
                                .max_w(px(180.))
                                .truncate()
                                .font_family(mono.clone())
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child(item.hint.clone()),
                        )
                    });
                list = list.child(row);
            }
        }
        v_flex()
            .id("palette-panel")
            .mt(px(110.))
            .w(px(600.))
            .rounded(px(12.))
            .border_1()
            .border_color(strong_border(theme))
            .bg(theme.sidebar)
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(strong_border(theme))
                    .when(self.palette_folder != PaletteFolder::None, |this| {
                        this.child(
                            div()
                                .flex_none()
                                .font_family(mono.clone())
                                .text_size(fs(13.))
                                .text_color(theme.ring)
                                .child(folder_label),
                        )
                        .child(
                            div()
                                .flex_none()
                                .font_family(mono.clone())
                                .text_size(fs(13.))
                                .text_color(theme.muted_foreground)
                                .child("/"),
                        )
                    })
                    .when(self.palette_folder == PaletteFolder::None, |this| {
                        this.child(
                            div()
                                .flex_none()
                                .font_family(mono.clone())
                                .text_size(fs(13.))
                                .text_color(if self.palette_prefix == '>' {
                                    bright_fg(theme)
                                } else {
                                    theme.ring
                                })
                                .child(self.palette_prefix.to_string()),
                        )
                    })
                    .child(
                        Input::new(&self.palette_input)
                            .appearance(false)
                            .small()
                            .font_family(mono.clone())
                            .text_size(fs(13.))
                            .text_color(bright_fg(theme))
                            .flex_1()
                            .min_w_0(),
                    ),
            )
            .child(list)
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .px_3p5()
                    .py_3()
                    .when(
                        self.palette_folder == PaletteFolder::None && self.palette_prefix == '>',
                        |this| this.child(self.chip(theme, "/ commands  : commands")),
                    )
                    .when(self.palette_save_preset, |this| {
                        this.child(self.chip(theme, "enter save"))
                            .child(self.chip(theme, "esc cancel"))
                    })
                    .when(
                        !self.palette_save_preset
                            && self.palette_folder == PaletteFolder::Presets,
                        |this| {
                            this.child(self.chip(theme, "ctrl d delete"))
                                .child(self.chip(theme, "enter use"))
                        },
                    )
                    .child(self.chip(theme, "ctrl n/p move"))
                    .child(self.chip(theme, "enter open"))
                    .child(self.chip(
                        theme,
                        if self.palette_folder != PaletteFolder::None {
                            "esc back"
                        } else {
                            "esc close"
                        },
                    )),
            )
            .into_any_element()
    }

    fn render_theme_choice(
        &self,
        id: &'static str,
        label: &'static str,
        swatches: [u32; 4],
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let mut preview = h_flex().gap_1();
        for hex in swatches {
            preview = preview.child(
                div()
                    .size(px(12.))
                    .rounded(px(3.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(rgb(hex)),
            );
        }
        v_flex()
            .id(ElementId::Name(format!("theme-choice-{}", id).into()))
            .w(px(144.))
            .gap_1p5()
            .px_2()
            .py_2()
            .rounded(px(8.))
            .border_1()
            .border_color(if selected {
                theme.ring
            } else {
                theme.border
            })
            .when(selected, |this| this.bg(palette_sel_bg(theme)))
            .when(!selected, |this| {
                this.bg(theme.group_box)
                    .hover(|s| s.border_color(strong_border(theme)))
            })
            .cursor_pointer()
            .text_size(fs(12.))
            .font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if selected {
                bright_fg(theme)
            } else {
                theme.foreground
            })
            .on_click(cx.listener(move |this, _, _, cx| this.set_theme_mode(id, cx)))
            .child(preview)
            .child(label)
            .into_any_element()
    }

    fn render_settings_panel(&self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let mono = theme.mono_font_family.clone();
        let tabs = [
            (SettingsTab::Appearance, "Appearance"),
            (SettingsTab::Chat, "Chat"),
            (SettingsTab::Presets, "Presets"),
            (SettingsTab::Privacy, "Privacy"),
            (SettingsTab::About, "About"),
        ];
        let mut nav = v_flex()
            .w(px(156.))
            .flex_none()
            .h_full()
            .bg(theme.sidebar)
            .border_r_1()
            .border_color(strong_border(&theme).opacity(0.6))
            .py_3()
            .px_2()
            .gap_0p5()
            .child(
                div()
                    .px_2()
                    .pb_2()
                    .font_family(mono.clone())
                    .text_size(fs(12.))
                    .text_color(theme.muted_foreground)
                    .child("SETTINGS"),
            );
        for (index, (tab, label)) in tabs.into_iter().enumerate() {
            let selected = self.settings_tab == tab;
            nav = nav.child(
                h_flex()
                    .id(ElementId::Name(format!("settings-tab-{}", index).into()))
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1p5()
                    .cursor_pointer()
                    .when(selected, |this| this.bg(theme.list_active))
                    .when(!selected, |this| this.hover(|s| s.bg(theme.list_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_tab = tab;
                        if tab == SettingsTab::Presets {
                            this.refresh_file_presets();
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_size(fs(13.))
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if selected {
                                bright_fg(&theme)
                            } else {
                                theme.muted_foreground
                            })
                            .child(label),
                    )
                    .child(
                        div()
                            .font_family(mono.clone())
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child((index + 1).to_string()),
                    ),
            );
        }

        let mut content = v_flex()
            .id("settings-content")
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(theme.popover)
            .font_family(mono.clone())
            .p_5()
            .gap_4()
            .overflow_y_scroll();
        let header = h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(fs(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(bright_fg(&theme))
                    .child(match self.settings_tab {
                        SettingsTab::Appearance => "Appearance",
                        SettingsTab::Chat => "Chat",
                        SettingsTab::Presets => "Presets",
                        SettingsTab::Privacy => "Privacy",
                        SettingsTab::About => "About",
                    }),
            )
            .child(
                Button::new("settings-close")
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .tooltip("Close (Esc)")
                    .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
            );
        content = content.child(header);
        match self.settings_tab {
            SettingsTab::Appearance => {
                let current_scale = self.settings.normalized_font_scale();
                let font_choice = |label: &'static str,
                                   value: f32,
                                   selected: bool,
                                   cx: &mut Context<Self>| {
                    div()
                        .id(ElementId::Name(format!("font-scale-{}", label).into()))
                        .flex_1()
                        .pb_1()
                        .cursor_pointer()
                        .text_size(fs(13.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if selected {
                            bright_fg(&theme)
                        } else {
                            theme.muted_foreground
                        })
                        .border_b_1()
                        .border_color(if selected {
                            theme.ring
                        } else {
                            theme.border.opacity(0.0)
                        })
                        .hover(|s| s.text_color(bright_fg(&theme)))
                        .on_click(cx.listener(move |this, _, _, cx| this.set_font_scale(value, cx)))
                        .child(label)
                        .into_any_element()
                };
                let system_selected =
                    canonical_theme_id(&self.settings.theme_mode) == "system";
                let canonical = canonical_theme_id(&self.settings.theme_mode);
                let mut theme_cards = h_flex().w_full().flex_wrap().gap_2().pt_1();
                theme_cards = theme_cards.child(self.render_theme_choice(
                    "system",
                    "System",
                    [0x282c34, 0xfcfcfd, 0x74ade8, 0xe5e9f0],
                    system_selected,
                    cx,
                ));
                for palette in named_palettes() {
                    let selected = !system_selected && canonical == palette.id;
                    theme_cards = theme_cards.child(self.render_theme_choice(
                        palette.id,
                        palette.label,
                        palette.swatches(),
                        selected,
                        cx,
                    ));
                }
                content = content
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("Follow the system or pick a color theme."),
                    )
                    .child(
                        div()
                            .pt_1()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("THEME"),
                    )
                    .child(theme_cards)
                    .child(
                        div()
                            .pt_2()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("FONT SIZE"),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_4()
                            .pt_1()
                            .child(font_choice("90%", 0.9, (current_scale - 0.9).abs() < 0.01, cx))
                            .child(font_choice("100%", 1.0, (current_scale - 1.0).abs() < 0.01, cx))
                            .child(font_choice("110%", 1.1, (current_scale - 1.1).abs() < 0.01, cx))
                            .child(font_choice("120%", 1.2, (current_scale - 1.2).abs() < 0.01, cx))
                            .child(font_choice("130%", 1.3, (current_scale - 1.3).abs() < 0.01, cx)),
                    );
                if cfg!(target_os = "macos") {
                    let auto_switch = self.settings.auto_switch_input_language;
                    let switch_choice = |label: &'static str,
                                         value: bool,
                                         selected: bool,
                                         cx: &mut Context<Self>| {
                        div()
                            .id(ElementId::Name(format!("auto-input-{label}").into()))
                            .flex_1()
                            .pb_1()
                            .cursor_pointer()
                            .text_size(fs(13.))
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if selected {
                                bright_fg(&theme)
                            } else {
                                theme.muted_foreground
                            })
                            .border_b_1()
                            .border_color(if selected {
                                theme.ring
                            } else {
                                theme.border.opacity(0.0)
                            })
                            .hover(|s| s.text_color(bright_fg(&theme)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_auto_switch_input(value, cx)
                            }))
                            .child(label)
                            .into_any_element()
                    };
                    content = content
                        .child(
                            div()
                                .pt_2()
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child("INPUT LANGUAGE (INSERT → VIETNAMESE, NORMAL → ENGLISH)"),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap_4()
                                .pt_1()
                                .child(switch_choice("Off", false, !auto_switch, cx))
                                .child(switch_choice("On", true, auto_switch, cx)),
                        );
                }
            }
            SettingsTab::Chat => {
                let send_cmd_enter = self.settings.send_message_key == "cmd_enter";
                let choice = |label: &'static str,
                              value: &'static str,
                              selected: bool,
                              cx: &mut Context<Self>| {
                    div()
                        .id(ElementId::Name(format!("send-key-{}", value).into()))
                        .flex_1()
                        .pb_1()
                        .cursor_pointer()
                        .text_size(fs(13.))
                        .text_color(if selected {
                            bright_fg(&theme)
                        } else {
                            theme.muted_foreground
                        })
                        .border_b_1()
                        .border_color(if selected {
                            theme.ring
                        } else {
                            theme.border.opacity(0.0)
                        })
                        .hover(|s| s.text_color(bright_fg(&theme)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings.send_message_key = value.to_string();
                            this.settings.save();
                            let submit = value != "cmd_enter";
                            this.composer_input.update(cx, |state, cx| {
                                state.set_submit_on_enter(submit, cx);
                            });
                            this.status_msg = if submit {
                                "Enter to send".into()
                            } else {
                                "⌘ Enter to send".into()
                            };
                            cx.notify();
                        }))
                        .child(label)
                        .into_any_element()
                };
                content = content
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("SEND KEY"),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_5()
                            .child(choice("Enter to send", "enter", !send_cmd_enter, cx))
                            .child(choice("⌘ Enter to send", "cmd_enter", send_cmd_enter, cx)),
                    )
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child(
                                "Shift + Enter always inserts a newline. Drafts are saved per conversation.",
                            ),
                    )
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .pt_2()
                            .child("NOTIFICATIONS"),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                Switch::new("notifications-enabled")
                                    .checked(self.settings.enable_notifications)
                                    .label("Desktop notifications")
                                    .on_change(cx.listener(|this, checked, _, cx| {
                                        this.settings.enable_notifications = *checked;
                                        this.settings.save();
                                        this.status_msg = if *checked {
                                            "Desktop notifications on".into()
                                        } else {
                                            "Desktop notifications off".into()
                                        };
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_size(fs(12.))
                                    .text_color(theme.muted_foreground)
                                    .child(
                                        "OS banner for new messages; clicking it jumps to the message. Suppressed for the conversation on screen.",
                                    ),
                            ),
                    )
                    .child(
                        Switch::new("notifications-sound")
                            .checked(self.settings.play_notification_sound)
                            .label("Notification sound")
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.settings.play_notification_sound = *checked;
                                this.settings.save();
                                this.status_msg = if *checked {
                                    "Notification sound on".into()
                                } else {
                                    "Notification sound off".into()
                                };
                                cx.notify();
                            })),
                    );
            }
            SettingsTab::Presets => {
                let path = std::env::current_dir()
                    .unwrap_or_default()
                    .join(super::super::preset_dir())
                    .display()
                    .to_string();
                content = content
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child(
                                "Presets are plain files: one file per preset, named after the preset. Add or edit them with any editor — changes are picked up automatically. In the composer, type @name then \u{2191}\u{2193} and tab to insert. To save the current composer as a preset, use the Presets button in the composer.",
                            ),
                    )
                    .child(
                        div()
                            .pt_2()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("FOLDER"),
                    )
                    .child(self.chip(&theme, path))
                    .child(
                        h_flex().w_full().gap_2().items_center().child(
                            Button::new("settings-preset-open-folder")
                                .ghost()
                                .xsmall()
                                .label("Open folder")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_preset_dir(cx)
                                })),
                        ),
                    )
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child(format!("{} presets saved", self.merged_presets().len())),
                    );
            }
            SettingsTab::Privacy => {
                content = content
                    .child(
                        div()
                            .text_size(fs(12.))
                            .text_color(theme.muted_foreground)
                            .child("Applied immediately to the network layer and saved locally."),
                    )
                    .child(
                        v_flex()
                            .gap_4()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        Switch::new("privacy-typing")
                                            .checked(self.settings.block_typing)
                                            .label("Block typing indicator")
                                            .on_change(cx.listener(|this, checked, _, cx| {
                                                this.settings.block_typing = *checked;
                                                this.apply_privacy_from_settings(cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_size(fs(12.))
                                            .text_color(theme.muted_foreground)
                                            .child("Do not send “typing…” status."),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        Switch::new("privacy-delivered")
                                            .checked(self.settings.block_delivered)
                                            .label("Block delivery receipts")
                                            .on_change(cx.listener(|this, checked, _, cx| {
                                                this.settings.block_delivered = *checked;
                                                this.apply_privacy_from_settings(cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_size(fs(12.))
                                            .text_color(theme.muted_foreground)
                                            .child("Do not send delivery receipts."),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        Switch::new("privacy-seen")
                                            .checked(self.settings.block_seen)
                                            .label("Block read receipts")
                                            .on_change(cx.listener(|this, checked, _, cx| {
                                                this.settings.block_seen = *checked;
                                                this.apply_privacy_from_settings(cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_size(fs(12.))
                                            .text_color(theme.muted_foreground)
                                            .child("Do not send read receipts when opening a conversation."),
                                    ),
                            ),
                    );
            }
            SettingsTab::About => {
                content = content.child(
                    v_flex()
                        .w_full()
                        .items_start()
                        .gap_3()
                        .child(
                            div()
                                .text_size(fs(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(bright_fg(&theme))
                                .child(super::APP_NAME),
                        )
                        .child(
                            div()
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child("Minimal keyboard-first Zalo desktop client built with Rust and GPUI."),
                        )
                        .child(
                            div()
                                .text_size(fs(12.))
                                .text_color(theme.muted_foreground)
                                .child("Protocol reference for learning and interoperability only. Not affiliated with VNG/Zalo."),
                        ),
                );
            }
        }
        h_flex()
            .id("settings-panel")
            .w(px(660.))
            .h(px(440.))
            .rounded(px(12.))
            .border_1()
            .border_color(strong_border(&theme))
            .bg(theme.sidebar)
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(nav)
            .child(content)
            .into_any_element()
    }

    fn render_shortcuts_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let group_title = |title: &str| {
            div()
                .pt_3()
                .pb_1()
                .font_family(mono.clone())
                .text_size(fs(12.))
                .text_color(theme.muted_foreground)
                .child(title.to_string())
                .into_any_element()
        };
        let keys = |spec: &str| {
            let mut row = h_flex().flex_none().items_center().gap_1();
            for token in spec.split_whitespace() {
                row = row.child(
                    div()
                        .flex_none()
                        .px_2()
                        .py_0p5()
                        .rounded(px(4.))
                        .bg(chip_bg(theme))
                        .font_family(mono.clone())
                        .text_size(fs(12.))
                        .text_color(bright_fg(theme))
                        .child(token.to_string()),
                );
            }
            row
        };
        let row = |label: &str, spec: &str| {
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_4()
                .py_1()
                .child(
                    div()
                        .text_size(fs(13.))
                        .text_color(theme.foreground)
                        .child(label.to_string()),
                )
                .child(keys(spec))
                .into_any_element()
        };
        v_flex()
            .id("shortcuts-panel")
            .w(px(560.))
            .max_h(px(600.))
            .rounded(px(12.))
            .border_1()
            .border_color(strong_border(theme))
            .bg(theme.sidebar)
            .font_family(mono.clone())
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .pt_4()
                    .pb_2()
                    .border_b_1()
                    .border_color(strong_border(theme))
                    .child(
                        div()
                            .text_size(fs(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(bright_fg(theme))
                            .child("Keyboard shortcuts"),
                    )
                    .child(
                        Button::new("shortcuts-close")
                            .ghost()
                            .xsmall()
                            .icon(IconName::X)
                            .tooltip("Close (Esc)")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .id("shortcuts-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_5()
                    .pb_5()
                    .child(group_title("NAVIGATION & INBOX"))
                    .child(row("Jump to anything", "space space  ⌘K  ⌘F"))
                    .child(row("Command mode", ":"))
                    .child(row("Find user by phone / OA by id", ": find"))
                    .child(row("Friend requests (send/accept/reject/cancel)", ": friend"))
                    .child(row("Keyboard shortcuts", "?"))
                    .child(row("Settings", "⌘,"))
                    .child(row("Next / previous unread conversation", ".  ,"))
                    .child(row("Save for later", "s"))
                    .child(row("Mark handled & next unread", "x"))
                    .child(row("Mark unread", "u"))
                    .child(row("Next / previous conversation", "⌘[  ⌘]"))
                    .child(row("Jump history back / forward", "ctrl o  ctrl i"))
                    .child(row("Jump to pinned conversation", "1…9"))
                    .child(group_title("CONVERSATION"))
                    .child(row("Select line down / up", "j k"))
                    .child(row("First / last line", "gg G"))
                    .child(row("Top / middle / bottom of screen", "H M L"))
                    .child(row("Half page down / up", "ctrl d  ctrl u"))
                    .child(row("Search messages in conversation", "/"))
                    .child(row("Follow quoted message", "gd"))
                    .child(row("View image larger", "K"))
                    .child(row("In image viewer: copy image / open externally", "y  o"))
                    .child(row("Submit search / cancel command line", "↵  esc"))
                    .child(row("Next / previous match (after search)", "n  N"))
                    .child(row("Write message", "i"))
                    .child(row("Reply to selected line", "r"))
                    .child(row("Copy selected line (image messages copy the image)", "y"))
                    .child(row("Visual select messages (motions extend, y copies)", "v"))
                    .child(row("React prompt (↵ toggles 👍)", "R  gr"))
                    .child(row("Move in reaction panel", "h j k l"))
                    .child(row(
                        "Pick highlighted reaction · ✖ removes mine · cancel",
                        "↵  esc",
                    ))
                    .child(row("Open preset messages", "P  ctrl-p"))
                    .child(group_title("COMPOSE"))
                    .child(row("Send", "↵"))
                    .child(row("New line", "⇧↵"))
                    .child(row("Emoji suggestion", ":name  tab"))
                    .child(row("Finish / cancel reply", "Esc"))
                    .child(row("Attach files", "⇧⌘A"))
                    .child(row("Paste image / files", "⌘V"))
                    .child(row("Save composer as preset", "ctrl-s"))
                    .child(row("Insert preset by name", "@name  ↑↓  tab"))
                    .child(row("Reply to latest message", "⇧⌘R"))
                    .child(group_title("INTERFACE"))
                    .child(row("Toggle info panel", "⌘I"))
                    .child(row("Refresh conversations", "⌘R"))
                    .child(row("Sync all messages from phone", "⇧⌘S"))
                    .child(row("Quit", "⌘Q")),
            )
            .into_any_element()
    }

    fn render_image_panel(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let max_w = (viewport.width.as_f32() * 0.86).max(200.);
        let max_h = (viewport.height.as_f32() * 0.78).max(160.);
        let content = if let Some((key, _)) = self.image_view.as_ref() {
            if let Some(image) = self.images.get(key) {
                img(image.clone())
                    .max_w(px(max_w))
                    .max_h(px(max_h))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .font_family(theme.mono_font_family.clone())
                    .text_size(fs(13.))
                    .text_color(theme.muted_foreground)
                    .child("Loading image…")
                    .into_any_element()
            }
        } else {
            return div().into_any_element();
        };
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(content)
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("image-copy")
                            .ghost()
                            .xsmall()
                            .label("Copy image (y)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.copy_viewed_image(window, cx)
                            })),
                    )
                    .child(
                        Button::new("image-open-external")
                            .ghost()
                            .xsmall()
                            .label("Open external (o)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_viewed_image_external(window, cx)
                            })),
                    )
                    .child(
                        Button::new("image-close")
                            .ghost()
                            .xsmall()
                            .label("Close (Esc)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_overlay(window, cx)
                            })),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_overlay(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let panel = match self.overlay {
            Overlay::Palette => self.render_palette_panel(window, cx),
            Overlay::Settings => self.render_settings_panel(window, cx),
            Overlay::Shortcuts => self.render_shortcuts_panel(cx),
            Overlay::Image => self.render_image_panel(window, cx),
            Overlay::None => return div().into_any_element(),
        };
        div()
            .id("overlay-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .bg(theme::scrim(cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
            )
            .child(panel)
            .into_any_element()
    }
}
