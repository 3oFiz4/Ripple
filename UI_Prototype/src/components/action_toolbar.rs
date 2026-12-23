use crate::components::icons::{IconButton, VectorIcon};
use crate::state::AppAction;
use crate::theme::Palette;
use eframe::egui::{self, Align, Layout, Sense, Ui, Vec2};

/// Visual sizing preset so the same `ScriptActionGroup` component renders
/// in both the editor's top-right bar (Large) and each sidebar row (Compact).
#[derive(Debug, Clone, Copy)]
pub enum ActionGroupSize {
    Editor { scale: f32 },
    SidebarRow { scale: f32 },
}

/// Reusable 3-icon action bar (`▶`, `+`, `◇`).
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
        let mut action = None;

        let (btn_px, glyph_scale, gap, stroke) = match self.preset {
            ActionGroupSize::Editor { scale } => (
                (22.0 * scale).clamp(16.0, 28.0),
                0.86,
                (12.0 * scale).clamp(6.0, 18.0),
                (1.75 * scale).clamp(1.3, 2.3),
            ),
            ActionGroupSize::SidebarRow { scale } => (
                (16.0 * scale).clamp(12.0, 21.0),
                0.76,
                (6.0 * scale).clamp(3.0, 10.0),
                (1.35 * scale).clamp(1.0, 1.8),
            ),
        };

        let size = Vec2::splat(btn_px);
        let total_w = btn_px * 3.0 + gap * 2.0;

        // Always render left-to-right (`▶`, `+`, `◇`), even inside a right-to-left parent.
        let (group_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, btn_px), Sense::hover());
        let mut group_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        group_ui.spacing_mut().item_spacing.x = gap;

        // 1. Execute (green play triangle `▶`)
        if IconButton::new(
            VectorIcon::Play,
            size,
            Palette::PLAY_GREEN,
            Palette::PLAY_GREEN_HOVER,
        )
        .glyph_scale(glyph_scale)
        .tooltip("Execute script")
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(AppAction::ExecuteScript(self.script_index));
        }

        // 2. Plus (`+`): in script collection adds script as a new monitored tab; in editor creates a new script
        let (plus_tip, plus_action) = match self.preset {
            ActionGroupSize::SidebarRow { .. } => (
                "Add script to monitored tabs",
                AppAction::MonitorScript(self.script_index),
            ),
            ActionGroupSize::Editor { .. } => ("New script", AppAction::AddNewScript),
        };

        if IconButton::new(
            VectorIcon::Plus,
            size,
            Palette::ICON_GRAY,
            Palette::ICON_GRAY_HOVER,
        )
        .glyph_scale(glyph_scale)
        .stroke_width(stroke)
        .tooltip(plus_tip)
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(plus_action);
        }

        // 3. Diamond (`◇`): in script collection removes script from collection; in editor clears buffer
        let (diamond_tip, diamond_action) = match self.preset {
            ActionGroupSize::SidebarRow { .. } => (
                "Remove script from collection",
                AppAction::RemoveScript(self.script_index),
            ),
            ActionGroupSize::Editor { .. } => {
                ("Clear script", AppAction::ClearScript(self.script_index))
            }
        };

        if IconButton::new(
            VectorIcon::Diamond,
            size,
            Palette::ICON_GRAY,
            Palette::ICON_GRAY_HOVER,
        )
        .glyph_scale(glyph_scale * 0.92)
        .stroke_width(stroke)
        .tooltip(diamond_tip)
        .show(&mut group_ui)
        .clicked()
        {
            action = Some(diamond_action);
        }

        action
    }
}
