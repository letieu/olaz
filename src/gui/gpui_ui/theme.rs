use std::sync::atomic::{AtomicU32, Ordering};

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::{hsla, px, rgb, App, Hsla, Pixels, WindowAppearance};

static UI_FONT_SCALE_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000);

fn normalized_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Scale a hardcoded px font size by the user's font-size setting.
pub(super) fn fs(size: f32) -> Pixels {
    px(size * f32::from_bits(UI_FONT_SCALE_BITS.load(Ordering::Relaxed)))
}

/// Height cap for auto-grow textareas: 6 rows at the input line height
/// (1.25rem). An auto-height parent would otherwise let the editor grow
/// past its row cap and push the caret out of view instead of scrolling.
pub(super) const TEXTAREA_MAX_H: gpui_kit::Rems = gpui_kit::Rems(7.5);

pub(super) fn set_font_scale(scale: f32, cx: &mut App) {
    let scale = normalized_scale(scale);
    UI_FONT_SCALE_BITS.store(scale.to_bits(), Ordering::Relaxed);
    Theme::update(cx, |theme| {
        theme.font_size = px(13. * scale);
    });
}

/// Stable accent color for an attachment token `#N` (1-based id).
pub(super) fn attachment_color(theme: &Theme, id: usize) -> Hsla {
    let dark = theme.is_dark();
    let palette: [u32; 6] = if dark {
        [0x74ade8, 0xa1c181, 0xdec184, 0xe06c75, 0xc678dd, 0x56b6c2]
    } else {
        [0x2f6feb, 0x3f8f4f, 0xa07020, 0xc0392b, 0x8e44ad, 0x1f7a8c]
    };
    rgb(palette[id % palette.len()]).into()
}

pub(super) fn resolve_theme_mode(setting: &str, appearance: WindowAppearance) -> ThemeMode {
    match setting.trim().to_ascii_lowercase().as_str() {
        "light" => ThemeMode::Light,
        "dark" => ThemeMode::Dark,
        _ => ThemeMode::from(appearance),
    }
}

