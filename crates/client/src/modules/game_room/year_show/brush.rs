use std::f64::consts::TAU;

pub const CREAM: u32 = 0xFF_F8E6;
pub const PALE: u32 = 0xFF_F3AE;
pub const AMBER: u32 = 0xFF_B759;
pub const GREEN: u32 = 0x51_FFC0;
pub const RED: u32 = 0xFF_4975;
pub const GOLD: [u32; 4] = [0xFF_F9C4, 0xFF_E56A, 0xFF_C02B, 0xFF_851C];
pub const ICE: [u32; 4] = [0xD9_FFF8, 0x8B_F5FF, 0x37_CFFF, 0x86_9AFF];
pub const SUNSET: [u32; 4] = [PALE, 0xFF_B64A, 0xFF_7841, RED];
const SPARKS: [u32; 4] = [PALE, 0xFE_6C96, 0x84_F9FB, AMBER];

const LEAST_SEEN: f64 = 0.01;
const TITLE: (f64, f64) = (240.0, 64.0);
const TITLE_WIDTH: f64 = 408.0;

type Pair = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    Drone,
    Halo,
    Ember,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    Glow { glow: Glow, at: (f64, f64), radius: f64, color: u32, alpha: f64 },
    Light { at: (f64, f64), size: (f64, f64), color: u32, alpha: f64 },
    Paint { at: (f64, f64), size: (f64, f64), slant: f64, color: u32, alpha: f64 },
}

pub fn clamp(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

pub fn ease(value: f64, from: f64, to: f64) -> f64 {
    let part = clamp((value - from) / (to - from));
    part * part * (3.0 - 2.0 * part)
}

pub fn between(from: f64, to: f64, part: f64) -> f64 {
    from + (to - from) * part
}

pub fn next_random(seed: u32) -> u32 {
    seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)
}

pub fn part_of(seed: u32) -> f64 {
    f64::from(seed) / 4_294_967_296.0
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub angle: f64,
    pub cos: f64,
    pub sin: f64,
    pub delay: f64,
    pub radius: f64,
    pub drift: f64,
    pub size: f64,
    pub color: u32,
}

pub fn particles(count: usize) -> Vec<Particle> {
    let mut seed = 1807;
    let mut random = || {
        seed = next_random(seed);
        part_of(seed)
    };
    let one = |_| {
        let angle = random() * TAU;
        let [delay, radius, drift, size, color] = std::array::from_fn(|_| random());
        Particle { angle, cos: angle.cos(), sin: angle.sin(), delay, radius, drift, size, color: SPARKS[(color * 4.0) as usize] }
    };
    (0..count).map(one).collect()
}

pub struct Brush<'m> {
    marks: &'m mut Vec<Mark>,
    pub width: f64,
    pub fit: f64,
}

impl<'m> Brush<'m> {
    pub fn new(marks: &'m mut Vec<Mark>, width: f64) -> Self {
        Self { marks, width, fit: (width / TITLE_WIDTH).min(1.0) }
    }

    pub fn out_of_the_title(&self, (x, y): (f64, f64)) -> f64 {
        let (across, down) = ((x - TITLE.0).abs() - 122.0 * self.fit, (y - TITLE.1).abs() - 37.0 * self.fit);
        ease(across.max(down), 0.0, 10.0)
    }

    fn glow(&mut self, glow: Glow, at: (f64, f64), radius: f64, color: u32, alpha: f64) {
        if alpha > LEAST_SEEN && radius > 0.0 {
            self.marks.push(Mark::Glow { glow, at, radius, color, alpha: alpha.min(1.0) });
        }
    }

    pub fn light(&mut self, at: (f64, f64), color: u32, size: f64, alpha: f64) {
        self.glow(Glow::Drone, at, size * 4.0, color, alpha);
    }

    pub fn halo(&mut self, at: (f64, f64), radius: f64, color: u32, alpha: f64) {
        self.glow(Glow::Halo, at, radius, color, alpha);
    }

    pub fn ember(&mut self, at: (f64, f64), color: u32, size: f64, alpha: f64) {
        self.glow(Glow::Ember, at, size * 3.0, color, alpha);
    }

    pub fn sparkle(&mut self, (x, y): (f64, f64), radius: f64, alpha: f64) {
        self.light((x, y), CREAM, 1.8, alpha);
        let alpha = clamp(alpha * 0.75);
        self.marks.push(Mark::Light { at: (x - 0.28, y - radius), size: (0.56, 2.0 * radius), color: CREAM, alpha });
        self.marks.push(Mark::Light { at: (x - radius * 0.72, y - 0.28), size: (radius * 1.44, 0.56), color: CREAM, alpha });
    }

    pub fn paint(&mut self, at: (f64, f64), size: (f64, f64), slant: f64, color: u32, alpha: f64) {
        self.marks.push(Mark::Paint { at, size, slant, color, alpha: clamp(alpha) });
    }

    pub fn duck(&mut self, (x, y): (f64, f64), shown: f64) {
        const PARTS: [(Pair, Pair, u32); 8] = [
            ((-4.0, -2.0), (7.0, 3.0), 0xFF_CA24),
            ((-3.0, 1.0), (5.0, 1.0), 0xED_8624),
            ((-1.0, -6.0), (4.0, 5.0), 0xFF_DE40),
            ((-5.0, -3.0), (1.0, 2.0), PALE),
            ((0.0, -7.0), (2.0, 1.0), PALE),
            ((-2.0, -2.0), (2.0, 1.0), PALE),
            ((2.0, -5.0), (1.0, 1.0), 0x0B_1026),
            ((3.0, -4.0), (2.0, 1.0), 0xFF_7236),
        ];
        self.halo((x, y), 12.0, 0xFF_C946, 0.48 * shown);
        let (x, y) = ((x + 0.5).floor(), (y + 0.5).floor());
        for ((left, top), size, color) in PARTS {
            self.paint((x + left, y + top), size, 0.0, color, shown);
        }
    }
}
