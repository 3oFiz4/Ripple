use crate::components::icons::{IconButton, VectorIcon};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

/// Bottom bar hosting the monitored script tabs right alongside the 45-degree Injector icon.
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

        // Subtle top hairline separating workspace from the bottom tab bar
        ui.painter().line_segment(
            [
                Pos2::new(bar_rect.left(), bar_rect.top() + 0.5),
                Pos2::new(bar_rect.right(), bar_rect.top() + 0.5),
            ],
            Stroke::new(1.0, Color32::from_rgb(24, 24, 24)),
        );

        let bar_h = bar_rect.height();
        let tab_font = (12.0 * s).clamp(10.0, 15.0);
        let injector_size = Vec2::splat((24.0 * s).clamp(19.0, 30.0));

        // Anchor the injector icon right at the left edge of the sidebar column (or right side when narrow)
        let sidebar_total_w = if m.show_sidebar_inline {
            m.sidebar_w + m.outer_margin_right
        } else {
            (46.0 * s).clamp(38.0, 56.0)
        };
        let tabs_right_x = (bar_rect.right() - sidebar_total_w - (8.0 * s)).max(bar_rect.left() + 80.0);

        // 1. Monitored Script Tabs strip (left/main area right next to the injector icon)
        let tabs_rect = Rect::from_min_max(
            Pos2::new(bar_rect.left() + m.gutter_w + (8.0 * s), bar_rect.top() + 1.0),
            Pos2::new(tabs_right_x, bar_rect.bottom()),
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
                    ui.spacing_mut().item_spacing.x = (6.0 * s).clamp(4.0, 10.0);

                    if self.monitored_tabs.is_empty() {
                        ui.label(
                            RichText::new("/ no monitored scripts /")
                                .font(Fonts::light((11.5 * s).clamp(9.5, 14.0)))
                                .color(Color32::from_rgb(64, 64, 64)),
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
                                (bar_h - 8.0).max(20.0),
                            ) {
                                action = Some(act);
                            }
                        }
                    }
                });
            });

        // 2. Injector / Attach icon positioned right beside the monitored tabs
        let injector_rect = Rect::from_min_max(
            Pos2::new(tabs_right_x + (10.0 * s), bar_rect.top() + 1.0),
            Pos2::new(bar_rect.right(), bar_rect.bottom()),
        );
        let mut inj_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(injector_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );

        let (idle_color, hover_color, tip) = if self.is_attached {
            (
                Palette::PLAY_GREEN,
                Palette::PLAY_GREEN_HOVER,
                "Attached (click to detach)",
            )
        } else {
            (
                Palette::INJECTOR_IDLE,
                Palette::INJECTOR_HOVER,
                "Attach / Inject",
            )
        };

        if IconButton::new(VectorIcon::Injector, injector_size, idle_color, hover_color)
            .glyph_scale(0.88)
            .tooltip(tip)
            .show(&mut inj_ui)
            .clicked()
        {
            action = Some(AppAction::ToggleAttach);
        }

        action
    }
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
        f.layout_no_wrap(label.to_owned(), label_font, Color32::WHITE)
    });
    let close_galley = ui.fonts(|f| {
        f.layout_no_wrap("x".to_owned(), Fonts::light(font_size * 0.92), Color32::WHITE)
    });

    let pad_x = 10.0;
    let gap = 8.0;
    let close_w = close_galley.size().x + 6.0;
    let tab_w = (pad_x + label_galley.size().x + gap + close_w + 6.0).ceil();

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tab_w, tab_h), Sense::click());

    // Close button hitbox on the right side of the tab pill
    let close_rect = Rect::from_min_max(
        Pos2::new(rect.right() - close_w - 4.0, rect.top() + 2.0),
        Pos2::new(rect.right() - 2.0, rect.bottom() - 2.0),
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
            Color32::from_rgb(14, 14, 14)
        } else if resp.hovered() {
            Color32::from_rgb(18, 18, 18)
        } else {
            Palette::PURE_BLACK
        };
        let border = if is_active {
            Stroke::new(1.0, Color32::from_rgb(44, 44, 44))
        } else {
            Stroke::new(1.0, Color32::from_rgb(28, 28, 28))
        };

        ui.painter()
            .rect(rect, 2.0, bg, border, egui::StrokeKind::Inside);

        // Crisp red bottom accent indicator on active monitored tab
        if is_active {
            ui.painter().line_segment(
                [
                    Pos2::new(rect.left() + 1.0, rect.bottom() - 1.0),
                    Pos2::new(rect.right() - 1.0, rect.bottom() - 1.0),
                ],
                Stroke::new(1.5, Palette::SCRIPT_ACTIVE_RED),
            );
        }

        // Script filename text
        let text_color = if is_active {
            Palette::BRAND_WHITE
        } else if resp.hovered() {
            Palette::STATUS_LABEL
        } else {
            Palette::VERSION_GRAY
        };
        let label_pos = Pos2::new(
            rect.left() + pad_x,
            rect.center().y - label_galley.size().y * 0.5,
        );
        ui.painter().galley(label_pos, label_galley, text_color);

        // Mini close `x` glyph
        let close_color = if close_resp.hovered() {
            Palette::CTRL_CLOSE_HOVER
        } else {
            Color32::from_rgb(92, 92, 92)
        };
        let close_pos = Pos2::new(
            close_rect.center().x - close_galley.size().x * 0.5,
            close_rect.center().y - close_galley.size().y * 0.5,
        );
        ui.painter().galley(close_pos, close_galley, close_color);
    }

    action
}
