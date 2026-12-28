use crate::animation::fade::{DelayedFade, Fading};

const FADE_MS: f64 = 300.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    Settled,
    Asked,
    Held,
    Fading(DelayedFade),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Crossfade {
    stage: Stage,
    painted_at: (i32, i32),
    held_at: (i32, i32),
    epoch: u64,
}

impl Crossfade {
    pub(super) fn ask(&mut self) {
        self.stage = Stage::Asked;
    }

    pub fn is_asked(&self) -> bool {
        self.stage == Stage::Asked
    }

    pub fn is_running(&self) -> bool {
        matches!(self.stage, Stage::Held | Stage::Fading(_))
    }

    pub fn hold(&mut self, epoch: u64) {
        *self = Self { stage: Stage::Held, held_at: self.painted_at, epoch, ..*self };
    }

    pub fn settle(&mut self) {
        self.stage = Stage::Settled;
    }

    pub fn start(&mut self, now_ms: f64) {
        if self.stage == Stage::Held {
            self.stage = Stage::Fading(DelayedFade::new(now_ms, 0.0, FADE_MS, Fading::Fades));
        }
    }

    pub fn blend(&mut self, now_ms: f64, epoch: u64) -> Option<f64> {
        let blend = match self.stage {
            Stage::Held => 1.0,
            Stage::Fading(fade) if !fade.gone(now_ms) => fade.blend(now_ms),
            _ => 0.0,
        };
        if blend <= 0.0 || epoch != self.epoch {
            self.settle();
            return None;
        }
        Some(blend)
    }

    pub fn paint_at(&mut self, origin: (i32, i32)) {
        self.painted_at = origin;
    }

    pub fn moved(&self) -> (i32, i32) {
        (self.painted_at.0 - self.held_at.0, self.painted_at.1 - self.held_at.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held() -> Crossfade {
        let mut crossfade = Crossfade::default();
        crossfade.paint_at((10, 20));
        crossfade.ask();
        crossfade.hold(7);
        crossfade
    }

    #[test]
    fn the_old_look_stays_whole_until_the_new_one_is_ready() {
        let mut crossfade = held();
        assert_eq!((crossfade.blend(0.0, 7), crossfade.blend(9_000.0, 7)), (Some(1.0), Some(1.0)));
        crossfade.start(9_000.0);
        crossfade.start(9_100.0);
        assert_eq!(crossfade.blend(9_000.0 + FADE_MS / 2.0, 7), Some(0.5));
        assert_eq!(crossfade.blend(9_000.0 + FADE_MS, 7), None);
        assert!(!crossfade.is_running());
    }

    #[test]
    fn it_follows_the_window_and_ends_when_its_pictures_are_gone() {
        let mut crossfade = held();
        crossfade.paint_at((15, 18));
        assert_eq!(crossfade.moved(), (5, -2));
        assert_eq!(crossfade.blend(0.0, 8), None);
        assert!(!crossfade.is_running() && !crossfade.is_asked());
    }
}
