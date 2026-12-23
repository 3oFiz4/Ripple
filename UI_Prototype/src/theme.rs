use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, Visuals};
use std::path::Path;

/// Vercel Geist + TradingView dark obsidian color system.
#[allow(dead_code)]
pub struct Palette;

#[allow(dead_code)]
impl Palette {
    // Core Surface Hierarchy (OLED canvas -> matte chrome -> elevated pills)
    pub const PURE_BLACK: Color32 = Color32::from_rgb(0, 0, 0);
    pub const SURFACE_CHROME: Color32 = Color32::from_rgb(10, 10, 10);
    pub const SURFACE_ELEVATED: Color32 = Color32::from_rgb(17, 17, 17);
    pub const HOVER_BG: Color32 = Color32::from_rgb(24, 24, 24);
    pub const ACTIVE_BG: Color32 = Color32::from_rgb(34, 34, 34);

    // Hairline Borders
    pub const BORDER_HAIRLINE: Color32 = Color32::from_rgb(31, 31, 31);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(42, 42, 42);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(63, 63, 70);

    // Typography Hierarchy (Zinc scale)
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(250, 250, 250);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(161, 161, 170);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(113, 113, 122);
    pub const TEXT_SUBTLE: Color32 = Color32::from_rgb(82, 82, 91);

    // Semantic Accents
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(34, 197, 94);
    pub const ACCENT_GREEN_HOVER: Color32 = Color32::from_rgb(74, 222, 128);
    pub const ACCENT_GREEN_BG: Color32 = Color32::from_rgb(7, 30, 18);
    pub const ACCENT_GREEN_BORDER: Color32 = Color32::from_rgb(20, 83, 45);

    pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
    pub const ACCENT_RED_HOVER: Color32 = Color32::from_rgb(248, 113, 113);
    pub const ACCENT_RED_BG: Color32 = Color32::from_rgb(35, 11, 14);
    pub const ACCENT_RED_BORDER: Color32 = Color32::from_rgb(92, 27, 34);

    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(59, 130, 246);

    // Legacy aliases mapped to the refined palette
    pub const BRAND_WHITE: Color32 = Self::TEXT_PRIMARY;
    pub const VERSION_GRAY: Color32 = Self::TEXT_MUTED;
    pub const STATUS_LABEL: Color32 = Self::TEXT_SECONDARY;
    pub const STATUS_SLASH: Color32 = Self::TEXT_SUBTLE;
    pub const STATUS_PLUS: Color32 = Self::TEXT_SUBTLE;
    pub const STATUS_RED: Color32 = Self::ACCENT_RED;
    pub const STATUS_GREEN: Color32 = Self::ACCENT_GREEN;

    // Window Controls
    pub const CTRL_ICON: Color32 = Self::TEXT_SECONDARY;
    pub const CTRL_ICON_HOVER: Color32 = Self::TEXT_PRIMARY;
    pub const CTRL_BRACKET: Color32 = Self::TEXT_SUBTLE;
    pub const CTRL_HOVER_WHITE_BG: Color32 = Self::HOVER_BG;
    pub const CTRL_CLOSE_RED: Color32 = Self::ACCENT_RED;
    pub const CTRL_CLOSE_HOVER: Color32 = Self::ACCENT_RED_HOVER;
    pub const CTRL_HOVER_RED_BG: Color32 = Self::ACCENT_RED_BG;

    // Editor & Gutter
    pub const LINE_NUMBER: Color32 = Self::TEXT_SUBTLE;
    pub const GUTTER_LINE: Color32 = Self::BORDER_HAIRLINE;
    pub const FILENAME_DIM: Color32 = Self::TEXT_SECONDARY;

    // Action Icons
    pub const PLAY_GREEN: Color32 = Self::ACCENT_GREEN;
    pub const PLAY_GREEN_HOVER: Color32 = Self::ACCENT_GREEN_HOVER;
    pub const ICON_GRAY: Color32 = Self::TEXT_MUTED;
    pub const ICON_GRAY_HOVER: Color32 = Self::TEXT_PRIMARY;
    pub const INJECTOR_IDLE: Color32 = Self::TEXT_MUTED;
    pub const INJECTOR_HOVER: Color32 = Self::TEXT_PRIMARY;

