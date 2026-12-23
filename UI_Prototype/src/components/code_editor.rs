use crate::code_themes::CodeTheme;
use crate::components::action_toolbar::{ActionGroupSize, ScriptActionGroup};
use crate::components::syntax::highlight_code;
use crate::state::{AppAction, ScriptEntry};
use crate::theme::{Fonts, Palette, ResponsiveMetrics};
use eframe::egui::{self, Align, Align2, Layout, Pos2, Rect, RichText, ScrollArea, Stroke, TextEdit, Ui, Vec2};

/// Responsive code editor pane combining:
/// 1. Zero-padded line-number gutter (`01`, `02`, ..., dynamically scaled to height)
/// 2. Crisp 1px vertical gutter separator
/// 3. Live editable syntax-highlighted multiline code area
/// 4. Top-right floating `EditorHeader` (`<filename>.lua  ▶  +  '+  ◇`)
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
        let pane_rect = ui.available_rect_before_wrap();
        let bottom_pad = (18.0 * m.scale).clamp(10.0, 26.0);
        let content_h = (pane_rect.height() - bottom_pad).max(m.line_height * 4.0);

        // Compute how many line numbers to show: fill the visible viewport cleanly (25 at 1342x747)
        // and expand automatically if the script has more lines or the window grows taller.
        let code_lines = self.script.content.split('\n').count().max(1);
        let viewport_lines = (content_h / m.line_height).floor().max(8.0) as usize;
        let total_lines = code_lines.max(viewport_lines);

        let filename = self.script.full_filename();
        let code_font_size = m.code_font_size;
        let line_height = m.line_height;
        let gutter_w = m.gutter_w;
        let code_pad_left = (16.0 * m.scale).clamp(10.0, 24.0);

        // Reserve space for the scrollable editor (gutter + vertical divider + editable code)
        ScrollArea::vertical()
            .id_salt("code_editor_scroll")
            .auto_shrink([false, false])
            .max_height(content_h)
            .show(ui, |ui| {
                let row_total_h = total_lines as f32 * line_height;
                let avail_w = ui.available_width();

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // 1. Line number gutter
                    let (gutter_rect, _) = ui.allocate_exact_size(
                        Vec2::new(gutter_w, row_total_h),
                        egui::Sense::hover(),
                    );

                    if ui.is_rect_visible(gutter_rect) {
                        let painter = ui.painter();
                        let num_right_x = gutter_rect.right() - (11.0 * m.scale).clamp(7.0, 15.0);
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
                                Pos2::new(sep_x, gutter_rect.top() + 2.0),
                                Pos2::new(sep_x, gutter_rect.bottom() - 2.0),
                            ],
                            Stroke::new(1.0, Palette::GUTTER_LINE),
                        );
                    }

                    // 2. Code text area (padded right of the gutter line)
                    ui.add_space(code_pad_left);

                    let editor_w = (avail_w - gutter_w - code_pad_left - 8.0).max(120.0);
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

        // 3. Floating top-right EditorHeader (`test.lua  ▶  +  '+  ◇`), aligned with line 01
        let header_h = (line_height * 1.15).max(26.0);
        let header_w = (pane_rect.width() - gutter_w - code_pad_left).clamp(160.0, 360.0);
        let header_right_pad = (6.0 * m.scale).clamp(2.0, 12.0);
        let header_rect = Rect::from_min_max(
            Pos2::new(
                pane_rect.right() - header_w - header_right_pad,
                pane_rect.top(),
            ),
            Pos2::new(
                pane_rect.right() - header_right_pad,
                pane_rect.top() + header_h,
            ),
        );

        let mut header_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(header_rect)
                .layout(Layout::right_to_left(Align::Center)),
        );

        if let Some(act) = ScriptActionGroup::new(
            self.script_index,
            ActionGroupSize::Editor { scale: m.scale },
        )
        .show(&mut header_ui)
        {
            action = Some(act);
        }

        if pane_rect.width() >= 420.0 {
            header_ui.add_space((16.0 * m.scale).clamp(8.0, 22.0));
            let name_font_size = (16.5 * m.scale).clamp(12.5, 21.0);

            if self.is_renaming {
                let edit_w = (140.0 * m.scale).clamp(96.0, 210.0);
                let resp = header_ui.add_sized(
                    Vec2::new(edit_w, header_h * 0.85),
                    TextEdit::singleline(self.rename_buffer)
                        .id_salt(("rename_filename_input", self.script_index))
                        .frame(false)
                        .font(Fonts::bold(name_font_size))
                        .text_color(Palette::BRAND_WHITE)
                        .horizontal_align(Align::Max),
                );

                // Crisp red underline while actively renaming
                header_ui.painter().line_segment(
                    [
                        Pos2::new(resp.rect.left(), resp.rect.bottom()),
                        Pos2::new(resp.rect.right(), resp.rect.bottom()),
                    ],
                    Stroke::new(1.2, Palette::SCRIPT_ACTIVE_RED),
                );

                if *self.rename_focus_requested {
                    resp.request_focus();
                    *self.rename_focus_requested = false;
                }

                let esc_pressed = header_ui.input(|i| i.key_pressed(egui::Key::Escape));
                let enter_pressed = header_ui.input(|i| i.key_pressed(egui::Key::Enter));

                if esc_pressed {
                    action = Some(AppAction::CancelRename);
                } else if enter_pressed || resp.lost_focus() {
                    action = Some(AppAction::CommitRename);
                }
            } else {
                let label_resp = header_ui
                    .add(
                        egui::Label::new(
                            RichText::new(filename)
                                .font(Fonts::bold(name_font_size))
                                .color(Palette::FILENAME_DIM),
                        )
                        .sense(egui::Sense::click()),
                    )
                    .on_hover_text("Click to rename file");

                if label_resp.hovered() {
                    header_ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                    // Subtle hover underline hint
                    header_ui.painter().line_segment(
                        [
                            Pos2::new(label_resp.rect.left(), label_resp.rect.bottom()),
                            Pos2::new(label_resp.rect.right(), label_resp.rect.bottom()),
                        ],
                        Stroke::new(1.0, Palette::ICON_GRAY),
                    );
                }

                if label_resp.clicked() {
                    action = Some(AppAction::StartRename(self.script_index));
                }
            }
        }

        action
    }
}
