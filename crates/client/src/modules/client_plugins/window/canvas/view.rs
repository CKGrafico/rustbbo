use plugins::limits::MOST_ZOOM;
use plugins::ui::{CanvasLook, Figure, Point, Shape, Sight};

const FARTHEST: i32 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub zoom: i32,
    pub shift: (i32, i32),
}

impl Default for View {
    fn default() -> Self {
        Self { zoom: 1, shift: (0, 0) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub size: (i32, i32),
    pub most_zoom: i32,
    pub is_movable: bool,
    reach: (Point, Point),
}

fn reach<'f>(size: (i32, i32), figures: impl Iterator<Item = &'f Figure>) -> (Point, Point) {
    let join = |(least, most): (Point, Point), point: Point| {
        let least = Point { x: least.x.min(point.x), y: least.y.min(point.y) };
        (least, Point { x: most.x.max(point.x), y: most.y.max(point.y) })
    };
    figures.fold((Point::default(), size.into()), |all, figure| match &figure.shape {
        Shape::Polygon(corners) => corners.iter().fold(all, |all, corner| join(all, figure.at + *corner)),
        Shape::Line { to, .. } => join(join(all, figure.at), *to),
        Shape::Path { points, .. } => points.iter().fold(all, |all, point| join(all, figure.at + *point)),
        Shape::Rect { width, height, .. } => join(join(all, figure.at), figure.at + Point { x: *width as i32, y: *height as i32 }),
        _ => join(all, figure.at),
    })
}

impl Frame {
    pub fn of<'f>(look: &CanvasLook, size: (i32, i32), figures: impl Iterator<Item = &'f Figure>) -> Self {
        let reach = if look.is_movable { reach(size, figures) } else { (Point::default(), size.into()) };
        Self { size, most_zoom: look.most_zoom.clamp(1, MOST_ZOOM) as i32, is_movable: look.is_movable, reach }
    }

    pub fn can_change(&self) -> bool {
        self.most_zoom > 1 || self.is_movable
    }
}

impl View {
    pub fn seen(sight: &Sight) -> Self {
        let zoom = sight.zoom.clamp(1, MOST_ZOOM) as i32;
        let near = |side: i32| side.clamp(-FARTHEST, FARTHEST);
        Self { zoom, shift: (-near(sight.corner.x) * zoom, -near(sight.corner.y) * zoom) }
    }

    pub fn sight(self, (width, height): (i32, i32)) -> Sight {
        Sight { zoom: self.zoom as u32, corner: self.to_drawing((0, 0)), width: width as u32, height: height as u32 }
    }

    pub fn to_drawing(self, (x, y): (i32, i32)) -> Point {
        Point { x: (x - self.shift.0).div_euclid(self.zoom), y: (y - self.shift.1).div_euclid(self.zoom) }
    }

    pub fn on_screen(self, point: Point) -> (i32, i32) {
        (point.x * self.zoom + self.shift.0, point.y * self.zoom + self.shift.1)
    }

    pub fn move_by(&mut self, (x, y): (i32, i32), frame: &Frame) {
        self.shift = (self.shift.0 + x, self.shift.1 + y);
        self.stay_in_sight(frame);
    }

    pub fn zoom_at(&mut self, steps: i32, (x, y): (i32, i32), frame: &Frame) {
        let before = self.zoom;
        self.zoom = (before + steps.signum()).clamp(1, frame.most_zoom);
        let kept = |pointer: i32, shift: i32| pointer - (pointer - shift) * self.zoom / before;
        self.shift = (kept(x, self.shift.0), kept(y, self.shift.1));
        self.stay_in_sight(frame);
    }

    pub fn stay_in_sight(&mut self, frame: &Frame) {
        self.zoom = self.zoom.clamp(1, frame.most_zoom);
        let size = frame.size;
        if !frame.is_movable {
            let kept = |shift: i32, side: i32| shift.clamp(side - side * self.zoom, 0);
            self.shift = (kept(self.shift.0, size.0), kept(self.shift.1, size.1));
            return;
        }
        let (least, most) = frame.reach;
        let kept = |shift: i32, side: i32, least: i32, most: i32| shift.clamp(side / 2 - most * self.zoom, side / 2 - least * self.zoom);
        self.shift = (kept(self.shift.0, size.0, least.x, most.x), kept(self.shift.1, size.1, least.y, most.y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(most_zoom: u32, is_movable: bool) -> Frame {
        Frame::of(&CanvasLook { most_zoom, is_movable, ..CanvasLook::default() }, (100, 60), [].iter())
    }

    #[test]
    fn what_is_under_the_pointer_stays_there_while_it_gets_larger() {
        let (mut view, frame) = (View::default(), frame(4, false));
        for _ in 0..6 {
            view.zoom_at(1, (30, 20), &frame);
            assert_eq!(view.to_drawing((30, 20)), Point { x: 30, y: 20 });
        }
        assert_eq!(view.zoom, 4);
        (0..6).for_each(|_| view.zoom_at(-1, (90, 5), &frame));
        assert_eq!(view, View::default());
    }

    #[test]
    fn what_the_plugin_says_is_seen_and_told_the_same() {
        let sight = Sight { zoom: 3, corner: Point { x: -4, y: 9 }, width: 100, height: 60 };
        assert_eq!(View::seen(&sight).sight((100, 60)), sight);
        assert_eq!(View::seen(&Sight { zoom: 0, corner: Point { x: i32::MIN, y: i32::MAX }, ..sight }).zoom, 1);
    }

    #[test]
    fn a_drawing_never_goes_out_of_sight() {
        let (mut still, mut loose) = (View::default(), View::default());
        still.move_by((40, 40), &frame(4, false));
        assert_eq!(still.shift, (0, 0));
        loose.move_by((900, -900), &frame(1, true));
        assert_eq!(loose.shift, (50, -30));
        assert_eq!(loose.to_drawing(loose.on_screen(Point { x: 7, y: 9 })), Point { x: 7, y: 9 });
    }
}
