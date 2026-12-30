//! Annotation editor (egui view): tools, undo/redo, Enter-to-copy.

pub mod history;
pub mod raster;
pub mod shape;
pub mod tools;

use image::RgbaImage;
use tools::Tool;

pub use history::History;
pub use shape::{Point, Shape};
pub use tools::Drawing;

/// What happened when the editor finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorResult {
    Copied,
    Cancelled,
}

pub struct EditorState {
    pub base: RgbaImage,
    base_texture: Option<egui::TextureHandle>,
    pub history: History,
    pub tool: Tool,
    pub color: egui::Color32,
    pub width: f32,
    pub block: u32,
    drawing: Option<Drawing>,
    /// Active text entry: image-space anchor + buffer.
    pending_text: Option<(Point, String)>,
    pub done: Option<EditorResult>,
}

impl EditorState {
    pub fn new(base: RgbaImage) -> Self {
        Self {
            base,
            base_texture: None,
            history: History::new(),
            tool: Tool::Rect,
            color: egui::Color32::from_rgb(230, 40, 40),
            width: 3.0,
            block: 12,
            drawing: None,
            pending_text: None,
            done: None,
        }
    }

    fn rgba_color(&self) -> [u8; 4] {
        let c = self.color.to_array();
        [c[0], c[1], c[2], c[3]]
    }

