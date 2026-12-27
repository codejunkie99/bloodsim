#![allow(dead_code)]
//! BloodSim Studio — Obsidian Carbon Rune Design Tokens & Crisp 16pt Stroke SVG Icons.
//! Matches the exact aesthetic of x86Sim + RattleDoc Obsidian IDE in native GPU Rune.

use rune::{Color, El, Icon, Spring, SystemMaterial, TextStyle};
use rune_kit::{Kit, PaletteFocus, PaletteSeed, PopupBackdrop};

#[inline]
const fn srgb_u8_to_linear(u: u8) -> f32 {
    let x = (u as f32) / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        x * (x * (x * 0.305_306_02 + 0.682_171_1) + 0.012_522_878)
    }
}

#[inline]
pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: srgb_u8_to_linear(r),
        g: srgb_u8_to_linear(g),
        b: srgb_u8_to_linear(b),
        a,
    }
}

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    rgba(r, g, b, 1.0)
}

pub struct StudioPalette {
    pub bg_root: Color,
    pub bg_side: Color,
    pub bg_top: Color,
    pub bg_stage: Color,
    pub bg_card: Color,
    pub bg_card_hi: Color,
    pub bg_btn: Color,
    pub bg_hover: Color,
    pub bg_pill: Color,
    pub border: Color,
    pub border_mid: Color,
    pub border_hi: Color,
    pub ink: Color,
    pub ink_2: Color,
    pub ink_3: Color,
    pub ink_dim: Color,
    pub green: Color,
    pub green_tint: Color,
    pub green_border: Color,
    pub amber: Color,
    pub amber_tint: Color,
    pub red: Color,
    pub red_tint: Color,
    pub blue: Color,
    pub blue_bright: Color,
    pub blue_tint: Color,
    pub blue_border: Color,
    pub bar_bg: Color,
    pub bar_fg: Color,
}

pub const PAL: StudioPalette = StudioPalette {
    bg_root: rgb(12, 12, 14),
    bg_side: rgb(13, 13, 15),
    bg_top: rgb(14, 14, 16),
    bg_stage: rgb(20, 20, 22),
    bg_card: rgb(22, 22, 25),
    bg_card_hi: rgb(30, 30, 35),
    bg_btn: rgb(23, 23, 27),
    bg_hover: rgb(29, 29, 34),
    bg_pill: rgb(14, 14, 17),
    border: rgb(30, 30, 34),
    border_mid: rgb(40, 40, 47),
    border_hi: rgb(54, 54, 64),
    ink: rgb(244, 244, 245),
    ink_2: rgb(161, 161, 170),
    ink_3: rgb(113, 113, 122),
    ink_dim: rgb(68, 68, 76),
    green: rgb(34, 197, 94),
    green_tint: rgba(34, 197, 94, 0.14),
    green_border: rgba(34, 197, 94, 0.48),
    amber: rgb(245, 158, 11),
    amber_tint: rgba(245, 158, 11, 0.16),
    red: rgb(239, 68, 68),
    red_tint: rgba(239, 68, 68, 0.16),
    blue: rgb(37, 99, 235),
    blue_bright: rgb(96, 165, 250),
    blue_tint: rgba(59, 130, 246, 0.16),
    blue_border: rgba(59, 130, 246, 0.45),
    bar_bg: rgb(38, 38, 44),
    bar_fg: rgb(200, 200, 208),
};

pub const SPRING_SNAPPY: Spring = Spring::new(0.18, 0.0);

