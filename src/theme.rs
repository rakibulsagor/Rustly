//! Rustly visual design system: colours, typography, icon codepoints and egui styling.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, Visuals,
};
use std::sync::Arc;

// --- Reference palette (Stitch design system) ---------------------------------

pub const ACCENT_HEX: u32 = 0xFF8A00;
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0F, 0x11, 0x15);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0xDC, 0x76, 0x00);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xFF, 0xED, 0xE3);

pub const DARK_BG: Color32 = Color32::from_rgb(0x0F, 0x11, 0x15);
pub const DARK_CARD: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x26);
pub const DARK_KEY: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x3A);
pub const DARK_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const DARK_MUTED: Color32 = Color32::from_rgb(0x8A, 0x8F, 0x98);
pub const DARK_BORDER: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x3A);

pub const LIGHT_BG: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xF8);
pub const LIGHT_CARD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const LIGHT_KEY: Color32 = Color32::from_rgb(0xE4, 0xE7, 0xEE);
pub const LIGHT_TEXT: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
pub const LIGHT_MUTED: Color32 = Color32::from_rgb(0x5E, 0x64, 0x70);
pub const LIGHT_BORDER: Color32 = Color32::from_rgb(0xE4, 0xE7, 0xEE);

pub const DANGER: Color32 = Color32::from_rgb(0xBA, 0x1A, 0x1A);
pub const SUCCESS: Color32 = Color32::from_rgb(0x2E, 0x7D, 0x32);

pub const RADIUS: u8 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentPreset {
    pub name: &'static str,
    pub rgb: [u8; 3],
}

pub const ACCENT_PRESETS: [AccentPreset; 5] = [
    AccentPreset {
        name: "Amber",
        rgb: [0xFF, 0x8A, 0x00],
    },
    AccentPreset {
        name: "Gold",
        rgb: [0xC4, 0x8A, 0x08],
    },
    AccentPreset {
        name: "Crimson",
        rgb: [0xBA, 0x1A, 0x1A],
    },
    AccentPreset {
        name: "Sand",
        rgb: [0xE5, 0xDC, 0xCD],
    },
    AccentPreset {
        name: "Slate",
        rgb: [0x5B, 0x64, 0x72],
    },
];

pub fn accent_name(rgb: [u8; 3]) -> &'static str {
    ACCENT_PRESETS
        .iter()
        .find(|p| p.rgb == rgb)
        .map(|p| p.name)
        .unwrap_or("Custom")
}

fn channel_luminance(c: u8) -> f32 {
    let s = f32::from(c) / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(rgb: [u8; 3]) -> f32 {
    0.2126 * channel_luminance(rgb[0])
        + 0.7152 * channel_luminance(rgb[1])
        + 0.0722 * channel_luminance(rgb[2])
}

/// Pick a readable foreground for an accent fill.
pub fn on_accent_for(rgb: [u8; 3]) -> Color32 {
    if relative_luminance(rgb) > 0.36 {
        ON_ACCENT
    } else {
        Color32::WHITE
    }
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub accent: [u8; 3],
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            dark: true,
            accent: ACCENT_PRESETS[0].rgb,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color32,
    pub card: Color32,
    pub key: Color32,
    pub key_pressed: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_pressed: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub field: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub scrim: Color32,
}

impl Theme {
    pub fn new(dark: bool, accent: [u8; 3]) -> Self {
        Self { dark, accent }
    }

    pub fn palette(&self) -> Palette {
        let accent = Color32::from_rgb(self.accent[0], self.accent[1], self.accent[2]);
        let on_accent = on_accent_for(self.accent);
        if self.dark {
            Palette {
                bg: DARK_BG,
                card: DARK_CARD,
                key: DARK_KEY,
                key_pressed: mix(DARK_KEY, DARK_TEXT, 0.10),
                text: DARK_TEXT,
                muted: DARK_MUTED,
                border: DARK_BORDER,
                accent,
                accent_pressed: mix(accent, Color32::BLACK, 0.14),
                on_accent,
                accent_soft: mix(DARK_CARD, accent, 0.18),
                field: mix(DARK_CARD, DARK_KEY, 0.5),
                danger: DANGER,
                success: Color32::from_rgb(0x4C, 0xAF, 0x50),
                scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 180),
            }
        } else {
            Palette {
                bg: LIGHT_BG,
                card: LIGHT_CARD,
                key: LIGHT_KEY,
                key_pressed: mix(LIGHT_KEY, LIGHT_TEXT, 0.10),
                text: LIGHT_TEXT,
                muted: LIGHT_MUTED,
                border: LIGHT_BORDER,
                accent,
                accent_pressed: mix(accent, Color32::BLACK, 0.14),
                on_accent,
                accent_soft: mix(LIGHT_CARD, accent, 0.12),
                field: mix(LIGHT_CARD, LIGHT_KEY, 0.6),
                danger: DANGER,
                success: SUCCESS,
                scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 90),
            }
        }
    }
}

