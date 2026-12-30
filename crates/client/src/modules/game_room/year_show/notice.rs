use assets::image::Rgba;

use super::stops::Stop;
use crate::engine::assets::{AssetStore, Decoded};
use crate::session::notification::{Notification, NotificationIcon, NotificationId, NotificationStyle, Visit};

const DUCK: &str = "year_show_duck";
const SIZE: (usize, usize) = (20, 18);
const DOTS: [&str; 9] = ["     hh", "    llll", "    llle", "    llllbb", "h   llll", "hyyhhlll", " yyyyyyy", " yyyyyyy", "  ooooo"];

fn color(dot: char) -> Option<[u8; 4]> {
    let color: u32 = match dot {
        'h' => 0xFF_FF86,
        'l' => 0xFF_DE40,
        'e' => 0x0B_1026,
        'b' => 0xFF_7236,
        'y' => 0xFF_CA24,
        'o' => 0xED_8624,
        _ => return None,
    };
    let [_, red, green, blue] = color.to_be_bytes();
    Some([red, green, blue, 255])
}

fn duck() -> Rgba {
    let (width, height) = SIZE;
    let pixels = (0..width * height).flat_map(|at| {
        let row = DOTS[at / width / 2];
        row.chars().nth(at % width / 2).and_then(color).unwrap_or_default()
    });
    Rgba { width: width as u32, height: height as u32, pixels: pixels.collect() }
}

pub fn notice(assets: &mut AssetStore, stop: &Stop, room_id: i32, begins_at_ms: i64) -> Notification {
    if !assets.contains(DUCK) {
        assets.adopt(DUCK, Decoded::Image(duck()));
    }
    Notification::new(stop.city, NotificationStyle::Picnic)
        .icon(NotificationIcon::Asset(DUCK.into()))
        .id(NotificationId::Show)
        .visit(Visit { room_id, begins_at_ms })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_duck_is_drawn_in_dots_of_two_pixels() {
        let duck = duck();
        let at = |x: usize, y: usize| duck.pixels[(y * SIZE.0 + x) * 4 + 3];
        assert_eq!((duck.pixels.len(), at(0, 0), at(10, 0), at(13, 1), at(14, 0)), (20 * 18 * 4, 0, 255, 255, 0));
    }
}
