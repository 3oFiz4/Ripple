use crate::code_themes::CodeTheme;
use crate::components::action_toolbar::{ActionGroupSize, ScriptActionGroup};
use crate::components::anim::{hover_factor, lerp_color, paint_click_ripple};
use crate::components::syntax::highlight_code;
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{
    self, Align, Align2, Layout, Pos2, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};

/// Vercel/TradingView-inspired code editor pane combining:
/// 1. Docked 36px Editor Header strip (breadcrumb + editable filename + line count + Run/New/Clear toolbar)
/// 2. Zero-padded line-number gutter with crisp 1px hairline separator
/// 3. Live editable syntax-highlighted multiline code canvas on pure `#000000`
pub struct CodeEditor<'a> {
    script: &'a mut ScriptEntry,
    script_index: usize,
    is_renaming: bool,
    rename_buffer: &'a mut String,
    rename_focus_requested: &'a mut bool,
    code_theme: CodeTheme,
    metrics: ResponsiveMetrics,
}

impl<'a> CodeEditor<'a> {
    pub fn new(
        script: &'a mut ScriptEntry,
        script_index: usize,
        is_renaming: bool,
        rename_buffer: &'a mut String,
        rename_focus_requested: &'a mut bool,
        code_theme: CodeTheme,
        metrics: ResponsiveMetrics,
    ) -> Self {
        Self {
            script,
            script_index,
            is_renaming,
            rename_buffer,
            rename_focus_requested,
            code_theme,
            metrics,
        }
    }

