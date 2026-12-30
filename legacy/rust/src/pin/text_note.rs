//! Render plain clipboard text into a sticky-note bitmap (straight RGBA).

use image::RgbaImage;

use crate::font;

const PAD: usize = 14;
const MAX_TEXT_WIDTH: usize = 360;
const BG: [u8; 4] = [255, 252, 214, 255]; // cornsilk-ish
const FG: [u8; 4] = [40, 40, 40, 255];
const BORDER: [u8; 4] = [214, 196, 120, 255];
const PX: f32 = 16.0;
const LINE_H: f32 = PX * 1.45;

/// Turn text into a note image. Empty text → a small placeholder.
pub fn render(text: &str) -> RgbaImage {
    let Some(font) = font::font() else {
        return RgbaImage::from_pixel(120, 40, image::Rgba(BG));
    };

    let text = text.trim_end();
    let lines = if text.is_empty() {
        vec![String::from(" ")]
    } else {
        font::wrap_lines(font, text, PX, MAX_TEXT_WIDTH as f32)
    };

    let mut max_w = 0.0f32;
    for line in &lines {
        max_w = max_w.max(font::text_width(font, line, PX));
    }

    let w = (max_w as usize + PAD * 2)
        .clamp(80, MAX_TEXT_WIDTH + PAD * 2)
        .max(40);
    let h = (lines.len() as f32 * LINE_H) as usize + PAD * 2;

    let mut buf = vec![0u8; w * h * 4];
    // background
    for px in buf.chunks_exact_mut(4) {
        px.copy_from_slice(&BG);
    }
    // border: 1px frame
    for x in 0..w {
        set_px(&mut buf, w, h, x, 0, BORDER);
        set_px(&mut buf, w, h, x, h - 1, BORDER);
    }
    for y in 0..h {
        set_px(&mut buf, w, h, 0, y, BORDER);
        set_px(&mut buf, w, h, w - 1, y, BORDER);
    }

    font::draw_lines_into(font, &mut buf, w, h, &lines, PAD as i32, PAD as i32, PX, FG);

    RgbaImage::from_raw(w as u32, h as u32, buf).expect("buffer size")
}

fn set_px(buf: &mut [u8], w: usize, h: usize, x: usize, y: usize, c: [u8; 4]) {
    if x >= w || y >= h {
        return;
    }
    let i = (y * w + x) * 4;
    buf[i..i + 4].copy_from_slice(&c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_has_expected_structure() {
        let img = render("Hello, Snipaste!\n第二行文字");
        let (w, h) = img.dimensions();
        assert!(w >= 80 && w <= (MAX_TEXT_WIDTH + PAD * 2) as u32);
        assert!(h > 30);
        // background pixel in the middle-ish is BG color
        let p = img.get_pixel(w / 2, 2).0;
        assert_eq!(p, BG);
        // border pixel
        assert_eq!(img.get_pixel(0, 0).0, BORDER);
    }

    #[test]
    fn longer_text_is_wider_or_taller() {
        let a = render("short");
        let b = render("a much longer piece of text that should wrap onto multiple lines for sure");
        assert!(b.height() >= a.height());
    }

    #[test]
    fn empty_text_still_renders() {
        let img = render("   ");
        assert!(img.width() >= 40);
        assert!(img.height() >= 20);
    }
}
