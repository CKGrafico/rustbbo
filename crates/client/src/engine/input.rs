use std::time::Duration;

use platform::clock::Instant;

use crate::host::Modifiers;

pub const ROOM_DRAG_THRESHOLD: f32 = 15.0;
pub const REPEATED_CLICK: Duration = Duration::from_millis(500);
pub const REPEATED_CLICK_SLOP: f32 = 2.0;
pub const MOST_CLICKS: u32 = 3;
const DOUBLE: u32 = 2;

#[derive(Debug, Clone, Copy)]
struct Press {
    start: (f32, f32),
    last: (f32, f32),
    room: bool,
    dragging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressed {
    pub at: (f32, f32),
    pub when: Instant,
    pub modifiers: Modifiers,
}

impl Pressed {
    fn repeats(&self, last: &Self) -> bool {
        self.when.duration_since(last.when) <= REPEATED_CLICK
            && (self.at.0 - last.at.0).abs() <= REPEATED_CLICK_SLOP
            && (self.at.1 - last.at.1).abs() <= REPEATED_CLICK_SLOP
            && self.modifiers == last.modifiers
    }
}

#[derive(Debug, Default)]
pub struct Clicks {
    last: Option<(Pressed, u32)>,
}

impl Clicks {
    pub fn press(&mut self, now: Pressed) {
        let before = self.last.filter(|(last, _)| now.repeats(last)).map_or(0, |(_, count)| count);
        self.last = Some((now, (before + 1).min(MOST_CLICKS)));
    }

    pub fn interrupt(&mut self) {
        self.last = None;
    }

    pub fn is_double(&self) -> bool {
        self.last.is_some_and(|(_, count)| count == DOUBLE)
    }
}

#[derive(Debug, Default)]
pub struct PointerInput {
    press: Option<Press>,
}

impl PointerInput {
    pub fn press(&mut self, at: (f32, f32), over_ui: bool) {
        self.press = Some(Press { start: at, last: at, room: !over_ui, dragging: false });
    }

    pub fn moved(&mut self, at: (f32, f32)) -> Option<(f32, f32)> {
        let press = self.press.as_mut().filter(|p| p.room)?;
        if !press.dragging {
            let (dx, dy) = (at.0 - press.start.0, at.1 - press.start.1);
            if dx.abs() >= ROOM_DRAG_THRESHOLD || dy.abs() >= ROOM_DRAG_THRESHOLD {
                press.dragging = true;
                press.last = at;
            }
            return None;
        }
        let delta = (at.0 - press.last.0, at.1 - press.last.1);
        press.last = at;
        (delta != (0.0, 0.0)).then_some(delta)
    }

    pub fn release(&mut self) -> bool {
        self.press.take().is_some_and(|p| !p.dragging)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drags_after_the_threshold_and_swallow_the_click() {
        let mut input = PointerInput::default();
        input.press((100.0, 100.0), false);
        assert_eq!(input.moved((110.0, 100.0)), None);
        assert_eq!(input.moved((116.0, 100.0)), None);
        assert_eq!(input.moved((120.0, 104.0)), Some((4.0, 4.0)));
        assert!(!input.release());
        input.press((100.0, 100.0), false);
        assert_eq!(input.moved((104.0, 100.0)), None);
        assert!(input.release());
        input.press((100.0, 100.0), true);
        assert_eq!(input.moved((200.0, 100.0)), None);
        assert!(input.release());
    }

    #[test]
    fn a_double_click_is_the_second_press_within_the_time_and_the_place_of_the_browsers() {
        let start = Instant::now();
        let none = Modifiers::default();
        let counted = |presses: &[(u64, f32, Modifiers)]| -> Vec<bool> {
            let mut clicks = Clicks::default();
            let press = |&(ms, x, modifiers): &(u64, f32, Modifiers)| {
                clicks.press(Pressed { at: (x, 5.0), when: start + Duration::from_millis(ms), modifiers });
                clicks.is_double()
            };
            presses.iter().map(press).collect()
        };
        assert_eq!(counted(&[(0, 5.0, none), (500, 7.0, none)]), [false, true]);
        assert_eq!(counted(&[(0, 5.0, none), (501, 5.0, none), (700, 5.0, none)]), [false, false, true]);
        assert_eq!(counted(&[(0, 5.0, none), (100, 8.0, none)]), [false, false]);
        assert_eq!(counted(&[(0, 5.0, none), (100, 5.0, Modifiers { shift: true, ..none })]), [false, false]);
        assert_eq!(counted(&[0, 100, 200, 300, 400].map(|ms| (ms, 5.0, none))), [false, true, false, false, false]);
        assert_eq!(counted(&[0, 100, 700, 800].map(|ms| (ms, 5.0, none))), [false, true, false, true]);
    }

    #[test]
    fn another_button_between_two_clicks_breaks_the_double_one() {
        let mut clicks = Clicks::default();
        let now = Pressed { at: (5.0, 5.0), when: Instant::now(), modifiers: Modifiers::default() };
        clicks.press(now);
        clicks.interrupt();
        clicks.press(now);
        assert!(!clicks.is_double());
    }
}