// --- Typography & icons -------------------------------------------------------

pub fn display_family() -> FontFamily {
    FontFamily::Name("display".into())
}

pub fn icon_family() -> FontFamily {
    FontFamily::Name("icons".into())
}

pub fn font_display(size: f32) -> FontId {
    FontId::new(size, display_family())
}

pub fn font_body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn font_icon(size: f32) -> FontId {
    FontId::new(size, icon_family())
}

/// Material Symbols Outlined ligature names are mapped to their PUA codepoints
/// (egui's font stack does not run ligature substitution).
pub mod icons {
    pub const CALCULATE: &str = "\u{ea5f}";
    pub const ARROW_BACK: &str = "\u{e5c4}";
    pub const ARROW_FORWARD: &str = "\u{e5c8}";
    pub const STAR: &str = "\u{f09a}";
    pub const MENU: &str = "\u{e5d2}";
    pub const HISTORY: &str = "\u{e8b3}";
    pub const BACKSPACE: &str = "\u{e14a}";
    pub const EXPAND_MORE: &str = "\u{e5cf}";
    pub const EXPAND_LESS: &str = "\u{e5ce}";
    pub const SWAP_VERT: &str = "\u{e8d5}";
    pub const CONTENT_COPY: &str = "\u{e14d}";
    pub const CONTENT_PASTE: &str = "\u{e14f}";
    pub const CHECK: &str = "\u{e668}";
    pub const ADD: &str = "\u{e145}";
    pub const REFRESH: &str = "\u{e5d5}";
    pub const DELETE_SWEEP: &str = "\u{e16c}";
    pub const SETTINGS: &str = "\u{e8b8}";
    pub const DARK_MODE: &str = "\u{e51c}";
    pub const LIGHT_MODE: &str = "\u{e518}";
    pub const VISIBILITY: &str = "\u{e8f4}";
    pub const VISIBILITY_OFF: &str = "\u{e8f5}";
    pub const CLOSE: &str = "\u{e5cd}";
    pub const EDIT: &str = "\u{f097}";
    pub const INFO: &str = "\u{e88e}";
    pub const LOCK: &str = "\u{e899}";
    pub const KEY: &str = "\u{e73c}";
    pub const TUNE: &str = "\u{e429}";
    pub const CATEGORY: &str = "\u{e72c}";
    pub const TIMER: &str = "\u{e425}";
    pub const NUMBERS: &str = "\u{eac7}";
    pub const ERROR: &str = "\u{f8b6}";
    pub const WARNING: &str = "\u{f083}";
    pub const CHECK_CIRCLE: &str = "\u{f0be}";

