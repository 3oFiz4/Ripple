use crate::components::icons::{IconButton, VectorIcon};
use crate::components::logo::{LogoBadge, LogoSource};
use crate::components::status_bar::StatusTelemetry;
use crate::components::window_controls::WindowControls;
use crate::state::{AppAction, AppState};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Layout, Pos2, RichText, Sense, Stroke, TextureHandle, Ui, Vec2, ViewportCommand};

/// Frameless top header bar styled after Vercel & TradingView:
/// Brand lockup + version badge | live telemetry status pills | settings + window controls.
pub struct TitleBar<'a> {
    state: &'a AppState,
    logo: Option<&'a TextureHandle>,
    metrics: ResponsiveMetrics,
}

impl<'a> TitleBar<'a> {
    pub fn new(
        state: &'a AppState,
        logo: Option<&'a TextureHandle>,
        metrics: ResponsiveMetrics,
    ) -> Self {
        Self {
            state,
            logo,
            metrics,
        }
    }

    pub fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;
        let s = self.metrics.scale;
        let bar_rect = ui.max_rect();

        // Background drag surface covering the entire Window Bar.
        let drag_resp = ui.interact(
            bar_rect,
            ui.id().with("titlebar_drag"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag_resp.double_clicked() {
            let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        }

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // Left padding + Logo
            ui.add_space((14.0 * s).clamp(10.0, 20.0));
            let logo_h = (18.0 * s).clamp(14.0, 24.0);
            let logo_source = match self.logo {
                Some(tex) => LogoSource::Texture(tex),
                None => LogoSource::Placeholder,
            };
            LogoBadge::new(logo_source, logo_h).show(ui);
            ui.add_space((9.0 * s).clamp(6.0, 14.0));

            // Brand name
            ui.label(
                RichText::new(&self.state.app_name)
                    .font(Fonts::bold((14.5 * s).clamp(12.0, 20.0)))
                    .color(Palette::TEXT_PRIMARY)
                    .extra_letter_spacing((0.6 * s).clamp(0.3, 1.2)),
            );
            ui.add_space((8.0 * s).clamp(5.0, 12.0));

            // Vercel-style bordered version pill
            show_version_pill(ui, &self.state.version, s);

            // Hairline vertical divider between brand and telemetry
            if self.metrics.show_full_status || self.metrics.compact_status {
                ui.add_space((14.0 * s).clamp(10.0, 20.0));
                draw_vertical_divider(ui, (16.0 * s).clamp(12.0, 22.0));
                ui.add_space((14.0 * s).clamp(10.0, 20.0));
            }

            // Runtime telemetry status pills
            StatusTelemetry::new(&self.state.status, self.metrics).show(ui);

            // Right-aligned controls: drawer toggle (narrow), settings gear, divider, window controls
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space((10.0 * s).clamp(6.0, 14.0));
                WindowControls::new(self.metrics).show(ui);

                ui.add_space((8.0 * s).clamp(6.0, 12.0));
                draw_vertical_divider(ui, (16.0 * s).clamp(12.0, 22.0));
                ui.add_space((8.0 * s).clamp(6.0, 12.0));

                let btn_size = Vec2::new((26.0 * s).clamp(22.0, 34.0), (24.0 * s).clamp(20.0, 32.0));
                let mut gear_btn = IconButton::new(
                    VectorIcon::SettingsGear,
                    btn_size,
                    if self.state.config_open {
                        Palette::TEXT_PRIMARY
                    } else {
                        Palette::TEXT_SECONDARY
                    },
                    Palette::TEXT_PRIMARY,
                )
                .glyph_scale(0.56)
                .hover_bg(Palette::HOVER_BG)
                .hover_border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
                .tooltip("Configuration");

                if self.state.config_open {
                    gear_btn = gear_btn
                        .bg(Palette::SURFACE_ELEVATED)
                        .border(Stroke::new(1.0, Palette::BORDER_STRONG));
                }

                if gear_btn.show(ui).clicked() {
                    action = Some(AppAction::ToggleConfig);
                }

                if !self.metrics.show_sidebar_inline {
                    ui.add_space((6.0 * s).clamp(4.0, 10.0));
                    let mut drawer_btn = IconButton::new(
                        VectorIcon::MenuBars,
                        btn_size,
                        if self.state.mobile_sidebar_open {
                            Palette::TEXT_PRIMARY
                        } else {
                            Palette::TEXT_SECONDARY
                        },
                        Palette::TEXT_PRIMARY,
                    )
                    .glyph_scale(0.58)
                    .hover_bg(Palette::HOVER_BG)
                    .hover_border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
                    .tooltip("Toggle scripts panel");

                    if self.state.mobile_sidebar_open {
                        drawer_btn = drawer_btn
                            .bg(Palette::SURFACE_ELEVATED)
                            .border(Stroke::new(1.0, Palette::BORDER_STRONG));
                    }

                    if drawer_btn.show(ui).clicked() {
                        action = Some(AppAction::ToggleDrawer);
                    }
                }
            });
        });

        action
    }
}

fn show_version_pill(ui: &mut Ui, version: &str, scale: f32) {
    let font = Fonts::regular((10.5 * scale).clamp(9.0, 13.5));
    let galley = ui.fonts(|f| f.layout_no_wrap(version.to_owned(), font, Palette::TEXT_MUTED));
    let pad_x = (6.0 * scale).clamp(4.0, 9.0);
    let h = (18.0 * scale).clamp(15.0, 24.0);
    let w = (galley.size().x + pad_x * 2.0).ceil();

    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            4.0,
            Palette::SURFACE_ELEVATED,
            Stroke::new(1.0, Palette::BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );
        let text_pos = Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, Palette::TEXT_MUTED);
    }
}

fn draw_vertical_divider(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, height), Sense::hover());
    if ui.is_rect_visible(rect) {
        let x = rect.center().x.round() + 0.5;
        ui.painter().line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, Palette::BORDER_SUBTLE),
        );
    }
}
