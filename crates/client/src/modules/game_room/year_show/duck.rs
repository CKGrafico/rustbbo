use std::f64::consts::{PI, TAU};

use super::brush::{GOLD, ICE, between, clamp, ease};
use super::shapes::{Heart, Point};

const COLUMNS: usize = 47;
const ROWS: usize = 40;
const CELL: f64 = 2.12;

struct Solid {
    at: (f64, f64, f64),
    size: (f64, f64, f64),
    color: Option<u32>,
    opacity: f64,
    light: f64,
}

const fn solid(at: (f64, f64, f64), size: (f64, f64, f64)) -> Solid {
    Solid { at, size, color: None, opacity: 1.0, light: 0.0 }
}

const fn colored(at: (f64, f64, f64), size: (f64, f64, f64), color: u32, opacity: f64) -> Solid {
    Solid { at, size, color: Some(color), opacity, light: 0.0 }
}

const BODY: [Solid; 9] = [
    solid((-5.0, 15.0, 0.0), (34.0, 21.0, 24.0)),
    solid((-27.0, 10.0, 0.0), (14.0, 13.0, 16.0)),
    solid((-35.0, 4.0, 0.0), (8.0, 7.0, 9.0)),
    solid((-41.0, 0.0, 0.0), (4.6, 4.4, 6.0)),
    solid((11.0, -15.0, 0.0), (22.0, 22.0, 21.0)),
    solid((4.0, -34.0, 0.0), (7.0, 5.0, 6.0)),
    solid((-1.0, -38.0, 0.0), (4.0, 3.8, 4.0)),
    colored((31.0, -8.0, 0.0), (12.0, 4.6, 11.0), 0xFB_3E18, 0.64),
    colored((34.0, -12.0, 0.0), (13.0, 3.8, 12.7), 0xFF_751C, 1.0),
];

pub struct Duck {
    is_edge: Vec<bool>,
    heart: Vec<Point>,
    depth: Vec<f64>,
    grid: Vec<Point>,
    points: Vec<Point>,
}

fn drift(turn: f64) -> f64 {
    let turn = turn.max(0.0);
    -2.0 + 22.0 * (PI * turn).sin() - 3.2 * (TAU * turn).sin() - 16.0 * ease(turn, 0.53, 1.0)
}

fn wave(x: f64, turn: f64) -> f64 {
    22.0 - 2.4 * (x * 0.087 - 2.0 * turn).cos() + 1.15 * (x * 0.18 + turn).sin()
}

impl Duck {
    pub fn new(heart: &Heart) -> Self {
        let cell = |index: usize| Point {
            x: ((index % COLUMNS) as f64 - 23.0) * CELL,
            y: ((index / COLUMNS) as f64 - 21.0) * CELL,
            color: 0,
            opacity: 1.0,
        };
        Self {
            is_edge: heart.is_edge.clone(),
            heart: heart.points.clone(),
            depth: vec![f64::NEG_INFINITY; COLUMNS * ROWS],
            grid: (0..COLUMNS * ROWS).map(cell).collect(),
            points: Vec::new(),
        }
    }

    pub fn at(&mut self, seconds: f64) -> &[Point] {
        let part = (seconds - 9.21) / 3.81;
        let turn = part * TAU;
        let angle = -0.16 - (PI - 0.32) * between(part, ease(part, 0.0, 1.0), 0.68);
        let sink = 22.0 * (1.0 - ease(seconds, 7.42, 8.64));
        let side = angle.sin().powi(2);
        let x = drift(part);
        self.points.clear();
        if seconds < 8.94 {
            self.melt(seconds, turn, sink);
        }
        if seconds > 7.74 {
            self.float(angle, turn, x, seconds, sink);
        }
        if seconds > 7.37 {
            self.water(x, turn, side, seconds, sink);
        }
        &self.points
    }

    fn shade(&mut self, x: f64, y: f64, color: u32, opacity: f64) {
        self.points.push(Point { x, y, color, opacity });
    }

