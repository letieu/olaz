use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::OnceLock;

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::{hsla, px, rgb, App, Hsla, Pixels, WindowAppearance};

static UI_FONT_SCALE_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000);
static ACTIVE_PALETTE: AtomicUsize = AtomicUsize::new(0);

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

/// Monospace families with full Vietnamese diacritic coverage, ordered by
/// preference. Menlo is excluded: it is missing several Vietnamese glyphs.
const PREFERRED_MONO_FONTS: &[&str] = &[
    "JetBrains Mono",
    "JetBrainsMono Nerd Font Mono",
    "JetBrainsMono Nerd Font",
    "Iosevka Nerd Font Mono",
    "Iosevka Nerd Font",
    "Iosevka",
    "Cascadia Mono",
    "Cascadia Code",
    "Roboto Mono",
    "Noto Sans Mono",
    "DejaVu Sans Mono",
    "SF Mono",
    "Monaco",
];

const SYSTEM_UI_FONT: &str = ".SystemUIFont";

/// Pick the first installed Vietnamese-capable monospace family, falling back
/// to the system UI font rather than a mono font with missing glyphs.
pub fn preferred_mono_font(installed: &[String]) -> &'static str {
    PREFERRED_MONO_FONTS
        .iter()
        .copied()
        .find(|candidate| installed.iter().any(|name| name == candidate))
        .unwrap_or(SYSTEM_UI_FONT)
}

fn mono_font_family(cx: &App) -> &'static str {
    static RESOLVED: OnceLock<&'static str> = OnceLock::new();
    RESOLVED.get_or_init(|| preferred_mono_font(&cx.text_system().all_font_names()))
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

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    dark: bool,
    background: u32,
    foreground: u32,
    bright: u32,
    border: u32,
    muted: u32,
    muted_foreground: u32,
    sidebar: u32,
    sidebar_border: u32,
    popover: u32,
    group_box: u32,
    ring: u32,
    hover: u32,
    selected: u32,
    strong_border: u32,
    chip_bg: u32,
    palette_sel: u32,
    success: u32,
    warning: u32,
    danger: u32,
    bar: u32,
    senders: [u32; 6],
}

impl Palette {
    pub(super) fn swatches(&self) -> [u32; 4] {
        [self.background, self.sidebar, self.ring, self.foreground]
    }
}

