//! Snapshot-based undo/redo (≤ [`MAX_HISTORY`] steps).

use super::shape::Shape;

pub const MAX_HISTORY: usize = 50;

#[derive(Debug, Clone)]
pub struct History {
    past: Vec<Vec<Shape>>,
    current: Vec<Shape>,
    future: Vec<Vec<Shape>>,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    pub fn new() -> Self {
        Self {
            past: Vec::new(),
            current: Vec::new(),
            future: Vec::new(),
        }
    }

    pub fn shapes(&self) -> &[Shape] {
        &self.current
    }

    /// Commit a new shape (clears the redo stack).
    pub fn commit(&mut self, shape: Shape) {
        self.past.push(self.current.clone());
        self.current.push(shape);
        self.future.clear();
        if self.past.len() > MAX_HISTORY {
            self.past.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.past.pop() {
            self.future.push(std::mem::replace(&mut self.current, prev));
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.future.pop() {
            self.past.push(std::mem::replace(&mut self.current, next));
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::shape::{Point, Rect};

    fn rect_shape(v: f32) -> Shape {
        Shape::Rect {
            rect: Rect {
                x: v,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
            color: [255, 0, 0, 255],
            width: 2.0,
        }
    }

    fn stroke_shape() -> Shape {
        Shape::Stroke {
            points: vec![Point::new(0.0, 0.0), Point::new(5.0, 5.0)],
            color: [0, 0, 255, 255],
            width: 3.0,
        }
    }

    #[test]
    fn commit_undo_redo_sequence() {
        let mut h = History::new();
        h.commit(rect_shape(1.0));
        h.commit(rect_shape(2.0));
        h.commit(stroke_shape());
        assert_eq!(h.shapes().len(), 3);

        assert!(h.undo());
        assert!(h.undo());
        assert_eq!(h.shapes().len(), 1);
        assert_eq!(h.shapes()[0], rect_shape(1.0));

        assert!(h.redo());
        assert_eq!(h.shapes().len(), 2);
        assert_eq!(h.shapes()[1], rect_shape(2.0));
    }

    #[test]
    fn undo_redo_out_of_range_are_noops() {
        let mut h = History::new();
        assert!(!h.undo());
        assert!(!h.redo());
        h.commit(rect_shape(1.0));
        assert!(h.undo());
        assert!(!h.undo()); // second undo fails
        assert!(h.redo());
        assert!(!h.redo()); // redo stack empty again
    }

    #[test]
    fn commit_clears_redo() {
        let mut h = History::new();
        h.commit(rect_shape(1.0));
        h.commit(rect_shape(2.0));
        assert!(h.undo());
        assert!(h.can_redo());
        h.commit(rect_shape(3.0));
        assert!(!h.can_redo());
        assert_eq!(h.shapes().len(), 2);
        assert_eq!(h.shapes()[1], rect_shape(3.0));
    }

    #[test]
    fn history_is_capped() {
        let mut h = History::new();
        for i in 0..(MAX_HISTORY + 10) {
            h.commit(rect_shape(i as f32));
        }
        assert!(h.past.len() <= MAX_HISTORY);
        // can still undo up to the cap
        let mut n = 0;
        while h.undo() {
            n += 1;
            if n > MAX_HISTORY + 5 {
                panic!("undo loop did not terminate");
            }
        }
        assert!(n <= MAX_HISTORY);
    }
}
