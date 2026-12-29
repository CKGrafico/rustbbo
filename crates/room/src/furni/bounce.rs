const STEPS: u8 = 8;
const STEP_HEIGHT: f64 = 1.0 / 16.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bounce {
    step: u8,
    turn: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hop {
    pub lift: f64,
    pub turn: Option<i32>,
}

impl Bounce {
    pub fn start(&mut self, direction: i32) {
        *self = Self { step: 1, turn: Some(direction) };
    }

    pub fn next_frame(&mut self) -> Option<Hop> {
        let height = self.step;
        if height == 0 {
            return None;
        }
        self.step = if height == STEPS { 0 } else { height + 1 };
        let is_rising = height <= STEPS / 2;
        let turn = if is_rising { None } else { self.turn.take() };
        let lifted = if is_rising { height } else { STEPS - height };
        Some(Hop { lift: f64::from(lifted) * STEP_HEIGHT, turn })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hop_lasts_eight_frames_and_the_furni_turns_at_its_top() {
        let mut bounce = Bounce::default();
        assert_eq!(bounce.next_frame(), None);
        bounce.start(90);
        let hops: Vec<Hop> = std::iter::from_fn(|| bounce.next_frame()).collect();
        let heights: Vec<f64> = hops.iter().map(|hop| hop.lift * 16.0).collect();
        assert_eq!(heights, [1.0, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0, 0.0]);
        let turns: Vec<Option<i32>> = hops.iter().map(|hop| hop.turn).collect();
        assert_eq!(turns, [None, None, None, None, Some(90), None, None, None]);
    }

    #[test]
    fn another_turn_begins_the_hop_again() {
        let mut bounce = Bounce::default();
        bounce.start(90);
        assert!((0..3).all(|_| bounce.next_frame().is_some_and(|hop| hop.turn.is_none())));
        bounce.start(180);
        assert_eq!(bounce.next_frame(), Some(Hop { lift: STEP_HEIGHT, turn: None }));
        assert_eq!(std::iter::from_fn(|| bounce.next_frame()).find_map(|hop| hop.turn), Some(180));
    }
}
