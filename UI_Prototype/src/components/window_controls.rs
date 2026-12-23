use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Color32, Layout, Response, Sense, TextFormat, Ui, Vec2, ViewportCommand};

/// Bracketed text window-control button: `[ _ ]`, `[ □ ]`, `[ X ]`.
/// Shows a faint translucent background tint on hover (white for min/max, red for close).
struct BracketControlButton<'a> {
    glyph: &'a str,
    glyph_color: Color32,
    glyph_hover_color: Color32,
    hover_bg: Color32,
    font_size: f32,
    btn_height: f32,
    tooltip: &'a str,
}

impl<'a> BracketControlButton<'a> {
    fn build_job(&self, bracket_color: Color32, glyph_color: Color32) -> egui::text::LayoutJob {
        let mut job = egui::text::LayoutJob::default();
        let bracket_fmt = TextFormat {
            font_id: Fonts::light(self.font_size),
            color: bracket_color,
            valign: Align::Center,
            ..Default::default()
        };
        let glyph_fmt = TextFormat {
            font_id: Fonts::regular(self.font_size),
            color: glyph_color,
            valign: Align::Center,
            ..Default::default()
        };

        job.append("[ ", 0.0, bracket_fmt.clone());
        job.append(self.glyph, 0.0, glyph_fmt);
        job.append(" ]", 0.0, bracket_fmt);
        job
    }

    fn measure_width(&self, ui: &Ui) -> f32 {
        let galley = ui.fonts(|f| f.layout_job(self.build_job(Palette::CTRL_BRACKET, self.glyph_color)));
        let pad_x = (6.0 * (self.font_size / 13.0)).clamp(4.0, 9.0);
        (galley.size().x + pad_x * 2.0).ceil()
    }

    fn show(self, ui: &mut Ui) -> Response {
        let width = self.measure_width(ui);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, self.btn_height), Sense::click());
        let response = response.on_hover_text(self.tooltip);

        if ui.is_rect_visible(rect) {
            let hovered = response.hovered() || response.is_pointer_button_down_on();
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                ui.painter().rect_filled(rect, 2.0, self.hover_bg);
            }

            let job = if hovered {
                let hover_bracket_color = if self.glyph_hover_color == Palette::CTRL_CLOSE_HOVER {
                    Palette::CTRL_CLOSE_HOVER
                } else {
                    Palette::CTRL_ICON_HOVER
                };
                self.build_job(hover_bracket_color, self.glyph_hover_color)
            } else {
                self.build_job(Palette::CTRL_BRACKET, self.glyph_color)
            };

            let galley = ui.fonts(|f| f.layout_job(job));
            let text_pos = egui::Pos2::new(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            );
            ui.painter().galley(text_pos, galley, Color32::WHITE);
        }

        response
    }
}

/// Custom frameless window controls rendered as bracketed text: `[ _ ]`, `[ □ ]`, `[ X ]`.
pub struct WindowControls {
    metrics: ResponsiveMetrics,
}

impl WindowControls {
    pub fn new(metrics: ResponsiveMetrics) -> Self {
        Self { metrics }
    }

    pub fn show(self, ui: &mut Ui) {
        let s = self.metrics.scale;
        let font_size = (13.0 * s).clamp(10.5, 16.5);
        let btn_height = (self.metrics.titlebar_h - 6.0).max(18.0);
        let gap = (6.0 * s).clamp(4.0, 10.0);
        let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));

        let min_btn = BracketControlButton {
            glyph: "_",
            glyph_color: Palette::CTRL_ICON,
            glyph_hover_color: Palette::CTRL_ICON_HOVER,
            hover_bg: Palette::CTRL_HOVER_WHITE_BG,
            font_size,
            btn_height,
            tooltip: "Minimize",
        };
        let max_btn = BracketControlButton {
            glyph: "\u{25A1}",
            glyph_color: Palette::CTRL_ICON,
            glyph_hover_color: Palette::CTRL_ICON_HOVER,
            hover_bg: Palette::CTRL_HOVER_WHITE_BG,
            font_size,
            btn_height,
            tooltip: if is_maximized { "Restore" } else { "Maximize" },
        };
        let close_btn = BracketControlButton {
            glyph: "X",
            glyph_color: Palette::CTRL_CLOSE_RED,
            glyph_hover_color: Palette::CTRL_CLOSE_HOVER,
            hover_bg: Palette::CTRL_HOVER_RED_BG,
            font_size,
            btn_height,
            tooltip: "Close",
        };

        // Pre-measure exact group width so right-to-left placement never clips off the right edge.
        let total_w =
            min_btn.measure_width(ui) + max_btn.measure_width(ui) + close_btn.measure_width(ui) + gap * 2.0;

        let (group_rect, _) =
            ui.allocate_exact_size(Vec2::new(total_w, btn_height), Sense::hover());
        let mut group_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        group_ui.spacing_mut().item_spacing.x = gap;

        if min_btn.show(&mut group_ui).clicked() {
            group_ui
                .ctx()
                .send_viewport_cmd(ViewportCommand::Minimized(true));
        }

        if max_btn.show(&mut group_ui).clicked() {
            group_ui
                .ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
        }

        if close_btn.show(&mut group_ui).clicked() {
            group_ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
