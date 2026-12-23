use crate::components::anim::{hover_factor, lerp_color, paint_click_ripple};
use crate::components::icons::{paint_vector_icon, IconButton, VectorIcon};
use crate::state::AppAction;
use crate::theme::{Fonts, Palette};
use eframe::egui::{self, Align, Layout, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Visual sizing preset so the same `ScriptActionGroup` component renders
/// in both the editor header bar (Vercel/TradingView pills) and each sidebar row (Compact).
#[derive(Debug, Clone, Copy)]
pub enum ActionGroupSize {
    Editor { scale: f32 },
    SidebarRow { scale: f32 },
}

/// Reusable 3-action bar (`Run`, `New/Monitor`, `Clear/Remove`).
pub struct ScriptActionGroup {
    script_index: usize,
    preset: ActionGroupSize,
}

impl ScriptActionGroup {
    pub fn new(script_index: usize, preset: ActionGroupSize) -> Self {
        Self {
            script_index,
            preset,
        }
    }

    pub fn show(self, ui: &mut Ui) -> Option<AppAction> {
        match self.preset {
            ActionGroupSize::Editor { scale } => self.show_editor_toolbar(ui, scale),
            ActionGroupSize::SidebarRow { scale } => self.show_sidebar_actions(ui, scale),
        }
    }

    fn show_editor_toolbar(self, ui: &mut Ui, s: f32) -> Option<AppAction> {
        let mut action = None;

        let btn_h = (24.0 * s).clamp(20.0, 32.0);
        let icon_btn_w = (26.0 * s).clamp(22.0, 34.0);
        let gap = (6.0 * s).clamp(4.0, 10.0);
        let stroke = (1.4 * s).clamp(1.1, 1.9);
        let font_size = (11.5 * s).clamp(9.5, 15.0);

        // Measure the "Run" pill width so left-to-right group fits cleanly inside RTL parent.
        let run_galley = ui.fonts(|f| {
            f.layout_no_wrap("Run".to_owned(), Fonts::bold(font_size), Palette::ACCENT_GREEN)
        });
        let run_pad_x = (9.0 * s).clamp(7.0, 13.0);
        let run_icon_sz = (10.0 * s).clamp(8.0, 14.0);
        let run_icon_gap = (6.0 * s).clamp(4.0, 8.0);
        let run_w = (run_pad_x * 2.0 + run_icon_sz + run_icon_gap + run_galley.size().x).ceil();

        let total_w = run_w + icon_btn_w * 2.0 + gap * 2.0;
        let (group_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, btn_h), Sense::hover());
        let mut group_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        group_ui.spacing_mut().item_spacing.x = gap;

        // 1. Primary Run button (`▶ Run`) with sharp 0px corners, hover easing & emerald ripple
        let (run_rect, run_resp) =
            group_ui.allocate_exact_size(Vec2::new(run_w, btn_h), Sense::click());
        let run_resp = run_resp.on_hover_text("Execute script");
        if group_ui.is_rect_visible(run_rect) {
            let hot = run_resp.hovered() || run_resp.is_pointer_button_down_on();
            if run_resp.hovered() {
                group_ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let t = hover_factor(&group_ui, run_resp.id, hot);
            let bg = lerp_color(
                Palette::ACCENT_GREEN_BG,
                egui::Color32::from_rgb(12, 46, 26),
                t,
            );
            let border_col = lerp_color(Palette::ACCENT_GREEN_BORDER, Palette::ACCENT_GREEN, t);
            let fg = lerp_color(Palette::ACCENT_GREEN, Palette::ACCENT_GREEN_HOVER, t);

            group_ui.painter().rect(
                run_rect,
                0.0,
                bg,
                Stroke::new(1.0, border_col),
                egui::StrokeKind::Inside,
            );

            paint_click_ripple(
                &group_ui,
                run_resp.id,
                run_rect,
                &run_resp,
                Palette::ACCENT_GREEN_HOVER,
            );

            let icon_rect = Rect::from_center_size(
                Pos2::new(run_rect.left() + run_pad_x + run_icon_sz * 0.5, run_rect.center().y),
                Vec2::splat(run_icon_sz),
            );
            paint_vector_icon(group_ui.painter(), VectorIcon::Play, icon_rect, fg, stroke);

            let text_pos = Pos2::new(
                icon_rect.right() + run_icon_gap,
                run_rect.center().y - run_galley.size().y * 0.5,
            );
            group_ui.painter().galley(text_pos, run_galley, fg);
        }
        if run_resp.clicked() {
            action = Some(AppAction::ExecuteScript(self.script_index));
        }

        // 2. New script bordered icon button (`+`)
        let icon_size = Vec2::new(icon_btn_w, btn_h);
        if IconButton::new(
            VectorIcon::Plus,
            icon_size,
            Palette::TEXT_SECONDARY,
            Palette::TEXT_PRIMARY,
        )
        .glyph_scale(0.54)
        .stroke_width(stroke)
        .bg(Palette::SURFACE_ELEVATED)
        .hover_bg(Palette::HOVER_BG)
        .border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
        .hover_border(Stroke::new(1.0, Palette::BORDER_STRONG))
        .tooltip("New script")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::AddNewScript);
        }

        // 3. Clear buffer bordered icon button (`◇`)
        if IconButton::new(
            VectorIcon::Diamond,
            icon_size,
            Palette::TEXT_SECONDARY,
            Palette::TEXT_PRIMARY,
        )
        .glyph_scale(0.52)
        .stroke_width(stroke)
        .bg(Palette::SURFACE_ELEVATED)
        .hover_bg(Palette::HOVER_BG)
        .border(Stroke::new(1.0, Palette::BORDER_SUBTLE))
        .hover_border(Stroke::new(1.0, Palette::BORDER_STRONG))
        .tooltip("Clear script")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::ClearScript(self.script_index));
        }

        action
    }

    fn show_sidebar_actions(self, ui: &mut Ui, scale: f32) -> Option<AppAction> {
        let mut action = None;

        let btn_px = (20.0 * scale).clamp(16.0, 26.0);
        let gap = (3.0 * scale).clamp(2.0, 6.0);
        let stroke = (1.25 * scale).clamp(1.0, 1.7);
        let size = Vec2::splat(btn_px);
        let total_w = btn_px * 3.0 + gap * 2.0;

        let (group_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, btn_px), Sense::hover());
        let mut group_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        group_ui.spacing_mut().item_spacing.x = gap;

        if IconButton::new(
            VectorIcon::Play,
            size,
            Palette::ACCENT_GREEN,
            Palette::ACCENT_GREEN_HOVER,
        )
        .glyph_scale(0.56)
        .hover_bg(Palette::ACCENT_GREEN_BG)
        .tooltip("Execute script")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::ExecuteScript(self.script_index));
        }

        if IconButton::new(
            VectorIcon::Plus,
            size,
            Palette::TEXT_MUTED,
            Palette::TEXT_PRIMARY,
        )
        .glyph_scale(0.58)
        .stroke_width(stroke)
        .hover_bg(Palette::ACTIVE_BG)
        .tooltip("Add script to monitored tabs")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::MonitorScript(self.script_index));
        }

        if IconButton::new(
            VectorIcon::Diamond,
            size,
            Palette::ACCENT_RED,
            Palette::ACCENT_RED_HOVER,
        )
        .glyph_scale(0.56)
        .stroke_width(stroke)
        .hover_bg(Palette::ACCENT_RED_BG)
        .ripple_color(Palette::ACCENT_RED_HOVER)
        .tooltip("Remove script from collection")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::RemoveScript(self.script_index));
        }

        action
    }
}
