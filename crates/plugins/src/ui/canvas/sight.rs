use serde::{Deserialize, Serialize};

use super::Point;

/// How a canvas is seen: what `canvas.sight(…)` ties to a field. Change it to move the drawing or to see it larger, such as from a
/// button of yours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sight {
    /// How many times larger it is seen.
    pub zoom: u32,
    /// The point of the drawing that is in the corner above on the left.
    pub corner: Point,
    /// How wide the canvas is in the window, in pixels. The client says it, and nothing changes when you do.
    pub width: u32,
    /// How high the canvas is in the window, in pixels.
    pub height: u32,
}

impl Default for Sight {
    fn default() -> Self {
        Self { zoom: 1, corner: Point::default(), width: 0, height: 0 }
    }
}

impl Sight {
    fn half(self, zoom: u32) -> Point {
        let half = |side: u32| (side / zoom.max(1) / 2) as i32;
        Point { x: half(self.width), y: half(self.height) }
    }

    /// Sees it so many times larger, with the same thing in the middle.
    pub fn zoom_to(&mut self, zoom: u32) {
        let zoom = zoom.max(1);
        self.corner = self.corner + self.half(self.zoom) - self.half(zoom);
        self.zoom = zoom;
    }

    /// Puts a part of the drawing in the middle, by its corner, its width and its height, as large as it fits up to so many times.
    pub fn show(&mut self, corner: impl Into<Point>, (width, height): (u32, u32), most_zoom: u32) {
        let fits = (self.width / width.max(1)).min(self.height / height.max(1));
        self.zoom = fits.clamp(1, most_zoom.max(1));
        let middle = corner.into() + Point { x: (width / 2) as i32, y: (height / 2) as i32 };
        self.corner = middle - self.half(self.zoom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_shown_in_the_middle_as_large_as_it_fits() {
        let mut sight = Sight { width: 400, height: 200, ..Sight::default() };
        sight.show((100, 100), (60, 40), 4);
        assert_eq!((sight.zoom, sight.corner), (4, Point { x: 80, y: 95 }));
        sight.show((0, 0), (900, 40), 4);
        assert_eq!((sight.zoom, sight.corner), (1, Point { x: 250, y: -80 }));
    }

    #[test]
    fn what_is_in_the_middle_stays_there() {
        let mut sight = Sight { width: 400, height: 200, ..Sight::default() };
        sight.zoom_to(2);
        assert_eq!((sight.zoom, sight.corner), (2, Point { x: 100, y: 50 }));
        sight.zoom_to(1);
        assert_eq!(sight, Sight { width: 400, height: 200, ..Sight::default() });
    }
}
