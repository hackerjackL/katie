//! Rasterize the annotation stack onto the base image with tiny-skia.

use image::RgbaImage;
use tiny_skia::{
    BlendMode, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect as TsRect, Stroke,
    Transform,
};

use super::shape::{Point, Rect, Shape};
use crate::font;

/// Render `base` + `shapes` into a new image (straight RGBA, same size as base).
pub fn render(base: &RgbaImage, shapes: &[Shape]) -> RgbaImage {
    let (w, h) = base.dimensions();
    let mut pixmap = match Pixmap::from_vec(
        base.clone().into_raw(),
        tiny_skia::IntSize::from_wh(w, h).unwrap(),
    ) {
        Some(p) => p,
        None => return base.clone(),
    };

    for shape in shapes {
        draw_shape(&mut pixmap, shape);
    }

    let straight = pixmap.take_demultiplied();
    RgbaImage::from_raw(w, h, straight).unwrap_or_else(|| base.clone())
}

fn solid_paint(color: [u8; 4]) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(tiny_skia::Color::from_rgba8(
        color[0], color[1], color[2], color[3],
    ));
    paint.blend_mode = BlendMode::SourceOver;
    paint.anti_alias = true;
    paint
}

fn stroke_style(width: f32) -> Stroke {
    Stroke {
        width: width.max(1.0),
        miter_limit: 4.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        dash: None,
    }
}