    /// Run one frame. Returns `Some(result)` when finished.
    pub fn update(&mut self, ui: &mut egui::Ui) -> Option<EditorResult> {
        let ctx = ui.ctx().clone();
        self.handle_shortcuts(&ctx);
        if self.done.is_some() {
            return self.done;
        }

        self.toolbar_ui(ui);
        self.canvas_ui(ui);
        self.text_entry_ui(&ctx);

        self.done
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Don't steal keys from the text entry.
        if self.pending_text.is_some() {
            return;
        }
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter) {
                self.done = Some(EditorResult::Copied);
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                self.done = Some(EditorResult::Cancelled);
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::R) {
                self.tool = Tool::Rect;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::E) {
                self.tool = Tool::Ellipse;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::A) {
                self.tool = Tool::Arrow;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::L) {
                self.tool = Tool::Line;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::P) {
                self.tool = Tool::Pen;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::M) {
                self.tool = Tool::Mosaic;
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::T) {
                self.tool = Tool::Text;
            } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z) {
                self.history.undo();
            } else if i.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::Z,
            ) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
            {
                self.history.redo();
            }
        });
    }

    fn toolbar_ui(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("editor_toolbar")
            .frame(
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(18, 26, 43))
                    .inner_margin(8.0),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for tool in Tool::all() {
                        ui.selectable_value(
                            &mut self.tool,
                            tool,
                            format!("{} {}", tool.label(), tool.shortcut()),
                        );
                    }
                    ui.separator();
                    ui.label("颜色");
                    let _ = egui::color_picker::color_edit_button_srgba(
                        ui,
                        &mut self.color,
                        egui::color_picker::Alpha::Opaque,
                    );
                    for color in [
                        egui::Color32::from_rgb(239, 68, 68),
                        egui::Color32::from_rgb(249, 115, 22),
                        egui::Color32::from_rgb(234, 179, 8),
                        egui::Color32::from_rgb(34, 197, 94),
                        egui::Color32::from_rgb(59, 130, 246),
                        egui::Color32::from_rgb(139, 92, 246),
                        egui::Color32::from_rgb(17, 24, 39),
                        egui::Color32::WHITE,
                    ] {
                        if ui
                            .add_sized(egui::vec2(18.0, 18.0), egui::Button::new("").fill(color))
                            .clicked()
                        {
                            self.color = color;
                        }
                    }
                    ui.label("粗细:");
                    ui.add(egui::Slider::new(&mut self.width, 1.0..=20.0).show_value(true));
                    if self.tool == Tool::Mosaic {
                        ui.label("马赛克块:");
                        ui.add(egui::Slider::new(&mut self.block, 4..=40));
                    }
                    ui.separator();
                    if ui
                        .add_enabled(self.history.can_undo(), egui::Button::new("↶ 撤销"))
                        .clicked()
                    {
                        self.history.undo();
                    }
                    if ui
                        .add_enabled(self.history.can_redo(), egui::Button::new("↷ 重做"))
                        .clicked()
                    {
                        self.history.redo();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("取消 (Esc)").clicked() {
                            self.done = Some(EditorResult::Cancelled);
                        }
                        if ui
                            .add(
                                egui::Button::new("复制 Ctrl+Enter")
                                    .fill(egui::Color32::from_rgb(91, 140, 255)),
                            )
                            .clicked()
                        {
                            self.done = Some(EditorResult::Copied);
                        }
                        ui.label("Ctrl+Enter 复制到剪贴板");
                    });
                });
            });
    }

    /// Layout: fit image in the central panel; handle pointer drawing.
    fn canvas_ui(&mut self, ui: &mut egui::Ui) {
        let color = self.rgba_color();
        let width = self.width;
        let block = self.block;
        let tool = self.tool;

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let avail = ui.available_size();
                let (iw, ih) = (self.base.width() as f32, self.base.height() as f32);
                let scale = (avail.x / iw).min(avail.y / ih).max(0.01);
                let disp = egui::vec2(iw * scale, ih * scale);
                let origin = ui.max_rect().left_top() + (ui.max_rect().size() - disp) * 0.5;

                // Base image texture
                if self.base_texture.is_none() {
                    let img = egui::ColorImage::from_rgba_unmultiplied(
                        [self.base.width() as usize, self.base.height() as usize],
                        self.base.as_raw(),
                    );
                    self.base_texture = Some(ui.ctx().load_texture(
                        "editor_base",
                        img,
                        Default::default(),
                    ));
                }
                if let Some(tex) = &self.base_texture {
                    ui.painter().image(
                        tex.id(),
                        egui::Rect::from_min_size(origin, disp),
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }

                let to_image =
                    |p: egui::Pos2| Point::new((p.x - origin.x) / scale, (p.y - origin.y) / scale);

                let sense = egui::Sense::click_and_drag();
                let response = ui.interact(
                    egui::Rect::from_min_size(origin, disp),
                    ui.scope_id().with("canvas"),
                    sense,
                );

                // Text tool: single click starts entry.
                if tool == Tool::Text {
                    if response.clicked()
                        && let Some(pos) = response.interact_pointer_pos()
                    {
                        let ip = to_image(pos);
                        self.pending_text = Some((ip, String::new()));
                        self.drawing = None;
                    }
                } else if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let ip = to_image(pos);
                        self.drawing = Some(match tool {
                            Tool::Pen => Drawing::Pen { points: vec![ip] },
                            _ => Drawing::Drag {
                                start: ip,
                                current: ip,
                            },
                        });
                    }
                } else if response.dragged() {
                    if let (Some(pos), Some(d)) =
                        (response.interact_pointer_pos(), &mut self.drawing)
                    {
                        let ip = to_image(pos);
                        match d {
                            Drawing::Pen { points } => {
                                if let Some(last) = points.last() {
                                    let dx = ip.x - last.x;
                                    let dy = ip.y - last.y;
                                    if dx * dx + dy * dy > 4.0 {
                                        points.push(ip);
                                    }
                                }
                            }
                            Drawing::Drag { current, .. } => *current = ip,
                        }
                    }
                } else if response.drag_stopped()
                    && let Some(d) = self.drawing.take()
                    && let Some(shape) = d.finish(tool, color, width, block)
                {
                    self.history.commit(shape);
                }

                // Preview painted shapes in image space → screen space
                let to_screen =
                    |p: &Point| egui::pos2(origin.x + p.x * scale, origin.y + p.y * scale);
                let painter = ui.painter().clone();
                for shape in self.history.shapes() {
                    self.paint_shape(&painter, shape, &to_screen, scale);
                }
                if let Some(d) = &self.drawing {
                    if let Some(shape) = d.clone().finish(tool, color, width, block) {
                        self.paint_shape(&painter, &shape, &to_screen, scale);
                    } else if let Drawing::Pen { points } = d {
                        // partial pen preview
                        if points.len() >= 2 {
                            let pts: Vec<egui::Pos2> = points.iter().map(&to_screen).collect();
                            painter.add(egui::Shape::line(
                                pts,
                                egui::Stroke::new(
                                    width * scale.max(1.0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        color[0], color[1], color[2], color[3],
                                    ),
                                ),
                            ));
                        }
                    }
                }
            });
    }

    fn paint_shape(
        &self,
        painter: &egui::Painter,
        shape: &Shape,
        to_screen: &impl Fn(&Point) -> egui::Pos2,
        scale: f32,
    ) {
        match shape {
            Shape::Rect { rect, color, width } => {
                let min = to_screen(&Point::new(rect.x, rect.y));
                let max = to_screen(&Point::new(rect.right(), rect.bottom()));
                let r = egui::Rect::from_min_max(min, max);
                painter.rect_stroke(
                    r,
                    0,
                    egui::Stroke::new(
                        width * scale.max(0.5),
                        egui::Color32::from_rgba_unmultiplied(
                            color[0], color[1], color[2], color[3],
                        ),
                    ),
                    egui::StrokeKind::Middle,
                );
            }
            Shape::Ellipse { rect, color, width } => {
                let min = to_screen(&Point::new(rect.x, rect.y));
                let max = to_screen(&Point::new(rect.right(), rect.bottom()));
                let bounds = egui::Rect::from_min_max(min, max);
                painter.add(egui::Shape::ellipse_stroke(
                    bounds.center(),
                    bounds.size() * 0.5,
                    egui::Stroke::new(
                        width * scale.max(0.5),
                        egui::Color32::from_rgba_unmultiplied(
                            color[0], color[1], color[2], color[3],
                        ),
                    ),
                ));
            }
            Shape::Arrow {
                from,
                to,
                color,
                width,
            } => {
                let c =
                    egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]);
                let st = egui::Stroke::new(width * scale.max(0.5), c);
                let a = to_screen(from);
                let b = to_screen(to);
                painter.line_segment([a, b], st);
                // arrow head preview
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let len = (dx * dx + dy * dy).sqrt();
                if len < 4.0 {
                    return;
                }
                let ux = dx / len;
                let uy = dy / len;
                let head = (12.0 * scale + width * 2.0).min(len);
                let side = (5.0 * scale + width * 1.5).min(len);
                let bx = b.x - ux * head;
                let by = b.y - uy * head;
                let px = -uy;
                let py = ux;
                let p1 = b;
                let p2 = egui::pos2(bx + px * side, by + py * side);
                let p3 = egui::pos2(bx - px * side, by - py * side);
                painter.add(egui::Shape::convex_polygon(
                    vec![p1, p2, p3],
                    c,
                    egui::Stroke::NONE,
                ));
            }
            Shape::Line {
                from,
                to,
                color,
                width,
            } => {
                painter.line_segment(
                    [to_screen(from), to_screen(to)],
                    egui::Stroke::new(
                        width * scale.max(0.5),
                        egui::Color32::from_rgba_unmultiplied(
                            color[0], color[1], color[2], color[3],
                        ),
                    ),
                );
            }
            Shape::Stroke {
                points,
                color,
                width,
            } => {
                if points.len() >= 2 {
                    let pts: Vec<egui::Pos2> = points.iter().map(to_screen).collect();
                    painter.add(egui::Shape::line(
                        pts,
                        egui::Stroke::new(
                            width * scale.max(0.5),
                            egui::Color32::from_rgba_unmultiplied(
                                color[0], color[1], color[2], color[3],
                            ),
                        ),
                    ));
                }
            }
            Shape::Mosaic { rect, .. } => {
                let min = to_screen(&Point::new(rect.x, rect.y));
                let max = to_screen(&Point::new(rect.right(), rect.bottom()));
                let r = egui::Rect::from_min_max(min, max);
                // Preview: translucent pixelated-looking fill + dashed-ish border.
                painter.rect_filled(r, 0, egui::Color32::from_gray(120));
                painter.rect_stroke(
                    r,
                    0,
                    egui::Stroke::new(1.0, egui::Color32::from_gray(200)),
                    egui::StrokeKind::Middle,
                );
            }
            Shape::Text {
                pos,
                text,
                color,
                size,
            } => {
                painter.text(
                    to_screen(pos),
                    egui::Align2::LEFT_TOP,
                    text,
                    egui::FontId::proportional(*size * scale),
                    egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]),
                );
            }
        }
    }

    fn text_entry_ui(&mut self, ctx: &egui::Context) {
        let Some((pos, buf)) = self.pending_text.take() else {
            return;
        };
        // Position near the text anchor in screen space is unknown here; show a
        // bottom-anchored entry strip which is always visible.
        let mut commit = false;
        let mut cancel = false;
        let mut buf = buf;
        egui::Area::new(egui::Id::unique("text_entry"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -16.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label("输入文字，Enter 确认，Esc 取消");
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut buf)
                            .desired_width(320.0)
                            .hint_text("文字内容"),
                    );
                    resp.request_focus();
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        commit = true;
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        cancel = true;
                    }
                    ui.horizontal(|ui| {
                        if ui.button("确定").clicked() {
                            commit = true;
                        }
                        if ui.button("取消").clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if cancel {
            self.pending_text = None;
        } else if commit {
            let text = buf.trim().to_string();
            if !text.is_empty() {
                self.history.commit(Shape::Text {
                    pos,
                    text,
                    color: self.rgba_color(),
                    size: (self.width * 5.0).clamp(12.0, 48.0),
                });
            }
            self.pending_text = None;
        } else {
            self.pending_text = Some((pos, buf));
        }
    }

    /// Rasterize + copy to clipboard. Call when `done == Some(Copied)`.
    pub fn copy_to_clipboard(&self) -> anyhow::Result<()> {
        let out = raster::render(&self.base, self.history.shapes());
        let mut cb = arboard::Clipboard::new()?;
        cb.set_image(arboard::ImageData {
            width: out.width() as usize,
            height: out.height() as usize,
            bytes: std::borrow::Cow::Owned(out.into_raw()),
        })?;
        Ok(())
    }
}
