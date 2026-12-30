use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::ops::Range;

use crate::quad::{Clip, Quad};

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

#[derive(Debug, Clone, PartialEq)]
pub struct Gap {
    pub name: u64,
    pub at: [f32; 2],
    pub opacity: f32,
    pub around: Clip,
    pub clip: Clip,
    pub quads: Range<usize>,
}

impl Gap {
    fn place(&self, quad: &Quad) -> Quad {
        let mut placed = quad.translated(self.at[0], self.at[1]).brighten(0);
        placed.color[3] = (f32::from(quad.color[3]) * self.opacity).round() as u8;
        placed.clip = if placed.clip == Clip::None { self.clip } else { placed.clip.within(self.around) };
        placed
    }
}

#[derive(Default)]
struct Segment {
    key: u64,
    quads: Vec<Quad>,
    used: bool,
    still: u64,
    gaps: Vec<Gap>,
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
        if let Some(before) = self.held.insert(slot, Segment { key: segment.key, quads, used: true, ..Segment::default() }) {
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

    pub fn gaps(&self, slot: u64) -> &[Gap] {
        self.segments.get(&slot).map_or(&[], |segment| &segment.gaps)
    }

    pub fn refill<'q>(
        &mut self,
        slot: u64,
        (key, still): (u64, u64),
        mut quads_of: impl FnMut(u64) -> &'q [Quad],
        out: &mut Vec<Quad>,
    ) -> bool {
        let Some(segment) = self.segments.get_mut(&slot).filter(|segment| segment.still == still && !segment.gaps.is_empty()) else {
            return false;
        };
        let before = std::mem::replace(&mut segment.quads, self.spare.pop().unwrap_or_default());
        let mut from = 0;
        for gap in &mut segment.gaps {
            segment.quads.extend_from_slice(&before[from..gap.quads.start]);
            from = gap.quads.end;
            let start = segment.quads.len();
            let placed = quads_of(gap.name).iter().map(|quad| gap.place(quad));
            segment.quads.extend(placed);
            gap.quads = start..segment.quads.len();
        }
        segment.quads.extend_from_slice(&before[from..]);
        recycle(&mut self.spare, before);
        (segment.key, segment.used) = (key, true);
        out.extend_from_slice(&segment.quads);
        true
    }

    pub fn store_with_gaps(&mut self, slot: u64, (key, still): (u64, u64), quads: &[Quad], gaps: &mut Vec<Gap>) {
        self.store(slot, key, quads);
        if let Some(segment) = self.segments.get_mut(&slot) {
            segment.still = still;
            std::mem::swap(&mut segment.gaps, gaps);
        }
    }

    pub fn store(&mut self, slot: u64, key: u64, quads: &[Quad]) {
        let spare = &mut self.spare;
        let segment = self.segments.entry(slot).or_insert_with(|| Segment { quads: spare.pop().unwrap_or_default(), ..Segment::default() });
        segment.key = key;
        segment.gaps.clear();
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
    fn only_what_goes_in_the_gaps_is_drawn_again() {
        let mut retained = Retained::default();
        let clip = Clip::Rect { x: 0.0, y: 0.0, w: 50.0, h: 50.0 };
        let gap = |name, quads| Gap { name, at: [10.0, 0.0], opacity: 0.5, around: Clip::None, clip, quads };
        let mut gaps = vec![gap(7, 1..2), gap(8, 3..3)];
        retained.store_with_gaps(1, (5, 50), &[quad(1.0), quad(2.0), quad(3.0), quad(4.0)], &mut gaps);
        let (new, mut out) = ([quad(20.0), quad(21.0)], Vec::new());
        let of = |name| if name == 7 { &new[..] } else { &new[..1] };
        assert!(!retained.refill(1, (6, 51), of, &mut out), "something else has changed");
        assert!(retained.refill(1, (6, 50), of, &mut out));
        let origins = |quads: &[Quad]| quads.iter().map(|quad| quad.origin[0]).collect::<Vec<_>>();
        assert_eq!(origins(&out), [1.0, 30.0, 31.0, 3.0, 30.0, 4.0]);
        assert_eq!((out[1].color[3], out[1].clip, out[0].clip), (128, clip, Clip::None));
        out.clear();
        assert!(retained.replay(1, 6, &mut out) && out.len() == 6);
        out.clear();
        assert!(retained.refill(1, (7, 50), |_| &[], &mut out));
        assert_eq!(origins(&out), [1.0, 3.0, 4.0]);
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
