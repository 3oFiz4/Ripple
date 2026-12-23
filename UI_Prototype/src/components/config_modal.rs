use crate::code_themes::{CodeTheme, CODE_THEMES};
use crate::components::anim::{hover_factor, lerp_color, paint_click_ripple};
use crate::components::icons::{IconButton, VectorIcon};
use crate::state::AppAction;
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, Pos2, RichText, ScrollArea, Sense, Stroke, Ui,
    Vec2,
};

/// Vercel-style floating Configuration dialog opened from the top bar gear icon.
/// Controls:
/// 1. Whole-UI scale (`70%` .. `145%` + quick segmented presets)
/// 2. Code syntax theme (`Ripple Default` + 11 pure-black-adherent themes)
pub struct ConfigModal {
    ui_scale: f32,
    active_theme_index: usize,
    metrics: ResponsiveMetrics,
}

impl ConfigModal {
    pub fn new(ui_scale: f32, active_theme_index: usize, metrics: ResponsiveMetrics) -> Self {
        Self {
            ui_scale,
            active_theme_index,
            metrics,
        }
    }

    pub fn show(self, ctx: &egui::Context) -> Vec<AppAction> {
        let mut actions = Vec::new();
        let screen = ctx.screen_rect();
        let s = self.metrics.scale;

        let modal_w = (460.0 * s).clamp(320.0, (screen.width() - 32.0).max(280.0));
        let modal_h = (490.0 * s).clamp(300.0, (screen.height() - 64.0).max(240.0));

        // Translucent backdrop dim behind the dialog (clicking outside or pressing Escape closes it)
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            actions.push(AppAction::CloseConfig);
        }

        egui::Area::new(egui::Id::new("config_modal_backdrop"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, bg_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    0.0,
                    Color32::from_rgba_premultiplied(0, 0, 0, 165),
                );
                if bg_resp.clicked() {
                    actions.push(AppAction::CloseConfig);
                }
            });

        egui::Window::new("config_modal_window")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(modal_w, modal_h))
            .frame(
                Frame::new()
                    .fill(Palette::PURE_BLACK)
                    .stroke(Stroke::new(1.0, Palette::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(Margin::same((18.0 * s).clamp(12.0, 24.0) as i8)),
            )
            .show(ctx, |ui| {
                let title_fs = (14.5 * s).clamp(12.0, 18.5);
                let label_fs = (11.5 * s).clamp(10.0, 15.0);
                let small_fs = (11.0 * s).clamp(9.5, 14.0);

                // Dialog Header
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new("Configuration")
                                .font(Fonts::bold(title_fs))
                                .color(Palette::TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new("Display scaling & syntax highlighting")
                                .font(Fonts::regular(small_fs))
                                .color(Palette::TEXT_MUTED),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        let close_sz = Vec2::splat((24.0 * s).clamp(20.0, 30.0));
                        if IconButton::new(
                            VectorIcon::Close,
                            close_sz,
                            Palette::TEXT_MUTED,
                            Palette::TEXT_PRIMARY,
                        )
                        .glyph_scale(0.54)
                        .stroke_width(1.3)
                        .bg(Palette::SURFACE_ELEVATED)
                        .hover_bg(Palette::HOVER_BG)
                        .border(Stroke::new(1.0, Palette::BORDER_HAIRLINE))
                        .hover_border(Stroke::new(1.0, Palette::BORDER_STRONG))
                        .tooltip("Close (Esc)")
                        .show(ui)
                        .clicked()
                        {
                            actions.push(AppAction::CloseConfig);
                        }
                    });
                });

                ui.add_space(10.0);
                draw_divider(ui);
                ui.add_space(12.0);

                // Section 1: UI Scale
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("UI SCALE")
                            .font(Fonts::bold(label_fs))
                            .color(Palette::TEXT_SECONDARY)
                            .extra_letter_spacing(0.8),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let reset = ui.add(
                            egui::Button::new(
                                RichText::new("Reset")
                                    .font(Fonts::regular(small_fs))
                                    .color(Palette::TEXT_MUTED),
                            )
                            .fill(Palette::PURE_BLACK)
                            .stroke(Stroke::new(1.0, Palette::BORDER_HAIRLINE))
                            .corner_radius(egui::CornerRadius::ZERO),
                        );
                        if reset.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        paint_click_ripple(ui, reset.id, reset.rect, &reset, Palette::TEXT_PRIMARY);
                        if reset.clicked() {
                            actions.push(AppAction::SetUiScale(1.0));
                        }

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{}%", (self.ui_scale * 100.0).round() as i32))
                                .font(Fonts::bold(label_fs))
                                .color(Palette::TEXT_PRIMARY),
                        );
                    });
                });

                ui.add_space(8.0);

                let mut scale_val = self.ui_scale;
                let slider_changed = ui
                    .scope(|ui| {
                        let v = ui.visuals_mut();
                        v.widgets.inactive.bg_fill = Palette::SURFACE_ELEVATED;
                        v.widgets.inactive.weak_bg_fill = Palette::SURFACE_ELEVATED;
                        v.widgets.inactive.bg_stroke = Stroke::new(1.0, Palette::BORDER_SUBTLE);
                        v.widgets.hovered.bg_fill = Palette::HOVER_BG;
                        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Palette::BORDER_STRONG);
                        v.widgets.active.bg_fill = Palette::ACTIVE_BG;
                        v.widgets.active.bg_stroke = Stroke::new(1.0, Palette::TEXT_PRIMARY);
                        v.selection.bg_fill = Palette::TEXT_PRIMARY;

                        ui.spacing_mut().slider_width = ui.available_width();
                        ui.add(
                            egui::Slider::new(&mut scale_val, 0.70..=1.45)
                                .step_by(0.05)
                                .show_value(false),
                        )
                        .changed()
                    })
                    .inner;
                if slider_changed {
                    actions.push(AppAction::SetUiScale(scale_val));
                }

                ui.add_space(8.0);

                // Sharp 0px segmented preset chips with hover + click ripple
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for preset in [0.75_f32, 0.85, 1.0, 1.15, 1.30] {
                        let active = (self.ui_scale - preset).abs() < 0.025;
                        let fill = if active {
                            Palette::ACTIVE_BG
                        } else {
                            Palette::PURE_BLACK
                        };
                        let border = if active {
                            Stroke::new(1.0, Palette::BORDER_STRONG)
                        } else {
                            Stroke::new(1.0, Palette::BORDER_HAIRLINE)
                        };
                        let text_color = if active {
                            Palette::TEXT_PRIMARY
                        } else {
                            Palette::TEXT_MUTED
                        };
                        let btn = ui.add(
                            egui::Button::new(
                                RichText::new(format!("{}%", (preset * 100.0).round() as i32))
                                    .font(if active {
                                        Fonts::bold(small_fs)
                                    } else {
                                        Fonts::regular(small_fs)
                                    })
                                    .color(text_color),
                            )
                            .fill(fill)
                            .stroke(border)
                            .corner_radius(egui::CornerRadius::ZERO),
                        );
                        if btn.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        paint_click_ripple(ui, btn.id, btn.rect, &btn, Palette::TEXT_PRIMARY);
                        if btn.clicked() {
                            actions.push(AppAction::SetUiScale(preset));
                        }
                    }
                });

                ui.add_space(14.0);
                draw_divider(ui);
                ui.add_space(12.0);

                // Section 2: Code Theme
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("CODE THEME")
                            .font(Fonts::bold(label_fs))
                            .color(Palette::TEXT_SECONDARY)
                            .extra_letter_spacing(0.8),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} presets", CODE_THEMES.len()))
                                .font(Fonts::regular(small_fs))
                                .color(Palette::TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(8.0);

                let list_h = ui.available_height().max(120.0);
                ScrollArea::vertical()
                    .id_salt("config_theme_list")
                    .auto_shrink([false, false])
                    .max_height(list_h)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (idx, theme) in CODE_THEMES.iter().enumerate() {
                            if show_theme_row(
                                ui,
                                theme,
                                idx == self.active_theme_index,
                                small_fs,
                            ) {
                                actions.push(AppAction::SetCodeTheme(idx));
                            }
                        }
                    });
            });

        actions
    }
}

