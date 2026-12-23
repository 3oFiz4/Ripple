use crate::components::icons::{paint_vector_icon, VectorIcon};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

/// Docked bottom bar hosting monitored script tabs and the right-aligned Attach/Inject pill.
pub struct BottomTabBar<'a> {
    scripts: &'a [ScriptEntry],
    monitored_tabs: &'a [usize],
    active_index: usize,
    is_attached: bool,
    metrics: ResponsiveMetrics,
}

impl<'a> BottomTabBar<'a> {
    pub fn new(
        scripts: &'a [ScriptEntry],
        monitored_tabs: &'a [usize],
        active_index: usize,
        is_attached: bool,
        metrics: ResponsiveMetrics,
    ) -> Self {
        Self {
            scripts,
            monitored_tabs,
            active_index,
            is_attached,
            metrics,
        }
    }

    pub fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;
        let m = self.metrics;
        let s = m.scale;
        let bar_rect = ui.max_rect();

        // Crisp 1px top hairline separating workspace from the bottom dock
        ui.painter().line_segment(
            [
                Pos2::new(bar_rect.left(), bar_rect.top() + 0.5),
                Pos2::new(bar_rect.right(), bar_rect.top() + 0.5),
            ],
            Stroke::new(1.0, Palette::BORDER_HAIRLINE),
        );

        let bar_h = bar_rect.height();
        let tab_font = (11.5 * s).clamp(9.5, 15.0);

        // Align right section with the sidebar column when visible
        let right_col_w = if m.show_sidebar_inline {
            m.sidebar_w
        } else {
            (116.0 * s).clamp(96.0, 148.0)
        };
        let split_x = (bar_rect.right() - right_col_w).max(bar_rect.left() + 100.0);

        // 1px vertical hairline aligned with sidebar left edge
        ui.painter().line_segment(
            [
                Pos2::new(split_x + 0.5, bar_rect.top() + 1.0),
                Pos2::new(split_x + 0.5, bar_rect.bottom()),
            ],
            Stroke::new(1.0, Palette::BORDER_HAIRLINE),
        );

        // 1. Monitored Script Tabs strip
        let tabs_rect = Rect::from_min_max(
            Pos2::new(bar_rect.left() + (10.0 * s).clamp(6.0, 14.0), bar_rect.top() + 1.0),
            Pos2::new(split_x - (8.0 * s).clamp(4.0, 12.0), bar_rect.bottom()),
        );

        let mut tabs_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(tabs_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );

        ScrollArea::horizontal()
            .id_salt("bottom_monitored_tabs")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(&mut tabs_ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = (5.0 * s).clamp(3.0, 8.0);

                    if self.monitored_tabs.is_empty() {
                        ui.label(
                            RichText::new("No monitored tabs")
                                .font(Fonts::regular((11.0 * s).clamp(9.5, 14.0)))
                                .color(Palette::TEXT_SUBTLE),
                        );
                    } else {
                        for (tab_pos, &script_idx) in self.monitored_tabs.iter().enumerate() {
                            let Some(script) = self.scripts.get(script_idx) else {
                                continue;
                            };
                            let is_active = script_idx == self.active_index;
                            if let Some(act) = show_tab_pill(
                                ui,
                                &script.full_filename(),
                                tab_pos,
                                script_idx,
                                is_active,
                                tab_font,
                                (bar_h - 10.0).max(20.0),
                            ) {
                                action = Some(act);
                            }
                        }
                    }
                });
            });

        // 2. Right-docked Attach / Inject pill button
        let right_rect = Rect::from_min_max(
            Pos2::new(split_x + (12.0 * s).clamp(8.0, 16.0), bar_rect.top() + 1.0),
            Pos2::new(bar_rect.right() - (12.0 * s).clamp(8.0, 16.0), bar_rect.bottom()),
        );
        let mut right_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );

        if show_attach_pill(&mut right_ui, self.is_attached, s, (bar_h - 11.0).max(20.0)) {
            action = Some(AppAction::ToggleAttach);
        }

        action
    }
}