pub const TY_BRAND: TextStyle = TextStyle::new(15.0, 680.0);
pub const TY_PAGE_TITLE: TextStyle = TextStyle::new(18.0, 660.0);
pub const TY_TITLE: TextStyle = TextStyle::new(13.5, 620.0);
pub const TY_METRIC: TextStyle = TextStyle::new(14.5, 650.0);
pub const TY_UI: TextStyle = TextStyle::new(12.5, 480.0);
pub const TY_UI_SEMI: TextStyle = TextStyle::new(12.5, 580.0);
pub const TY_SMALL: TextStyle = TextStyle::new(11.5, 480.0);
pub const TY_SMALL_SEMI: TextStyle = TextStyle::new(11.5, 600.0);
pub const TY_TINY: TextStyle = TextStyle::new(10.5, 520.0);
pub const TY_MONO: TextStyle = TextStyle::new(11.5, 460.0).mono();
pub const TY_MONO_TINY: TextStyle = TextStyle::new(10.5, 500.0).mono();

pub fn studio_kit() -> Kit {
    let mut k = Kit::from_palette_focus(
        PaletteSeed {
            bg: PAL.bg_side,
            fg: PAL.ink,
            accent: PAL.blue_bright,
        },
        PaletteFocus::Custom(PAL.blue_bright),
    );
    k.c.border_weak = PAL.border;
    k.c.border_base = PAL.border_mid;
    k.c.border_strong = PAL.border_hi;
    k.c.hover = PAL.bg_hover;
    k.c.bg_base = PAL.bg_side;
    k.c.layer_01 = PAL.bg_card;
    k.c.layer_02 = PAL.bg_card_hi;
    k.metrics.popup_backdrop = Some(PopupBackdrop::frosted(22.0, 0.94));
    k
}

pub fn obsidian_modal(e: El, radius: f32) -> El {
    e.radius(radius)
        .fill(rgba(18, 18, 22, 0.97))
        .border(1.0, PAL.border_hi)
        .backdrop_blur(24.0)
        .system_material(SystemMaterial::Popover)
        .shadow(18.0, 48.0, rgba(0, 0, 0, 0.72))
}

// ── Crisp 16pt Stroke SVG Icons ──────────────────────────────────────────

pub static IC_PHONE: Icon = Icon {
    name: "bs-phone",
    view: 16.0,
    body: r#"<rect x="4" y="1.6" width="8" height="12.8" rx="1.8" stroke="currentColor" stroke-width="1.35" fill="none"/><line x1="6.7" y1="12.2" x2="9.3" y2="12.2" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/>"#,
};