    // Sidebar
    pub const SCRIPT_TEXT: Color32 = Self::TEXT_SECONDARY;
    pub const SCRIPT_ACTIVE_RED: Color32 = Self::TEXT_PRIMARY;
    pub const ROW_DIVIDER: Color32 = Self::BORDER_HAIRLINE;
    pub const ROW_DIVIDER_SUBTLE: Color32 = Self::BORDER_HAIRLINE;
}

/// Named font families configured at startup (JetBrains Mono variants with built-in fallback).
pub struct Fonts;

impl Fonts {
    pub const REGULAR: &'static str = "jb_regular";
    pub const BOLD: &'static str = "jb_bold";
    pub const ITALIC: &'static str = "jb_italic";
    pub const BOLD_ITALIC: &'static str = "jb_bold_italic";
    pub const LIGHT: &'static str = "jb_light";

    pub fn regular(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(Self::REGULAR.into()))
    }

    pub fn bold(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(Self::BOLD.into()))
    }

    pub fn italic(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(Self::ITALIC.into()))
    }

    pub fn bold_italic(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(Self::BOLD_ITALIC.into()))
    }

    pub fn light(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(Self::LIGHT.into()))
    }
}

/// Responsive layout metrics computed dynamically from the current viewport size.
/// UI scale stays locked to the user's configured `ui_scale` so window resizes reflow cleanly.
#[derive(Debug, Clone, Copy)]
pub struct ResponsiveMetrics {
    pub scale: f32,
    pub titlebar_h: f32,
    pub subheader_h: f32,
    pub bottombar_h: f32,
    pub sidebar_w: f32,
    pub show_sidebar_inline: bool,
    pub show_full_status: bool,
    pub compact_status: bool,
    pub gutter_w: f32,
    pub code_font_size: f32,
    pub line_num_font_size: f32,
    pub line_height: f32,
    pub outer_margin_right: f32,
    pub editor_sidebar_gap: f32,
}

impl ResponsiveMetrics {
    pub const BASE_WIDTH: f32 = 1342.0;
    pub const BASE_HEIGHT: f32 = 747.0;

    pub fn from_rect(rect: egui::Rect, ui_scale: f32) -> Self {
        let w = rect.width().max(320.0);

        // Keep UI scale strictly tied to the user's configured scale so resizing
        // the window reflows panels instead of zooming fonts and controls.
        let scale = ui_scale.clamp(0.70, 1.45);

        let show_sidebar_inline = w >= 660.0;
        let sidebar_w = if show_sidebar_inline {
            (256.0 * scale).clamp(210.0, 340.0).min(w * 0.38)
        } else {
            w * 0.92
        };

        let titlebar_h = (38.0 * scale).clamp(30.0, 52.0);
        let subheader_h = (36.0 * scale).clamp(28.0, 48.0);
        let bottombar_h = (36.0 * scale).clamp(28.0, 48.0);
        let gutter_w = (50.0 * scale).clamp(38.0, 72.0);
        let code_font_size = (13.5 * scale).clamp(11.0, 20.0);
        let line_num_font_size = (12.0 * scale).clamp(10.0, 17.0);
        let line_height = (21.0 * scale).clamp(16.0, 30.0);

        Self {
            scale,
            titlebar_h,
            subheader_h,
            bottombar_h,
            sidebar_w,
            show_sidebar_inline,
            show_full_status: w >= (960.0 * scale.max(1.0)),
            compact_status: w >= (700.0 * scale.max(1.0)) && w < (960.0 * scale.max(1.0)),
            gutter_w,
            code_font_size,
            line_num_font_size,
            line_height,
            outer_margin_right: 0.0,
            editor_sidebar_gap: 0.0,
        }
    }
}

