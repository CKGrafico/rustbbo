use super::{CanvasTouch, Gesture, Point};
use crate::limits::LONGEST_PATH;
use crate::room::Held;

/// The button that is down over a canvas, from when it goes down until it goes up.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grip {
    from: Point,
    at: Point,
    since: Point,
    id: Option<u32>,
    is_dragging: bool,
    has_moved: bool,
    path: Vec<Point>,
}

impl Grip {
    pub fn new(from: Point, id: Option<u32>, is_draggable: bool) -> Self {
        Self { from, at: from, since: from, id, is_dragging: is_draggable && id.is_some(), has_moved: false, path: Vec::new() }
    }

    /// What is being dragged and how far it is, once it has moved.
    pub fn dragged(&self) -> Option<(u32, Point)> {
        self.id.filter(|_| self.is_dragging && self.has_moved).map(|id| (id, self.at - self.from))
    }

    /// What is held, that is not under the pointer for who asks what is there.
    pub fn held(&self) -> Option<u32> {
        self.id.filter(|_| self.is_dragging)
    }

    /// The pointer goes to another point. Until it is farther than `slack` it is still a click.
    pub fn go(&mut self, to: Point, slack: i32) {
        if to == self.at {
            return;
        }
        let away = to - self.from;
        self.has_moved |= away.x.abs().max(away.y.abs()) > slack;
        self.at = to;
        if self.path.len() == LONGEST_PATH {
            self.path.pop();
        }
        self.path.push(to);
    }

    fn touch(&mut self, gesture: Gesture, over: Option<u32>, held: Held) -> CanvasTouch {
        let mut path = std::mem::take(&mut self.path);
        if path.is_empty() {
            path.push(self.at);
        }
        let since = std::mem::replace(&mut self.since, self.at);
        CanvasTouch { gesture, at: self.at, from: self.from, id: self.id, over, path, held, is_dragging: self.is_dragging, since }
    }

    pub fn pressed(&mut self, held: Held) -> CanvasTouch {
        self.touch(Gesture::Pressed, self.id, held)
    }

    /// What has moved since the last time, if the plugin has to know.
    pub fn news(&mut self, over: Option<u32>, held: Held) -> Option<CanvasTouch> {
        (!self.is_dragging && !self.path.is_empty()).then(|| self.touch(Gesture::Dragged, over, held))
    }

    pub fn released(mut self, over: Option<u32>, held: Held) -> CanvasTouch {
        let gesture = if self.has_moved { Gesture::Released } else { Gesture::Clicked };
        self.touch(gesture, over, held)
    }
}

impl CanvasTouch {
    /// Something that is done with no button down.
    #[doc(hidden)]
    pub fn passing(gesture: Gesture, at: Point, over: Option<u32>, held: Held) -> Self {
        Self { gesture, at, from: at, id: over, over, path: vec![at], held, is_dragging: false, since: at }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLACK: i32 = 3;

    #[test]
    fn a_short_movement_is_a_click_and_a_long_one_is_not() {
        let mut grip = Grip::new((10, 10).into(), Some(4), true);
        assert_eq!(grip.pressed(Held::default()).gesture, Gesture::Pressed);
        grip.go((12, 11).into(), SLACK);
        assert_eq!((grip.dragged(), grip.clone().released(None, Held::default()).clicked()), (None, Some(4)));
        grip.go((30, 5).into(), SLACK);
        assert_eq!(grip.dragged(), Some((4, (20, -5).into())));
        let touch = grip.released(Some(9), Held::default());
        assert_eq!((touch.dropped(), touch.clicked(), touch.over), (Some((4, (20, -5).into())), None, Some(9)));
    }

    #[test]
    fn a_stroke_tells_every_point_once() {
        let mut grip = Grip::new((0, 0).into(), None, false);
        assert_eq!(grip.news(None, Held::default()), None);
        [(1, 0), (2, 0), (2, 0), (9, 0)].into_iter().for_each(|point| grip.go(point.into(), SLACK));
        let told = grip.news(None, Held::default()).map(|touch| touch.path);
        assert_eq!(told, Some(vec![(1, 0).into(), (2, 0).into(), (9, 0).into()]));
        assert_eq!(grip.news(None, Held::default()), None);
        let last = grip.released(None, Held::default());
        assert_eq!((last.gesture, last.dropped(), last.path), (Gesture::Released, None, vec![(9, 0).into()]));
    }

    #[test]
    fn a_trail_has_no_holes_between_what_is_told() {
        let mut grip = Grip::new((0, 0).into(), None, false);
        assert_eq!(grip.pressed(Held::default()).trail(), [(0, 0).into()]);
        [(4, 2), (4, 5)].into_iter().for_each(|point| grip.go(point.into(), SLACK));
        let first = grip.news(None, Held::default()).map(|touch| touch.trail()).unwrap_or_default();
        grip.go((-1, 5).into(), SLACK);
        let second = grip.news(None, Held::default()).map(|touch| touch.trail()).unwrap_or_default();
        assert_eq!((first.len(), second.len()), (7, 5));
        let all: Vec<Point> = [(0, 0).into()].into_iter().chain(first).chain(second).collect();
        let is_beside = |pair: &[Point]| (pair[1].x - pair[0].x).abs().max((pair[1].y - pair[0].y).abs()) == 1;
        assert!(all.windows(2).all(is_beside), "{all:?}");
    }

    #[test]
    fn what_can_be_dragged_is_only_told_when_it_is_left() {
        let mut grip = Grip::new((0, 0).into(), Some(1), true);
        grip.go((50, 0).into(), SLACK);
        assert_eq!((grip.news(None, Held::default()), grip.held()), (None, Some(1)));
        let mut loose = Grip::new((0, 0).into(), None, true);
        loose.go((50, 0).into(), SLACK);
        assert!(loose.news(None, Held::default()).is_some());
    }

    #[test]
    fn a_path_has_an_end_and_keeps_its_last_point() {
        let mut grip = Grip::new((0, 0).into(), None, false);
        (1..=2 * LONGEST_PATH as i32).for_each(|x| grip.go((x, 0).into(), SLACK));
        let path = grip.news(None, Held::default()).map(|touch| touch.path).unwrap_or_default();
        assert_eq!((path.len(), path.last().map(|point| point.x)), (LONGEST_PATH, Some(2 * LONGEST_PATH as i32)));
    }
}
