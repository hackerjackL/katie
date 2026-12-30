//! System font loading and CPU text rasterization (shared by the annotation
//! editor and clipboard-text pins).

use std::path::PathBuf;
use std::sync::OnceLock;

use fontdue::{Font, FontSettings};

const FONT_NAMES: &[&str] = &[
    "msyh.ttc",    // Microsoft YaHei: CJK + Latin
    "msyhbd.ttc",  // YaHei Bold
    "segoeui.ttf", // Segoe UI
    "arial.ttf",   // Arial
    "tahoma.ttf",  // Tahoma
];

static FONT: OnceLock<Option<Font>> = OnceLock::new();

fn font_paths() -> Vec<PathBuf> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    FONT_NAMES
        .iter()
        .map(|name| PathBuf::from(&root).join("Fonts").join(name))
        .collect()
}

/// Process-wide shared font (index 0 of a collection).
pub fn font() -> Option<&'static Font> {
    FONT.get_or_init(|| {
        for path in font_paths() {
            if let Ok(bytes) = std::fs::read(path) {
                let settings = FontSettings {
                    collection_index: 0,
                    ..FontSettings::default()
                };
                if let Ok(font) = Font::from_bytes(bytes, settings) {
                    return Some(font);
                }
            }
        }
        None
    })
    .as_ref()
}

/// Horizontal advance of `text` at `px` size.
pub fn text_width(font: &Font, text: &str, px: f32) -> f32 {
    let mut w = 0.0f32;
    for ch in text.chars() {
        let space = font.metrics(' ', px).advance_width;
        w += if ch == '\t' {
            space * 4.0
        } else {
            font.metrics(ch, px).advance_width
        };
    }
    w
}

/// Greedy wrap by characters (works for CJK and latin).
///
/// Returns lines that each fit within `max_width` (single glyphs never split).
pub fn wrap_lines(font: &Font, text: &str, px: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        let mut current = String::new();
        let mut current_w = 0.0f32;
        for ch in raw_line.chars() {
            let adv = if ch == '\t' {
                font.metrics(' ', px).advance_width * 4.0
            } else {
                font.metrics(ch, px).advance_width
            };
            if current_w + adv > max_width && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_w = 0.0;
                if ch == ' ' {
                    continue; // don't start a line with a space
                }
            }
            current.push(ch);
            current_w += adv;
        }
        lines.push(current);
    }
    lines
}

/// Blend `text` into an RGBA8 buffer (straight alpha, row-major, 4 bytes/px).
///
/// `x`/`y` is the top-left of the text layout box; `y` is the top of the first line.
#[allow(clippy::too_many_arguments)] // pixel-blend helper
pub fn draw_text_into(
    font: &Font,
    buf: &mut [u8],
    buf_w: usize,
    buf_h: usize,
    text: &str,
    x: i32,
    y: i32,
    px: f32,
    color: [u8; 4],
    max_width: usize,
) {
    if buf_w == 0 || buf_h == 0 {
        return;
    }
    let lines = wrap_lines(font, text, px, max_width as f32);
    draw_lines_into(font, buf, buf_w, buf_h, &lines, x, y, px, color);
}