    pub fn show(self, ui: &mut Ui) -> Option<AppAction> {
        let mut action = None;
        let m = self.metrics;
        let s = m.scale;
        let pane_rect = ui.available_rect_before_wrap();
        let filename = self.script.full_filename();
        let code_lines = self.script.content.split('\n').count().max(1);

        // 1. Docked Editor Header Strip (aligned with Sidebar Header at `metrics.subheader_h`)
        let (header_rect, _) =
            ui.allocate_exact_size(Vec2::new(pane_rect.width(), m.subheader_h), Sense::hover());

        if ui.is_rect_visible(header_rect) {
            let painter = ui.painter();
            painter.rect_filled(header_rect, 0.0, Palette::SURFACE_CHROME);
            painter.line_segment(
                [
                    Pos2::new(header_rect.left(), header_rect.bottom() - 0.5),
                    Pos2::new(header_rect.right(), header_rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, Palette::BORDER_HAIRLINE),
            );
        }

        let header_inner = header_rect.shrink2(Vec2::new((14.0 * s).clamp(10.0, 20.0), 0.0));
        let mut header_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(header_inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        header_ui.spacing_mut().item_spacing.x = 0.0;

        let name_font_size = (12.5 * s).clamp(10.5, 16.0);
        let meta_font_size = (11.0 * s).clamp(9.5, 14.0);

        if pane_rect.width() >= 480.0 {
            header_ui.label(
                RichText::new("workspace")
                    .font(Fonts::regular(meta_font_size))
                    .color(Palette::TEXT_SUBTLE),
            );
            header_ui.add_space((6.0 * s).clamp(4.0, 8.0));
            header_ui.label(
                RichText::new("/")
                    .font(Fonts::light(meta_font_size))
                    .color(Palette::TEXT_SUBTLE),
            );
            header_ui.add_space((6.0 * s).clamp(4.0, 8.0));
        }

        if self.is_renaming {
            let edit_w = (170.0 * s).clamp(110.0, 240.0);
            let edit_h = (22.0 * s).clamp(18.0, 28.0);
            let (box_rect, _) =
                header_ui.allocate_exact_size(Vec2::new(edit_w, edit_h), Sense::hover());
            header_ui.painter().rect(
                box_rect,
                0.0,
                Palette::PURE_BLACK,
                Stroke::new(1.0, Palette::TEXT_PRIMARY),
                egui::StrokeKind::Inside,
            );
            let mut input_ui = header_ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(box_rect.shrink2(Vec2::new(6.0, 1.0)))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let resp = input_ui.add_sized(
                Vec2::new((edit_w - 12.0).max(60.0), edit_h - 2.0),
                TextEdit::singleline(self.rename_buffer)
                    .id_salt(("rename_filename_input", self.script_index))
                    .frame(false)
                    .font(Fonts::bold(name_font_size))
                    .text_color(Palette::TEXT_PRIMARY),
            );

            if *self.rename_focus_requested {
                resp.request_focus();
                *self.rename_focus_requested = false;
            }

            let esc_pressed = input_ui.input(|i| i.key_pressed(egui::Key::Escape));
            let enter_pressed = input_ui.input(|i| i.key_pressed(egui::Key::Enter));

            if esc_pressed {
                action = Some(AppAction::CancelRename);
            } else if enter_pressed || resp.lost_focus() {
                action = Some(AppAction::CommitRename);
            }
        } else {
            let galley = header_ui.fonts(|f| {
                f.layout_no_wrap(filename.clone(), Fonts::bold(name_font_size), Palette::TEXT_PRIMARY)
            });
            let chip_pad_x = (7.0 * s).clamp(5.0, 10.0);
            let chip_h = (22.0 * s).clamp(18.0, 28.0);
            let chip_w = (galley.size().x + chip_pad_x * 2.0).ceil();
            let (chip_rect, chip_resp) =
                header_ui.allocate_exact_size(Vec2::new(chip_w, chip_h), Sense::click());
            let chip_resp = chip_resp.on_hover_text("Click to rename file");

            if header_ui.is_rect_visible(chip_rect) {
                let t = hover_factor(&header_ui, chip_resp.id, chip_resp.hovered());
                if chip_resp.hovered() {
                    header_ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                }
                if t > 0.01 {
                    let fill = lerp_color(egui::Color32::TRANSPARENT, Palette::HOVER_BG, t);
                    let border_col = lerp_color(egui::Color32::TRANSPARENT, Palette::BORDER_SUBTLE, t);
                    header_ui.painter().rect(
                        chip_rect,
                        0.0,
                        fill,
                        Stroke::new(1.0, border_col),
                        egui::StrokeKind::Inside,
                    );
                }
                paint_click_ripple(
                    &header_ui,
                    chip_resp.id,
                    chip_rect,
                    &chip_resp,
                    Palette::TEXT_PRIMARY,
                );
                let text_pos = Pos2::new(
                    chip_rect.left() + chip_pad_x,
                    chip_rect.center().y - galley.size().y * 0.5,
                );
                header_ui
                    .painter()
                    .galley(text_pos, galley, Palette::TEXT_PRIMARY);
            }
            if chip_resp.clicked() {
                action = Some(AppAction::StartRename(self.script_index));
            }
        }

        // Subtle line-count badge next to filename
        if pane_rect.width() >= 540.0 {
            header_ui.add_space((10.0 * s).clamp(6.0, 14.0));
            let count_text = if code_lines == 1 {
                "1 line".to_owned()
            } else {
                format!("{} lines", code_lines)
            };
            let count_galley = header_ui.fonts(|f| {
                f.layout_no_wrap(count_text, Fonts::regular((10.5 * s).clamp(9.0, 13.0)), Palette::TEXT_MUTED)
            });
            let badge_w = (count_galley.size().x + (12.0 * s).clamp(8.0, 16.0)).ceil();
            let badge_h = (18.0 * s).clamp(15.0, 24.0);
            let (badge_rect, _) =
                header_ui.allocate_exact_size(Vec2::new(badge_w, badge_h), Sense::hover());
            if header_ui.is_rect_visible(badge_rect) {
                header_ui.painter().rect(
                    badge_rect,
                    0.0,
                    Palette::PURE_BLACK,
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
        }

        // Right-aligned action toolbar (`▶ Run`, `+`, `◇`)
        header_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(act) = ScriptActionGroup::new(
                self.script_index,
                ActionGroupSize::Editor { scale: s },
            )
            .show(ui)
            {
                action = Some(act);
            }
        });

        // 2. Scrollable Editor Canvas (gutter + 1px hairline + syntax-highlighted editor)
        let top_pad = (8.0 * s).clamp(4.0, 12.0);
        ui.add_space(top_pad);

        let content_h = ui.available_height().max(m.line_height * 4.0);
        let viewport_lines = (content_h / m.line_height).floor().max(8.0) as usize;
        let total_lines = code_lines.max(viewport_lines);

        let code_font_size = m.code_font_size;
        let line_height = m.line_height;
        let gutter_w = m.gutter_w;
        let code_pad_left = (14.0 * s).clamp(10.0, 22.0);

        ScrollArea::vertical()
            .id_salt("code_editor_scroll")
            .auto_shrink([false, false])
            .max_height(content_h)
            .show(ui, |ui| {
                let row_total_h = total_lines as f32 * line_height;
                let avail_w = ui.available_width();

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // Line number gutter
                    let (gutter_rect, _) =
                        ui.allocate_exact_size(Vec2::new(gutter_w, row_total_h), Sense::hover());

                    if ui.is_rect_visible(gutter_rect) {
                        let painter = ui.painter();
                        let num_right_x = gutter_rect.right() - (12.0 * s).clamp(8.0, 16.0);
                        let num_font = Fonts::regular(m.line_num_font_size);

                        for idx in 0..total_lines {
                            let y_center =
                                gutter_rect.top() + (idx as f32 + 0.5) * line_height;
                            if y_center + line_height < ui.clip_rect().top()
                                || y_center - line_height > ui.clip_rect().bottom()
                            {
                                continue;
                            }
                            painter.text(
                                Pos2::new(num_right_x, y_center),
                                Align2::RIGHT_CENTER,
                                format!("{:02}", idx + 1),
                                num_font.clone(),
                                Palette::LINE_NUMBER,
                            );
                        }

                        // Crisp 1px vertical gutter separator line
                        let sep_x = gutter_rect.right().round() - 0.5;
                        painter.line_segment(
                            [
                                Pos2::new(sep_x, gutter_rect.top()),
                                Pos2::new(sep_x, gutter_rect.bottom()),
                            ],
                            Stroke::new(1.0, Palette::GUTTER_LINE),
                        );
                    }

                    // Code text area (padded right of the gutter hairline)
                    ui.add_space(code_pad_left);

                    let editor_w = (avail_w - gutter_w - code_pad_left - 12.0).max(120.0);
                    let active_theme = self.code_theme;
                    let mut layouter =
                        move |ui: &egui::Ui, string: &str, wrap_width: f32| {
                            let job = highlight_code(
                                string,
                                active_theme,
                                code_font_size,
                                line_height,
                                wrap_width.max(editor_w),
                            );
                            ui.fonts(|f| f.layout_job(job))
                        };

                    let edit = TextEdit::multiline(&mut self.script.content)
                        .id_salt(("code_buffer", self.script_index))
                        .frame(false)
                        .code_editor()
                        .lock_focus(true)
                        .desired_width(editor_w)
                        .desired_rows(total_lines)
                        .layouter(&mut layouter);

                    ui.add_sized(Vec2::new(editor_w, row_total_h), edit);
                });
            });

        action
    }
}
