use eframe::egui::{self, Color32, Id, Pos2, Rect, Response, Stroke, Ui, Vec2};

/// Lightweight per-widget click ripple state (Copy, 16 bytes, zero heap allocations).
#[derive(Clone, Copy)]
struct RippleState {
    origin_uv: Vec2,
    start_time: f64,
}

const RIPPLE_DURATION: f64 = 0.34;
const HOVER_DURATION: f32 = 0.13;

/// Smoothly animate hover progress (`0.0` -> `1.0`) using egui's built-in exponential/linear animator.
/// Stops repainting automatically once settled.
pub fn hover_factor(ui: &Ui, id: Id, hovered: bool) -> f32 {
    ui.ctx()
        .animate_bool_with_time(id.with("hover_t"), hovered, HOVER_DURATION)
}

/// Linearly interpolate between two `Color32` values (including alpha).
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Trigger and paint a clipped, ease-out circular click ripple inside `rect`.
/// Performant: stores 16 bytes in egui's memory map and only requests repaints during the 340ms wave.
pub fn paint_click_ripple(ui: &Ui, id: Id, rect: Rect, resp: &Response, ripple_color: Color32) {
    let state_id = id.with("click_ripple");
    let now = ui.input(|i| i.time);

    if resp.clicked() {
        let origin = resp
            .interact_pointer_pos()
            .unwrap_or_else(|| rect.center());
        let uv = Vec2::new(
            ((origin.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0),
            ((origin.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0),
        );
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                state_id,
                RippleState {
                    origin_uv: uv,
                    start_time: now,
                },
            );
        });
    }

    let state: Option<RippleState> = ui.ctx().data(|d| d.get_temp(state_id));
    let Some(ripple) = state else {
        return;
    };

    let elapsed = now - ripple.start_time;
    if !(0.0..RIPPLE_DURATION).contains(&elapsed) {
        return;
    }

    let t = (elapsed / RIPPLE_DURATION) as f32;
    let ease_out = 1.0 - (1.0 - t).powi(3);
    let fade = (1.0 - t).powi(2);

    let center = Pos2::new(
        rect.left() + ripple.origin_uv.x * rect.width(),
        rect.top() + ripple.origin_uv.y * rect.height(),
    );

    // Distance to the farthest corner ensures the wave sweeps cleanly across the entire button.
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ];
    let max_radius = corners
        .iter()
        .map(|c| c.distance(center))
        .fold(0.0_f32, f32::max)
        .max(8.0);

    let radius = (max_radius * ease_out).max(1.0);
    let fill_alpha = (fade * 58.0).round() as u8;
    let ring_alpha = (fade * 120.0).round() as u8;

    let fill = Color32::from_rgba_unmultiplied(
        ripple_color.r(),
        ripple_color.g(),
        ripple_color.b(),
        fill_alpha,
    );
    let ring = Color32::from_rgba_unmultiplied(
        ripple_color.r(),
        ripple_color.g(),
        ripple_color.b(),
        ring_alpha,
    );

    let clip = rect.intersect(ui.clip_rect());
    if clip.is_positive() {
        let painter = ui.painter().with_clip_rect(clip);
        painter.circle_filled(center, radius, fill);
        painter.circle_stroke(center, radius, Stroke::new(1.0, ring));
    }

    ui.ctx().request_repaint();
}