pub(super) fn apply_theme(mode: ThemeMode, scale: f32, cx: &mut App) {
    let scale = normalized_scale(scale);
    UI_FONT_SCALE_BITS.store(scale.to_bits(), Ordering::Relaxed);
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.radius = px(4.);
        theme.radius_lg = px(8.);
        theme.font_size = px(13. * scale);
        theme.shadow = false;
        theme.focus_ring = false;

        let dark = theme.is_dark();
        let background: Hsla = if dark {
            rgb(0x282c34).into()
        } else {
            rgb(0xfcfcfd).into()
        };
        let foreground: Hsla = if dark {
            rgb(0xc8ccd4).into()
        } else {
            rgb(0x14161a).into()
        };
        let border: Hsla = if dark {
            rgb(0x181a1f).into()
        } else {
            rgb(0xe3e5e9).into()
        };
        let muted: Hsla = if dark {
            rgb(0x3a404c).into()
        } else {
            rgb(0xf4f5f7).into()
        };
        let muted_foreground: Hsla = if dark {
            rgb(0x939bab).into()
        } else {
            rgb(0x68707c).into()
        };
        let sidebar: Hsla = if dark {
            rgb(0x21252b).into()
        } else {
            rgb(0xf5f6f8).into()
        };
        let sidebar_border: Hsla = if dark {
            rgb(0x181a1f).into()
        } else {
            rgb(0xe4e6ea).into()
        };
        let sidebar_foreground: Hsla = if dark {
            rgb(0xc8ccd4).into()
        } else {
            rgb(0x1a1d22).into()
        };
        let popover: Hsla = if dark {
            rgb(0x21252b).into()
        } else {
            rgb(0xffffff).into()
        };
        let group_box: Hsla = if dark {
            rgb(0x2f343e).into()
        } else {
            rgb(0xf5f6f8).into()
        };
        let ring: Hsla = if dark {
            rgb(0x74ade8).into()
        } else {
            rgb(0x2f6feb).into()
        };
        let hover: Hsla = if dark {
            rgb(0x262b33).into()
        } else {
            rgb(0xedeff2).into()
        };
        let selected: Hsla = if dark {
            rgb(0x2f343e).into()
        } else {
            rgb(0xe9ecf1).into()
        };

        theme.colors.primary = foreground;
        theme.colors.primary_foreground = background;
        theme.colors.primary_hover = if dark {
            rgb(0xe5e9f0).into()
        } else {
            rgb(0x24272b).into()
        };
        theme.colors.primary_active = foreground.opacity(0.85);
        theme.colors.ring = ring;
        theme.colors.caret = ring;
        theme.colors.background = background;
        theme.colors.foreground = foreground;
        theme.colors.border = border;
        theme.colors.input = border;
        theme.colors.muted = muted;
        theme.colors.muted_foreground = muted_foreground;
        theme.colors.group_box = group_box;
        theme.colors.group_box_foreground = foreground;
        theme.colors.popover = popover;
        theme.colors.popover_foreground = foreground;
        theme.colors.secondary = muted;
        theme.colors.secondary_foreground = if dark {
            rgb(0xe5e9f0).into()
        } else {
            foreground
        };
        theme.colors.secondary_hover = hover;
        theme.colors.secondary_active = hover;
        theme.colors.list = sidebar;
        theme.colors.list_active = selected;
        theme.colors.list_active_border = ring;
        theme.colors.list_hover = hover;
        theme.colors.sidebar = sidebar;
        theme.colors.sidebar_border = sidebar_border;
        theme.colors.sidebar_foreground = sidebar_foreground;
        theme.colors.sidebar_accent = selected;
        theme.colors.sidebar_accent_foreground = foreground;
        theme.colors.sidebar_primary = ring;
        theme.colors.sidebar_primary_foreground = if dark {
            rgb(0x181a1f).into()
        } else {
            background
        };
        theme.colors.title_bar = if dark { rgb(0x2f343e).into() } else { sidebar };
        theme.colors.title_bar_border = sidebar_border;
        theme.colors.status_bar = if dark { rgb(0x2f343e).into() } else { sidebar };
        theme.colors.status_bar_border = border;
        theme.colors.scrollbar_thumb = foreground.opacity(0.14);
        theme.colors.scrollbar_thumb_hover = foreground.opacity(0.24);
        theme.colors.switch = if dark { rgb(0x454c5a).into() } else { border };
        theme.colors.success = if dark {
            rgb(0xa1c181).into()
        } else {
            rgb(0x1a7f4b).into()
        };
        theme.colors.warning = if dark {
            rgb(0xdec184).into()
        } else {
            rgb(0x9a6500).into()
        };
        theme.colors.danger = if dark {
            rgb(0xe06c75).into()
        } else {
            rgb(0xb42318).into()
        };
    });
}

pub(super) fn bright_fg(theme: &Theme) -> Hsla {
    if theme.is_dark() {
        rgb(0xe5e9f0).into()
    } else {
        rgb(0x14161a).into()
    }
}

pub(super) fn strong_border(theme: &Theme) -> Hsla {
    if theme.is_dark() {
        rgb(0x454c5a).into()
    } else {
        rgb(0xc9ced8).into()
    }
}

pub(super) fn chip_bg(theme: &Theme) -> Hsla {
    if theme.is_dark() {
        rgb(0x3a404c).into()
    } else {
        rgb(0xeceef2).into()
    }
}

pub(super) fn blend_over(base: Hsla, over: Hsla) -> Hsla {
    let a = over.a;
    hsla(
        base.h + (over.h - base.h) * a,
        base.s + (over.s - base.s) * a,
        base.l + (over.l - base.l) * a,
        a + base.a * (1.0 - a),
    )
}

pub(super) fn palette_sel_bg(theme: &Theme) -> Hsla {
    if theme.is_dark() {
        rgb(0x3a404c).into()
    } else {
        rgb(0xe4e8ef).into()
    }
}

pub(super) fn sender_color(theme: &Theme, key: &str, outgoing: bool) -> Hsla {
    if outgoing {
        return theme.ring;
    }
    let palette: [u32; 6] = if theme.is_dark() {
        [0xa1c181, 0xc99be0, 0xdec184, 0x74ade8, 0x56b6c2, 0xe06c75]
    } else {
        [0x3f7f4f, 0x8452b0, 0x8a6a1f, 0x2f6feb, 0x1f7f8f, 0xc0392b]
    };
    let hash: usize = key.bytes().fold(0usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    rgb(palette[hash % palette.len()]).into()
}

pub(super) fn scrim(cx: &App) -> Hsla {
    let dark = cx.theme().is_dark();
    if dark {
        hsla(220.0, 0.13, 0.09, 0.80)
    } else {
        hsla(0.0, 0.0, 0.0, 0.20)
    }
}
