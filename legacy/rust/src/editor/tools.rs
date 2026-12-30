//! Active tool and in-progress drawing interaction.

use super::shape::{Point, Rect, Shape};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Rect,
    Ellipse,
    Arrow,
    Line,
    Pen,
    Mosaic,
    Text,
}

impl Tool {
    pub fn label(&self) -> &'static str {
        match self {
            Tool::Rect => "矩形",
            Tool::Ellipse => "椭圆",
            Tool::Arrow => "箭头",
            Tool::Line => "直线",
            Tool::Pen => "画笔",
            Tool::Mosaic => "马赛克",
            Tool::Text => "文字",
        }
    }

    pub const fn shortcut(self) -> &'static str {
        match self {
            Tool::Rect => "R",
            Tool::Ellipse => "E",
            Tool::Arrow => "A",
            Tool::Line => "L",
            Tool::Pen => "P",
            Tool::Mosaic => "M",
            Tool::Text => "T",
        }
    }

    pub fn all() -> [Tool; 7] {
        [
            Tool::Rect,
            Tool::Ellipse,
            Tool::Arrow,
            Tool::Line,
            Tool::Pen,
            Tool::Mosaic,
            Tool::Text,
        ]
    }
}

/// Transient interaction while a shape is being drawn (image coordinates).
#[derive(Debug, Clone, PartialEq)]
pub enum Drawing {
    /// Rect / arrow / mosaic: press point → current point.
    Drag { start: Point, current: Point },
    /// Pen: accumulated points.
    Pen { points: Vec<Point> },
}

impl Drawing {
    /// Produce the final shape if the interaction is meaningful; otherwise None.
    pub fn finish(&self, tool: Tool, color: [u8; 4], width: f32, block: u32) -> Option<Shape> {
        match (tool, self) {
            (Tool::Rect | Tool::Ellipse | Tool::Mosaic, Drawing::Drag { start, current }) => {
                let rect = Rect::from_points(*start, *current);
                if rect.is_empty() {
                    return None;
                }
                if tool == Tool::Mosaic {
                    Some(Shape::Mosaic { rect, block })
                } else if tool == Tool::Ellipse {
                    Some(Shape::Ellipse { rect, color, width })
                } else {
                    Some(Shape::Rect { rect, color, width })
                }
            }
            (Tool::Arrow, Drawing::Drag { start, current }) => {
                let dx = current.x - start.x;
                let dy = current.y - start.y;
                if (dx * dx + dy * dy).sqrt() < 4.0 {
                    return None;
                }
                Some(Shape::Arrow {
                    from: *start,
                    to: *current,
                    color,
                    width,
                })
            }
            (Tool::Line, Drawing::Drag { start, current }) => {
                let dx = current.x - start.x;
                let dy = current.y - start.y;
                if (dx * dx + dy * dy).sqrt() < 4.0 {
                    return None;
                }
                Some(Shape::Line {
                    from: *start,
                    to: *current,
                    color,
                    width,
                })
            }
            (Tool::Pen, Drawing::Pen { points }) => {
                if points.len() < 2 {
                    return None;
                }
                Some(Shape::Stroke {
                    points: points.clone(),
                    color,
                    width,
                })
            }
            (Tool::Text, _) => None, // text commits separately
            // Mismatched tool/drawing pairs shouldn't happen; treat as no-op.
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_rect_requires_size() {
        let d = Drawing::Drag {
            start: Point::new(10.0, 10.0),
            current: Point::new(10.0, 10.0),
        };
        assert!(d.finish(Tool::Rect, [0, 0, 0, 255], 2.0, 8).is_none());

        let d = Drawing::Drag {
            start: Point::new(10.0, 10.0),
            current: Point::new(50.0, 40.0),
        };
        match d.finish(Tool::Rect, [0, 0, 0, 255], 2.0, 8) {
            Some(Shape::Rect { rect, .. }) => {
                assert_eq!(rect.x, 10.0);
                assert_eq!(rect.w, 40.0);
                assert_eq!(rect.h, 30.0);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn drag_mosaic_uses_block_size() {
        let d = Drawing::Drag {
            start: Point::new(0.0, 0.0),
            current: Point::new(20.0, 20.0),
        };
        match d.finish(Tool::Mosaic, [0, 0, 0, 255], 2.0, 12) {
            Some(Shape::Mosaic { block, .. }) => assert_eq!(block, 12),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn arrow_needs_minimum_length() {
        let d = Drawing::Drag {
            start: Point::new(0.0, 0.0),
            current: Point::new(1.0, 1.0),
        };
        assert!(d.finish(Tool::Arrow, [0, 0, 0, 255], 2.0, 8).is_none());
    }

    #[test]
    fn ellipse_and_line_finish_from_drag() {
        let drag = Drawing::Drag {
            start: Point::new(2.0, 3.0),
            current: Point::new(12.0, 13.0),
        };
        assert!(matches!(
            drag.finish(Tool::Ellipse, [0, 0, 0, 255], 2.0, 8),
            Some(Shape::Ellipse { .. })
        ));
        assert!(matches!(
            drag.finish(Tool::Line, [0, 0, 0, 255], 2.0, 8),
            Some(Shape::Line { .. })
        ));
    }

    #[test]
    fn pen_needs_two_points() {
        let d = Drawing::Pen {
            points: vec![Point::new(0.0, 0.0)],
        };
        assert!(d.finish(Tool::Pen, [0, 0, 0, 255], 2.0, 8).is_none());

        let d = Drawing::Pen {
            points: vec![Point::new(0.0, 0.0), Point::new(5.0, 5.0)],
        };
        assert!(matches!(
            d.finish(Tool::Pen, [0, 0, 0, 255], 2.0, 8),
            Some(Shape::Stroke { .. })
        ));
    }
}
