use std::f64::consts::{PI, TAU};

use super::super::brush::{AMBER, CREAM, GOLD, ICE, PALE, ease};
use super::super::tables::KANGAROO;
use super::Drawing;

const STARS: [(f64, f64); 5] = [(-123.0, 17.0), (-145.0, 41.0), (-113.0, 43.0), (-135.0, 72.0), (-133.0, 50.0)];

fn color_of(fur: char) -> Option<u32> {
    Some(match fur {
        'g' => GOLD[0],
        'y' => GOLD[2],
        'o' => GOLD[3],
        'w' => CREAM,
        _ => return None,
    })
}

pub fn jump(draw: &mut Drawing, part: f64) {
    let hop = part * 3.0 % 1.0;
    let high = 4.0 * hop * (1.0 - hop);
    let along = 104.0 * ease(part, 0.0, 1.0) - 48.0;
    for (line, fur) in KANGAROO.iter().enumerate() {
        let down = line as f64;
        for (column, color) in fur.chars().enumerate().filter_map(|(column, fur)| Some((column as f64, color_of(fur)?))) {
            let leg = ease(down, 23.0, 31.0) * ease(column, 15.0, 20.0);
            let tail = 1.0 - ease(column, 0.0, 20.0);
            let x = along + (column - 25.0) * 2.12 - leg * 8.0 * (hop * TAU).sin() + high * (15.0 - down) * 0.18;
            let y = 20.0 + down * 2.05 - (11.0 + leg * 4.0) * high - tail * 7.0 * (hop * TAU - column * 0.09).cos();
            draw.dot(x, y, color);
        }
    }
    for grain in 0..38 {
        let far = (hop * 1.8).min(0.63);
        let from = 104.0 * ease((part * 3.0).floor() / 3.0, 0.0, 1.0) - 48.0;
        let (angle, reach) = (PI * f64::from(grain + 1) / 40.0, f64::from(42 + grain * 13 % 34));
        let y = 82.0 - angle.sin() * reach * far + 78.0 * far.powi(2);
        let opacity = ease(far, 0.0, 0.12) * (1.0 - ease(far, 0.19, 0.63));
        draw.shade(from + angle.cos() * reach * far, y, if grain % 2 != 0 { AMBER } else { PALE }, opacity);
    }
    for (index, (x, y)) in STARS.into_iter().enumerate() {
        let shine = 0.7 + 0.3 * (part * 13.0 + index as f64 * 2.0).cos();
        for step in -3..=3 {
            let far = f64::from(step) * if index == 4 { 1.0 } else { 1.9 };
            draw.shade(x, y + far, ICE[1], shine);
            if step != 0 {
                draw.shade(x + far * 0.8, y, CREAM, shine);
            }
        }
    }
}