pub static IC_IPAD: Icon = Icon {
    name: "bs-ipad",
    view: 16.0,
    body: r#"<rect x="2.6" y="1.8" width="10.8" height="12.4" rx="1.6" stroke="currentColor" stroke-width="1.3" fill="none"/><line x1="6.4" y1="12.2" x2="9.6" y2="12.2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};

pub static IC_DUO: Icon = Icon {
    name: "bs-duo",
    view: 16.0,
    body: r#"<rect x="2" y="2.2" width="12" height="11.6" rx="1.7" stroke="currentColor" stroke-width="1.25" fill="none"/><line x1="8" y1="2.4" x2="8" y2="13.6" stroke="currentColor" stroke-width="1.15" stroke-dasharray="1.6 1.2"/>"#,
};

pub static IC_GRID: Icon = Icon {
    name: "bs-grid",
    view: 16.0,
    body: r#"<rect x="2.2" y="2.2" width="4.8" height="4.8" rx="1.1" stroke="currentColor" stroke-width="1.25" fill="none"/><rect x="9" y="2.2" width="4.8" height="4.8" rx="1.1" stroke="currentColor" stroke-width="1.25" fill="none"/><rect x="2.2" y="9" width="4.8" height="4.8" rx="1.1" stroke="currentColor" stroke-width="1.25" fill="none"/><rect x="9" y="9" width="4.8" height="4.8" rx="1.1" stroke="currentColor" stroke-width="1.25" fill="none"/>"#,
};

pub static IC_WRENCH: Icon = Icon {
    name: "bs-wrench",
    view: 16.0,
    body: r#"<path d="M9.8 4.2a3.3 3.3 0 0 1 4.1 4.1l-1.9-1.9-1.4 1.4 1.9 1.9a3.3 3.3 0 0 1-4.1-4.1L3.6 10.4a1.3 1.3 0 1 1-1.8-1.8l4.8-4.8z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_DOWNLOAD: Icon = Icon {
    name: "bs-download",
    view: 16.0,
    body: r#"<path d="M8 2.4v7.6M5.2 7.4L8 10.2l2.8-2.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.6 10.8v1.8c0 .6.5 1.1 1.1 1.1h8.6c.6 0 1.1-.5 1.1-1.1v-1.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_BOLT: Icon = Icon {
    name: "bs-bolt",
    view: 16.0,
    body: r#"<polygon points="8.8 1.8 2.8 9 7.8 9 7.2 14.2 13.2 7 8.2 7 8.8 1.8" stroke="currentColor" stroke-width="1.25" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_SLIDERS: Icon = Icon {
    name: "bs-sliders",
    view: 16.0,
    body: r#"<path d="M3.5 13.5V9.5M3.5 6.8V2.5M8 13.5V8M8 5.2V2.5M12.5 13.5V10.8M12.5 8V2.5" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/><path d="M2 9.5h3M6.5 5.2h3M11 10.8h3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};

pub static IC_HOME: Icon = Icon {
    name: "bs-home",
    view: 16.0,
    body: r#"<path d="M2.2 7.4L8 2.4l5.8 5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3.6 6.5v6.2c0 .5.4.9.9.9h7c.5 0 .9-.4.9-.9V6.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_LOCK: Icon = Icon {
    name: "bs-lock",
    view: 16.0,
    body: r#"<rect x="3.5" y="7.2" width="9" height="6.2" rx="1.5" stroke="currentColor" stroke-width="1.25" fill="none"/><path d="M5.5 7.2V5.3a2.5 2.5 0 0 1 5 0v1.9" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_VOL_UP: Icon = Icon {
    name: "bs-vol-up",
    view: 16.0,
    body: r#"<polygon points="7.6 3.5 4.4 6 2 6 2 10 4.4 10 7.6 12.5 7.6 3.5" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><path d="M10.2 5.7a3.2 3.2 0 0 1 0 4.6M12.2 3.8a5.8 5.8 0 0 1 0 8.4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_VOL_DN: Icon = Icon {
    name: "bs-vol-dn",
    view: 16.0,
    body: r#"<polygon points="8.2 3.5 5 6 2.6 6 2.6 10 5 10 8.2 12.5 8.2 3.5" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><path d="M10.8 5.7a3.2 3.2 0 0 1 0 4.6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_LAYERS: Icon = Icon {
    name: "bs-layers",
    view: 16.0,
    body: r#"<polygon points="8 2 2 5.2 8 8.4 14 5.2 8 2" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><polyline points="2 8.2 8 11.4 14 8.2" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/><polyline points="2 11.2 8 14.4 14 11.2" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_ROT_L: Icon = Icon {
    name: "bs-rot-l",
    view: 16.0,
    body: r#"<polyline points="2.2 3.2 2.2 6.8 5.8 6.8" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3.6 9.8a5 5 0 1 0 1.2-5.4L2.2 6.8" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_ROT_R: Icon = Icon {
    name: "bs-rot-r",
    view: 16.0,
    body: r#"<polyline points="13.8 3.2 13.8 6.8 10.2 6.8" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12.4 9.8a5 5 0 1 1-1.2-5.4l2.6 2.4" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" fill="none"/>"#,
};

pub static IC_KEYBOARD: Icon = Icon {
    name: "bs-kb",
    view: 16.0,
    body: r#"<rect x="1.8" y="3.8" width="12.4" height="8.4" rx="1.4" stroke="currentColor" stroke-width="1.25" fill="none"/><path d="M4.4 6.6h.8M7.6 6.6h.8M10.8 6.6h.8M5.2 9.6h5.6" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/>"#,
};

pub static IC_AX: Icon = Icon {
    name: "bs-ax",
    view: 16.0,
    body: r#"<path d="M3.2 8h6.4M7.2 5.4L9.8 8 7.2 10.6M12.6 4.2v7.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_PAUSE: Icon = Icon {
    name: "bs-pause",
    view: 16.0,
    body: r#"<rect x="4" y="3.2" width="2.8" height="9.6" rx="0.8" stroke="currentColor" stroke-width="1.25" fill="none"/><rect x="9.2" y="3.2" width="2.8" height="9.6" rx="0.8" stroke="currentColor" stroke-width="1.25" fill="none"/>"#,
};

pub static IC_PLAY: Icon = Icon {
    name: "bs-play",
    view: 16.0,
    body: r#"<polygon points="4.5 3 13 8 4.5 13 4.5 3" stroke="currentColor" stroke-width="1.25" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_STOP: Icon = Icon {
    name: "bs-stop",
    view: 16.0,
    body: r#"<rect x="3.5" y="3.5" width="9" height="9" rx="1.4" stroke="currentColor" stroke-width="1.3" fill="none"/>"#,
};

pub static IC_CAMERA: Icon = Icon {
    name: "bs-camera",
    view: 16.0,
    body: r#"<path d="M14 12.2a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 12.2V5.8A1.2 1.2 0 0 1 3.2 4.6h2.2l1.1-1.6h3l1.1 1.6h2.2A1.2 1.2 0 0 1 14 5.8v6.4z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" fill="none"/><circle cx="8" cy="8.8" r="2.2" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

pub static IC_THEME: Icon = Icon {
    name: "bs-theme",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="5.2" stroke="currentColor" stroke-width="1.25" fill="none"/><path d="M8 2.8v10.4a5.2 5.2 0 0 0 0-10.4z" fill="currentColor"/>"#,
};

pub static IC_SHARE: Icon = Icon {
    name: "bs-share",
    view: 16.0,
    body: r#"<circle cx="11.8" cy="3.6" r="1.8" stroke="currentColor" stroke-width="1.2" fill="none"/><circle cx="4.2" cy="8" r="1.8" stroke="currentColor" stroke-width="1.2" fill="none"/><circle cx="11.8" cy="12.4" r="1.8" stroke="currentColor" stroke-width="1.2" fill="none"/><path d="M5.8 7.1l4.4-2.6M5.8 8.9l4.4 2.6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static IC_MORE: Icon = Icon {
    name: "bs-more",
    view: 16.0,
    body: r#"<circle cx="3.8" cy="8" r="1.15" fill="currentColor"/><circle cx="8" cy="8" r="1.15" fill="currentColor"/><circle cx="12.2" cy="8" r="1.15" fill="currentColor"/>"#,
};

pub static IC_PLUS: Icon = Icon {
    name: "bs-plus",
    view: 16.0,
    body: r#"<path d="M8 3.2v9.6M3.2 8h9.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round"/>"#,
};

pub static IC_CHEV_RIGHT: Icon = Icon {
    name: "bs-chev-r",
    view: 16.0,
    body: r#"<polyline points="6 4 10 8 6 12" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_CHEV_DOWN: Icon = Icon {
    name: "bs-chev-d",
    view: 16.0,
    body: r#"<polyline points="4 6 8 10 12 6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_CHEV_LEFT: Icon = Icon {
    name: "bs-chev-l",
    view: 16.0,
    body: r#"<polyline points="10 4 6 8 10 12" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static IC_CLOSE: Icon = Icon {
    name: "bs-close",
    view: 16.0,
    body: r#"<path d="M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

pub static IC_TRASH: Icon = Icon {
    name: "bs-trash",
    view: 16.0,
    body: r#"<path d="M3 4.4h10M5.8 4.4V3.1c0-.5.4-.9.9-.9h2.6c.5 0 .9.4.9.9v1.3M4.4 4.4l.6 8.3c0 .6.5 1 1.1 1h3.8c.6 0 1.1-.4 1.1-1l.6-8.3" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
