use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

/// Pure-egui vector icon primitives so all symbols stay razor-sharp at any DPI and window size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorIcon {
    Play,
    Plus,
    Diamond,
    Injector,
    SettingsGear,
    MenuBars,
}

/// Reusable React-like `IconButton` component.
pub struct IconButton<'a> {
    icon: VectorIcon,
    size: Vec2,
    glyph_scale: f32,
    color: Color32,
    hover_color: Color32,
    stroke_width: f32,
    tooltip: Option<&'a str>,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: VectorIcon, size: Vec2, color: Color32, hover_color: Color32) -> Self {
        Self {
            icon,
            size,
            glyph_scale: 1.0,
            color,
            hover_color,
            stroke_width: 1.6,
            tooltip: None,
        }
    }

    pub fn glyph_scale(mut self, scale: f32) -> Self {
        self.glyph_scale = scale;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    pub fn tooltip(mut self, tip: &'a str) -> Self {
        self.tooltip = Some(tip);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());
        let response = if let Some(tip) = self.tooltip {
            response.on_hover_text(tip)
        } else {
            response
        };

        if ui.is_rect_visible(rect) {
            let color = if response.hovered() || response.is_pointer_button_down_on() {
                self.hover_color
            } else {
                self.color
            };

            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }

            let icon_rect = Rect::from_center_size(rect.center(), rect.size() * self.glyph_scale);
            paint_vector_icon(ui.painter(), self.icon, icon_rect, color, self.stroke_width);
        }

        response
    }
}

pub fn paint_vector_icon(
    painter: &egui::Painter,
    icon: VectorIcon,
    rect: Rect,
    color: Color32,
    stroke_width: f32,
) {
    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    let r = w.min(h) * 0.5;
    let stroke = Stroke::new(stroke_width, color);

    match icon {
        VectorIcon::Play => {
            // Solid right-pointing triangle matching the green execute icon
            let dx = r * 0.78;
            let dy = r * 0.88;
            let pts = vec![
                Pos2::new(c.x - dx * 0.75, c.y - dy),
                Pos2::new(c.x + dx * 1.05, c.y),
                Pos2::new(c.x - dx * 0.75, c.y + dy),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }

        VectorIcon::Plus => {
            let arm = r * 0.88;
            painter.line_segment([Pos2::new(c.x - arm, c.y), Pos2::new(c.x + arm, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - arm), Pos2::new(c.x, c.y + arm)], stroke);
        }

        VectorIcon::Diamond => {
            let d = r * 0.78;
            let pts = vec![
                Pos2::new(c.x, c.y - d),
                Pos2::new(c.x + d, c.y),
                Pos2::new(c.x, c.y + d),
                Pos2::new(c.x - d, c.y),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }

        VectorIcon::Injector => {
            // 45-degree angled syringe/injector icon pointing down-left (matches reference bottom_icon)
            let rot = |lx: f32, ly: f32| -> Pos2 {
                // Local +x points down-left (-0.707, +0.707), +y points up-left (-0.707, -0.707)
                let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
                let rx = (-lx - ly) * inv_sqrt2;
                let ry = (lx - ly) * inv_sqrt2;
                Pos2::new(c.x + rx * r, c.y + ry * r)
            };

            // Chunkier octagonal barrel body with beveled shoulder & rear
            let barrel = vec![
                rot(-0.48, -0.34),
                rot(0.32, -0.34),
                rot(0.46, -0.22),
                rot(0.46, 0.22),
                rot(0.32, 0.34),
                rot(-0.48, 0.34),
            ];
            painter.add(Shape::convex_polygon(barrel, color, Stroke::NONE));

            // Top-right plunger cap / flange
            let flange = vec![
                rot(-0.82, -0.44),
                rot(-0.62, -0.44),
                rot(-0.62, 0.44),
                rot(-0.82, 0.44),
            ];
            painter.add(Shape::convex_polygon(flange, color, Stroke::NONE));

            // Short collar connecting flange and barrel
            let neck = vec![
                rot(-0.64, -0.26),
                rot(-0.46, -0.26),
                rot(-0.46, 0.26),
                rot(-0.64, 0.26),
            ];
            painter.add(Shape::convex_polygon(neck, color, Stroke::NONE));

            // Needle / nozzle tip pointing down-left
            let needle = vec![
                rot(0.40, -0.14),
                rot(0.96, -0.12),
                rot(0.96, 0.12),
                rot(0.40, 0.14),
            ];
            painter.add(Shape::convex_polygon(needle, color, Stroke::NONE));
        }

        VectorIcon::SettingsGear => {
            // Crisp mini 8-tooth SVG-style cog/gear icon
            let teeth = 8usize;
            let outer_r = r * 0.94;
            let body_r = r * 0.68;
            let inner_r = r * 0.34;
            let ring_stroke = Stroke::new((r * 0.28).max(1.3), color);
            let tooth_stroke = Stroke::new((r * 0.26).max(1.4), color);

            // Center cog body ring
            painter.circle_stroke(c, (body_r + inner_r) * 0.5, ring_stroke);

            // 8 evenly spaced radial teeth
            for i in 0..teeth {
                let angle = (i as f32 / teeth as f32) * std::f32::consts::TAU;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let p0 = c + dir * (body_r * 0.85);
                let p1 = c + dir * outer_r;
                painter.line_segment([p0, p1], tooth_stroke);
            }
        }

        VectorIcon::MenuBars => {
            let hw = r * 0.75;
            let dy = r * 0.48;
            painter.line_segment([Pos2::new(c.x - hw, c.y - dy), Pos2::new(c.x + hw, c.y - dy)], stroke);
            painter.line_segment([Pos2::new(c.x - hw, c.y), Pos2::new(c.x + hw, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x - hw, c.y + dy), Pos2::new(c.x + hw, c.y + dy)], stroke);
        }
    }
}