const PALETTES: [Palette; 8] = [
    Palette {
        id: "dark",
        label: "One Dark",
        dark: true,
        background: 0x282c34,
        foreground: 0xc8ccd4,
        bright: 0xe5e9f0,
        border: 0x181a1f,
        muted: 0x3a404c,
        muted_foreground: 0x939bab,
        sidebar: 0x21252b,
        sidebar_border: 0x181a1f,
        popover: 0x21252b,
        group_box: 0x2f343e,
        ring: 0x74ade8,
        hover: 0x262b33,
        selected: 0x2f343e,
        strong_border: 0x454c5a,
        chip_bg: 0x3a404c,
        palette_sel: 0x3a404c,
        success: 0xa1c181,
        warning: 0xdec184,
        danger: 0xe06c75,
        bar: 0x2f343e,
        senders: [0xa1c181, 0xc99be0, 0xdec184, 0x74ade8, 0x56b6c2, 0xe06c75],
    },
    Palette {
        id: "light",
        label: "One Light",
        dark: false,
        background: 0xfcfcfd,
        foreground: 0x14161a,
        bright: 0x14161a,
        border: 0xe3e5e9,
        muted: 0xf4f5f7,
        muted_foreground: 0x68707c,
        sidebar: 0xf5f6f8,
        sidebar_border: 0xe4e6ea,
        popover: 0xffffff,
        group_box: 0xf5f6f8,
        ring: 0x2f6feb,
        hover: 0xedeff2,
        selected: 0xe9ecf1,
        strong_border: 0xc9ced8,
        chip_bg: 0xeceef2,
        palette_sel: 0xe4e8ef,
        success: 0x1a7f4b,
        warning: 0x9a6500,
        danger: 0xb42318,
        bar: 0xf5f6f8,
        senders: [0x3f7f4f, 0x8452b0, 0x8a6a1f, 0x2f6feb, 0x1f7f8f, 0xc0392b],
    },
    Palette {
        id: "github-dark",
        label: "GitHub Dark",
        dark: true,
        background: 0x0d1117,
        foreground: 0xc9d1d9,
        bright: 0xf0f6fc,
        border: 0x30363d,
        muted: 0x161b22,
        muted_foreground: 0x8b949e,
        sidebar: 0x161b22,
        sidebar_border: 0x30363d,
        popover: 0x161b22,
        group_box: 0x21262d,
        ring: 0x58a6ff,
        hover: 0x1c2128,
        selected: 0x1f2a3a,
        strong_border: 0x484f58,
        chip_bg: 0x21262d,
        palette_sel: 0x1f2a3a,
        success: 0x3fb950,
        warning: 0xd29922,
        danger: 0xf85149,
        bar: 0x161b22,
        senders: [0x58a6ff, 0x3fb950, 0xd29922, 0xf85149, 0xbc8cff, 0x39c5cf],
    },
    Palette {
        id: "github-light",
        label: "GitHub Light",
        dark: false,
        background: 0xffffff,
        foreground: 0x1f2328,
        bright: 0x0a0c10,
        border: 0xd0d7de,
        muted: 0xf6f8fa,
        muted_foreground: 0x57606a,
        sidebar: 0xf6f8fa,
        sidebar_border: 0xd0d7de,
        popover: 0xffffff,
        group_box: 0xf6f8fa,
        ring: 0x0969da,
        hover: 0xeaeef2,
        selected: 0xddf4ff,
        strong_border: 0xafb8c1,
        chip_bg: 0xeaeef2,
        palette_sel: 0xddf4ff,
        success: 0x1a7f37,
        warning: 0x9a6700,
        danger: 0xcf222e,
        bar: 0xf6f8fa,
        senders: [0x0969da, 0x1a7f37, 0x9a6700, 0xcf222e, 0x8250df, 0x0598bc],
    },
    Palette {
        id: "kanagawa",
        label: "Kanagawa",
        dark: true,
        background: 0x1f1f28,
        foreground: 0xdcd7ba,
        bright: 0xf5f0d0,
        border: 0x16161d,
        muted: 0x2a2a37,
        muted_foreground: 0x9a9a8c,
        sidebar: 0x16161d,
        sidebar_border: 0x16161d,
        popover: 0x24242e,
        group_box: 0x2a2a37,
        ring: 0x7e9cd8,
        hover: 0x262633,
        selected: 0x2d3f55,
        strong_border: 0x54546d,
        chip_bg: 0x2a2a37,
        palette_sel: 0x2d3f55,
        success: 0x76946a,
        warning: 0xc0a36e,
        danger: 0xe46876,
        bar: 0x181820,
        senders: [0x7e9cd8, 0x76946a, 0xc0a36e, 0xe46876, 0x957fb8, 0x7fb4ca],
    },
    Palette {
        id: "rose-pine",
        label: "Rosé Pine",
        dark: true,
        background: 0x191724,
        foreground: 0xe0def4,
        bright: 0xf5f3ff,
        border: 0x26233a,
        muted: 0x26233a,
        muted_foreground: 0x908caa,
        sidebar: 0x1f1d2e,
        sidebar_border: 0x26233a,
        popover: 0x1f1d2e,
        group_box: 0x26233a,
        ring: 0xc4a7e7,
        hover: 0x21202e,
        selected: 0x2e2a42,
        strong_border: 0x524f67,
        chip_bg: 0x26233a,
        palette_sel: 0x2e2a42,
        success: 0x9ccfd8,
        warning: 0xf6c177,
        danger: 0xeb6f92,
        bar: 0x1f1d2e,
        senders: [0xc4a7e7, 0xebbcba, 0xf6c177, 0xeb6f92, 0x9ccfd8, 0x31748f],
    },
    Palette {
        id: "tokyo-night",
        label: "Tokyo Night",
        dark: true,
        background: 0x1a1b26,
        foreground: 0xc0caf5,
        bright: 0xe5e9ff,
        border: 0x15161e,
        muted: 0x24283b,
        muted_foreground: 0x7b85b0,
        sidebar: 0x16161e,
        sidebar_border: 0x15161e,
        popover: 0x1f2335,
        group_box: 0x24283b,
        ring: 0x7aa2f7,
        hover: 0x1f2335,
        selected: 0x283457,
        strong_border: 0x3b4261,
        chip_bg: 0x24283b,
        palette_sel: 0x283457,
        success: 0x9ece6a,
        warning: 0xe0af68,
        danger: 0xf7768e,
        bar: 0x16161e,
        senders: [0x7aa2f7, 0x9ece6a, 0xe0af68, 0xf7768e, 0xbb9af7, 0x7dcfff],
    },
    Palette {
        id: "nord",
        label: "Nord",
        dark: true,
        background: 0x2e3440,
        foreground: 0xd8dee9,
        bright: 0xeceff4,
        border: 0x272c36,
        muted: 0x3b4252,
        muted_foreground: 0x9aa3b2,
        sidebar: 0x292e39,
        sidebar_border: 0x272c36,
        popover: 0x343a46,
        group_box: 0x3b4252,
        ring: 0x88c0d0,
        hover: 0x353b48,
        selected: 0x3d4a5c,
        strong_border: 0x4c566a,
        chip_bg: 0x3b4252,
        palette_sel: 0x434c5e,
        success: 0xa3be8c,
        warning: 0xebcb8b,
        danger: 0xbf616a,
        bar: 0x272c36,
        senders: [0x88c0d0, 0xa3be8c, 0xebcb8b, 0xbf616a, 0xb48ead, 0x81a1c1],
    },
];

pub(super) fn named_palettes() -> &'static [Palette] {
    &PALETTES
}

fn palette_index(id: &str) -> usize {
    PALETTES
        .iter()
        .position(|palette| palette.id == id)
        .unwrap_or(0)
}

