use std::f64::consts::{PI, TAU};

use super::super::brush::{AMBER, CREAM, GOLD, GREEN, ICE, PALE, RED, ease};
use super::super::tables::CHARIOT;
use super::{Drawing, steps};

pub fn big_ben(draw: &mut Drawing, part: f64) {
    let turn = TAU * part;
    for y in steps(4, 16, 2) {
        draw.dot(0.0, f64::from(y), GOLD[1]);
        if y >= 10 {
            draw.row(f64::from(10 - y), f64::from(y - 10), f64::from(y), GREEN);
        }
    }
    for side in [-1.0, 1.0] {
        for y in steps(18, 22, 2) {
            draw.dot(side * 4.0, f64::from(y), CREAM);
        }
        for line in 0..6 {
            let (half, y) = (6 + 2 * line, 23.0 + f64::from(line) * 1.5);
            draw.dot(side * f64::from(half), y, GOLD[1]);
            for x in (1..half).step_by(2) {
                draw.shade(side * f64::from(x), y, GREEN, 0.7);
            }
        }
        for line in 0..3 {
            for y in steps(27 + 2 * line, 82, 2) {
                draw.shade(side * f64::from(17 + 2 * line), f64::from(y), GOLD[line as usize], if line == 1 { 0.48 } else { 0.9 });
            }
        }
        for house in 0..9 {
            let (x, is_tower) = (f64::from(26 + 8 * house), house % 4 == 3);
            let top = if is_tower { 50 } else { 63 };
            let late = f64::from(house) * 0.08;
            let shine = 0.25 + 0.75 * ease(part, 0.65 - late, 0.84 - late);
            if is_tower {
                for y in steps(50, 63, 2) {
                    draw.dot(side * (x + 4.0), f64::from(y), GOLD[2]);
                }
            }
            for y in steps(top, 81, 2) {
                draw.dot(side * (x - 4.0), f64::from(y), GOLD[2]);
                if y > top + 2 && y != 73 {
                    draw.shade(side * x, f64::from(y), PALE, shine);
                }
            }
            let half: i32 = if is_tower { 4 } else { 2 };
            for step in -half..=half {
                let y = f64::from(top) - f64::from(half - step.abs()) * if is_tower { 2.0 } else { 1.5 };
                draw.dot(side * (x + f64::from(step * 4) / f64::from(half)), y, if is_tower { ICE[1] } else { AMBER });
            }
            for step in -2..=2 {
                draw.shade(side * (x + f64::from(2 * step)), 73.0, GOLD[3], 0.65);
            }
        }
        for x in steps(3, 15, 4) {
            for y in steps(70, 82, 2) {
                draw.shade(side * f64::from(x), f64::from(y), GOLD[2], 0.85);
            }
        }
    }
    draw.row(-22.0, 22.0, 32.0, GOLD[0]);
    draw.row(-22.0, 22.0, 66.0, GOLD[0]);
    draw.row(-96.0, 96.0, 83.0, AMBER);
    draw.clock_face(part, 49.0, 15.0, ICE[0], GOLD[1]);
    for side in [-1.0, 1.0] {
        for wave in (0..3).map(f64::from) {
            let shine = (turn * 2.0 - wave * 1.25).cos().max(0.0).powi(2);
            for step in (-6..=6).map(f64::from) {
                draw.shade(side * (32.0 + 6.0 * wave - step * step * 0.18), 30.0 + step * 2.0, GOLD[1], shine);
            }
        }
    }
}