    fn melt(&mut self, seconds: f64, turn: f64, sink: f64) {
        let (soft, thin) = (ease(seconds, 7.24, 8.53), ease(seconds, 8.49, 8.94));
        for index in 0..self.heart.len() {
            let (point, is_edge, number) = (self.heart[index], self.is_edge[index], index as f64);
            let late = seconds - 0.008 * point.x.hypot(point.y + 4.0) - 0.04 * (number * 3.38).sin();
            let shown = if is_edge { 1.0 - thin } else { 1.0 - ease(late, 7.62, 7.94) };
            if shown <= 0.0 {
                continue;
            }
            let grown = 1.0 + 0.18 * soft + thin * (0.07 + 0.06 * (number * 3.38).sin());
            let x = point.x * grown + thin * 6.0 * (number * 2.8).sin();
            let y = -1.0 + point.y * grown - 2.0 * soft + 4.0 * thin * (number * 1.8).cos();
            let under = sink + wave(x, turn) - y;
            let dry = 1.0 - ease(seconds, 7.36, 7.97) * (1.0 - clamp(under / 3.0));
            let color = if is_edge || late < 7.57 {
                point.color
            } else if late < 7.7 {
                0xFF_8B38
            } else {
                GOLD[1]
            };
            self.shade(x, y, color, shown * dry * if is_edge { 1.0 - 0.18 * soft } else { 1.0 });
        }
    }

    fn float(&mut self, angle: f64, turn: f64, x: f64, seconds: f64, sink: f64) {
        let bob = turn * 1.91 + 0.52 + 0.29 * turn.sin();
        let y = -4.0 - 4.7 * bob.cos() + 1.4 * (turn * 2.8).sin() + 6.0 * (1.0 - ease(seconds, 8.48, 9.21));
        let lean = 0.105 * (bob - 0.9).sin() - 0.042 * (turn * 2.6).cos();
        let grown = 1.0 + 0.075 * angle.sin().powi(2);
        let (cos, sin) = (grown * lean.cos(), grown * lean.sin());
        self.surface(angle, 2.1 * (bob - 1.6).sin());
        for index in 0..self.grid.len() {
            if self.depth[index] == f64::NEG_INFINITY {
                continue;
            }
            let point = self.grid[index];
            let across = x + point.x * cos - (point.y - 15.0) * sin;
            let down = y + 15.0 + point.x * sin + (point.y - 15.0) * cos;
            let under = sink + wave(across, turn) - down;
            if under <= 0.0 {
                continue;
            }
            let late = 0.0065 * across.hypot(down + 4.0);
            let shown = ease(seconds, 7.74 + late, 8.04 + late);
            self.shade(across, down, point.color, point.opacity * clamp(under / 2.0) * shown);
        }
    }

    fn water(&mut self, x: f64, turn: f64, side: f64, seconds: f64, sink: f64) {
        let middle = (x - 4.0 * (turn / 2.0).cos()) * ease(seconds, 7.9, 8.55);
        for step in (-48..=48).map(f64::from) {
            let across = step * 2.0;
            let (top, late) = (sink + wave(across, turn), across.abs() * 0.0065);
            let shown = (1.0 - ease(across.abs(), 67.0, 97.0)) * ease(seconds, 7.37 + late, 7.92 + late);
            self.shade(across, top, ICE[0], shown * (0.83 + 0.17 * (step * 0.44 + turn * 3.0).cos()));
            self.shade(across, top + 2.0, 0x21_EACB, shown);
            self.shade(across, top + 4.0, ICE[2], 0.73 * shown);
            for line in 0..6 {
                let down = line as f64;
                let sway = (step / 5.0 + turn * 2.0 + down * 1.4).sin();
                let shine = (turn * 3.0 - step * 0.45 + down * 4.0).cos();
                let is_mirror = (across - middle - 4.0 * sway).abs() < 32.0 - 9.0 * side - 2.7 * down + shine * 5.0;
                let color = if !is_mirror {
                    ICE[line % 2 + 2]
                } else if seconds < 7.94 + 0.09 * sway + 0.035 * down {
                    0xFF_4975
                } else {
                    GOLD[line % 3 + 1]
                };
                let opacity = shown * (1.0 - down / 6.0) * (0.52 + 0.46 * shine);
                self.shade(across + 2.0 * sway, sink + 30.0 + 4.0 * down + sway * 1.7, color, opacity);
            }
        }
        for splash in [0.19, 0.755] {
            let part = (turn / TAU - splash) / 0.24;
            if part <= 0.0 || part >= 1.0 {
                continue;
            }
            let from = drift(splash);
            for drop in 0..6 {
                let third = f64::from(drop % 3);
                let far = (part - 0.045 * third) / 0.54;
                if far <= 0.0 || far >= 1.0 {
                    continue;
                }
                let side = if drop % 2 != 0 { 1.0 } else { -1.0 };
                let x = from + side * (31.0 + far * (14.0 + 5.0 * third));
                let y = 24.0 - (11.0 + third * 5.0) * 4.0 * far * (1.0 - far);
                self.shade(x, y, ICE[0], (PI * far).sin());
                self.shade(x, y + 2.0, ICE[2], 0.6 * (PI * far).sin());
            }
            let radius = 28.0 + 60.0 * part;
            let shown = 0.78 * ease(part, 0.0, 0.13) * (1.0 - ease(part, 0.32, 1.0));
            for step in 0..100 {
                let angle = TAU * f64::from(step) / 100.0;
                let (x, y) = (radius * angle.cos(), radius * 0.17 * angle.sin());
                if y >= 0.0 || x.abs() >= 43.0 {
                    self.shade(from + x, 27.0 + y, ICE[1], shown);
                }
            }
        }
    }

