use glam::DVec3;

use crate::animation::UPDATE_INTERVAL_MS;
use crate::motion::{DEFAULT_UPDATE_INTERVAL, MovingObject};

pub const LOGIC_TYPE: &str = "furniture_pushable";
pub const ANIMATION_NOT_MOVING: i32 = 0;
const MAX_ANIMATION_COUNT: i32 = 10;

pub fn animation_value(state: i32) -> i32 {
    state % MAX_ANIMATION_COUNT
}

pub fn move_interval(state: i32) -> f64 {
    if state > 0 { DEFAULT_UPDATE_INTERVAL as f64 / (state / MAX_ANIMATION_COUNT) as f64 } else { 1.0 }
}

pub fn move_start(current: DVec3, target: DVec3) -> Option<DVec3> {
    let d = target - current;
    if d.x.abs() >= 2.0 || d.y.abs() >= 2.0 {
        return None;
    }
    if d.x.abs() > 1.0 || d.y.abs() > 1.0 {
        return Some(current + d * 0.5);
    }
    Some(current)
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rest {
    at: DVec3,
    since_ms: f64,
}

impl Rest {
    pub fn is_still(&mut self, object: &MovingObject, now_ms: f64) -> bool {
        if object.is_moving() || object.position() != self.at {
            *self = Self { at: object.position(), since_ms: now_ms };
        }
        now_ms - self.since_ms >= UPDATE_INTERVAL_MS
    }
}

#[cfg(test)]
mod tests {
    use crate::motion::Move;

    use super::*;

    fn stops_while_rolling(frame_ms: f64) -> usize {
        const TILE_MS: f64 = 520.0;
        let mut ball = MovingObject::at(DVec3::ZERO);
        let mut rest = Rest::default();
        let (mut now, mut tiles, mut stops) = (1000.0, 0, 0);
        while tiles < 6 {
            if now >= 1000.0 + f64::from(tiles) * TILE_MS {
                let from = ball.position();
                tiles += 1;
                ball.move_to(from, Move::to(Some(DVec3::new(f64::from(tiles), 0.0, 0.0))), now as i64);
            }
            ball.update(now as i64);
            stops += usize::from(rest.is_still(&ball, now));
            now += frame_ms;
        }
        stops
    }

    #[test]
    fn a_ball_rolls_without_stopping_at_any_frame_rate() {
        for fps in [30.0, 60.0, 144.0, 240.0, 1000.0, 3000.0] {
            assert_eq!(stops_while_rolling(1000.0 / fps), 0, "{fps} fps");
        }
    }

    #[test]
    fn a_ball_that_does_not_move_rests() {
        let mut rest = Rest::default();
        let mut ball = MovingObject::at(DVec3::new(2.0, 1.0, 0.0));
        assert!(!rest.is_still(&ball, 1000.0) && !rest.is_still(&ball, 1040.0));
        assert!(rest.is_still(&ball, 1041.0));
        ball.move_to(ball.position(), Move::to(Some(DVec3::ZERO)), 1042);
        assert!(!rest.is_still(&ball, 1042.0), "a kick counts before the ball leaves its place");
    }

    #[test]
    fn the_state_carries_speed_and_animation() {
        assert_eq!(animation_value(57), 7);
        assert_eq!(move_interval(57), 100.0);
        assert_eq!(move_interval(0), 1.0);
        assert!(move_interval(5).is_infinite());
    }

    #[test]
    fn near_moves_slide_and_far_moves_jump() {
        let at = DVec3::new(3.0, 3.0, 0.0);
        assert_eq!(move_start(at, DVec3::new(4.0, 3.0, 0.0)), Some(at));
        assert_eq!(move_start(at, DVec3::new(4.5, 3.0, 0.0)), Some(DVec3::new(3.75, 3.0, 0.0)));
        assert_eq!(move_start(at, DVec3::new(5.0, 3.0, 0.0)), None);
    }
}