pub fn gate(draw: &mut Drawing, part: f64) {
    let sweep = part * 2.0 * TAU - 2.45;
    for (line, row) in CHARIOT.iter().enumerate() {
        let down = line as f64;
        let shine = ease(part, 0.35 - down * 0.025, 0.6 - down * 0.025);
        for (column, letter) in row.chars().enumerate().filter(|(_, letter)| *letter != ' ') {
            draw.shade((column as f64 - 13.0) * 1.9, 5.0 + down * 2.0, if letter == '*' { PALE } else { GREEN }, shine);
        }
    }
    draw.row(-44.0, 44.0, 25.0, GOLD[1]);
    draw.row_shade(-44.0, 44.0, 27.0, AMBER, 0.7);
    draw.row(-64.0, 64.0, 29.0, CREAM);
    draw.row(-62.0, 62.0, 31.0, GOLD[2]);
    for x in steps(-56, 56, 4).map(f64::from) {
        draw.shade(x, 34.0, GOLD[2], 0.65 + 0.35 * (x * 0.07 - sweep).cos());
        draw.dot(x, 36.0, GOLD[3]);
    }
    draw.row(-60.0, 60.0, 39.0, GOLD[0]);
    for side in [-1.0, 1.0] {
        for column in [12.0, 32.0, 52.0] {
            let x = column * side;
            let lit = (sweep - x * 0.047).cos().max(0.0).powi(4);
            draw.row(x - 6.0, x + 6.0, 41.0, GOLD[1]);
            draw.row(x - 4.0, x + 4.0, 43.0, AMBER);
            for line in (0..17).map(f64::from) {
                let (y, half) = (45.0 + 2.0 * line, 3.0 + line / 16.0);
                draw.shade(x - half, y, PALE, 0.75 + lit * 0.25);
                draw.shade(x - 1.0, y, GOLD[1], 0.15 + lit * 0.85);
                draw.shade(x + 1.0, y, AMBER, 0.12 + lit * 0.88);
                draw.dot(x + half, y, GOLD[3]);
            }
            draw.row(x - 5.0, x + 5.0, 79.0, GOLD[1]);
        }
        for x in steps(60, 90, 2).map(f64::from) {
            draw.dot(x * side, 55.0 - (15.0 - (75.0 - x).abs()) * 0.4, GOLD[1]);
            draw.dot(x * side, 58.0, AMBER);
        }
        for x in steps(64, 88, 8) {
            for y in steps(61, 79, 2) {
                draw.shade(f64::from(x) * side, f64::from(y), GOLD[2], 0.83);
            }
        }
    }
    draw.row(-92.0, 92.0, 81.0, GOLD[0]);
    draw.row(-62.0, 62.0, 83.0, GOLD[3]);
}

pub fn sol(draw: &mut Drawing, part: f64) {
    let ball = ease(part, 0.78, 0.94);
    for y in steps(4, 14, 2) {
        draw.dot(0.0, f64::from(y), AMBER);
    }
    for step in 0..10 {
        let angle = f64::from(step) * TAU / 10.0;
        draw.dot(3.0 * angle.cos(), 6.0 + 6.0 * ball + 3.0 * angle.sin(), GOLD[1]);
    }
    for x in steps(-14, 14, 2).map(f64::from) {
        draw.dot(x, 14.0 + x.abs() * 0.42, ICE[1]);
        draw.dot(x, 22.0, ICE[2]);
    }
    for side in [-1.0, 1.0] {
        for y in steps(24, 30, 2) {
            draw.dot(side * 10.0, f64::from(y), CREAM);
            draw.dot(side * 6.0, f64::from(y), AMBER);
        }
        for y in steps(34, 72, 2) {
            draw.dot(side * 21.0, f64::from(y), GOLD[0]);
            draw.dot(side * 23.0, f64::from(y), RED);
        }
        for x in steps(25, 55, 2).map(f64::from) {
            draw.dot(side * x, 55.0 + (x - 25.0) * 0.23, ICE[2]);
            draw.dot(side * x, 64.0, CREAM);
            draw.dot(side * x, 80.0, RED);
        }
        for x in steps(28, 52, 8) {
            for y in steps(67, 77, 2) {
                draw.dot(side * f64::from(x), f64::from(y), 0xFF_5447);
                if y < 75 {
                    draw.dot(side * f64::from(x + 4), f64::from(y), GOLD[1]);
                }
            }
        }
    }
    draw.row(-24.0, 24.0, 32.0, CREAM);
    draw.row(-24.0, 24.0, 73.0, CREAM);
    draw.row(-26.0, 26.0, 76.0, GOLD[2]);
    draw.row(-28.0, 28.0, 80.0, RED);
    draw.clock_face(part, 52.0, 17.0, GOLD[1], CREAM);
    for grape in 0..12 {
        let side = if grape < 6 { 1.0 } else { -1.0 };
        let angle = (f64::from(grape % 6) - 2.5) * 0.4;
        let shown = ease(part, f64::from(grape) / 14.0, f64::from(grape + 1) / 14.0);
        let x = side * (42.0 + 50.0 * angle.cos() + 4.0 * (shown * PI).sin());
        let y = 44.0 + side * 39.0 * angle.sin();
        let shine = 0.28 + 0.72 * shown;
        for down in -2_i32..=2 {
            for right in -2_i32..=2 {
                if down * down + right * right > 5 {
                    continue;
                }
                let color = if down == -1 && right == -1 {
                    CREAM
                } else if down + right < 0 {
                    0xDB_FF53
                } else {
                    0x56_E52D
                };
                draw.shade(x + f64::from(right * 2), y + f64::from(down * 2), color, shine);
            }
        }
        draw.shade(x + 2.0, y - 6.0, GREEN, shine);
        draw.shade(x + 4.0, y - 7.0, GREEN, shine);
    }
}

