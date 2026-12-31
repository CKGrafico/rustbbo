use std::f64::consts::{PI, TAU};

use super::brush::{AMBER, Brush, CREAM, GREEN, PALE, Particle, between, clamp, ease};
use super::crowd::{Face, Place};
use super::show::{Billboard, Spot};

const RISES: f64 = 0.79;
const LONGEST: f64 = 3.25;
const SUN: u32 = 0xFF_CB36;
const AQUA: u32 = 0x84_F9FB;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Round,
    Willow,
    Portrait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Behind {
    Title,
    Nothing,
}

struct Burst {
    at: (f64, f64),
    radius: f64,
    color: u32,
    first: usize,
    behind: Behind,
    shape: Shape,
}

struct Launch {
    from: (f64, f64),
    to: (f64, f64),
    color: u32,
    behind: Behind,
}

fn roof(boards: &[Billboard], side: f64, width: f64) -> (f64, f64) {
    let (name, x, y) = if side < 0.0 {
        ("picnic_c.png", 366.0, 93.0)
    } else if side > 0.0 {
        ("picnic_a.png", 444.0, 263.0)
    } else {
        ("picnic_b.png", 365.0, 31.0)
    };
    if let Some(board) = boards.iter().find(|board| board.name == name) {
        let at = (board.x + x * board.scale, board.y + y * board.scale);
        if (at.0 - 240.0).abs() < width / 2.0 && at.1 > 115.0 && at.1 < 294.0 {
            return at;
        }
    }
    (240.0 + 105.0 * side, if side == 0.0 { 123.0 } else { 145.0 })
}

fn sign(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value.signum() }
}

fn launch(brush: &mut Brush, seconds: f64, launch: &Launch) {
    let Launch { from, to, color, behind } = launch;
    for spark in 0..31 {
        let late = f64::from(spark);
        let part = 1.0 + seconds / RISES - late * 0.014;
        if part <= 0.0 {
            break;
        }
        let x = between(from.0, to.0, part) + sign(to.0 - 240.0) * 17.0 * (PI * part).sin();
        let y = between(from.1, to.1, 1.0 - (1.0 - part).max(0.0).powf(1.62));
        let clear = if *behind == Behind::Title { brush.out_of_the_title((x, y)) } else { 1.0 };
        brush.ember((x, y), if spark > 8 { *color } else { PALE }, 1.48 - late * 0.036, clear * (1.0 - late / 31.0));
        if spark == 0 {
            brush.sparkle((x, y), 4.0, clear);
        }
    }
}

fn burst(brush: &mut Brush, particles: &[Particle], seconds: f64, burst: &Burst) {
    if seconds > LONGEST {
        return;
    }
    let Burst { at: (x, y), radius, color, first, behind, shape } = *burst;
    let is_willow = shape == Shape::Willow;
    let flash = 1.0 - ease(seconds, 0.05, 0.56);
    brush.halo((x, y), radius * 1.3, color, 0.14 * (1.0 - ease(seconds, 0.62, 2.44)) + 0.18 * flash);
    brush.halo((x, y), radius * 0.47, PALE, 0.28 * flash);
    brush.halo((x, 184.0), 111.0, color, 0.24 * (1.0 - ease(seconds, 0.0, 1.55)));
    let count = match shape {
        Shape::Willow => 36,
        Shape::Portrait => 54,
        Shape::Round => 86,
    };
    for index in 0..count {
        let particle = &particles[first + index];
        let left = if is_willow {
            1.0 - ease(seconds, 1.77 + particle.delay * 0.85, LONGEST)
        } else {
            1.0 - ease(seconds, 0.56 + particle.delay * 0.64, 1.55 + particle.size * 0.9)
        };
        if left < 0.01 {
            continue;
        }
        let angle = TAU * index as f64 / count as f64 + particle.drift * 0.05;
        let far = radius * if shape == Shape::Portrait { 0.9 + 0.21 * particle.radius } else { 0.43 + 0.75 * particle.radius };
        let across = angle.cos() * far;
        let down = angle.sin() * far * if is_willow { 0.62 } else { 0.94 };
        let tail = if is_willow { 22 } else { 6 };
        for step in 0..tail {
            let late = f64::from(step);
            let then = seconds - late * if is_willow { 0.035 } else { 0.041 };
            if then < 0.0 {
                break;
            }
            let speed = match shape {
                Shape::Willow => 1.5,
                Shape::Portrait => 3.6,
                Shape::Round => 2.12,
            };
            let open = 1.0 - (-then * speed).exp();
            let at = (x + across * open, y + down * open + if is_willow { 18.0 } else { 10.0 } * then * then);
            let clear = if behind == Behind::Title { brush.out_of_the_title(at) } else { 1.0 };
            let shown = clear * left * (1.0 - late / f64::from(tail)) * (1.0 - ease(at.1, 145.0, 190.0));
            if shown < 0.01 {
                continue;
            }
            let shine = if is_willow { 0.7 + 0.3 * (22.0 * then + particle.angle).cos() } else { 1.0 };
            let color = if step == 0 && particle.delay > 0.43 { CREAM } else { color };
            brush.ember(at, color, if step == 0 { 1.14 } else { 0.77 }, shown * shine);
        }
    }
}

