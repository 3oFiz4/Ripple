use eframe::egui::{self, CursorIcon, Pos2, Rect, ResizeDirection, Sense, ViewportCommand};

/// Invisible 8-direction resize frame for the frameless (decorations=false) native window,
/// allowing smooth resizing from any window edge or corner.
pub struct WindowResizeHandles;

impl WindowResizeHandles {
    pub fn show(ctx: &egui::Context) {
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if is_maximized {
            return;
        }

        let rect = ctx.screen_rect();
        let edge = 5.0;
        let corner = 10.0;

        let zones: [(&str, Rect, ResizeDirection, CursorIcon); 8] = [
            (
                "resize_nw",
                Rect::from_min_max(rect.min, rect.min + egui::vec2(corner, corner)),
                ResizeDirection::NorthWest,
                CursorIcon::ResizeNwSe,
            ),
            (
                "resize_ne",
                Rect::from_min_max(
                    Pos2::new(rect.max.x - corner, rect.min.y),
                    Pos2::new(rect.max.x, rect.min.y + corner),
                ),
                ResizeDirection::NorthEast,
                CursorIcon::ResizeNeSw,
            ),
            (
                "resize_sw",
                Rect::from_min_max(
                    Pos2::new(rect.min.x, rect.max.y - corner),
                    Pos2::new(rect.min.x + corner, rect.max.y),
                ),
                ResizeDirection::SouthWest,
                CursorIcon::ResizeNeSw,
            ),
            (
                "resize_se",
                Rect::from_min_max(rect.max - egui::vec2(corner, corner), rect.max),
                ResizeDirection::SouthEast,
                CursorIcon::ResizeNwSe,
            ),
            (
                "resize_n",
                Rect::from_min_max(
                    Pos2::new(rect.min.x + corner, rect.min.y),
                    Pos2::new(rect.max.x - corner, rect.min.y + edge),
                ),
                ResizeDirection::North,
                CursorIcon::ResizeVertical,
            ),
            (
                "resize_s",
                Rect::from_min_max(
                    Pos2::new(rect.min.x + corner, rect.max.y - edge),
                    Pos2::new(rect.max.x - corner, rect.max.y),
                ),
                ResizeDirection::South,
                CursorIcon::ResizeVertical,
            ),
            (
                "resize_w",
                Rect::from_min_max(
                    Pos2::new(rect.min.x, rect.min.y + corner),
                    Pos2::new(rect.min.x + edge, rect.max.y - corner),
                ),
                ResizeDirection::West,
                CursorIcon::ResizeHorizontal,
            ),
            (
                "resize_e",
                Rect::from_min_max(
                    Pos2::new(rect.max.x - edge, rect.min.y + corner),
                    Pos2::new(rect.max.x, rect.max.y - corner),
                ),
                ResizeDirection::East,
                CursorIcon::ResizeHorizontal,
            ),
        ];

        egui::Area::new(egui::Id::new("window_resize_handles"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                for (id, zone_rect, dir, cursor) in zones {
                    let resp = ui.interact(zone_rect, egui::Id::new(id), Sense::drag());
                    if resp.hovered() {
                        ctx.set_cursor_icon(cursor);
                    }
                    if resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
                    }
                }
            });
    }
}
