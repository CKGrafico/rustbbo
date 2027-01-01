use std::sync::Arc;

use assets::image::{Rgba, averaged};

use crate::scene::screenshot::Negative;

const CHANNELS: usize = 4;
const SQUARE: usize = 8;
const LIGHT: u8 = 0xFF;
const DARK: u8 = 0xE2;
const OPAQUE: u32 = 255;

pub struct Print {
    pub whole: Arc<Rgba>,
    pub preview: Rgba,
}

fn times_to_fit(image: &Rgba, (width, height): (u32, u32)) -> u32 {
    image.width.div_ceil(width.max(1)).max(image.height.div_ceil(height.max(1))).max(1)
}

fn over_a_board(image: &Rgba, square: usize) -> Rgba {
    let mut over = image.clone();
    let width = image.width.max(1) as usize;
    for (at, texel) in over.pixels.as_chunks_mut::<CHANNELS>().0.iter_mut().enumerate() {
        let is_light = (at % width / square + at / width / square).is_multiple_of(2);
        let (board, alpha) = (u32::from(if is_light { LIGHT } else { DARK }), u32::from(texel[3]));
        for channel in &mut texel[..3] {
            *channel = ((u32::from(*channel) * alpha + board * (OPAQUE - alpha) + OPAQUE / 2) / OPAQUE) as u8;
        }
        texel[3] = LIGHT;
    }
    over
}

pub fn preview(image: &Rgba, room: (u32, u32)) -> Rgba {
    let times = times_to_fit(image, room);
    averaged(&over_a_board(image, SQUARE * times as usize), times)
}

impl Print {
    pub fn develop(negative: Negative, room: (u32, u32)) -> Self {
        let whole = negative.develop();
        Self { preview: preview(&whole, room), whole: Arc::new(whole) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(width: u32, height: u32, pixel: [u8; 4]) -> Rgba {
        Rgba { width, height, pixels: pixel.repeat((width * height) as usize) }
    }

    #[test]
    fn a_large_picture_is_seen_reduced_by_whole_times_and_a_small_one_as_it_is() {
        let size = |width, height| {
            let seen = preview(&filled(width, height, [10, 20, 30, 255]), (100, 50));
            (seen.width, seen.height)
        };
        assert_eq!((size(40, 30), size(100, 50)), ((40, 30), (100, 50)));
        assert_eq!((size(250, 50), size(100, 120)), ((83, 16), (33, 40)));
    }

    #[test]
    fn what_is_empty_shows_the_squares_behind_it() {
        let seen = preview(&filled(16, 8, [0; 4]), (16, 8));
        assert_eq!((seen.pixels[0], seen.pixels[8 * CHANNELS]), (LIGHT, DARK));
        let solid = preview(&filled(16, 8, [10, 20, 30, 255]), (16, 8));
        assert_eq!(solid.pixels[8 * CHANNELS..][..CHANNELS], [10, 20, 30, 255]);
    }
}