    fn surface(&mut self, angle: f64, flap: f64) {
        self.depth.fill(f64::NEG_INFINITY);
        for part in &BODY {
            self.solid(angle, part);
        }
        let (cos, sin) = (angle.cos(), angle.sin());
        let front = sin.powi(2);
        for side in [-1.0, 1.0] {
            let wing = |at, size| Solid { light: 0.16, ..solid(at, size) };
            self.solid(angle, &wing((-8.0, 14.0, side * 19.0), (18.0, 11.0, 6.6)));
            self.solid(angle, &wing((-18.0, 10.0 + flap, side * 20.0), (11.0, 6.0, 5.0)));
            let (x, z) = (21.0 + 9.0 * front, side * (17.8 - 7.0 * front));
            self.solid(angle, &colored((x, -20.0, z), (4.4, 5.2, 4.4), 0x35_4075, 0.14));
            if (z.atan2(x - 11.0) - angle).sin() > 0.48 {
                let at = (x - 3.6 * sin - cos, -22.0, z + 3.6 * cos - sin);
                self.solid(angle, &colored(at, (1.65, 1.65, 1.65), 0xFF_FCEA, 1.0));
            }
            let cheek = (14.0 + 12.0 * front, -12.0, side * (19.0 - 3.0 * front));
            self.solid(angle, &colored(cheek, (3.4, 2.3, 3.2), 0xFF_7841, 1.0));
        }
    }

    fn solid(&mut self, angle: f64, part: &Solid) {
        let (cos, sin) = (angle.cos(), angle.sin());
        let (f, l, b) = part.at;
        let (wide, high, deep) = part.size;
        let middle = cos * f + sin * b;
        let behind = -sin * f + cos * b;
        let across = sin.powi(2) / wide.powi(2) + cos.powi(2) / deep.powi(2);
        let mixed = cos * sin * (1.0 / deep.powi(2) - 1.0 / wide.powi(2));
        let along = cos.powi(2) / wide.powi(2) + sin.powi(2) / deep.powi(2);
        let half = (cos * wide).hypot(sin * deep);
        let from = (((middle - half) / CELL).ceil() + 23.0).max(0.0) as usize;
        let to = (((middle + half) / CELL).floor() + 23.0).min(46.0);
        if to < 0.0 {
            return;
        }
        for row in 0..ROWS {
            let down = (self.grid[row * COLUMNS].y - l) / high;
            if down.abs() > 1.0 {
                continue;
            }
            for index in row * COLUMNS + from..=row * COLUMNS + to as usize {
                let x = self.grid[index].x - middle;
                let inside = (x * mixed).powi(2) - across * (x.powi(2) * along + down.powi(2) - 1.0);
                if inside < 0.0 {
                    continue;
                }
                let depth = (inside.sqrt() - x * mixed) / across;
                if depth + behind <= self.depth[index] {
                    continue;
                }
                self.depth[index] = depth + behind;
                let shine = part.light - down * 0.8 - (along * x + mixed * depth) * wide * 0.38;
                let shade = if shine > 0.74 {
                    0
                } else if shine > 0.18 {
                    1
                } else if shine > -0.51 {
                    2
                } else {
                    3
                };
                let cell = &mut self.grid[index];
                (cell.color, cell.opacity) = (part.color.unwrap_or(GOLD[shade]), part.opacity);
            }
        }
    }
}