/// Draw already-wrapped lines. Useful when the caller needs the same layout
/// to size a surface and rasterize it, avoiding a second wrapping pass.
#[allow(clippy::too_many_arguments)] // pixel-blend helper
pub fn draw_lines_into(
    font: &Font,
    buf: &mut [u8],
    buf_w: usize,
    buf_h: usize,
    lines: &[String],
    x: i32,
    y: i32,
    px: f32,
    color: [u8; 4],
) {
    if buf_w == 0 || buf_h == 0 {
        return;
    }
    let line_height = px * 1.35;
    for (li, line) in lines.iter().enumerate() {
        let baseline_y = y + (li as f32 * line_height + px) as i32;
        let mut cursor_x = x as f32;
        for ch in line.chars() {
            let (metrics, coverage) = font.rasterize(ch, px);
            let gx = cursor_x.round() as i32 + metrics.xmin;
            // fontdue: ymin = bottom of bitmap relative to baseline (positive up).
            // Screen (y down): bitmap top = baseline - (ymin + height).
            let top = baseline_y - (metrics.ymin + metrics.height as i32);
            blit_glyph(buf, buf_w, buf_h, gx, top, &metrics, &coverage, color);
            cursor_x += metrics.advance_width;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_glyph(
    buf: &mut [u8],
    buf_w: usize,
    buf_h: usize,
    left: i32,
    top: i32,
    metrics: &fontdue::Metrics,
    coverage: &[u8],
    color: [u8; 4],
) {
    let (gw, gh) = (metrics.width as i32, metrics.height as i32);
    for row in 0..gh {
        let sy = top + row;
        if sy < 0 || sy >= buf_h as i32 {
            continue;
        }
        for col in 0..gw {
            let sx = left + col;
            if sx < 0 || sx >= buf_w as i32 {
                continue;
            }
            let cov = coverage[(row as usize) * metrics.width + col as usize] as u32;
            if cov == 0 {
                continue;
            }
            let di = ((sy as usize) * buf_w + sx as usize) * 4;
            blend_pixel(&mut buf[di..di + 4], color, cov as u8);
        }
    }
}

/// Alpha-over blend of a straight-alpha source color with coverage onto straight RGBA.
fn blend_pixel(dst: &mut [u8], src: [u8; 4], coverage: u8) {
    let sa = (src[3] as u32 * coverage as u32) / 255;
    if sa == 0 {
        return;
    }
    let da = dst[3] as u32;
    let out_a = sa + (da * (255 - sa)) / 255;
    if out_a == 0 {
        return;
    }
    for c in 0..3 {
        // straight-alpha source-over: (Cs*As + Cd*Ad*(1-As)) / Ao
        let s = src[c] as u32 * sa;
        let d = dst[c] as u32 * da * (255 - sa) / 255;
        let v = (s + d) / out_a;
        dst[c] = v.min(255) as u8;
    }
    dst[3] = out_a.min(255) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_font() -> Font {
        // Use a system font; tests skip if unavailable.
        for path in font_paths() {
            if let Ok(bytes) = std::fs::read(path)
                && let Ok(f) = Font::from_bytes(bytes, FontSettings::default())
            {
                return f;
            }
        }
        panic!("no system font available for tests");
    }

    #[test]
    fn wrap_respects_max_width() {
        let font = test_font();
        let lines = wrap_lines(&font, "hello world foo bar", 16.0, 50.0);
        for line in &lines {
            assert!(text_width(&font, line, 16.0) <= 50.0 + 16.0); // one glyph slack
        }
        assert!(lines.len() >= 2);
    }

    #[test]
    fn wrap_keeps_newlines() {
        let font = test_font();
        let lines = wrap_lines(&font, "a\nb\nc", 16.0, 1000.0);
        assert_eq!(
            lines,
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn draw_text_marks_pixels() {
        let font = test_font();
        let w = 100usize;
        let h = 40usize;
        let mut buf = vec![0u8; w * h * 4];
        draw_text_into(
            &font,
            &mut buf,
            w,
            h,
            "Hi",
            2,
            2,
            20.0,
            [255, 0, 0, 255],
            90,
        );
        assert!(
            buf.chunks(4).any(|p| p[3] > 0),
            "expected some covered pixels"
        );
    }

    #[test]
    fn chinese_and_emoji_keep_their_unicode_contents() {
        let font = test_font();
        let text = "中文截图 🦀\n第二行";
        let lines = wrap_lines(&font, text, 20.0, 500.0);
        assert_eq!(lines, vec!["中文截图 🦀".to_string(), "第二行".to_string()]);

        let mut buf = vec![0u8; 240 * 80 * 4];
        draw_text_into(
            &font,
            &mut buf,
            240,
            80,
            text,
            2,
            2,
            20.0,
            [255, 0, 0, 255],
            230,
        );
        assert!(buf.chunks(4).any(|pixel| pixel[3] > 0));
    }
}
