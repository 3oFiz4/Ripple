use crate::components::icons::{IconButton, VectorIcon};
use crate::theme::{Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Layout, Sense, Stroke, Ui, Vec2, ViewportCommand};

/// Clean geometric frameless window controls (Minimize, Maximize/Restore, Close)
/// styled with Vercel/TradingView hover pills.
pub struct WindowControls {
    metrics: ResponsiveMetrics,
}

impl WindowControls {
    pub fn new(metrics: ResponsiveMetrics) -> Self {
        Self { metrics }
    }

    pub fn show(self, ui: &mut Ui) {
        let s = self.metrics.scale;
        let btn_w = (28.0 * s).clamp(22.0, 38.0);
        let btn_h = (24.0 * s).clamp(20.0, 32.0);
        let gap = (4.0 * s).clamp(2.0, 6.0);
        let stroke_w = (1.3 * s).clamp(1.1, 1.8);
        let btn_size = Vec2::new(btn_w, btn_h);
        let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));

        let total_w = btn_w * 3.0 + gap * 2.0;
        let (group_rect, _) =
            ui.allocate_exact_size(Vec2::new(total_w, btn_h), Sense::hover());
        let mut group_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        group_ui.spacing_mut().item_spacing.x = gap;

        if IconButton::new(
            VectorIcon::Minimize,
            btn_size,
            Palette::TEXT_SECONDARY,
            Palette::TEXT_PRIMARY,
        )
        .glyph_scale(0.56)
        .stroke_width(stroke_w)
        .hover_bg(Palette::HOVER_BG)
        .hover_border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
        .tooltip("Minimize")
        .show(&mut group_ui)
        .clicked()
        {
            group_ui
                .ctx()
                .send_viewport_cmd(ViewportCommand::Minimized(true));
        }

        let (max_icon, max_tip) = if is_maximized {
            (VectorIcon::Restore, "Restore")
        } else {
            (VectorIcon::Maximize, "Maximize")
        };

        if IconButton::new(
            max_icon,
            btn_size,
            Palette::TEXT_SECONDARY,
            Palette::TEXT_PRIMARY,
        )
        .glyph_scale(0.56)
        .stroke_width(stroke_w)
        .hover_bg(Palette::HOVER_BG)
        .hover_border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
        .tooltip(max_tip)
        .show(&mut group_ui)
        .clicked()
        {
            group_ui
                .ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
        }

        if IconButton::new(
            VectorIcon::Close,
            btn_size,
            Palette::TEXT_SECONDARY,
            Palette::ACCENT_RED_HOVER,
        )
        .glyph_scale(0.56)
        .stroke_width(stroke_w)
        .hover_bg(Palette::ACCENT_RED_BG)
        .hover_border(Stroke::new(1.0, Palette::ACCENT_RED_BORDER))
        .tooltip("Close")
        .show(&mut group_ui)
        .clicked()
        {
            group_ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