pub struct Sky<'s> {
    pub particles: &'s [Particle],
    pub places: &'s [Place],
    pub boards: &'s [Billboard<'s>],
    pub blankets: &'s [Spot],
}

impl Sky<'_> {
    pub fn finale(&self, brush: &mut Brush, seconds: f64) {
        let after = seconds - 30.0;
        let reach = (brush.width * 0.5).min(244.0);
        for side in [-1.0, 1.0] {
            self.sides(brush, after, side, reach);
        }
        for place in self.places {
            let then = seconds - place.at;
            if then < -0.5 {
                break;
            }
            if then < place.interval + 0.45 {
                self.place(brush, place, then);
            }
        }
        for step in -2_i32..=2 {
            let (lane, far) = (f64::from(step), f64::from(step.abs()));
            let then = after - 27.55 - far * 0.13;
            if then < -0.6 {
                continue;
            }
            let at = (240.0 + lane * reach * 0.366, 33.0 + far * 15.0);
            if then < 0.0 {
                let from = roof(self.boards, sign(lane), brush.width);
                launch(brush, then * RISES / 0.6, &Launch { from, to: at, color: AMBER, behind: Behind::Nothing });
            } else {
                let color = if step % 2 != 0 { GREEN } else { SUN };
                let first = (700 + 110 * step) as usize;
                let shape = Shape::Willow;
                burst(brush, self.particles, then, &Burst { at, radius: 62.0, color, first, behind: Behind::Nothing, shape });
            }
        }
        if after >= 27.6 {
            self.rain(brush, after, reach);
        }
    }

    fn sides(&self, brush: &mut Brush, after: f64, side: f64, reach: f64) {
        let is_left = side < 0.0;
        let color = if is_left { GREEN } else { SUN };
        let x = 240.0 + side * reach * 0.76;
        let from = roof(self.boards, side, brush.width);
        let behind = Behind::Title;
        if after < 3.0 {
            let first = if is_left { 161 } else { 516 };
            let shape = Shape::Round;
            burst(brush, self.particles, after, &Burst { at: (x, 47.0), radius: reach * 0.3, color, first, behind, shape });
            if after < 0.6 {
                launch(brush, (after / 0.6 - 1.0) * RISES, &Launch { from, to: (x, 88.0), color: AMBER, behind });
            } else {
                let first = if is_left { 454 } else { 610 };
                let second = Burst { at: (x, 88.0), radius: reach * 0.23, color: AQUA, first, behind, shape };
                burst(brush, self.particles, after - 0.6, &second);
            }
        }
        if self.places.len() >= 10 {
            return;
        }
        for shot in 0..10_usize {
            let then = after - 2.5 - shot as f64 * 2.5 - if is_left { 0.0 } else { 0.7 };
            if then < -0.5 {
                break;
            }
            let at = (x, (44 + shot * 17 % 46) as f64);
            let behind = Behind::Nothing;
            if then < 0.0 {
                launch(brush, then * RISES / 0.5, &Launch { from, to: at, color, behind });
            } else {
                let first = if is_left { 179 + shot * 101 } else { 181 + shot * 101 };
                burst(brush, self.particles, then, &Burst { at, radius: reach * 0.24, color, first, behind, shape: Shape::Willow });
            }
        }
    }

    fn rain(&self, brush: &mut Brush, after: f64, reach: f64) {
        for (index, particle) in self.particles.iter().take(520).enumerate() {
            let part = ease(after, 27.6 + particle.delay * 0.66, 29.24 + particle.size * 0.64);
            if part <= 0.0 || part >= 1.0 {
                continue;
            }
            let blanket = self.blankets.get(index % self.blankets.len().max(1));
            let (x, y) = blanket.map_or((240.0, 214.0), |blanket| (blanket.x, blanket.foot));
            let x = between(240.0 + reach * particle.cos * particle.radius, x, part);
            let y = between(44.0 + 31.0 * particle.sin, y, part * part);
            let color = if index % 4 != 0 { AMBER } else { CREAM };
            brush.ember((x, y), color, 0.9 + particle.size * 0.6, (PI * part).sin());
        }
    }

    fn place(&self, brush: &mut Brush, place: &Place, then: f64) {
        let (wave, lane, columns) = (place.wave as f64, place.lane as f64, place.columns as f64);
        let room = (brush.width * 0.96).min(472.0).min(columns * 123.0) / columns;
        let across = (lane + 0.5 - columns / 2.0) * room;
        let at = (240.0 + across, 62.0 + (wave * 1.77 + lane * 1.92).cos() * 10.0);
        let (color, behind) = (place.color, Behind::Nothing);
        if then < 0.0 {
            let from = roof(self.boards, sign(across), brush.width);
            return launch(brush, then * RISES / 0.5, &Launch { from, to: at, color, behind });
        }
        let first = 43 + (place.wave * 97 + place.lane * 151) % 1200;
        let radius = (room * 0.5).min(59.0);
        let Some(face) = &place.face else {
            let shape = Shape::Willow;
            return burst(brush, self.particles, then * 2.4 / place.interval, &Burst { at, radius, color, first, behind, shape });
        };
        let speed = (place.interval / 1.25).min(1.0);
        let shape = Shape::Portrait;
        burst(brush, self.particles, then * 2.25 / speed, &Burst { at, radius, color, first, behind, shape });
        self.face(brush, (place, face), (then, speed), (at, room, first));
    }

    fn face(
        &self,
        brush: &mut Brush,
        (place, face): (&Place, &Face),
        (then, speed): (f64, f64),
        ((x, y), room, first): ((f64, f64), f64, usize),
    ) {
        let high = (room * 0.84 * face.height / face.width).min(83.0);
        let cell = high / face.height;
        for (index, star) in face.stars.iter().enumerate() {
            let particle = &self.particles[(first + index) % self.particles.len()];
            let since = then / speed - particle.delay * 0.025;
            if since <= 0.0 {
                continue;
            }
            let gone = ((then - place.interval) / speed + 0.46 - 0.24 * particle.delay).max(0.0);
            if gone >= 0.69 {
                continue;
            }
            let (open, fall) = (1.0 - (-since * 15.0).exp(), gone * gone);
            let right = star.x * high * open + particle.cos * (cell * 0.08 + 25.0 * gone);
            let down = star.y * high * open + particle.sin * 12.0 * gone + fall * (65.0 + 96.0 * particle.size);
            let shine = (0.86 + 0.14 * (particle.angle + since * 9.0).cos()) * (1.0 - ease(gone, 0.02, 0.58));
            let shown = (0.25 + 0.75 * star.brightness) * shine * ease(since, 0.0, 0.13);
            let at = (x + right, y + down);
            brush.ember(at, if gone > 0.17 { place.color } else { star.color }, cell * (0.45 + 0.09 * particle.radius), shown);
            if index % 7 == 0 && gone > 0.06 {
                brush.ember((at.0, at.1 - 14.0 * gone), AMBER, 0.82, shown * 0.58);
            }
            if index % 83 == 0 {
                brush.sparkle(at, 3.2, clamp(shown * shine.max(0.0).powi(16)));
            }
        }
    }
}
