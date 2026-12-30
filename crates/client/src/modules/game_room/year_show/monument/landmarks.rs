use std::f64::consts::{PI, TAU};

use super::super::brush::{CREAM, GOLD, GREEN, ICE, PALE, RED, ease};
use super::{Drawing, steps};

pub fn sugarloaf(draw: &mut Drawing, part: f64) {
    let turn = part * TAU;
    draw.sun(-84.0, 26.0 - 5.0 * (turn / 2.0).sin(), 16);
    for (middle, high, wide) in [(-69.0, 20.0, 27.0), (49.0, 53.0, 29.0)] {
        for step in 0..=44 {
            let far = f64::from(step) / 44.0;
            let y = 66.0 - high * (far * PI / 2.0).cos();
            let half = wide * (0.63 * (far * PI / 2.0).sin() + 0.62 * far.powi(5));
            let x = middle + 6.0 * far * far;
            draw.dot(x - half, y, PALE);
            draw.dot(x + half, y, GREEN);
            if step > 6 && step % 2 == 0 {
                for line in 1..8 {
                    let at = f64::from(line);
                    draw.shade(x - half + half * at / 4.0, y, if line < 3 { 0x99_FC43 } else { 0x16_DCA2 }, 0.8 - at * 0.07);
                }
            }
        }
    }
    let cable = |far: f64| 38.0 - 32.0 * far + 20.0 * far * (1.0 - far);
    for step in (0..=60).map(f64::from) {
        draw.shade(-69.0 + 118.0 * step / 60.0, cable(step / 60.0), ICE[0], 0.84);
    }
    for x in [-69.0, 49.0] {
        let y = if x < 0.0 { 38 } else { 6 };
        draw.row(x - 4.0, x + 4.0, f64::from(y), CREAM);
        for y in steps(y + 2, y + 8, 2) {
            draw.dot(x, f64::from(y), GOLD[1]);
        }
    }
    let far = 0.32 + 0.43 * ease(part, 0.0, 1.0);
    let (x, y) = (-69.0 + 118.0 * far, cable(far));
    for step in (1..=3).map(f64::from) {
        draw.dot(x, y + 2.0 * step, CREAM);
    }
    draw.row(x - 8.0, x + 8.0, y + 7.0, 0xFF_4445);
    for line in steps(9, 13, 2).map(f64::from) {
        for step in steps(-8, 8, 2) {
            draw.dot(x + f64::from(step), y + line, if step % 8 != 0 { ICE[1] } else { CREAM });
        }
    }
    draw.row(x - 8.0, x + 8.0, y + 15.0, 0xFF_4445);
    draw.row(x - 6.0, x + 6.0, y + 17.0, RED);
    for at in (-48..=48).map(f64::from) {
        let wave = 2.6 * (at * 0.36 + turn).sin();
        for (line, color) in [CREAM, ICE[1], ICE[2], ICE[3]].into_iter().enumerate() {
            draw.shade(2.0 * at, 69.0 + line as f64 * 4.0 + wave, color, 0.8 + 0.2 * (at * 0.22 - turn).cos());
        }
    }
}

pub fn cathedral(draw: &mut Drawing, turn: f64) {
    for at in -54_i32..=54 {
        let (x, far) = (f64::from(at), f64::from(at.abs()));
        if at.abs() < 12 {
            continue;
        }
        let base = 25.0 + 6.0 * (x * 0.15 + turn).cos() + 3.0 * (x * 0.25 - turn).sin() + 6.0 * ease(far, 33.0, 47.0);
        let shown = ease(far, 12.0, 24.0) * (1.0 - ease(far, 45.0, 55.0));
        for line in 0..10 {
            let up = f64::from(line);
            let y = base - 1.35 * up;
            let clear = 1.0 - ease(y, 24.0, 30.0) * (1.0 - ease(far, 19.0, 26.0));
            draw.shade(x * 2.0 + 0.5 * up, y, if line < 4 { GREEN } else { ICE[3] }, (1.0 - up / 11.0) * shown * clear);
        }
    }
    for middle in [-55_i32, -34, 0, 34, 55] {
        let (x, is_main) = (f64::from(middle), middle == 0);
        let (wide, high) = if is_main { (15, 14.0) } else { (7, 7.0) };
        let floor = match middle.abs() {
            0 => 28,
            34 => 43,
            _ => 48,
        };
        let (base, half) = (f64::from(floor), f64::from(wide));
        let top = base - high;
        draw.dome(x, base, half, high, GREEN);
        for up in steps(2, if is_main { 10 } else { 6 }, 2) {
            draw.dot(x, top - f64::from(up), GOLD[1]);
        }
        draw.row(x - 2.0, x + 2.0, top - if is_main { 7.0 } else { 4.0 }, GOLD[1]);
        draw.row(x - half - 1.0, x + half + 1.0, base + 2.0, CREAM);
        for step in steps(if is_main { -15 } else { -6 }, wide, if is_main { 5 } else { 4 }) {
            for y in steps(floor + 4, if is_main { 40 } else { 56 }, 2) {
                draw.dot(x + f64::from(step), f64::from(y), ICE[0]);
            }
        }
    }
    for side in [-1.0, 1.0] {
        for step in (0..=15).map(f64::from) {
            draw.dot(side * step * 2.0, 40.0 + step * 0.85, CREAM);
            draw.shade(side * step * 2.0, 43.0 + step * 0.85, ICE[2], 0.6);
        }
        for at in steps(30, 68, 2) {
            let x = f64::from(at) * side;
            draw.dot(x, 58.0, CREAM);
            draw.dot(x, 60.0, ICE[2]);
            if at % 6 == 0 {
                for y in steps(63, 73, 2) {
                    draw.dot(x, f64::from(y), ICE[0]);
                }
            } else if at % 6 == 2 {
                for y in steps(65, 69, 2) {
                    draw.shade(x, f64::from(y), GOLD[1], 0.72);
                }
            }
        }
        for at in [5.0, 14.0, 23.0] {
            let x = at * side;
            draw.row(x - 3.0, x + 3.0, 58.0, CREAM);
            for y in steps(60, 74, 2) {
                draw.dot(x - 1.0, f64::from(y), CREAM);
                draw.dot(x + 1.0, f64::from(y), ICE[1]);
            }
        }
    }
    draw.row(-30.0, 30.0, 55.0, CREAM);
    draw.row(-70.0, 70.0, 76.0, CREAM);
    for line in 0..3 {
        let down = line as f64;
        draw.row(-32.0 - down * 5.0, 32.0 + down * 5.0, 78.0 + 2.0 * down, ICE[line + 1]);
    }
}

