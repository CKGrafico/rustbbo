use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::quad::Quad;

const SPARE_BUFFERS: usize = 32;
const SPARE_QUADS: usize = 4096;

#[derive(Default)]
struct SlotHasher(u64);

impl Hasher for SlotHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.rotate_left(8) ^ b as u64;
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

struct Segment {
    key: u64,
    quads: Vec<Quad>,
    used: bool,
}

#[derive(Default)]
pub struct Retained {
    segments: HashMap<u64, Segment, BuildHasherDefault<SlotHasher>>,
    held: HashMap<u64, Segment, BuildHasherDefault<SlotHasher>>,
    spare: Vec<Vec<Quad>>,
}

impl Retained {
    pub fn hold(&mut self, slot: u64) -> bool {
        let Some(segment) = self.segments.get(&slot) else { return false };
        let mut quads = self.spare.pop().unwrap_or_default();
        quads.extend_from_slice(&segment.quads);
        if let Some(before) = self.held.insert(slot, Segment { key: segment.key, quads, used: true }) {
            recycle(&mut self.spare, before.quads);
        }
        true
    }

    pub fn held(&mut self, slot: u64) -> &[Quad] {
        self.held.get_mut(&slot).map_or(&[], |segment| {
            segment.used = true;
            &segment.quads
        })
    }

    pub fn let_go(&mut self, slot: u64) {
        if let Some(segment) = self.held.remove(&slot) {
            recycle(&mut self.spare, segment.quads);
        }
    }

    pub fn replay(&mut self, slot: u64, key: u64, out: &mut Vec<Quad>) -> bool {
        let Some(segment) = self.segments.get_mut(&slot) else { return false };
        segment.used = true;
        if segment.key != key {
            return false;
        }
        out.extend_from_slice(&segment.quads);
        true
    }

    pub fn store(&mut self, slot: u64, key: u64, quads: &[Quad]) {
        let spare = &mut self.spare;
        let segment = self.segments.entry(slot).or_insert_with(|| Segment { key, quads: spare.pop().unwrap_or_default(), used: true });
        segment.key = key;
        segment.used = true;
        segment.quads.clear();
        segment.quads.extend_from_slice(quads);
    }

    pub fn forget(&mut self, slot: u64) {
        if let Some(segment) = self.segments.remove(&slot) {
            recycle(&mut self.spare, segment.quads);
        }
    }

    pub fn sweep(&mut self) {
        let spare = &mut self.spare;
        let mut is_used = |_: &u64, segment: &mut Segment| {
            if std::mem::take(&mut segment.used) {
                return true;
            }
            recycle(spare, std::mem::take(&mut segment.quads));
            false
        };
        self.segments.retain(&mut is_used);
        self.held.retain(&mut is_used);
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
}

fn recycle(spare: &mut Vec<Vec<Quad>>, mut quads: Vec<Quad>) {
    if spare.len() < SPARE_BUFFERS && quads.capacity() <= SPARE_QUADS {
        quads.clear();
        spare.push(quads);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::TexRect;

    #[test]
    fn what_is_held_outlives_a_new_drawing_until_it_is_let_go_or_forgotten() {
        let mut retained = Retained::default();
        assert!(!retained.hold(1));
        retained.store(1, 5, &[quad(1.0)]);
        assert!(retained.hold(1));
        retained.store(1, 6, &[quad(2.0)]);
        assert_eq!(retained.held(1)[0].origin[0], 1.0);
        retained.sweep();
        retained.sweep();
        assert!(retained.held(1).is_empty());
        retained.store(1, 7, &[quad(3.0)]);
        assert!(retained.hold(1));
        retained.let_go(1);
        assert!(retained.held(1).is_empty());
    }

    fn quad(x: f32) -> Quad {
        Quad::sprite(TexRect::default(), x, 0.0, false)
    }

    #[test]
    fn replays_only_the_same_key() {
        let mut retained = Retained::default();
        let mut out = Vec::new();
        assert!(!retained.replay(1, 7, &mut out));
        retained.store(1, 7, &[quad(1.0), quad(2.0)]);
        assert!(retained.replay(1, 7, &mut out));
        assert_eq!(out.iter().map(|q| q.origin[0]).collect::<Vec<_>>(), [1.0, 2.0]);
        assert!(!retained.replay(1, 8, &mut out));
        assert_eq!(out.len(), 2);
        retained.forget(1);
        assert!(!retained.replay(1, 7, &mut out));
    }

    #[test]
    fn sweep_drops_segments_unused_since_the_last_sweep() {
        let mut retained = Retained::default();
        retained.store(1, 1, &[quad(0.0)]);
        retained.store(2, 1, &[quad(0.0)]);
        retained.sweep();
        assert_eq!(retained.len(), 2);
        assert!(retained.replay(1, 1, &mut Vec::new()));
        retained.sweep();
        assert_eq!(retained.len(), 1);
        retained.sweep();
        assert!(retained.is_empty());
    }
}
