use std::f64::consts::{PI, TAU};

use super::super::brush::{AMBER, CREAM, GOLD, GREEN, ICE, RED, ease};
use super::{Drawing, steps};

pub fn sail(draw: &mut Drawing, turn: f64) {
    draw.sea(turn);
    let (x, top) = (25.0 * turn.sin(), 10.0 + (turn * 2.0).cos() * 2.0);
    for line in 0..24 {
        let y = top + f64::from(2 * line);
        draw.dot(x, y, AMBER);
        for step in (0..).take_while(|step| 2 * step < line).map(f64::from) {
            draw.dot(x - 4.0 - 2.0 * step, y, CREAM);
            if line > 6 {
                draw.dot(x + 4.0 + 2.0 * step, y, RED);
            }
        }
    }
    for line in 0..6 {
        for step in -16 + line..=16 - line {
            draw.dot(x + f64::from(2 * step), top + f64::from(49 + 2 * line), if line > 0 { ICE[2] } else { CREAM });
        }
    }
}

pub fn bridge(draw: &mut Drawing, turn: f64) {
    draw.sea(turn);
    for at in steps(-84, 84, 2) {
        let x = f64::from(at);
        let beyond = x.abs() - 48.0;
        let cable = if beyond > 0.0 { 17.0 + beyond } else { 48.0 - 31.0 * (x / 48.0).powi(2) };
        draw.dot(x, 58.0, AMBER);
        draw.shade(x, 60.0, ICE[0], 0.6 + 0.4 * (x * 0.08 - turn).cos());
        draw.dot(x, cable, GOLD[1]);
        if at % 8 == 0 {
            let is_tower = beyond == 0.0;
            let (mut y, bottom) = if is_tower { (10.0, 74.0) } else { (cable + 2.0, 57.0) };
            while y < bottom {
                draw.shade(x, y, if is_tower { CREAM } else { GOLD[3] }, if is_tower { 1.0 } else { 0.6 });
                y += 2.0;
            }
        }
    }
}

pub fn spire(draw: &mut Drawing, turn: f64) {
    for line in 0..38 {
        let half = line / 6 * 2;
        for x in steps(-half, half, 2) {
            let color = if x.abs() == half { CREAM } else { ICE[2] };
            draw.shade(f64::from(x), f64::from(8 + 2 * line), color, 0.7 + 0.3 * (turn - f64::from(line) * 0.2).cos());
        }
    }
    for tower in [-32.0_f64, -20.0, 20.0, 32.0] {
        for line in (0..).take_while(|&line| f64::from(line) < 31.0 - tower.abs() / 2.0) {
            let y = 82.0 - f64::from(line) * 2.0;
            draw.dot(tower - 4.0, y, GOLD[2]);
            draw.dot(tower + 4.0, y, GOLD[2]);
            if line % 2 == 0 {
                draw.dot(tower, y, AMBER);
            }
        }
    }
}

pub fn island(draw: &mut Drawing, turn: f64) {
    draw.sun(0.0, 39.0 + 5.0 * turn.cos(), 28);
    draw.sea(turn);
    for side in [-1.0, 1.0] {
        for line in 0..=23 {
            let (bend, y) = (11.0 * (f64::from(line) / 23.0).powi(2), f64::from(28 + line * 2));
            draw.dot(side * (44.0 + bend), y, AMBER);
            draw.dot(side * (46.0 + bend), y, GOLD[3]);
        }
        for leaf in -2..=2 {
            let leaf = f64::from(leaf);
            for step in 0..15 {
                let far = f64::from(step) / 14.0;
                let x = side * (44.0 + leaf * far * 13.0) + far * (turn + leaf).sin() * 4.0;
                let y = 28.0 - 39.0 * far + 20.0 * far * far + 8.0 * far * leaf.powi(2);
                draw.dot(x, y, GREEN);
                if step < 12 {
                    draw.dot(x, y + 2.0, 0x14_D997);
                }
            }
        }
    }
}

pub fn peak(draw: &mut Drawing, part: f64) {
    draw.sun(46.0, 50.0 - 20.0 * ease(part, 0.0, 1.0), 20);
    for line in 0..=27 {
        let down = f64::from(line);
        let half = 8.0 + down * 1.35 + down.powi(2) * 0.033;
        let mut x = -half;
        while x <= half {
            let is_snow = down < 8.0 + 1.6 * (x * 0.7).sin();
            let is_lit = x < -down;
            let color = if is_snow {
                CREAM
            } else if is_lit {
                ICE[1]
            } else {
                ICE[3]
            };
            draw.shade(x - 9.0, 25.0 + down * 2.0, color, if is_snow || is_lit { 1.0 } else { 0.62 });
            x += 2.0;
        }
    }
}