pub fn bosphorus(draw: &mut Drawing, turn: f64) {
    draw.dome(0.0, 31.0, 16.0, 13.0, ICE[1]);
    for y in steps(11, 17, 2) {
        draw.dot(0.0, f64::from(y), GOLD[1]);
    }
    for side in [-1.0, 1.0] {
        draw.dome(side * 20.0, 38.0, 8.0, 6.0, ICE[2]);
        draw.dome(side * 81.0, 37.0, 8.0, 8.0, ICE[3]);
        for (at, top, bottom) in [(31.0, 5, 42), (43.0, 13, 36), (92.0, 19, 49)] {
            let x = side * at;
            for y in steps(top, bottom, 2) {
                let half = (f64::from(y - top) / 8.0).min(1.0);
                draw.dot(x - half, f64::from(y), if y < top + 8 { GOLD[1] } else { ICE[1] });
                draw.dot(x + half, f64::from(y), ICE[3]);
            }
            for down in [10, 18] {
                draw.row(x - 3.0, x + 3.0, f64::from(top + down), CREAM);
            }
        }
        for at in steps(2, 26, 4) {
            let end = 48.0 - 23.0 * (f64::from(at) / 56.0).powi(2);
            for y in steps(if at < 12 { 34 } else { 40 }, 82, 2).take_while(|&y| f64::from(y) <= end) {
                draw.shade(f64::from(at) * side, f64::from(y), GOLD[1], if y <= 40 { 0.86 } else { 0.48 });
            }
        }
        for at in steps(76, 88, 4) {
            let end = 25.0 + f64::from(at - 56) * 0.62;
            for y in steps(39, 82, 2).take_while(|&y| f64::from(y) <= end) {
                draw.shade(f64::from(at) * side, f64::from(y), ICE[0], 0.55);
            }
        }
    }
    for step in -52..=52 {
        let at: i32 = step * 2;
        let (x, far) = (f64::from(at), f64::from(at.abs()));
        let cable = if at.abs() <= 56 { 51.0 - 23.0 * (far / 56.0).powi(2) } else { 28.0 + (far - 56.0) * 0.62 };
        let shine = 0.5 + 0.5 * (x * 0.058 - turn * 2.0).cos();
        draw.dot(x, cable, RED);
        draw.dot(x, 60.0, GOLD[1]);
        draw.shade(x, 62.0, CREAM, 0.32 + 0.68 * shine);
        if at.abs() == 56 {
            for y in steps(20, 71, 2) {
                draw.dot(x - 1.0, f64::from(y), CREAM);
                draw.dot(x + 1.0, f64::from(y), RED);
            }
        } else if step % 3 == 0 {
            let mut y = cable + 2.0;
            while y < 59.0 {
                draw.shade(x, y, 0xFF_5447, 0.42 + 0.58 * shine);
                y += 2.0;
            }
        }
        for line in 0..4 {
            let down = line as f64;
            let wave = (f64::from(step) / 4.0 + turn + down).sin();
            let is_lit = (at.abs() - 56).abs() < 6 || (at.abs() < 21 && step % 3 == 0);
            let color = if is_lit { GOLD[1] } else { ICE[line % 2 + 2] };
            draw.shade(x + wave * 2.0, 71.0 + down * 3.0 + wave, color, 0.55 + wave * 0.35);
        }
    }
}
