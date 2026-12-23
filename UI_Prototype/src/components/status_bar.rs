use crate::state::RuntimeStatus;
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Ui, Vec2};

/// Vercel/TradingView-style status telemetry pill:
/// `[ ●  DAEMON  running ]` with subtle 1px border and semantic status dot.
struct StatusPill<'a> {
    label: &'a str,
    value: &'a str,
    is_ok: bool,
    font_size: f32,
    pill_height: f32,
}

impl<'a> StatusPill<'a> {
    fn show(self, ui: &mut Ui) {
        let dot_color = if self.is_ok {
            Palette::ACCENT_GREEN
        } else {
            Palette::ACCENT_RED
        };
        let value_color = if self.is_ok {
            Palette::ACCENT_GREEN
        } else {
            Palette::TEXT_SECONDARY
        };

        let mut job = egui::text::LayoutJob::default();
        job.append(
            self.label,
            0.0,
            egui::TextFormat {
                font_id: Fonts::regular(self.font_size),
                color: Palette::TEXT_MUTED,
                ..Default::default()
            },
        );
        job.append(
            "  ",
            0.0,
            egui::TextFormat {
                font_id: Fonts::regular(self.font_size),
                color: Palette::TEXT_SUBTLE,
                ..Default::default()
            },
        );
        job.append(
            self.value,
            0.0,
            egui::TextFormat {
                font_id: Fonts::bold(self.font_size),
                color: value_color,
                ..Default::default()
            },
        );

        let galley = ui.fonts(|f| f.layout_job(job));
        let pad_x = (9.0 * (self.font_size / 11.5)).clamp(7.0, 12.0);
        let dot_r = (3.0 * (self.font_size / 11.5)).clamp(2.5, 4.0);
        let dot_gap = (7.0 * (self.font_size / 11.5)).clamp(5.0, 9.0);
        let pill_w = (pad_x + dot_r * 2.0 + dot_gap + galley.size().x + pad_x).ceil();

        let (rect, _) = ui.allocate_exact_size(Vec2::new(pill_w, self.pill_height), Sense::hover());

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            painter.rect(
                rect,
                5.0,
                Palette::SURFACE_ELEVATED,
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );

            // Crisp status dot with subtle ambient halo
            let dot_center = Pos2::new(rect.left() + pad_x + dot_r, rect.center().y);
            let halo = Color32::from_rgba_unmultiplied(
                dot_color.r(),
                dot_color.g(),
                dot_color.b(),
                40,
            );
            painter.circle_filled(dot_center, dot_r + 2.0, halo);
            painter.circle_filled(dot_center, dot_r, dot_color);

            let text_pos = Pos2::new(
                dot_center.x + dot_r + dot_gap,
                rect.center().y - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, Palette::TEXT_PRIMARY);
        }
    }
}

/// Top bar status telemetry strip rendered as compact Vercel/TradingView pills.
pub struct StatusTelemetry<'a> {
    status: &'a RuntimeStatus,
    metrics: ResponsiveMetrics,
}

impl<'a> StatusTelemetry<'a> {
    pub fn new(status: &'a RuntimeStatus, metrics: ResponsiveMetrics) -> Self {
        Self { status, metrics }
    }

    pub fn show(self, ui: &mut Ui) {
        if !self.metrics.show_full_status && !self.metrics.compact_status {
            return;
        }

        let s = self.metrics.scale;
        let font_size = (11.5 * s).clamp(9.5, 15.0);
        let pill_height = (23.0 * s).clamp(19.0, 30.0);
        let gap = (6.0 * s).clamp(4.0, 10.0);

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            StatusPill {
                label: if self.metrics.show_full_status {
                    "RBX_DAEMON"
                } else {
                    "DAEMON"
                },
                value: &self.status.rbx_daemon,
                is_ok: self.status.rbx_daemon_ok,
                font_size,
                pill_height,
            }
            .show(ui);

            if self.metrics.show_full_status {
                StatusPill {
                    label: "DLL",
                    value: if self.status.dll_latest {
                        "latest"
                    } else {
                        "outdated"
                    },
                    is_ok: self.status.dll_latest,
                    font_size,
                    pill_height,
                }
                .show(ui);
            }

            StatusPill {
                label: "ATTACHED",
                value: if self.status.is_attached {
                    "true"
                } else {
                    "false"
                },
                is_ok: self.status.is_attached,
                font_size,
                pill_height,
            }
            .show(ui);
        });
    }
}
