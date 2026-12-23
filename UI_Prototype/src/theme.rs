use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, Visuals};
use std::path::Path;

/// Exact color palette sampled from the Ripple UI reference design.
pub struct Palette;

impl Palette {
    pub const PURE_BLACK: Color32 = Color32::from_rgb(0, 0, 0);
    pub const HOVER_BG: Color32 = Color32::from_rgb(16, 16, 16);
    pub const ACTIVE_BG: Color32 = Color32::from_rgb(24, 24, 24);

    // Brand & Title Bar
    pub const BRAND_WHITE: Color32 = Color32::from_rgb(255, 255, 255);
    pub const VERSION_GRAY: Color32 = Color32::from_rgb(128, 128, 128);
    pub const STATUS_LABEL: Color32 = Color32::from_rgb(189, 189, 189);
    pub const STATUS_SLASH: Color32 = Color32::from_rgb(142, 142, 142);
    pub const STATUS_PLUS: Color32 = Color32::from_rgb(92, 92, 92);
    pub const STATUS_RED: Color32 = Color32::from_rgb(224, 27, 34);
    pub const STATUS_GREEN: Color32 = Color32::from_rgb(47, 149, 62);

    // Window Controls
    pub const CTRL_ICON: Color32 = Color32::from_rgb(186, 186, 186);
    pub const CTRL_ICON_HOVER: Color32 = Color32::from_rgb(255, 255, 255);
    pub const CTRL_BRACKET: Color32 = Color32::from_rgb(122, 122, 122);
    pub const CTRL_HOVER_WHITE_BG: Color32 = Color32::from_rgba_premultiplied(28, 28, 28, 28);
    pub const CTRL_CLOSE_RED: Color32 = Color32::from_rgb(233, 28, 36);
    pub const CTRL_CLOSE_HOVER: Color32 = Color32::from_rgb(255, 72, 78);
    pub const CTRL_HOVER_RED_BG: Color32 = Color32::from_rgba_premultiplied(40, 5, 6, 44);

    // Editor & Gutter
    pub const LINE_NUMBER: Color32 = Color32::from_rgb(208, 208, 208);
    pub const GUTTER_LINE: Color32 = Color32::from_rgb(109, 109, 109);
    pub const FILENAME_DIM: Color32 = Color32::from_rgb(58, 58, 58);

    // Action Icons
    pub const PLAY_GREEN: Color32 = Color32::from_rgb(0, 146, 69);
    pub const PLAY_GREEN_HOVER: Color32 = Color32::from_rgb(38, 196, 102);
    pub const ICON_GRAY: Color32 = Color32::from_rgb(94, 94, 94);
    pub const ICON_GRAY_HOVER: Color32 = Color32::from_rgb(185, 185, 185);
    pub const INJECTOR_IDLE: Color32 = Color32::from_rgb(66, 66, 66);
    pub const INJECTOR_HOVER: Color32 = Color32::from_rgb(155, 155, 155);

    // Sidebar
    pub const SCRIPT_TEXT: Color32 = Color32::from_rgb(232, 232, 232);
    pub const SCRIPT_ACTIVE_RED: Color32 = Color32::from_rgb(237, 28, 36);
    pub const ROW_DIVIDER: Color32 = Color32::from_rgb(66, 66, 66);
    pub const ROW_DIVIDER_SUBTLE: Color32 = Color32::from_rgb(44, 44, 44);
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
/// Baseline reference viewport: 1342 x 747.
#[derive(Debug, Clone, Copy)]
pub struct ResponsiveMetrics {
    pub scale: f32,
    pub titlebar_h: f32,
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

        let show_sidebar_inline = w >= 640.0;
        let sidebar_w = if show_sidebar_inline {
            (256.0 * scale).clamp(200.0, 340.0).min(w * 0.38)
        } else {
            w * 0.92
        };

        // Compact Window Bar height: matches status text height + small vertical padding.
        let titlebar_h = (30.0 * scale).clamp(24.0, 44.0);
        let gutter_w = (46.0 * scale).clamp(34.0, 68.0);
        // Smaller, crisp code font size (not too small) paired with matching line pitch.
        let code_font_size = (14.5 * scale).clamp(11.0, 22.0);
        let line_num_font_size = (12.5 * scale).clamp(10.0, 18.0);
        let line_height = (21.5 * scale).clamp(16.0, 32.0);

        Self {
            scale,
            titlebar_h,
            sidebar_w,
            show_sidebar_inline,
            show_full_status: w >= (920.0 * scale.max(1.0)),
            compact_status: w >= (680.0 * scale.max(1.0)) && w < (920.0 * scale.max(1.0)),
            gutter_w,
            code_font_size,
            line_num_font_size,
            line_height,
            outer_margin_right: (16.0 * scale).clamp(10.0, 24.0),
            editor_sidebar_gap: (18.0 * scale).clamp(10.0, 28.0),
        }
    }
}

/// Apply pure black theme visuals and register JetBrains Mono font families.
pub fn configure_theme(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(Palette::BRAND_WHITE);
    visuals.panel_fill = Palette::PURE_BLACK;
    visuals.window_fill = Palette::PURE_BLACK;
    visuals.extreme_bg_color = Palette::PURE_BLACK;
    visuals.faint_bg_color = Palette::PURE_BLACK;
    visuals.code_bg_color = Palette::PURE_BLACK;
    visuals.window_stroke = Stroke::NONE;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = Palette::PURE_BLACK;
    visuals.widgets.noninteractive.weak_bg_fill = Palette::PURE_BLACK;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;

    visuals.widgets.inactive.bg_fill = Palette::PURE_BLACK;
    visuals.widgets.inactive.weak_bg_fill = Palette::PURE_BLACK;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    visuals.widgets.hovered.bg_fill = Palette::HOVER_BG;
    visuals.widgets.hovered.weak_bg_fill = Palette::HOVER_BG;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;

    visuals.widgets.active.bg_fill = Palette::ACTIVE_BG;
    visuals.widgets.active.weak_bg_fill = Palette::ACTIVE_BG;
    visuals.widgets.active.bg_stroke = Stroke::NONE;

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(237, 28, 36, 64);
    visuals.selection.stroke = Stroke::new(1.0, Palette::BRAND_WHITE);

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
