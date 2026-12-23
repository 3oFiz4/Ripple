use eframe::egui::{
    self, Color32, ColorImage, Pos2, Shape, Stroke, TextureFilter, TextureHandle, TextureOptions,
    Ui, Vec2,
};
use std::f32::consts::TAU;

const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../../asset/1x/icon.png");

/// High-resolution base texture size paired with GPU trilinear mipmapping so thin strokes
/// remain silky-smooth when rendered at 16-28px across any DPI.
const LOGO_MAX_TEXTURE_SIDE: u32 = 256;

/// Load `asset/1x/icon.png` from disk (or embedded fallback) using `eframe` alone,
/// downscaling with a full-coverage premultiplied-alpha area filter and trilinear mipmaps.
pub fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let bytes = std::fs::read("asset/1x/icon.png")
        .ok()
        .unwrap_or_else(|| EMBEDDED_ICON_PNG.to_vec());
    let icon = eframe::icon_data::from_png_bytes(&bytes).ok()?;
    let gpu_limit = (ctx.input(|i| i.max_texture_side) as u32).max(64);
    let max_side = LOGO_MAX_TEXTURE_SIDE.min(gpu_limit);

    let (w, h, rgba) = if icon.width > max_side || icon.height > max_side {
        downscale_area_rgba(&icon.rgba, icon.width, icon.height, max_side)
    } else {
        (icon.width, icon.height, icon.rgba)
    };

    let image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    let options = TextureOptions {
        magnification: TextureFilter::Linear,
        minification: TextureFilter::Linear,
        mipmap_mode: Some(TextureFilter::Linear),
        ..Default::default()
    };
    Some(ctx.load_texture("ripple_logo_icon", image, options))
}

/// Full-coverage separable premultiplied-alpha area downscaler (zero skipped pixels)
/// to eliminate jagged aliasing on thin vector logo lines.
fn downscale_area_rgba(src: &[u8], src_w: u32, src_h: u32, max_side: u32) -> (u32, u32, Vec<u8>) {
    let scale = (max_side as f32 / src_w.max(src_h) as f32).min(1.0);
    let dst_w = ((src_w as f32 * scale).round() as u32).max(1);
    let dst_h = ((src_h as f32 * scale).round() as u32).max(1);

    let sw = src_w as usize;
    let sh = src_h as usize;
    let dw = dst_w as usize;
    let dh = dst_h as usize;

    // Pass 1: Horizontal area average (premultiplied f32) from sw -> dw
    let mut mid = vec![0.0_f32; sh * dw * 4];
    for sy in 0..sh {
        let src_row = sy * sw * 4;
        let mid_row = sy * dw * 4;
        for dx in 0..dw {
            let x0 = (dx as f32 * sw as f32) / dw as f32;
            let x1 = ((dx + 1) as f32 * sw as f32) / dw as f32;
            let ix0 = x0.floor() as usize;
            let ix1 = (x1.ceil() as usize).min(sw);

            let mut r = 0.0_f32;
            let mut g = 0.0_f32;
            let mut b = 0.0_f32;
            let mut a = 0.0_f32;
            let mut wsum = 0.0_f32;

            for sx in ix0..ix1 {
                let left = (sx as f32).max(x0);
                let right = ((sx + 1) as f32).min(x1);
                let w = (right - left).max(0.0);
                let idx = src_row + sx * 4;
                let sa = src[idx + 3] as f32 / 255.0;
                let wa = w * sa;
                r += src[idx] as f32 * wa;
                g += src[idx + 1] as f32 * wa;
                b += src[idx + 2] as f32 * wa;
                a += sa * w;
                wsum += w;
            }

            let out = mid_row + dx * 4;
            if wsum > 0.0 {
                mid[out] = r / wsum;
                mid[out + 1] = g / wsum;
                mid[out + 2] = b / wsum;
                mid[out + 3] = a / wsum;
            }
        }
    }

    // Pass 2: Vertical area average from sh -> dh and un-premultiply back to u8 RGBA
    let mut dst = vec![0u8; dw * dh * 4];
    for dy in 0..dh {
        let y0 = (dy as f32 * sh as f32) / dh as f32;
        let y1 = ((dy + 1) as f32 * sh as f32) / dh as f32;
        let iy0 = y0.floor() as usize;
        let iy1 = (y1.ceil() as usize).min(sh);

        for dx in 0..dw {
            let mut r = 0.0_f32;
            let mut g = 0.0_f32;
            let mut b = 0.0_f32;
            let mut a = 0.0_f32;
            let mut wsum = 0.0_f32;

            for sy in iy0..iy1 {
                let top = (sy as f32).max(y0);
                let bot = ((sy + 1) as f32).min(y1);
                let w = (bot - top).max(0.0);
                let idx = (sy * dw + dx) * 4;
                r += mid[idx] * w;
                g += mid[idx + 1] * w;
                b += mid[idx + 2] * w;
                a += mid[idx + 3] * w;
                wsum += w;
            }

            let out = (dy * dw + dx) * 4;
            if wsum > 0.0 {
                let alpha = (a / wsum).clamp(0.0, 1.0);
                if alpha > 1e-4 {
                    dst[out] = ((r / wsum) / alpha).round().clamp(0.0, 255.0) as u8;
                    dst[out + 1] = ((g / wsum) / alpha).round().clamp(0.0, 255.0) as u8;
                    dst[out + 2] = ((b / wsum) / alpha).round().clamp(0.0, 255.0) as u8;
                    dst[out + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                }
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
                let snapped = egui::Rect::from_min_max(
                    Pos2::new(rect.min.x.round(), rect.min.y.round()),
                    Pos2::new(rect.max.x.round(), rect.max.y.round()),
                );
                ui.painter().image(
                    tex.id(),
                    snapped,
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
