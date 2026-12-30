//! Clipboard round-trip tests — require an interactive desktop session.
//!
//! Run with: `cargo test --test clipboard_roundtrip -- --ignored`

use std::borrow::Cow;

#[test]
#[ignore = "needs a desktop clipboard session"]
fn image_roundtrip() {
    let mut cb = arboard::Clipboard::new().expect("open clipboard");
    let (w, h) = (4u32, 3u32);
    let mut bytes = Vec::with_capacity((w * h * 4) as usize);
    for i in 0..(w * h) {
        bytes.extend_from_slice(&[(i * 17) as u8, 80, 160, 255]);
    }
    cb.set_image(arboard::ImageData {
        width: w as usize,
        height: h as usize,
        bytes: Cow::Owned(bytes.clone()),
    })
    .expect("set image");

    let back = cb.get_image().expect("get image");
    assert_eq!(back.width, w as usize);
    assert_eq!(back.height, h as usize);
    assert_eq!(back.bytes.as_ref(), bytes.as_slice());
}

#[test]
#[ignore = "needs a desktop clipboard session"]
fn text_roundtrip() {
    let mut cb = arboard::Clipboard::new().expect("open clipboard");
    cb.set_text("咔贴 KaTie 贴图测试").expect("set text");
    assert_eq!(cb.get_text().expect("get text"), "咔贴 KaTie 贴图测试");
}
