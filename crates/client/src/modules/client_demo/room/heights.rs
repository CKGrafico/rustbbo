use super::placed::Furni;
use super::{DemoRoom, Sink};

const NO_FLOOR: i16 = -1;
const CLOSED: i16 = i16::MIN;
const UNITS: f64 = 256.0;

impl DemoRoom {
    fn stacking_tile(&self, x: i32, y: i32) -> Option<&Furni> {
        self.furni.iter().find(|furni| furni.is_stacking_tile && furni.covers(x, y))
    }

    pub fn top(&self, x: i32, y: i32) -> f64 {
        self.top_without(x, y, None)
    }

    pub(super) fn top_without(&self, x: i32, y: i32, left_out: Option<usize>) -> f64 {
        if let Some(tile) = self.stacking_tile(x, y) {
            return tile.z;
        }
        let others = self.furni.iter().enumerate().filter(|(index, furni)| Some(*index) != left_out && furni.covers(x, y));
        others.map(|(_, furni)| furni.z + furni.height).fold(self.floor(x, y), f64::max)
    }

    pub(in super::super) fn takes(&self, furni: &Furni, left_out: Option<usize>) -> bool {
        furni.tiles().all(|(x, y)| {
            let is_open = furni.is_stacking_tile || self.stacking_tile(x, y).is_some();
            let is_closed =
                || self.furni.iter().enumerate().any(|(index, other)| Some(index) != left_out && other.covers(x, y) && !other.stand);
            self.map.get(x, y) >= 0 && (is_open || !is_closed())
        })
    }

    pub(super) fn cell(&self, x: i32, y: i32) -> i16 {
        if self.map.get(x, y) < 0 {
            return NO_FLOOR;
        }
        let height = (self.top(x, y) * UNITS) as i16 & i16::MAX;
        let is_closed = self.stacking_tile(x, y).is_none() && self.furni.iter().any(|furni| furni.covers(x, y) && !furni.stand);
        if is_closed { height | CLOSED } else { height }
    }

    pub(in super::super) fn send_heights(&self, out: &mut impl Sink, changed: &Furni) -> Result<(), String> {
        let tiles: Vec<(i32, i32)> = changed.tiles().filter(|&(x, y)| self.map.get(x, y) >= 0).collect();
        out.send("HeightMapUpdate", |w| {
            w.byte(tiles.len() as u8 as i8);
            for (x, y) in tiles {
                w.byte(x as u8 as i8).byte(y as u8 as i8).short(self.cell(x, y));
            }
        })
    }
}