    // Converter grid icons
    pub const CURRENCY_EXCHANGE: &str = "\u{eb70}";
    pub const STRAIGHTEN: &str = "\u{e41c}";
    pub const SCALE: &str = "\u{eb5f}";
    pub const SQUARE_FOOT: &str = "\u{ea49}";
    pub const SCHEDULE: &str = "\u{efd6}";
    pub const DATABASE: &str = "\u{f20e}";
    pub const SELL: &str = "\u{f05b}";
    pub const VOLUME: &str = "\u{f720}";
    pub const TAG: &str = "\u{e9ef}";
    pub const SPEED: &str = "\u{e9e4}";
    pub const THERMOSTAT: &str = "\u{f076}";
    pub const MONITOR_WEIGHT: &str = "\u{f039}";
    pub const LANDSCAPE: &str = "\u{e564}";
    pub const ACCOUNT_BALANCE: &str = "\u{e84f}";
    pub const SCHOOL: &str = "\u{e80c}";
    pub const CODE: &str = "\u{e86f}";
    pub const LAN: &str = "\u{eb2f}";
    pub const RECEIPT_LONG: &str = "\u{ef6e}";
    pub const ENHANCED_ENCRYPTION: &str = "\u{e63f}";
    pub const PAYMENTS: &str = "\u{ef63}";
    pub const SPELLCHECK: &str = "\u{e8ce}";
    pub const VOLUNTEER_ACTIVISM: &str = "\u{ea70}";
    pub const PASSWORD: &str = "\u{f042}";
    pub const FUNCTIONS: &str = "\u{e24a}";
    pub const DONE: &str = "\u{e876}";
    pub const SEARCH: &str = "\u{ef7a}";
    pub const RESTART_ALT: &str = "\u{f053}";
}

/// Install bundled fonts: Red Hat Text (display), Radio Canada Big (body),
/// Spline Sans Mono (monospace) and Material Symbols Outlined (icons).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        &mut fonts,
        "redhat",
        include_bytes!("../assets/fonts/RedHatText[wght].ttf"),
    );
    add(
        &mut fonts,
        "radiocanada",
        include_bytes!("../assets/fonts/RadioCanadaBig[wght].ttf"),
    );
    add(
        &mut fonts,
        "splinemono",
        include_bytes!("../assets/fonts/SplineSansMono[wght].ttf"),
    );
    add(
        &mut fonts,
        "material",
        include_bytes!("../assets/fonts/MaterialSymbolsOutlined.ttf"),
    );

    let default_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let default_mono = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut prop = vec!["radiocanada".to_string(), "redhat".to_string()];
    prop.extend(default_prop.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);

    let mut display = vec!["redhat".to_string(), "radiocanada".to_string()];
    display.extend(default_prop.iter().cloned());
    fonts.families.insert(display_family(), display);

    let mut mono = vec!["splinemono".to_string()];
    mono.extend(default_mono.iter().cloned());
    fonts.families.insert(FontFamily::Monospace, mono);

    fonts
        .families
        .insert(icon_family(), vec!["material".to_string()]);

    ctx.set_fonts(fonts);
}

/// Apply palette + spacing to egui's global style.
pub fn apply_style(ctx: &egui::Context, theme: Theme) {
    let pal = theme.palette();
    let mut visuals = if theme.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = theme.dark;
    visuals.panel_fill = pal.bg;
    visuals.window_fill = pal.bg;
    visuals.window_stroke = Stroke::NONE;
    visuals.extreme_bg_color = pal.card;
    visuals.faint_bg_color = pal.card;
    visuals.text_edit_bg_color = Some(pal.card);
    visuals.override_text_color = Some(pal.text);
    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = Stroke::new(1.0, pal.on_accent);
    visuals.hyperlink_color = pal.accent;
    visuals.warn_fg_color = pal.accent;

    let widgets = &mut visuals.widgets;
    for w in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        w.bg_fill = pal.card;
        w.weak_bg_fill = pal.card;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.0, pal.text);
        w.corner_radius = CornerRadius::same(RADIUS);
        w.expansion = 0.0;
    }
    widgets.hovered.bg_fill = pal.key;
    widgets.hovered.weak_bg_fill = pal.key;
    widgets.active.bg_fill = pal.key_pressed;
    widgets.active.weak_bg_fill = pal.key_pressed;
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.muted);
    widgets.open.bg_fill = pal.key;

    ctx.set_theme(if theme.dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.window_margin = Margin::same(0);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.combo_width = 160.0;
        style.spacing.interact_size = egui::vec2(40.0, 40.0);
        style.spacing.scroll.bar_width = 3.0;
        style
            .text_styles
            .insert(TextStyle::Heading, font_display(24.0));
        style.text_styles.insert(TextStyle::Body, font_body(14.0));
        style.text_styles.insert(TextStyle::Button, font_body(15.0));
        style.text_styles.insert(TextStyle::Small, font_body(12.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, font_mono(14.0));
    });
}