pub fn flower(draw: &mut Drawing, turn: f64) {
    for petal in 0..8 {
        let angle = f64::from(petal) * TAU / 8.0 + turn / 8.0;
        let long = 30.0 + 4.0 * (turn * 2.0).sin();
        for step in 0..44 {
            let around = f64::from(step) * TAU / 44.0;
            let far = 6.0 + long * (1.0 - around.cos()) / 2.0;
            for (line, color) in [(1.0, RED), (2.0, 0xFF_ABB1)] {
                let side = around.sin() * line * 3.5;
                draw.dot(angle.cos() * far - angle.sin() * side, 46.0 + angle.sin() * far + angle.cos() * side, color);
            }
        }
    }
    draw.sun(0.0, 46.0, 8);
}

pub fn clock(draw: &mut Drawing, part: f64) {
    for mark in 0..120 {
        let angle = f64::from(mark) * TAU / 120.0;
        let is_minute = mark % 10 != 0;
        for radius in steps(if is_minute { 34 } else { 26 }, 36, 2).map(f64::from) {
            draw.dot(angle.sin() * radius, 46.0 - angle.cos() * radius, if is_minute { AMBER } else { CREAM });
        }
    }
    for (slower, count) in [(1.0, 14), (12.0, 9)] {
        let angle = TAU * (ease(part, 0.0, 1.0) - 1.0) / slower;
        for step in (0..count).map(f64::from) {
            draw.dot(2.0 * step * angle.sin(), 46.0 - 2.0 * step * angle.cos(), CREAM);
        }
    }
}

pub fn aurora(draw: &mut Drawing, turn: f64) {
    for at in (-52..=52).map(f64::from) {
        let base = 55.0 + 12.0 * (at * 0.095 + turn).cos() + 6.0 * (at / 5.0 - turn).sin();
        for line in 0..16 {
            let up = f64::from(line);
            draw.shade(at * 2.0 + up * 0.6, base - 2.0 * up, if line < 7 { GREEN } else { ICE[3] }, 1.0 - up / 18.0);
        }
        draw.dot(at * 2.0, 77.0 - 6.0 * (at / 8.0).cos().powi(2), ICE[0]);
    }
}

pub fn tower(draw: &mut Drawing, turn: f64) {
    for side in [-1.0, 1.0] {
        for line in 0..=37 {
            let down = f64::from(line);
            let (half, y) = (1.0 + (down / 37.0).powf(2.8) * 32.0, 8.0 + down * 2.0);
            let shine = 0.78 + 0.22 * (down * 0.5 - turn * 3.0).cos();
            for (step, color) in (0..).map(f64::from).zip(GOLD) {
                draw.shade(side * (half + step * down / 56.0), y, color, shine);
            }
            draw.dot(side * half * 0.66, y, AMBER);
            if line == 21 || line == 30 {
                for x in (0..).map(|step| f64::from(2 * step)).take_while(|&x| x < half + 7.0) {
                    draw.dot(side * x, y, CREAM);
                    draw.dot(side * x, y + 2.0, AMBER);
                }
            }
        }
        for x in (1..20).map(f64::from) {
            draw.dot(side * x, 82.0 - (400.0 - x * x).sqrt() * 0.72, GOLD[1]);
        }
    }
}

pub fn ball(draw: &mut Drawing, part: f64) {
    let middle = 33.0 + 25.0 * ease(part, 0.18, 0.91);
    for line in 0..38 {
        draw.dot(0.0, f64::from(8 + line * 2), ICE[2]);
    }
    for line in -10_i32..=10 {
        let angle = f64::from(line) * PI / 20.0;
        for column in 0..36 {
            let around = (f64::from(column) / 36.0 + part * 0.5) * TAU;
            if around.cos() < 0.0 {
                continue;
            }
            let color = if (line + column) % 4 == 0 {
                CREAM
            } else if line % 2 != 0 {
                ICE[2]
            } else {
                RED
            };
            draw.dot(25.0 * angle.cos() * around.sin(), middle + 25.0 * angle.sin(), color);
        }
    }
}
