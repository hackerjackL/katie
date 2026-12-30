//! Clipboard helpers with predictable Unicode and image handling.

use std::borrow::Cow;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use image::RgbaImage;

#[derive(Debug)]
pub enum ClipboardContent {
    Image(RgbaImage),
    Text(String),
}

/// Open the Windows clipboard with a few short retries. Other applications can
/// hold it closed briefly, especially while copying images.
fn open_clipboard() -> Result<arboard::Clipboard> {
    const ATTEMPTS: u32 = 5;
    let mut last = None;
    for attempt in 0..ATTEMPTS {
        match arboard::Clipboard::new() {
            Ok(clipboard) => return Ok(clipboard),
            Err(error) => {
                last = Some(error);
                if attempt + 1 < ATTEMPTS {
                    std::thread::sleep(Duration::from_millis(2 << attempt));
                }
            }
        }
    }
    Err(last.expect("at least one attempt")).context("打开剪贴板失败")
}

/// Normalize clipboard text without changing its Unicode contents.
pub fn normalize_text(text: &str) -> String {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.trim_end_matches(['\n', ' ', '\t']).to_string()
}

/// Read an image first, then text. `Ok(None)` means the clipboard has neither.
pub fn read() -> Result<Option<ClipboardContent>> {
    let mut clipboard = open_clipboard()?;
    if let Ok(image) = clipboard.get_image() {
        let width = u32::try_from(image.width).context("剪贴板图片宽度无效")?;
        let height = u32::try_from(image.height).context("剪贴板图片高度无效")?;
        let expected = (width as u64)
            .checked_mul(height as u64)
            .and_then(|pixels| pixels.checked_mul(4))
            .context("剪贴板图片尺寸溢出")?;
        if expected != image.bytes.len() as u64 {
            bail!("剪贴板图片数据不完整");
        }
        if let Some(rgba) = RgbaImage::from_raw(width, height, image.bytes.into_owned()) {
            return Ok(Some(ClipboardContent::Image(rgba)));
        }
    }

    match clipboard.get_text() {
        Ok(text) => {
            let text = normalize_text(&text);
            if text.is_empty() {
                Ok(None)
            } else {
                Ok(Some(ClipboardContent::Text(text)))
            }
        }
        Err(error) => Err(error).context("读取剪贴板文本失败"),
    }
}

/// Copy straight-alpha RGBA pixels. Arboard writes PNG and CF_DIBV5 on Windows.
pub fn copy_image(image: &RgbaImage) -> Result<()> {
    let mut clipboard = open_clipboard()?;
    clipboard
        .set_image(arboard::ImageData {
            width: image.width() as usize,
            height: image.height() as usize,
            bytes: Cow::Borrowed(image.as_raw()),
        })
        .context("复制图片到剪贴板失败")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_text_is_preserved() {
        let text = "中文 🦀 café e\u{301}\n第二行\t制表符";
        assert_eq!(normalize_text(text), text);
    }

    #[test]
    fn crlf_and_bom_are_normalized() {
        assert_eq!(
            normalize_text("\u{feff}第一行\r\n第二行\r\n"),
            "第一行\n第二行"
        );
    }

    #[test]
    fn trailing_layout_whitespace_is_removed() {
        assert_eq!(
            normalize_text("  keep leading\nline  \n\t"),
            "  keep leading\nline"
        );
    }

    #[test]
    fn empty_text_stays_empty() {
        assert_eq!(normalize_text(" \r\n\t"), "");
    }
}
