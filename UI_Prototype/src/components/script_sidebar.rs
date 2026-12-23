use crate::components::action_toolbar::{ActionGroupSize, ScriptActionGroup};
use crate::components::anim::{hover_factor, lerp_color, paint_click_ripple};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

/// Individual row inside the right script collection (sharp 0px neo-futuristic row with hover/ripple).
struct ScriptRow<'a> {
    script: &'a ScriptEntry,
    index: usize,
    is_active: bool,
    metrics: ResponsiveMetrics,
}

impl<'a> ScriptRow<'a> {
    fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;
        let s = self.metrics.scale;
        let row_h = (32.0 * s).clamp(26.0, 42.0);
        let row_w = ui.available_width();

        let (row_rect, row_resp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());
        let t = hover_factor(ui, row_resp.id, row_resp.hovered());

        if ui.is_rect_visible(row_rect) {
            let base_bg = if self.is_active {
                Palette::SURFACE_ELEVATED
            } else {
                Palette::PURE_BLACK
            };
            let bg = lerp_color(base_bg, Palette::HOVER_BG, t);
            if bg != Palette::PURE_BLACK {
                ui.painter().rect_filled(row_rect, 0.0, bg);
            }

            if self.is_active {
                // Crisp 2px sharp left indicator bar
                let bar = Rect::from_min_max(
                    Pos2::new(row_rect.left() + 1.0, row_rect.top()),
                    Pos2::new(row_rect.left() + 3.0, row_rect.bottom()),
                );
                ui.painter().rect_filled(bar, 0.0, Palette::TEXT_PRIMARY);
            }

            // Clipped click ripple across the row
            paint_click_ripple(ui, row_resp.id, row_rect, &row_resp, Palette::TEXT_PRIMARY);

            // Crisp 1px hairline separator underneath each row
            let div_y = row_rect.bottom().round() - 0.5;
            ui.painter().line_segment(
                [
                    Pos2::new(row_rect.left(), div_y),
                    Pos2::new(row_rect.right(), div_y),
                ],
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
            );
        }

        if row_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        if row_resp.clicked() {
            action = Some(AppAction::SelectScript(self.index));
        }

        // Row inner layout: left script name + muted extension, right compact action icons
        let inner_rect = row_rect.shrink2(Vec2::new((12.0 * s).clamp(8.0, 16.0), 0.0));
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child_ui.spacing_mut().item_spacing.x = 0.0;

        let font_size = (12.5 * s).clamp(10.5, 16.0);
        let name_color = if self.is_active {
            Palette::TEXT_PRIMARY
        } else {
            lerp_color(Palette::TEXT_SECONDARY, Palette::TEXT_PRIMARY, t)
        };
        let name_font = if self.is_active {
            Fonts::bold(font_size)
        } else {
            Fonts::regular(font_size)
        };

        let name_resp = child_ui.add(
            egui::Label::new(RichText::new(&self.script.name).font(name_font).color(name_color))
                .sense(Sense::click()),
        );
        let ext_resp = child_ui.add(
            egui::Label::new(
                RichText::new(format!(".{}", self.script.extension))
                    .font(Fonts::regular((11.0 * s).clamp(9.5, 14.0)))
                    .color(Color32::from_rgb(76, 76, 84)),
            )
            .sense(Sense::click()),
        );
        if name_resp.clicked() || ext_resp.clicked() {
            action = Some(AppAction::SelectScript(self.index));
        }

        child_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(act) = ScriptActionGroup::new(
                self.index,
                ActionGroupSize::SidebarRow { scale: s },
            )
            .show(ui)
            {
                action = Some(act);
            }
        });

        action
    }
}

/// Right-hand docked sidebar listing saved scripts in the collection.
pub struct ScriptSidebar<'a> {
    scripts: &'a [ScriptEntry],
    active_index: usize,
    metrics: ResponsiveMetrics,
}

impl<'a> ScriptSidebar<'a> {
    pub fn new(scripts: &'a [ScriptEntry], active_index: usize, metrics: ResponsiveMetrics) -> Self {
        Self {
            scripts,
            active_index,
            metrics,
        }
    }

    pub fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;

        ScrollArea::vertical()
            .id_salt("script_sidebar_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (idx, script) in self.scripts.iter().enumerate() {
                    let row = ScriptRow {
                        script,
                        index: idx,
                        is_active: idx == self.active_index,
                        metrics: self.metrics,
                    };
                    if let Some(act) = row.show(ui) {
                        action = Some(act);
                    }
                }
            });

        action
    }
}
