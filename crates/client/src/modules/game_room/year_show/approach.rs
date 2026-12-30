use glam::DVec3;

use super::brush::ease;
use super::stage::Frame;
use super::stops::LASTS;
use crate::host::State;
use crate::wired::cinematic::{Framing, Phase};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Close {
    LittleByLittle,
    AtOnce,
}

const TILE: f64 = 64.0;
const PLACE: (f64, f64) = (17.0, 17.0 + 1.0 / 3.0);
const ARRIVES: f64 = 850.0;
const LEAVES: f64 = 2_500.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Approach {
    #[default]
    Waiting,
    Near,
    GivenUp,
}

impl Approach {
    pub fn advance(&mut self, state: &mut State, frame: &Frame, ms: f64, close: Close) {
        if *self == Self::Waiting && state.cinematic.phase == Phase::Idle {
            state.cinematic.phase = Phase::Approach(Framing { scale: state.screen.room_scale, pan: state.screen.pan });
            *self = Self::Near;
        }
        match state.cinematic.approach().filter(|_| *self == Self::Near) {
            Some(before) => follow(state, before, frame, ms, close),
            None => *self = Self::GivenUp,
        }
    }
}

fn follow(state: &mut State, before: Framing, frame: &Frame, ms: f64, close: Close) {
    let total = LASTS as f64;
    let near = if close == Close::AtOnce { 1.0 } else { ease(ms, 1_200.0, 4_600.0) };
    let part = ease(ms, 0.0, ARRIVES) * (1.0 - ease(ms, total - LEAVES, total));
    let size = (0.39 - 0.19 * near) * frame.unit;
    let up = (1.0 + 2.0625 * near) * frame.unit / size;
    let height = if state.screen.mirrored { -up } else { up };
    let Some(room) = state.room.as_ref() else { return };
    let Some((x, y, _)) = room.screen(DVec3::new(PLACE.0, PLACE.1, height)) else { return };
    let goal = size * TILE / room.geometry.scale();
    let from = f64::from(before.scale);
    let scale = from * (goal / from).powf(part);
    state.screen.scale_about_center(scale as f32);
    let factor = f64::from(state.screen.room_factor());
    let grown = scale / from;
    let pan = |own: f32, at: f64| {
        let own = f64::from(own) * grown;
        (own + (-at * factor - own) * part).round() as f32
    };
    state.screen.pan = [pan(before.pan[0], x), pan(before.pan[1], y)];
    state.cinematic.zooming = true;
}
