use crate::code_themes::{CodeTheme, CODE_THEMES};
use crate::state::AppAction;
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

/// Floating pure-black Configuration panel opened from the Window Bar gear icon.
/// Controls:
/// 1. Whole-UI scale (`70%` .. `145%` + quick presets)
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
        let modal_h = (470.0 * s).clamp(300.0, (screen.height() - 64.0).max(240.0));

        // Subtle backdrop dim behind the modal (clicking outside closes it)
        egui::Area::new(egui::Id::new("config_modal_backdrop"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, bg_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    0.0,
                    Color32::from_rgba_premultiplied(0, 0, 0, 140),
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
                    .stroke(Stroke::new(1.0, Color32::from_rgb(56, 56, 56)))
                    .inner_margin(Margin::same((16.0 * s).clamp(10.0, 22.0) as i8)),
            )
            .show(ctx, |ui| {
                let header_fs = (14.0 * s).clamp(11.5, 18.0);
                let label_fs = (12.5 * s).clamp(10.5, 16.0);
                let small_fs = (11.5 * s).clamp(9.5, 14.5);

                // Modal header: `/ CONFIGURATION /` + `[ X ]`
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("/  CONFIGURATION  /")
                            .font(Fonts::bold(header_fs))
                            .color(Palette::BRAND_WHITE),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close_btn = ui.add(
                            egui::Button::new(
                                RichText::new("[ X ]")
                                    .font(Fonts::regular(label_fs))
                                    .color(Palette::CTRL_CLOSE_RED),
                            )
                            .fill(Palette::PURE_BLACK)
                            .stroke(Stroke::NONE),
                        );
                        if close_btn.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter()
                                .rect_filled(close_btn.rect, 2.0, Palette::CTRL_HOVER_RED_BG);
                        }
                        if close_btn.clicked() {
                            actions.push(AppAction::CloseConfig);
                        }
                    });
                });

                ui.add_space(6.0);
                draw_divider(ui);
                ui.add_space(12.0);

                // Section 1: Whole UI Size / Scale
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("UI SIZE")
                            .font(Fonts::bold(label_fs))
                            .color(Palette::STATUS_LABEL),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let reset = ui.add(
                            egui::Button::new(
                                RichText::new("[ reset ]")
                                    .font(Fonts::light(small_fs))
                                    .color(Palette::VERSION_GRAY),
                            )
                            .fill(Palette::PURE_BLACK)
                            .stroke(Stroke::NONE),
                        );
                        if reset.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if reset.clicked() {
                            actions.push(AppAction::SetUiScale(1.0));
                        }

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{}%", (self.ui_scale * 100.0).round() as i32))
                                .font(Fonts::bold(label_fs))
                                .color(Palette::BRAND_WHITE),
                        );
                    });
                });

                ui.add_space(8.0);

                // Interactive scale slider with visible minimalist rail on pure black
                let mut scale_val = self.ui_scale;
                let slider_changed = ui
                    .scope(|ui| {
                        let v = ui.visuals_mut();
                        v.widgets.inactive.bg_fill = Color32::from_rgb(38, 38, 38);
                        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(38, 38, 38);
                        v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(68, 68, 68));
                        v.widgets.hovered.bg_fill = Color32::from_rgb(56, 56, 56);
                        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Palette::BRAND_WHITE);
                        v.widgets.active.bg_fill = Color32::from_rgb(72, 72, 72);
                        v.widgets.active.bg_stroke = Stroke::new(1.0, Palette::SCRIPT_ACTIVE_RED);
                        v.selection.bg_fill = Palette::SCRIPT_ACTIVE_RED;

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

                ui.add_space(6.0);

                // Quick scale preset chips
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for preset in [0.75_f32, 0.85, 1.0, 1.15, 1.30] {
                        let active = (self.ui_scale - preset).abs() < 0.025;
                        let border = if active {
                            Stroke::new(1.0, Palette::SCRIPT_ACTIVE_RED)
                        } else {
                            Stroke::new(1.0, Color32::from_rgb(48, 48, 48))
                        };
                        let text_color = if active {
                            Palette::SCRIPT_ACTIVE_RED
                        } else {
                            Palette::STATUS_LABEL
                        };
                        let btn = ui.add(
                            egui::Button::new(
                                RichText::new(format!("{}%", (preset * 100.0).round() as i32))
                                    .font(Fonts::regular(small_fs))
                                    .color(text_color),
                            )
                            .fill(Palette::PURE_BLACK)
                            .stroke(border),
                        );
                        if btn.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if btn.clicked() {
                            actions.push(AppAction::SetUiScale(preset));
                        }
                    }
                });

                ui.add_space(12.0);
                draw_divider(ui);
                ui.add_space(12.0);

                // Section 2: Code Theme (12 pure-black-adherent themes)
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("CODE THEME")
                            .font(Fonts::bold(label_fs))
                            .color(Palette::STATUS_LABEL),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} themes", CODE_THEMES.len()))
                                .font(Fonts::light(small_fs))
                                .color(Palette::VERSION_GRAY),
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
    let row_h = (font_size * 2.1).clamp(24.0, 32.0);
    let row_w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let bg = if resp.hovered() {
        Palette::HOVER_BG
    } else {
        Palette::PURE_BLACK
    };
    let border = if is_active {
        Stroke::new(1.0, theme.keyword)
    } else {
        Stroke::new(1.0, Color32::from_rgb(36, 36, 36))
    };

    ui.painter().rect(rect, 2.0, bg, border, egui::StrokeKind::Inside);

    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let mut row_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );

    let name_color = if is_active {
        Palette::BRAND_WHITE
    } else {
        Palette::STATUS_LABEL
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

    // Right side: 4 mini color swatches previewing keyword, function, string, ident
    row_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for swatch in [theme.ident, theme.string, theme.function, theme.keyword] {
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
            ui.painter().rect_filled(dot_rect, 1.5, swatch);
        }
    });

    resp.clicked()
}

fn draw_divider(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.top().round() + 0.5;
    ui.painter().line_segment(
        [egui::Pos2::new(rect.left(), y), egui::Pos2::new(rect.right(), y)],
        Stroke::new(1.0, Color32::from_rgb(42, 42, 42)),
    );
}
