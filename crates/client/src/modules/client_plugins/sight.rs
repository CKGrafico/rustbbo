use glam::DVec3;

use super::desk::things::{Under, under};
use crate::host::{Modifiers, State};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Sight {
    mouse: (i32, i32),
    under: Option<Under>,
    held: Modifiers,
    carried: Option<(DVec3, i32, bool)>,
    zoom: i32,
    is_mirrored: bool,
    heights: u32,
}

impl Sight {
    fn of(state: &State, before: &Self) -> Self {
        let mouse = state.ui.mouse;
        let carried = state.furni.placing.as_ref().or(state.furni.moving.as_ref());
        Self {
            mouse,
            under: if mouse == before.mouse { before.under } else { Some(under(state, mouse.0 as f32, mouse.1 as f32)) },
            held: state.modifiers,
            carried: carried.map(|shown| (shown.location, shown.direction, shown.valid)),
            zoom: state.screen.room_level,
            is_mirrored: state.screen.mirrored,
            heights: state.room.as_ref().map_or(0, |room| room.height_changes()),
        }
    }

    pub fn has_changed(&mut self, state: &State) -> bool {
        let before = *self;
        *self = Self::of(state, &before);
        Self { mouse: before.mouse, ..*self } != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    #[test]
    fn only_what_is_seen_in_another_way_counts() {
        let mut state = Engine::new(Default::default(), |_| {}).state;
        let mut sight = Sight::default();
        state.ui.mouse = (10, 10);
        assert!(sight.has_changed(&state) && !sight.has_changed(&state));
        state.ui.mouse = (11, 10);
        assert!(!sight.has_changed(&state), "it is over the same thing");
        state.modifiers.alt = true;
        assert!(sight.has_changed(&state) && !sight.has_changed(&state));
        state.screen.mirrored = true;
        assert!(sight.has_changed(&state));
    }
}
