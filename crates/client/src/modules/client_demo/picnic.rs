use assets::gamedata::Furnidata;

use super::room::{DemoRoom, Furni};

pub const SHOW: &str = "demo.year.show";
const SIDE: usize = 34;
const GUESTS: usize = 40;
const HEARTS: usize = 3;
const LAMP: &str = "room_info15_lamp1";
const BLANKET: &str = "room_pcnc15_blanket";
const LAMPS: [(i32, i32); 10] = [(14, 6), (6, 14), (22, 6), (6, 22), (30, 14), (14, 30), (20, 14), (14, 20), (28, 22), (22, 28)];
const BLANKETS: [(i32, i32); 9] = [(16, 16), (20, 20), (24, 24), (16, 24), (24, 16), (10, 18), (18, 10), (28, 28), (12, 26)];

impl DemoRoom {
    pub fn with_picnic(mut self, furnidata: &Furnidata) -> Self {
        let lay = |class: &str, places: &[(i32, i32)], state: &str| -> Vec<Furni> {
            let Some(kind) = furnidata.find_floor(class) else { return Vec::new() };
            places.iter().map(|&(x, y)| Furni::of(kind, x, y, 0.0, 0, state)).collect()
        };
        self.furni = lay(LAMP, &LAMPS, "1");
        self.furni.extend(lay(BLANKET, &BLANKETS, "0"));
        self.wall.clear();
        self.enlarged_to(furnidata, SIDE, GUESTS, 0).watching(HEARTS)
    }
}