fn show_attach_pill(ui: &mut Ui, is_attached: bool, scale: f32, height: f32) -> bool {
    let label = if is_attached { "Attached" } else { "Attach" };
    let tip = if is_attached {
        "DLL attached (click to re-attach)"
    } else {
        "Attach / Inject DLL"
    };

    let font = Fonts::bold((11.5 * scale).clamp(9.5, 14.5));
    let fg_idle = if is_attached {
        Palette::ACCENT_GREEN
    } else {
        Palette::TEXT_SECONDARY
    };
    let fg_hover = if is_attached {
        Palette::ACCENT_GREEN_HOVER
    } else {
        Palette::TEXT_PRIMARY
    };

    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg_idle));
    let pad_x = (10.0 * scale).clamp(7.0, 14.0);
    let icon_sz = (13.0 * scale).clamp(11.0, 18.0);
    let icon_gap = (7.0 * scale).clamp(5.0, 10.0);
    let pill_w = (pad_x * 2.0 + icon_sz + icon_gap + galley.size().x).ceil();

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(pill_w, height), Sense::click());
    let resp = resp.on_hover_text(tip);

    if ui.is_rect_visible(rect) {
        let hot = resp.hovered() || resp.is_pointer_button_down_on();
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let (bg, border, fg) = if is_attached {
            (
                if hot {
                    Color32::from_rgb(12, 46, 26)
                } else {
                    Palette::ACCENT_GREEN_BG
                },
                Stroke::new(
                    1.0,
                    if hot {
                        Palette::ACCENT_GREEN
                    } else {
                        Palette::ACCENT_GREEN_BORDER
                    },
                ),
                if hot { fg_hover } else { fg_idle },
            )
        } else {
            (
                if hot {
                    Palette::HOVER_BG
                } else {
                    Palette::SURFACE_ELEVATED
                },
                Stroke::new(
                    1.0,
                    if hot {
                        Palette::BORDER_STRONG
                    } else {
                        Palette::BORDER_SUBTLE
                    },
                ),
                if hot { fg_hover } else { fg_idle },
            )
        };

        ui.painter()
            .rect(rect, 5.0, bg, border, egui::StrokeKind::Inside);

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + pad_x + icon_sz * 0.5, rect.center().y),
            Vec2::splat(icon_sz),
        );
        paint_vector_icon(ui.painter(), VectorIcon::Injector, icon_rect, fg, 1.4);

        let text_pos = Pos2::new(
            icon_rect.right() + icon_gap,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, fg);
    }

    resp.clicked()
}

fn show_tab_pill(
    ui: &mut Ui,
    label: &str,
    tab_pos: usize,
    script_idx: usize,
    is_active: bool,
    font_size: f32,
    tab_h: f32,
) -> Option<AppAction> {
    let mut action = None;

    let label_font = if is_active {
        Fonts::bold(font_size)
    } else {
        Fonts::regular(font_size)
    };
    let label_galley = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), label_font, Palette::TEXT_PRIMARY)
    });

    let pad_x = 10.0;
    let gap = 8.0;
    let close_sz = 14.0;
    let tab_w = (pad_x + label_galley.size().x + gap + close_sz + 6.0).ceil();

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tab_w, tab_h), Sense::click());

    let close_rect = Rect::from_center_size(
        Pos2::new(rect.right() - close_sz * 0.5 - 5.0, rect.center().y),
        Vec2::splat(close_sz),
    );
    let close_resp = ui.interact(
        close_rect,
        ui.id().with(("tab_close", tab_pos, script_idx)),
        Sense::click(),
    );

    if close_resp.hovered() || resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if close_resp.clicked() {
        action = Some(AppAction::CloseTab(tab_pos));
    } else if resp.clicked() {
        action = Some(AppAction::SelectScript(script_idx));
    }

    if ui.is_rect_visible(rect) {
        let bg = if is_active {
            Palette::SURFACE_ELEVATED
        } else if resp.hovered() {
            Palette::HOVER_BG
        } else {
            Color32::TRANSPARENT
        };
        let border = if is_active {
            Stroke::new(1.0, Palette::BORDER_SUBTLE)
        } else if resp.hovered() {
            Stroke::new(1.0, Palette::BORDER_HAIRLINE)
        } else {
            Stroke::NONE
        };

        ui.painter()
            .rect(rect, 5.0, bg, border, egui::StrokeKind::Inside);

        // Crisp top accent bar on active tab
        if is_active {
            ui.painter().line_segment(
                [
                    Pos2::new(rect.left() + 6.0, rect.top() + 1.0),
                    Pos2::new(rect.right() - 6.0, rect.top() + 1.0),
                ],
                Stroke::new(1.5, Palette::TEXT_PRIMARY),
            );
        }

        let text_color = if is_active {
            Palette::TEXT_PRIMARY
        } else if resp.hovered() {
            Palette::TEXT_SECONDARY
        } else {
            Palette::TEXT_MUTED
        };
        let label_pos = Pos2::new(
            rect.left() + pad_x,
            rect.center().y - label_galley.size().y * 0.5,
        );
        ui.painter().galley(label_pos, label_galley, text_color);

        // Crisp vector close `×` glyph
        if close_resp.hovered() {
            ui.painter()
                .rect_filled(close_rect, 3.0, Palette::ACTIVE_BG);
        }
        let close_color = if close_resp.hovered() {
            Palette::TEXT_PRIMARY
        } else if is_active || resp.hovered() {
            Palette::TEXT_MUTED
        } else {
            Palette::TEXT_SUBTLE
        };
        paint_vector_icon(
            ui.painter(),
            VectorIcon::Close,
            close_rect.shrink(3.5),
            close_color,
            1.2,
        );
    }

    action
}
