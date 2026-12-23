use crate::components::icons::{IconButton, VectorIcon};
use crate::components::logo::{LogoBadge, LogoSource};
use crate::components::status_bar::StatusTelemetry;
use crate::components::window_controls::WindowControls;
use crate::state::{AppAction, AppState};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Layout, RichText, Sense, TextureHandle, Ui, Vec2, ViewportCommand};

/// Frameless top Window Bar:
/// Compact height matching status text height + small vertical padding,
/// vertically centering Logo (`icon.png`), `Ripple` + `v1.1`, `StatusTelemetry`,
/// and bracketed `WindowControls` (`[ _ ]`, `[ □ ]`, `[ X ]`).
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

            // Left margin & exported logo (`asset/1x/icon.png`) resized to fit the compact bar
            ui.add_space((14.0 * s).clamp(8.0, 20.0));
            let logo_h = (17.0 * s).clamp(14.0, 22.0);
            let logo_source = match self.logo {
                Some(tex) => LogoSource::Texture(tex),
                None => LogoSource::Placeholder,
            };
            LogoBadge::new(logo_source, logo_h).show(ui);
            ui.add_space((10.0 * s).clamp(6.0, 14.0));

            // Brand Title: `Ripple` and `v1.1` vertically center-aligned on the bar midline
            ui.label(
                RichText::new(&self.state.app_name)
                    .font(Fonts::bold((16.0 * s).clamp(13.0, 20.0)))
                    .color(Palette::BRAND_WHITE)
                    .extra_letter_spacing((1.8 * s).clamp(0.8, 2.4)),
            );
            ui.add_space((4.0 * s).clamp(2.0, 6.0));
            ui.label(
                RichText::new(&self.state.version)
                    .font(Fonts::light((12.0 * s).clamp(9.5, 15.0)))
                    .color(Palette::VERSION_GRAY)
                    .extra_letter_spacing((0.6 * s).clamp(0.3, 1.0)),
            );

            // Responsive gap before telemetry strip
            let status_gap = (44.0 * s).clamp(14.0, 60.0);
            ui.add_space(status_gap);

            // Runtime telemetry indicators (`/ RBX_DAEMON: ... / + ...`)
            StatusTelemetry::new(&self.state.status, self.metrics).show(ui);

            // Right-aligned bracketed window controls (`[ _ ]`, `[ □ ]`, `[ X ]`)
            // with mini gray Configuration gear icon right before `[ _ ]`.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space((12.0 * s).clamp(8.0, 18.0));
                WindowControls::new(self.metrics).show(ui);

                // Mini gray-ish Configuration gear icon right before `[ _ ]`
                ui.add_space((8.0 * s).clamp(5.0, 12.0));
                let gear_btn_size = Vec2::splat((20.0 * s).clamp(16.0, 26.0));
                let gear_idle = if self.state.config_open {
                    Palette::BRAND_WHITE
                } else {
                    eframe::egui::Color32::from_rgb(138, 138, 138)
                };
                if IconButton::new(
                    VectorIcon::SettingsGear,
                    gear_btn_size,
                    gear_idle,
                    Palette::CTRL_ICON_HOVER,
                )
                .glyph_scale(0.68)
                .tooltip("Configuration")
                .show(ui)
                .clicked()
                {
                    action = Some(AppAction::ToggleConfig);
                }

                if !self.metrics.show_sidebar_inline {
                    ui.add_space(10.0);
                    if IconButton::new(
                        VectorIcon::MenuBars,
                        Vec2::splat((18.0 * s).clamp(16.0, 22.0)),
                        Palette::CTRL_ICON,
                        Palette::CTRL_ICON_HOVER,
                    )
                    .tooltip("Toggle scripts panel")
                    .show(ui)
                    .clicked()
                    {
                        action = Some(AppAction::ToggleDrawer);
                    }
                }
            });
        });

        action
    }
}