fn active_palette() -> &'static Palette {
    &PALETTES[ACTIVE_PALETTE.load(Ordering::Relaxed) % PALETTES.len()]
}

pub fn canonical_theme_id(setting: &str) -> &'static str {
    let normalized = setting.trim().to_lowercase().replace(['_', ' '], "-");
    match normalized.as_str() {
        "system" | "auto" => "system",
        "light" | "one-light" | "onelight" => "light",
        "github-dark" | "githubdark" | "gh-dark" => "github-dark",
        "github-light" | "githublight" | "gh-light" => "github-light",
        "kanagawa" | "kanagawa-wave" => "kanagawa",
        "rose-pine" | "rosepine" | "rosé-pine" | "rosépine" => "rose-pine",
        "tokyo-night" | "tokyonight" | "tokyo" => "tokyo-night",
        "nord" => "nord",
        _ => "dark",
    }
}

pub(super) fn resolve_theme_name(setting: &str, appearance: WindowAppearance) -> &'static str {
    let canonical = canonical_theme_id(setting);
    if canonical == "system" {
        if ThemeMode::from(appearance).is_dark() {
            "dark"
        } else {
            "light"
        }
    } else {
        canonical
    }
}

pub(super) fn theme_label(theme_id: &str) -> &'static str {
    PALETTES[palette_index(theme_id) % PALETTES.len()].label
}

pub(super) fn apply_theme(theme_id: &str, scale: f32, cx: &mut App) {
    let scale = normalized_scale(scale);
    UI_FONT_SCALE_BITS.store(scale.to_bits(), Ordering::Relaxed);
    let index = palette_index(theme_id) % PALETTES.len();
    ACTIVE_PALETTE.store(index, Ordering::Relaxed);
    let palette = PALETTES[index];
    let mono_font = mono_font_family(cx);
    Theme::change(
        if palette.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    Theme::update(cx, |theme| {
        theme.radius = px(4.);
        theme.radius_lg = px(8.);
        theme.font_size = px(13. * scale);
        theme.mono_font_family = mono_font.into();
        theme.shadow = false;
        theme.focus_ring = false;

        let background: Hsla = rgb(palette.background).into();
        let foreground: Hsla = rgb(palette.foreground).into();
        let bright: Hsla = rgb(palette.bright).into();
        let border: Hsla = rgb(palette.border).into();
        let muted: Hsla = rgb(palette.muted).into();
        let muted_foreground: Hsla = rgb(palette.muted_foreground).into();
        let sidebar: Hsla = rgb(palette.sidebar).into();
        let sidebar_border: Hsla = rgb(palette.sidebar_border).into();
        let popover: Hsla = rgb(palette.popover).into();
        let group_box: Hsla = rgb(palette.group_box).into();
        let ring: Hsla = rgb(palette.ring).into();
        let hover: Hsla = rgb(palette.hover).into();
        let selected: Hsla = rgb(palette.selected).into();
        let strong_border: Hsla = rgb(palette.strong_border).into();
        let bar: Hsla = rgb(palette.bar).into();

        theme.colors.primary = foreground;
        theme.colors.primary_foreground = background;
        theme.colors.primary_hover = bright;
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
        theme.colors.secondary_foreground = bright;
        theme.colors.secondary_hover = hover;
        theme.colors.secondary_active = hover;
        theme.colors.list = sidebar;
        theme.colors.list_active = selected;
        theme.colors.list_active_border = ring;
        theme.colors.list_hover = hover;
        theme.colors.sidebar = sidebar;
        theme.colors.sidebar_border = sidebar_border;
        theme.colors.sidebar_foreground = foreground;
        theme.colors.sidebar_accent = selected;
        theme.colors.sidebar_accent_foreground = foreground;
        theme.colors.sidebar_primary = ring;
        theme.colors.sidebar_primary_foreground = background;
        theme.colors.title_bar = bar;
        theme.colors.title_bar_border = sidebar_border;
        theme.colors.status_bar = bar;
        theme.colors.status_bar_border = border;
        theme.colors.scrollbar_thumb = foreground.opacity(0.14);
        theme.colors.scrollbar_thumb_hover = foreground.opacity(0.24);
        theme.colors.switch = strong_border;
        theme.colors.success = rgb(palette.success).into();
        theme.colors.warning = rgb(palette.warning).into();
        theme.colors.danger = rgb(palette.danger).into();
    });
}

pub(super) fn bright_fg(_theme: &Theme) -> Hsla {
    rgb(active_palette().bright).into()
}

pub(super) fn strong_border(_theme: &Theme) -> Hsla {
    rgb(active_palette().strong_border).into()
}

pub(super) fn chip_bg(_theme: &Theme) -> Hsla {
    rgb(active_palette().chip_bg).into()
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

pub(super) fn palette_sel_bg(_theme: &Theme) -> Hsla {
    rgb(active_palette().palette_sel).into()
}

pub(super) fn sender_color(theme: &Theme, key: &str, outgoing: bool) -> Hsla {
    if outgoing {
        return theme.ring;
    }
    let palette = active_palette().senders;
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
