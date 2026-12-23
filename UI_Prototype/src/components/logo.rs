use eframe::egui::{self, Color32, ColorImage, Pos2, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2};
use std::f32::consts::TAU;

const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../../asset/1x/icon.png");

/// Maximum texture dimension used for the title-bar logo (crisp even at high DPI,
/// and guaranteed well below every GPU's `max_texture_side`).
const LOGO_MAX_TEXTURE_SIDE: u32 = 128;

/// Load `asset/1x/icon.png` from disk (or embedded fallback) using `eframe` alone,
/// automatically downscaling oversized images with a premultiplied-alpha box filter.
pub fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let bytes = std::fs::read("asset/1x/icon.png")
        .ok()
        .unwrap_or_else(|| EMBEDDED_ICON_PNG.to_vec());
    let icon = eframe::icon_data::from_png_bytes(&bytes).ok()?;
    let gpu_limit = (ctx.input(|i| i.max_texture_side) as u32).max(64);
    let max_side = LOGO_MAX_TEXTURE_SIDE.min(gpu_limit);

    let (w, h, rgba) = if icon.width > max_side || icon.height > max_side {
        downscale_rgba(&icon.rgba, icon.width, icon.height, max_side)
    } else {
        (icon.width, icon.height, icon.rgba)
    };

    let image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture("ripple_logo_icon", image, TextureOptions::LINEAR))
}

/// Fast, high-quality premultiplied-alpha supersampled downscaler for crisp anti-aliased icons.
/// Caps per-cell samples to 4x4 so even 4K+ PNGs downscale in < 5ms in unoptimized debug builds.
fn downscale_rgba(src: &[u8], src_w: u32, src_h: u32, max_side: u32) -> (u32, u32, Vec<u8>) {
    let scale = (max_side as f32 / src_w.max(src_h) as f32).min(1.0);
    let dst_w = ((src_w as f32 * scale).round() as u32).max(1);
    let dst_h = ((src_h as f32 * scale).round() as u32).max(1);

    let mut dst = vec![0u8; (dst_w * dst_h * 4) as usize];
    let sw = src_w as usize;

    for dy in 0..dst_h {
        let y0 = ((dy as u64 * src_h as u64) / dst_h as u64) as u32;
        let y1 = ((((dy + 1) as u64 * src_h as u64) / dst_h as u64) as u32)
            .max(y0 + 1)
            .min(src_h);
        let step_y = ((y1 - y0) / 4).max(1);

        for dx in 0..dst_w {
            let x0 = ((dx as u64 * src_w as u64) / dst_w as u64) as u32;
            let x1 = ((((dx + 1) as u64 * src_w as u64) / dst_w as u64) as u32)
                .max(x0 + 1)
                .min(src_w);
            let step_x = ((x1 - x0) / 4).max(1);

            let mut sum_r: u64 = 0;
            let mut sum_g: u64 = 0;
            let mut sum_b: u64 = 0;
            let mut sum_a: u64 = 0;
            let mut count: u64 = 0;

            let mut sy = y0;
            while sy < y1 {
                let row_off = sy as usize * sw;
                let mut sx = x0;
                while sx < x1 {
                    let idx = (row_off + sx as usize) * 4;
                    let a = src[idx + 3] as u64;
                    sum_r += src[idx] as u64 * a;
                    sum_g += src[idx + 1] as u64 * a;
                    sum_b += src[idx + 2] as u64 * a;
                    sum_a += a;
                    count += 1;
                    sx += step_x;
                }
                sy += step_y;
            }

            let out_idx = ((dy * dst_w + dx) * 4) as usize;
            if sum_a > 0 && count > 0 {
                dst[out_idx] = (sum_r / sum_a).min(255) as u8;
                dst[out_idx + 1] = (sum_g / sum_a).min(255) as u8;
                dst[out_idx + 2] = (sum_b / sum_a).min(255) as u8;
                dst[out_idx + 3] = (sum_a / count).min(255) as u8;
            }
        }
    }

    (dst_w, dst_h, dst)
}

/// Slot for the top-left brand logo.
pub enum LogoSource<'a> {
    #[allow(dead_code)]
    Placeholder,
    Texture(&'a TextureHandle),
}

/// Top-left corner brand logo component, aspect-ratio preserved to fit the Window Bar height.
pub struct LogoBadge<'a> {
    source: LogoSource<'a>,
    height: f32,
}

impl<'a> LogoBadge<'a> {
    pub fn new(source: LogoSource<'a>, height: f32) -> Self {
        Self { source, height }
    }

    pub fn show(self, ui: &mut Ui) {
        let size = match self.source {
            LogoSource::Texture(tex) => {
                let raw = tex.size_vec2();
                let aspect = if raw.y > 0.0 { raw.x / raw.y } else { 1.0 };
                Vec2::new(self.height * aspect, self.height)
            }
            LogoSource::Placeholder => Vec2::splat(self.height),
        };

        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }

        match self.source {
            LogoSource::Texture(tex) => {
                ui.painter().image(
                    tex.id(),
                    rect,
                    egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            LogoSource::Placeholder => {
                paint_ripple_placeholder(ui.painter(), rect);
            }
        }
    }
}

fn paint_ripple_placeholder(painter: &egui::Painter, rect: egui::Rect) {
    let p = |nx: f32, ny: f32| -> Pos2 {
        Pos2::new(rect.left() + nx * rect.width(), rect.top() + ny * rect.height())
    };
    let s = rect.width();

    let draw_ellipse = |cx: f32, cy: f32, rx: f32, ry: f32, color: Color32, width: f32| {
        const SEGMENTS: usize = 36;
        let pts: Vec<Pos2> = (0..SEGMENTS)
            .map(|i| {
                let a = (i as f32 / SEGMENTS as f32) * TAU;
                p(cx + a.cos() * rx, cy + a.sin() * ry)
            })
            .collect();
        painter.add(Shape::closed_line(pts, Stroke::new(width, color)));
    };

    draw_ellipse(0.50, 0.72, 0.28, 0.16, Color32::from_rgb(105, 105, 105), (s * 0.045).max(1.1));
    draw_ellipse(0.36, 0.42, 0.15, 0.10, Color32::from_rgb(112, 112, 112), (s * 0.042).max(1.0));
    draw_ellipse(0.62, 0.56, 0.27, 0.15, Color32::from_rgb(148, 148, 148), (s * 0.048).max(1.2));

    let streak_small = vec![p(0.14, 0.11), p(0.20, 0.13), p(0.38, 0.34), p(0.33, 0.38)];
    painter.add(Shape::convex_polygon(streak_small, Color32::from_rgb(205, 205, 205), Stroke::NONE));

    let streak_main = vec![p(0.30, 0.14), p(0.37, 0.16), p(0.65, 0.50), p(0.59, 0.55)];
    painter.add(Shape::convex_polygon(streak_main, Color32::from_rgb(245, 245, 245), Stroke::NONE));
}