fn draw_shape(pm: &mut Pixmap, shape: &Shape) {
    match shape {
        Shape::Rect { rect, color, width } => {
            let Some(r) = TsRect::from_xywh(rect.x, rect.y, rect.w, rect.h) else {
                return;
            };
            let mut pb = PathBuilder::new();
            // Build rect path manually (PathBuilder::rect may exist; manual is portable)
            pb.move_to(r.left(), r.top());
            pb.line_to(r.right(), r.top());
            pb.line_to(r.right(), r.bottom());
            pb.line_to(r.left(), r.bottom());
            pb.close();
            if let Some(path) = pb.finish() {
                let paint = solid_paint(*color);
                pm.stroke_path(
                    &path,
                    &paint,
                    &stroke_style(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Ellipse { rect, color, width } => {
            if rect.is_empty() {
                return;
            }
            let center_x = rect.x + rect.w * 0.5;
            let center_y = rect.y + rect.h * 0.5;
            let radius_x = rect.w * 0.5;
            let radius_y = rect.h * 0.5;
            let k = 0.552_284_8;
            let mut pb = PathBuilder::new();
            pb.move_to(center_x + radius_x, center_y);
            pb.cubic_to(
                center_x + radius_x,
                center_y + k * radius_y,
                center_x + k * radius_x,
                center_y + radius_y,
                center_x,
                center_y + radius_y,
            );
            pb.cubic_to(
                center_x - k * radius_x,
                center_y + radius_y,
                center_x - radius_x,
                center_y + k * radius_y,
                center_x - radius_x,
                center_y,
            );
            pb.cubic_to(
                center_x - radius_x,
                center_y - k * radius_y,
                center_x - k * radius_x,
                center_y - radius_y,
                center_x,
                center_y - radius_y,
            );
            pb.cubic_to(
                center_x + k * radius_x,
                center_y - radius_y,
                center_x + radius_x,
                center_y - k * radius_y,
                center_x + radius_x,
                center_y,
            );
            pb.close();
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &solid_paint(*color),
                    &stroke_style(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Arrow {
            from,
            to,
            color,
            width,
        } => {
            let paint = solid_paint(*color);
            let st = stroke_style(*width);
            // shaft
            let mut pb = PathBuilder::new();
            pb.move_to(from.x, from.y);
            pb.line_to(to.x, to.y);
            if let Some(path) = pb.finish() {
                pm.stroke_path(&path, &paint, &st, Transform::identity(), None);
            }
            // head: filled triangle
            let dx = to.x - from.x;
            let dy = to.y - from.y;
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1.0 {
                return;
            }
            let ux = dx / len;
            let uy = dy / len;
            let head = (10.0 + width * 2.0).min(len);
            let side = 4.0 + width * 1.5;
            // perpendicular
            let px = -uy;
            let py = ux;
            let base_x = to.x - ux * head;
            let base_y = to.y - uy * head;
            let mut hb = PathBuilder::new();
            hb.move_to(to.x, to.y);
            hb.line_to(base_x + px * side, base_y + py * side);
            hb.line_to(base_x - px * side, base_y - py * side);
            hb.close();
            if let Some(hpath) = hb.finish() {
                pm.fill_path(
                    &hpath,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Line {
            from,
            to,
            color,
            width,
        } => {
            let mut pb = PathBuilder::new();
            pb.move_to(from.x, from.y);
            pb.line_to(to.x, to.y);
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &solid_paint(*color),
                    &stroke_style(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Stroke {
            points,
            color,
            width,
        } => {
            if points.len() < 2 {
                return;
            }
            let mut pb = PathBuilder::new();
            pb.move_to(points[0].x, points[0].y);
            for p in &points[1..] {
                pb.line_to(p.x, p.y);
            }
            if let Some(path) = pb.finish() {
                let paint = solid_paint(*color);
                pm.stroke_path(
                    &path,
                    &paint,
                    &stroke_style(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Mosaic { rect, block } => {
            apply_mosaic(pm, rect, (*block).max(2));
        }
        Shape::Text {
            pos,
            text,
            color,
            size,
        } => {
            draw_text(pm, pos, text, *color, *size);
        }
    }
}

/// Pixelate `rect` region by averaging `block × block` cells.
pub fn apply_mosaic(pm: &mut Pixmap, rect: &Rect, block: u32) {
    let (iw, ih) = (pm.width(), pm.height());
    let Some(clamped) = rect.clamp_to(iw, ih) else {
        return;
    };
    let block = block.max(2);
    let x0 = clamped.x as u32;
    let y0 = clamped.y as u32;
    let x1 = clamped.right() as u32; // exclusive-ish; clamp_to ceil'd
    let y1 = clamped.bottom() as u32;
    let x1 = x1.min(iw);
    let y1 = y1.min(ih);

    let data = pm.data_mut();
    let stride = iw as usize * 4;

    for by in (y0..y1).step_by(block as usize) {
        for bx in (x0..x1).step_by(block as usize) {
            let bw = (bx + block).min(x1) - bx;
            let bh = (by + block).min(y1) - by;
            if bw == 0 || bh == 0 {
                continue;
            }
            let (mut sr, mut sg, mut sb, mut sa, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for yy in by..by + bh {
                for xx in bx..bx + bw {
                    let i = (yy as usize) * stride + (xx as usize) * 4;
                    sr += data[i] as u64;
                    sg += data[i + 1] as u64;
                    sb += data[i + 2] as u64;
                    sa += data[i + 3] as u64;
                    n += 1;
                }
            }
            let (sr, sg, sb, sa) = (sr / n, sg / n, sb / n, sa / n);
            for yy in by..by + bh {
                for xx in bx..bx + bw {
                    let i = (yy as usize) * stride + (xx as usize) * 4;
                    data[i] = sr as u8;
                    data[i + 1] = sg as u8;
                    data[i + 2] = sb as u8;
                    data[i + 3] = sa as u8;
                }
            }
        }
    }
}

/// Draw text into the pixmap using the system font (straight-alpha blend).
fn draw_text(pm: &mut Pixmap, pos: &Point, text: &str, color: [u8; 4], size: f32) {
    let Some(f) = font::font() else {
        // No font: draw a placeholder marker so the user sees something landed.
        let mut pb = PathBuilder::new();
        pb.move_to(pos.x, pos.y);
        pb.line_to(pos.x + 40.0, pos.y);
        pb.line_to(pos.x + 40.0, pos.y + size);
        pb.line_to(pos.x, pos.y + size);
        pb.close();
        if let Some(path) = pb.finish() {
            let paint = solid_paint(color);
            pm.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        return;
    };

    // Work on a demultiplied copy then put back — simpler than blending into premul.
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let owned = pm.clone();
    let mut buf = owned.take_demultiplied();
    let max_w = (w as f32 - pos.x).max(1.0) as usize;
    font::draw_text_into(
        f,
        &mut buf,
        w,
        h,
        text,
        pos.x.round() as i32,
        pos.y.round() as i32,
        size,
        color,
        max_w,
    );
    if let Some(back) = Pixmap::from_vec(
        buf,
        tiny_skia::IntSize::from_wh(w as u32, h as u32).unwrap(),
    ) {
        *pm = back;
    }
}

/// Rotate an RGBA image 90° clockwise. Pure function.
pub fn rotate_90_cw(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let mut out = RgbaImage::new(h, w);
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x, y);
            // (x,y) -> (h-1-y, x)
            out.put_pixel(h - 1 - y, x, *p);
        }
    }
    out
}

/// Premultiply straight RGBA in place.
pub fn premultiply(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u16;
        px[0] = ((px[0] as u16 * a) / 255) as u8;
        px[1] = ((px[1] as u16 * a) / 255) as u8;
        px[2] = ((px[2] as u16 * a) / 255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, rgba: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(w, h, image::Rgba(rgba))
    }

    #[test]
    fn empty_shapes_return_base() {
        let base = solid(8, 8, [10, 20, 30, 255]);
        let out = render(&base, &[]);
        assert_eq!(out.as_raw(), base.as_raw());
    }

    #[test]
    fn rect_marks_border_pixels() {
        let base = solid(20, 20, [255, 255, 255, 255]);
        let shapes = vec![Shape::Rect {
            rect: Rect {
                x: 5.0,
                y: 5.0,
                w: 10.0,
                h: 10.0,
            },
            color: [255, 0, 0, 255],
            width: 2.0,
        }];
        let out = render(&base, &shapes);
        // border pixel (5,5) area should be red-ish
        let p = out.get_pixel(5, 6).0;
        assert!(p[0] > 200 && p[1] < 80, "border got {:?}", p);
        // far corner untouched
        assert_eq!(out.get_pixel(0, 0).0, [255, 255, 255, 255]);
    }

    #[test]
    fn ellipse_and_line_mark_expected_pixels() {
        let base = solid(40, 40, [255, 255, 255, 255]);
        let shapes = vec![
            Shape::Ellipse {
                rect: Rect {
                    x: 5.0,
                    y: 5.0,
                    w: 20.0,
                    h: 20.0,
                },
                color: [255, 0, 0, 255],
                width: 2.0,
            },
            Shape::Line {
                from: Point::new(2.0, 32.0),
                to: Point::new(30.0, 32.0),
                color: [0, 0, 255, 255],
                width: 2.0,
            },
        ];
        let out = render(&base, &shapes);
        let ellipse_pixel = out.get_pixel(15, 5).0;
        assert!(ellipse_pixel[0] > 200 && ellipse_pixel[1] < 80);
        let line_pixel = out.get_pixel(15, 32).0;
        assert!(line_pixel[2] > 200 && line_pixel[0] < 80);
    }

    #[test]
    fn mosaic_blocks_are_uniform() {
        let shapes = vec![Shape::Mosaic {
            rect: Rect {
                x: 0.0,
                y: 0.0,
                w: 16.0,
                h: 16.0,
            },
            block: 4,
        }];
        // build gradient base so mosaic has something to average
        let mut grad = RgbaImage::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                grad.put_pixel(x, y, image::Rgba([x as u8 * 10, y as u8 * 10, 0, 255]));
            }
        }
        let out = render(&grad, &shapes);
        // each 4x4 block uniform
        for by in (0..16u32).step_by(4) {
            for bx in (0..16u32).step_by(4) {
                let first = out.get_pixel(bx, by).0;
                for y in by..by + 4 {
                    for x in bx..bx + 4 {
                        assert_eq!(
                            out.get_pixel(x, y).0,
                            first,
                            "block ({bx},{by}) pixel ({x},{y}) differs"
                        );
                    }
                }
            }
        }
        let _ = out;
    }

    #[test]
    fn rotate_90_twice_equals_180() {
        let mut base = RgbaImage::new(4, 2);
        for (i, p) in base.pixels_mut().enumerate() {
            *p = image::Rgba([i as u8, 0, 0, 255]);
        }
        let r1 = rotate_90_cw(&base);
        assert_eq!(r1.dimensions(), (2, 4));
        let r2 = rotate_90_cw(&r1);
        let r3 = rotate_90_cw(&r2);
        let r4 = rotate_90_cw(&r3);
        assert_eq!(r4.as_raw(), base.as_raw());
        // 180: (x,y) -> (w-1-x, h-1-y)
        let mut r180 = RgbaImage::new(4, 2);
        for y in 0..2 {
            for x in 0..4 {
                let p = base.get_pixel(3 - x, 1 - y);
                r180.put_pixel(x, y, *p);
            }
        }
        assert_eq!(r2.as_raw(), r180.as_raw());
    }

    #[test]
    fn premultiply_scales_rgb() {
        let mut buf = [100u8, 200, 50, 128];
        premultiply(&mut buf);
        assert_eq!(buf[3], 128);
        assert!(buf[0] < 100 && buf[0] > 45);
        assert_eq!(buf[0], ((100u16 * 128) / 255) as u8);
    }

    #[test]
    fn mosaic_on_pure_black_stays_black() {
        let base = solid(8, 8, [0, 0, 0, 255]);
        let shapes = vec![Shape::Mosaic {
            rect: Rect {
                x: 0.0,
                y: 0.0,
                w: 8.0,
                h: 8.0,
            },
            block: 2,
        }];
        let out = render(&base, &shapes);
        assert!(out.as_raw().chunks(4).all(|p| p == [0, 0, 0, 255]));
    }
}
