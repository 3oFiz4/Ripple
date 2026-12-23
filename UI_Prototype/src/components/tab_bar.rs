use crate::components::anim::{hover_factor, lerp_color, paint_click_ripple};
use crate::components::icons::{paint_vector_icon, IconButton, VectorIcon};
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

/// Docked bottom bar hosting monitored script tabs and the icon-only Injector button.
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
            (46.0 * s).clamp(38.0, 56.0)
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

        // 2. Right-docked icon-only Injector button (no "Attach" label)
        let right_rect = Rect::from_min_max(
            Pos2::new(split_x + (10.0 * s).clamp(6.0, 14.0), bar_rect.top() + 1.0),
            Pos2::new(bar_rect.right() - (10.0 * s).clamp(6.0, 14.0), bar_rect.bottom()),
        );
        let mut right_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );

        let inj_sz = Vec2::splat((26.0 * s).clamp(22.0, 34.0));
        let (idle_fg, hover_fg, bg, hover_bg, border, hover_border, tip) = if self.is_attached {
            (
                Palette::ACCENT_GREEN,
                Palette::ACCENT_GREEN_HOVER,
                Palette::ACCENT_GREEN_BG,
                Color32::from_rgb(12, 46, 26),
                Stroke::new(1.0, Palette::ACCENT_GREEN_BORDER),
                Stroke::new(1.0, Palette::ACCENT_GREEN),
                "Attached (click to re-attach)",
            )
        } else {
            (
                Palette::TEXT_MUTED,
                Palette::TEXT_PRIMARY,
                Palette::PURE_BLACK,
                Palette::HOVER_BG,
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
                Stroke::new(1.0, Palette::BORDER_STRONG),
                "Attach / Inject",
            )
        };

        if IconButton::new(VectorIcon::Injector, inj_sz, idle_fg, hover_fg)
            .glyph_scale(0.68)
            .bg(bg)
            .hover_bg(hover_bg)
            .border(border)
            .hover_border(hover_border)
            .ripple_color(hover_fg)
            .tooltip(tip)
            .show(&mut right_ui)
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
        let t = hover_factor(ui, resp.id, resp.hovered());
        let close_t = hover_factor(ui, close_resp.id, close_resp.hovered());

        let base_bg = if is_active {
            Palette::SURFACE_ELEVATED
        } else {
            Palette::PURE_BLACK
        };
        let bg = lerp_color(base_bg, Palette::HOVER_BG, t);

        let base_border = if is_active {
            Palette::BORDER_STRONG
        } else {
            Palette::BORDER_HAIRLINE
        };
        let border_col = lerp_color(base_border, Palette::BORDER_STRONG, t);

        ui.painter().rect(
            rect,
            0.0,
            bg,
            Stroke::new(1.0, border_col),
            egui::StrokeKind::Inside,
        );

        // Clipped click ripple inside sharp 0px tab
        paint_click_ripple(ui, resp.id, rect, &resp, Palette::TEXT_PRIMARY);

        let text_color = if is_active {
            Palette::TEXT_PRIMARY
        } else {
            lerp_color(Palette::TEXT_MUTED, Palette::TEXT_PRIMARY, t)
        };
        let label_pos = Pos2::new(
            rect.left() + pad_x,
            rect.center().y - label_galley.size().y * 0.5,
        );
        ui.painter().galley(label_pos, label_galley, text_color);

        // Crisp vector close `×` glyph with hover fill
        if close_t > 0.01 {
            ui.painter().rect_filled(
                close_rect,
                0.0,
                lerp_color(Color32::TRANSPARENT, Palette::ACTIVE_BG, close_t),
            );
        }
        let close_base = if is_active {
            Palette::TEXT_MUTED
        } else {
            Palette::TEXT_SUBTLE
        };
        let close_color = lerp_color(close_base, Palette::ACCENT_RED_HOVER, close_t);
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
