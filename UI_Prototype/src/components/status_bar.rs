use crate::state::RuntimeStatus;
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Color32, RichText, Ui};

/// Individual telemetry badge: `/  LABEL:  value  /`
struct StatusBadge<'a> {
    label: &'a str,
    value: &'a str,
    value_color: Color32,
    font_size: f32,
}

impl<'a> StatusBadge<'a> {
    fn show(self, ui: &mut Ui) {
        let mut job = egui::text::LayoutJob::default();

        let slash_fmt = egui::TextFormat {
            font_id: Fonts::light(self.font_size),
            color: Palette::STATUS_SLASH,
            ..Default::default()
        };
        let label_fmt = egui::TextFormat {
            font_id: Fonts::regular(self.font_size),
            color: Palette::STATUS_LABEL,
            ..Default::default()
        };
        let value_fmt = egui::TextFormat {
            font_id: Fonts::bold(self.font_size),
            color: self.value_color,
            ..Default::default()
        };

        job.append("/  ", 0.0, slash_fmt.clone());
        job.append(self.label, 0.0, label_fmt.clone());
        job.append(":  ", 0.0, label_fmt);
        job.append(self.value, 0.0, value_fmt);
        job.append("  /", 0.0, slash_fmt);

        ui.label(job);
    }
}

/// Top bar status telemetry strip:
/// `/ RBX_DAEMON: not exist /   +   / DLL_LATEST: true /   +   / IS_ATTACHED: false /`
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

        let font_size = (12.0 * self.metrics.scale).clamp(10.0, 15.5);
        let sep_gap = if self.metrics.show_full_status {
            (14.0 * self.metrics.scale).clamp(8.0, 22.0)
        } else {
            6.0
        };

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            StatusBadge {
                label: if self.metrics.show_full_status {
                    "RBX_DAEMON"
                } else {
                    "DAEMON"
                },
                value: &self.status.rbx_daemon,
                value_color: if self.status.rbx_daemon_ok {
                    Palette::ACCENT_GREEN
                } else {
                    Palette::ACCENT_RED
                },
                font_size,
            }
            .show(ui);

            if self.metrics.show_full_status {
                ui.add_space(sep_gap);
                ui.label(
                    RichText::new("+")
                        .font(Fonts::light(font_size * 0.92))
                        .color(Palette::STATUS_PLUS),
                );
                ui.add_space(sep_gap);

                StatusBadge {
                    label: "DLL_LATEST",
                    value: if self.status.dll_latest {
                        "true"
                    } else {
                        "false"
                    },
                    value_color: if self.status.dll_latest {
                        Palette::ACCENT_GREEN
                    } else {
                        Palette::ACCENT_RED
                    },
                    font_size,
                }
                .show(ui);

                ui.add_space(sep_gap);
                ui.label(
                    RichText::new("+")
                        .font(Fonts::light(font_size * 0.92))
                        .color(Palette::STATUS_PLUS),
                );
                ui.add_space(sep_gap);
            } else {
                ui.add_space(sep_gap);
            }

            StatusBadge {
                label: if self.metrics.show_full_status {
                    "IS_ATTACHED"
                } else {
                    "ATTACHED"
                },
                value: if self.status.is_attached {
                    "true"
                } else {
                    "false"
                },
                value_color: if self.status.is_attached {
                    Palette::ACCENT_GREEN
                } else {
                    Palette::ACCENT_RED
                },
                font_size,
            }
            .show(ui);
        });
    }
}
