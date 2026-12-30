//! Annotation primitives in **image pixel coordinates** (top-left origin).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Axis-aligned rectangle: `x,y` = top-left, `w,h` ≥ 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn from_points(a: Point, b: Point) -> Self {
        Self {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            w: (a.x - b.x).abs(),
            h: (a.y - b.y).abs(),
        }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn is_empty(&self) -> bool {
        self.w < 1.0 || self.h < 1.0
    }

    /// Clamp to image bounds, returns None if no overlap.
    pub fn clamp_to(&self, img_w: u32, img_h: u32) -> Option<Rect> {
        let x0 = self.x.floor().max(0.0).min(img_w as f32);
        let y0 = self.y.floor().max(0.0).min(img_h as f32);
        let x1 = self.right().ceil().max(0.0).min(img_w as f32);
        let y1 = self.bottom().ceil().max(0.0).min(img_h as f32);
        let w = x1 - x0;
        let h = y1 - y0;
        if w < 1.0 || h < 1.0 {
            None
        } else {
            Some(Rect { x: x0, y: y0, w, h })
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Rect {
        rect: Rect,
        color: [u8; 4],
        width: f32,
    },
    Ellipse {
        rect: Rect,
        color: [u8; 4],
        width: f32,
    },
    Arrow {
        from: Point,
        to: Point,
        color: [u8; 4],
        width: f32,
    },
    Line {
        from: Point,
        to: Point,
        color: [u8; 4],
        width: f32,
    },
    Stroke {
        points: Vec<Point>,
        color: [u8; 4],
        width: f32,
    },
    Mosaic {
        rect: Rect,
        block: u32,
    },
    Text {
        pos: Point,
        text: String,
        color: [u8; 4],
        size: f32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_from_points_normalizes() {
        let r = Rect::from_points(Point::new(100.0, 80.0), Point::new(40.0, 20.0));
        assert_eq!(
            r,
            Rect {
                x: 40.0,
                y: 20.0,
                w: 60.0,
                h: 60.0
            }
        );
    }

    #[test]
    fn clamp_to_image() {
        let r = Rect {
            x: -10.0,
            y: -5.0,
            w: 100.0,
            h: 100.0,
        };
        let c = r.clamp_to(50, 50).unwrap();
        assert_eq!(
            c,
            Rect {
                x: 0.0,
                y: 0.0,
                w: 50.0,
                h: 50.0
            }
        );
        // fully outside
        assert!(
            Rect {
                x: 100.0,
                y: 100.0,
                w: 10.0,
                h: 10.0
            }
            .clamp_to(50, 50)
            .is_none()
        );
    }
}