fn show_theme_row(ui: &mut Ui, theme: &CodeTheme, is_active: bool, font_size: f32) -> bool {
    let row_h = (font_size * 2.4).clamp(26.0, 36.0);
    let row_w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let t = hover_factor(ui, resp.id, resp.hovered());
    let base_bg = if is_active {
        Palette::SURFACE_ELEVATED
    } else {
        Palette::PURE_BLACK
    };
    let bg = lerp_color(base_bg, Palette::HOVER_BG, t);
    let border_col = if is_active {
        theme.keyword
    } else {
        lerp_color(Palette::BORDER_HAIRLINE, Palette::BORDER_STRONG, t)
    };

    ui.painter().rect(
        rect,
        0.0,
        bg,
        Stroke::new(1.0, border_col),
        egui::StrokeKind::Inside,
    );
    paint_click_ripple(ui, resp.id, rect, &resp, theme.keyword);

    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let mut row_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row_ui.spacing_mut().item_spacing.x = 8.0;

    // Sharp square active indicator
    let (dot_rect, _) = row_ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
    if is_active {
        row_ui.painter().rect_filled(dot_rect, 0.0, theme.keyword);
    } else {
        row_ui.painter().rect_stroke(
            dot_rect,
            0.0,
            Stroke::new(1.0, Palette::BORDER_STRONG),
            egui::StrokeKind::Inside,
        );
    }

    let name_color = if is_active {
        Palette::TEXT_PRIMARY
    } else {
        lerp_color(Palette::TEXT_SECONDARY, Palette::TEXT_PRIMARY, t)
    };
    row_ui.label(
        RichText::new(theme.name)
            .font(if is_active {
                Fonts::bold(font_size)
            } else {
                Fonts::regular(font_size)
            })
            .color(name_color),
    );

    // Right side: 4 sharp 0px color swatches previewing keyword, function, string, ident
    row_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for swatch in [theme.ident, theme.string, theme.function, theme.keyword] {
            let (swatch_rect, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
            ui.painter().rect_filled(swatch_rect, 0.0, swatch);
        }
    });

    resp.clicked()
}

fn draw_divider(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.top().round() + 0.5;
    ui.painter().line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0, Palette::BORDER_HAIRLINE),
    );
}