/// Apply Vercel/TradingView obsidian dark theme visuals and register JetBrains Mono fonts.
pub fn configure_theme(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(Palette::TEXT_PRIMARY);
    visuals.panel_fill = Palette::PURE_BLACK;
    visuals.window_fill = Palette::SURFACE_ELEVATED;
    visuals.extreme_bg_color = Palette::PURE_BLACK;
    visuals.faint_bg_color = Palette::SURFACE_CHROME;
    visuals.code_bg_color = Palette::PURE_BLACK;
    visuals.window_stroke = Stroke::new(1.0, Palette::BORDER_SUBTLE);
    visuals.window_corner_radius = egui::CornerRadius::same(6);
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = Palette::SURFACE_CHROME;
    visuals.widgets.noninteractive.weak_bg_fill = Palette::SURFACE_CHROME;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Palette::BORDER_HAIRLINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Palette::TEXT_SECONDARY);

    visuals.widgets.inactive.bg_fill = Palette::SURFACE_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = Palette::SURFACE_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Palette::BORDER_SUBTLE);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);

    visuals.widgets.hovered.bg_fill = Palette::HOVER_BG;
    visuals.widgets.hovered.weak_bg_fill = Palette::HOVER_BG;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Palette::BORDER_STRONG);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);

    visuals.widgets.active.bg_fill = Palette::ACTIVE_BG;
    visuals.widgets.active.weak_bg_fill = Palette::ACTIVE_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, Palette::TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(5);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(59, 130, 246, 56);
    visuals.selection.stroke = Stroke::new(1.0, Palette::TEXT_PRIMARY);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.window_margin = Margin::ZERO;
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.scroll.bar_width = 5.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);
}

fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();

    let load_first = |candidates: &[&str]| -> Option<Vec<u8>> {
        for path in candidates {
            if Path::new(path).exists() {
                if let Ok(bytes) = std::fs::read(path) {
                    return Some(bytes);
                }
            }
        }
        None
    };

    let variants: &[(&str, &[&str])] = &[
        (
            Fonts::REGULAR,
            &[
                "assets/fonts/JetBrainsMono-Regular.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Regular.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFont-Regular.ttf",
                r"C:\Windows\Fonts\JetBrainsMono-Regular.ttf",
                r"C:\Windows\Fonts\consola.ttf",
            ],
        ),
        (
            Fonts::BOLD,
            &[
                "assets/fonts/JetBrainsMono-SemiBold.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-SemiBold.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Medium.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Bold.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFont-SemiBold.ttf",
                r"C:\Windows\Fonts\consolab.ttf",
            ],
        ),
        (
            Fonts::ITALIC,
            &[
                "assets/fonts/JetBrainsMono-Italic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Italic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFont-Italic.ttf",
                r"C:\Windows\Fonts\consolai.ttf",
            ],
        ),
        (
            Fonts::BOLD_ITALIC,
            &[
                "assets/fonts/JetBrainsMono-SemiBoldItalic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-SemiBoldItalic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-MediumItalic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-BoldItalic.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFont-SemiBoldItalic.ttf",
                r"C:\Windows\Fonts\consolaz.ttf",
            ],
        ),
        (
            Fonts::LIGHT,
            &[
                "assets/fonts/JetBrainsMono-Light.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Light.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFont-Light.ttf",
                r"C:\Windows\Fonts\JetBrainsMonoNerdFontMono-Regular.ttf",
                r"C:\Windows\Fonts\consola.ttf",
            ],
        ),
    ];

    let default_mono = defs
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    for (family_name, candidates) in variants {
        let mut chain = Vec::new();
        if let Some(bytes) = load_first(candidates) {
            defs.font_data
                .insert((*family_name).to_owned(), FontData::from_owned(bytes).into());
            chain.push((*family_name).to_owned());
        }
        chain.extend(default_mono.iter().cloned());
        defs.families
            .insert(FontFamily::Name((*family_name).into()), chain);
    }

    // Also make JetBrains Mono Regular the primary Monospace & Proportional font so all widgets match.
    if defs.font_data.contains_key(Fonts::REGULAR) {
        if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
            mono.insert(0, Fonts::REGULAR.to_owned());
        }
        if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
            prop.insert(0, Fonts::REGULAR.to_owned());
        }
    }

    ctx.set_fonts(defs);
}
