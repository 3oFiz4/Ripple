use crate::components::action_toolbar::{ActionGroupSize, ScriptActionGroup};
use crate::components::icons::{IconButton, VectorIcon};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

/// Individual row inside the right script collection styled like a TradingView watchlist / Vercel file row.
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
        let pill_rect = row_rect.shrink2(Vec2::new((6.0 * s).clamp(4.0, 8.0), 1.5));

        if ui.is_rect_visible(row_rect) {
            if self.is_active {
                ui.painter().rect(
                    pill_rect,
                    5.0,
                    Palette::SURFACE_ELEVATED,
                    Stroke::new(1.0, Palette::BORDER_SUBTLE),
                    egui::StrokeKind::Inside,
                );
                // Crisp 2px left active indicator bar
                let bar = Rect::from_min_max(
                    Pos2::new(pill_rect.left() + 1.0, pill_rect.top() + 5.0),
                    Pos2::new(pill_rect.left() + 3.0, pill_rect.bottom() - 5.0),
                );
                ui.painter().rect_filled(bar, 1.0, Palette::TEXT_PRIMARY);
            } else if row_resp.hovered() {
                ui.painter().rect_filled(pill_rect, 5.0, Palette::HOVER_BG);
            }
        }

        if row_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        if row_resp.clicked() {
            action = Some(AppAction::SelectScript(self.index));
        }

        // Row inner layout: left script name + muted extension, right compact action icons
        let inner_rect = pill_rect.shrink2(Vec2::new((10.0 * s).clamp(7.0, 14.0), 0.0));
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child_ui.spacing_mut().item_spacing.x = 0.0;

        let font_size = (12.5 * s).clamp(10.5, 16.0);
        let name_color = if self.is_active {
            Palette::TEXT_PRIMARY
        } else if row_resp.hovered() {
            Palette::TEXT_PRIMARY
        } else {
            Palette::TEXT_SECONDARY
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
                    .color(Palette::TEXT_SUBTLE),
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
        let m = self.metrics;
        let s = m.scale;
        let avail_w = ui.available_width();

        // 1. Aligned Sidebar Header (`metrics.subheader_h` matches CodeEditor header)
        let (header_rect, _) =
            ui.allocate_exact_size(Vec2::new(avail_w, m.subheader_h), Sense::hover());

        if ui.is_rect_visible(header_rect) {
            ui.painter().line_segment(
                [
                    Pos2::new(header_rect.left(), header_rect.bottom() - 0.5),
                    Pos2::new(header_rect.right(), header_rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
            );
        }

        let header_inner = header_rect.shrink2(Vec2::new((12.0 * s).clamp(8.0, 16.0), 0.0));
        let mut header_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(header_inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        header_ui.spacing_mut().item_spacing.x = (8.0 * s).clamp(5.0, 10.0);

        header_ui.label(
            RichText::new("SCRIPTS")
                .font(Fonts::bold((10.5 * s).clamp(9.0, 13.5)))
                .color(Palette::TEXT_MUTED)
                .extra_letter_spacing((1.0 * s).clamp(0.5, 1.5)),
        );

        // Script count badge
        let count_text = self.scripts.len().to_string();
        let count_galley = header_ui.fonts(|f| {
            f.layout_no_wrap(
                count_text,
                Fonts::regular((10.0 * s).clamp(8.5, 13.0)),
                Palette::TEXT_MUTED,
            )
        });
        let badge_w = (count_galley.size().x + (10.0 * s).clamp(8.0, 14.0)).ceil();
        let badge_h = (17.0 * s).clamp(14.0, 22.0);
        let (badge_rect, _) =
            header_ui.allocate_exact_size(Vec2::new(badge_w, badge_h), Sense::hover());
        if header_ui.is_rect_visible(badge_rect) {
            header_ui.painter().rect(
                badge_rect,
                4.0,
                Palette::SURFACE_ELEVATED,
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );
            let pos = Pos2::new(
                badge_rect.center().x - count_galley.size().x * 0.5,
                badge_rect.center().y - count_galley.size().y * 0.5,
            );
            header_ui
                .painter()
                .galley(pos, count_galley, Palette::TEXT_MUTED);
        }

        // Right-aligned quick `+` new script button
        header_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let add_btn_sz = Vec2::splat((22.0 * s).clamp(18.0, 28.0));
            if IconButton::new(
                VectorIcon::Plus,
                add_btn_sz,
                Palette::TEXT_SECONDARY,
                Palette::TEXT_PRIMARY,
            )
            .glyph_scale(0.54)
            .stroke_width((1.35 * s).clamp(1.1, 1.8))
            .bg(Palette::SURFACE_ELEVATED)
            .hover_bg(Palette::HOVER_BG)
            .border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
            .hover_border(Stroke::new(1.0, Palette::BORDER_STRONG))
            .tooltip("New script")
            .show(ui)
            .clicked()
            {
                action = Some(AppAction::AddNewScript);
            }
        });

        // 2. Scrollable Script Rows
        ui.add_space((4.0 * s).clamp(2.0, 6.0));
        ScrollArea::vertical()
            .id_salt("script_sidebar_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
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
