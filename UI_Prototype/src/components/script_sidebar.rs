use crate::components::action_toolbar::{ActionGroupSize, ScriptActionGroup};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Layout, Pos2, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

/// Individual row inside the right script collection (`iyfe`, `test`, `noclip`).
struct ScriptRow<'a> {
    script: &'a ScriptEntry,
    index: usize,
    is_active: bool,
    is_even_divider: bool,
    metrics: ResponsiveMetrics,
}

impl<'a> ScriptRow<'a> {
    fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;
        let s = self.metrics.scale;
        let row_h = (28.0 * s).clamp(24.0, 36.0);
        let row_w = ui.available_width();

        let (row_rect, row_resp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());

        if row_resp.hovered() {
            ui.painter().rect_filled(row_rect, 0.0, Palette::HOVER_BG);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        if row_resp.clicked() {
            action = Some(AppAction::SelectScript(self.index));
        }

        // Row inner layout: left script name, right mini action icons (`▶`, `+`, `◇`)
        let inner_rect = row_rect.shrink2(Vec2::new((8.0 * s).clamp(5.0, 12.0), 0.0));
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );

        let name_color = if self.is_active {
            Palette::SCRIPT_ACTIVE_RED
        } else {
            Palette::SCRIPT_TEXT
        };

        let name_resp = child_ui.add(
            egui::Label::new(
                RichText::new(&self.script.name)
                    .font(Fonts::regular((15.0 * s).clamp(11.5, 19.0)))
                    .color(name_color),
            )
            .sense(Sense::click()),
        );
        if name_resp.clicked() {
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

        // Crisp 1px horizontal divider underneath each row
        let div_y = row_rect.bottom().round() - 0.5;
        let div_color = if self.is_even_divider {
            Palette::ROW_DIVIDER
        } else {
            Palette::ROW_DIVIDER_SUBTLE
        };
        ui.painter().line_segment(
            [
                Pos2::new(row_rect.left(), div_y),
                Pos2::new(row_rect.right(), div_y),
            ],
            Stroke::new(1.0, div_color),
        );

        action
    }
}

/// Right-hand sidebar listing saved scripts in the collection.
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
                        is_even_divider: idx % 2 == 0,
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