pub fn colosseum(draw: &mut Drawing, part: f64) {
    for step in 0..=42 {
        let far = f64::from(step) / 42.0;
        let (x, y) = (6.0 + 75.0 * far, 33.0 + 6.0 * far.powi(3));
        draw.shade(x, y, AMBER, 0.8);
        draw.shade(x, y + 3.0, GOLD[3], 0.56);
        if step % 3 != 0 {
            draw.shade(x, y + 5.0, 0xFF_6849, 0.5);
        }
    }
    for arch in 0..15 {
        let place = f64::from(arch);
        let left = 84.0 * ((place - 7.5) * 0.17).sin();
        let wide = 84.0 * ((place - 6.5) * 0.17).sin() - left;
        let middle = (left + left + wide) / 2.0;
        let bend = (middle / 83.0).powi(2);
        let (floor, high, levels) = (82.0 - 13.0 * bend, 17.0 - 0.6 * bend, if arch < 9 { 3 } else { 2 });
        let count = (wide / 2.0).ceil() as i32;
        let slope = |far: f64| (far - 0.5) * middle * wide * 26.0 / 83_f64.powi(2);
        for level in 0..levels {
            let y = floor - f64::from(level) * high;
            let wave = 0.5 + 0.5 * (part * TAU * 1.6 - place * 0.43 - f64::from(level) * 0.7).cos();
            let shine = 0.14 + 0.86 * wave.powi(3);
            for step in 0..count {
                let far = f64::from(step) / f64::from(count);
                let (x, y) = (left + far * wide, y - slope(far));
                draw.dot(x, y, GOLD[2]);
                draw.shade(x, y - high + 2.0, 0xFF_744D, 0.8);
            }
            for step in (1..=7).map(f64::from) {
                draw.shade(left, y - step * 2.0, GOLD[0], 0.88);
                draw.shade(left + 2.0, y - step * 2.0, GOLD[3], 0.64);
            }
            for step in 0..=count {
                let angle = PI * f64::from(step) / f64::from(count);
                let (x, y) = (angle.cos() * wide * 0.34, y - 8.0 - angle.sin() * 5.0);
                draw.shade(middle + x, y, PALE, 0.4 + 0.6 * shine);
                draw.shade(middle + x * 0.72, y + 2.0, 0xFF_6038, shine);
            }
            for step in (1..=4).map(f64::from) {
                draw.shade(middle + wide * 0.32, y - step * 2.0, AMBER, shine);
            }
        }
        let top = floor - f64::from(levels) * high;
        for step in 0..count {
            let far = f64::from(step) / f64::from(count);
            let (x, y) = (left + wide * far, top - slope(far));
            draw.dot(x, y, GOLD[0]);
            if levels == 2 {
                continue;
            }
            let wall = 13.0 - (x + 13.0).max(0.0) * 0.34;
            for up in (2..).step_by(2).map(f64::from).take_while(|&up| up < wall) {
                let is_window = (4.0..=8.0).contains(&up) && far > 0.3 && far < 0.7;
                if !is_window {
                    draw.shade(x, y - up, if up < 5.0 { GOLD[3] } else { AMBER }, 0.68);
                }
            }
            draw.dot(x, y - wall, GOLD[0]);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gable {
    Step,
    Bell,
    Peak,
}

pub fn canal(draw: &mut Drawing, part: f64) {
    const HOUSES: [(i32, i32, Gable, u32); 7] = [
        (10, 32, Gable::Step, 0xFF_724B),
        (11, 42, Gable::Bell, ICE[2]),
        (10, 36, Gable::Peak, 0xFF_CB36),
        (12, 46, Gable::Step, RED),
        (10, 32, Gable::Bell, GREEN),
        (11, 40, Gable::Peak, 0xFF_9242),
        (10, 34, Gable::Step, 0xA8_85FF),
    ];
    let turn = part * TAU;
    let mut left = -86;
    for (index, (half, high, gable, color)) in (0..).zip(HOUSES) {
        let (x, top) = (f64::from(left + half), 65 - high);
        left += half * 2 + 4;
        let (wide, house) = (f64::from(half), f64::from(index));
        for y in steps(top, 65, 2).map(f64::from) {
            draw.dot(x - wide, y, color);
            draw.dot(x + wide, y, color);
        }
        for side in [-1.0, 1.0] {
            for step in 0..=7 {
                let far = f64::from(step) / 7.0;
                let at = match gable {
                    Gable::Step => f64::from(half - 2 * (step / 2)),
                    Gable::Bell => 3.0 + (wide - 3.0) * (1.0 - far).powi(3),
                    Gable::Peak => wide * (1.0 - far),
                };
                let y = f64::from(top) - 1.8 * f64::from(step);
                draw.dot(x + side * at, y, CREAM);
                draw.shade(x + side * (at - 1.5), y + 1.5, color, 0.86);
            }
        }
        let roof = f64::from(top);
        if gable != Gable::Peak {
            draw.row(x - 3.0, x + 3.0, roof - 13.0, CREAM);
        }
        draw.dot(x, roof - 4.0, PALE);
        draw.dot(x, roof - 2.0, PALE);
        draw.row(x - wide, x + wide, 65.0, color);
        for floor in 0..high / 10 {
            let y = f64::from(57 - 10 * floor);
            draw.row_shade(x - wide + 2.0, x + wide - 2.0, y - 3.0, color, 0.6);
            for column in -1..=1 {
                let is_door = floor == 0 && column == 0;
                let at = x + f64::from(column * 6);
                let when = f64::from((index * 13 + floor * 5 + column * 3 + 17) % 29) / 39.0;
                let shine = if is_door { 1.0 } else { 0.16 + 0.84 * ease(part, when, when + 0.12) };
                for line in 0..if is_door { 4 } else { 3 } {
                    let y = y + f64::from(2 * line);
                    draw.shade(at - 1.0, y, if is_door { color } else { PALE }, shine);
                    draw.shade(at + 1.0, y, if is_door { color } else { GOLD[2] }, shine);
                }
            }
        }
        for line in (0..8).map(f64::from) {
            let sway = 2.0 * (line * 2.0 + turn * 2.0 + house).sin();
            for step in -4..=4 {
                let shine = 0.5 + 0.5 * (turn * 3.0 + line * 5.0 + f64::from(step) * 0.66 + house).cos();
                let color = if step % 3 != 0 { color } else { GOLD[1] };
                draw.shade(x + f64::from(step * 2) + sway, 69.0 + line * 2.0, color, shine * (1.0 - line / 9.0));
            }
        }
    }
    for at in (-54..=54).map(f64::from) {
        let shine = 0.64 + 0.35 * (at * 0.52 - turn * 2.0).cos();
        draw.shade(at * 2.0, 67.0 + (at / 4.0 + turn * 2.0).sin(), ICE[1], shine);
    }
}
