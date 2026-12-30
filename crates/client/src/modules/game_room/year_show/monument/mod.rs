mod europe;
mod kangaroo;
mod landmarks;
mod scenery;

use std::f64::consts::TAU;

use super::brush::{CREAM, GOLD, GREEN, ICE, RED, SUNSET, ease};
use super::shapes::{Point, title};
use super::stops::{Motif, Stop};

const NAME: f64 = 102.0;
const NAME_SCALE: f64 = 1.76;
const AUSTRALIA: [u32; 4] = [CREAM, 0xBA_FF71, GREEN, 0x14_D997];

fn colors(motif: Motif) -> [u32; 4] {
    match motif {
        Motif::Island | Motif::Bridge => SUNSET,
        Motif::Roo => AUSTRALIA,
        Motif::Peak | Motif::Ball | Motif::Sail => ICE,
        Motif::Flower => [0xFF_F4EA, 0xFF_ABB1, 0xFF_78AE, RED],
        Motif::Aurora => [CREAM, GREEN, ICE[2], ICE[3]],
        Motif::Sugarloaf => [CREAM, 0xFF_F36F, 0x99_FC43, 0x23_E694],
        Motif::BigBen | Motif::Gate | Motif::Clock | Motif::Tower | Motif::Spire => GOLD,
        Motif::Cathedral => [CREAM, ICE[1], ICE[2], ICE[3]],
        Motif::Bosphorus => [CREAM, 0xFF_C881, 0xFF_7044, RED],
        Motif::Sol => [CREAM, 0xFF_DC6B, 0xFF_8840, 0xFF_4569],
        Motif::Colosseum => [CREAM, 0xFF_E296, 0xFF_AB53, 0xFF_7044],
        Motif::Canal => [CREAM, ICE[1], GREEN, 0x0F_DEC1],
    }
}

pub struct Monument {
    motif: Motif,
    points: Vec<Point>,
    name: usize,
}

struct Drawing<'p>(&'p mut Vec<Point>);

impl Drawing<'_> {
    fn shade(&mut self, x: f64, y: f64, color: u32, opacity: f64) {
        self.0.push(Point { x, y: y - 64.0, color, opacity });
    }

    fn dot(&mut self, x: f64, y: f64, color: u32) {
        self.shade(x, y, color, 1.0);
    }

    fn row(&mut self, from: f64, to: f64, y: f64, color: u32) {
        self.row_shade(from, to, y, color, 1.0);
    }

    fn row_shade(&mut self, from: f64, to: f64, y: f64, color: u32, opacity: f64) {
        let mut x = from;
        while x <= to {
            self.shade(x, y, color, opacity);
            x += 2.0;
        }
    }

    fn sun(&mut self, x: f64, y: f64, radius: i32) {
        for down in steps(-radius, radius, 2) {
            for right in steps(-radius, radius, 2) {
                if right * right + down * down <= radius * radius && (down < 6 || down % 4 != 0) {
                    let color = SUNSET[(f64::from(down + radius) * 3.99 / f64::from(2 * radius)) as usize];
                    self.dot(x + f64::from(right), y + f64::from(down), color);
                }
            }
        }
    }

    fn sea(&mut self, turn: f64) {
        for x in steps(-67, 67, 2).map(f64::from) {
            for line in 0..3 {
                let at = line as f64;
                self.dot(x, 72.0 + at * 5.0 + 2.0 * (x / 8.0 + turn + at).sin(), ICE[line + 1]);
            }
        }
    }

    fn clock_face(&mut self, part: f64, y: f64, radius: f64, rim: u32, marks: u32) {
        for minute in 0..60 {
            let angle = f64::from(minute) * TAU / 60.0;
            self.dot(radius * angle.sin(), y - radius * angle.cos(), rim);
            if minute % 5 == 0 {
                self.dot((radius - 3.0) * angle.sin(), y - (radius - 3.0) * angle.cos(), marks);
            }
        }
        let turn = TAU * (ease(part, 0.0, 0.94) - 1.0);
        for slower in [1.0, 12.0] {
            let angle = turn / slower;
            let is_long = slower == 1.0;
            let length = (radius - if is_long { 3.0 } else { 7.0 }) / 2.0;
            for step in (1..).map(f64::from).take_while(|&step| step <= length) {
                let far = step * 1.8;
                self.dot(far * angle.sin(), y - far * angle.cos(), if is_long { CREAM } else { ICE[1] });
            }
        }
        self.dot(0.0, y, CREAM);
    }

    fn dome(&mut self, x: f64, y: f64, wide: f64, high: f64, color: u32) {
        let count = (high * 0.8).ceil() as i32;
        for step in 0..=count {
            let angle = f64::from(step) * std::f64::consts::PI / f64::from(2 * count);
            let (half, top) = (wide * angle.sin(), y - high * angle.cos());
            for side in -2..=2 {
                self.shade(x + half * f64::from(side) / 2.0, top, color, if side == 2 || side == -2 { 1.0 } else { 0.48 });
            }
        }
        self.row(x - wide, x + wide, y, color);
    }
}

fn steps(from: i32, to: i32, by: usize) -> impl Iterator<Item = i32> {
    (from..=to).step_by(by)
}

impl Monument {
    pub fn new(stop: &Stop) -> Self {
        let points = title(stop.city, NAME, NAME_SCALE, colors(stop.motif));
        Self { motif: stop.motif, name: points.len(), points }
    }

    pub fn at(&mut self, part: f64) -> &[Point] {
        self.points.truncate(self.name);
        let turn = part * TAU;
        let draw = &mut Drawing(&mut self.points);
        match self.motif {
            Motif::Sugarloaf => landmarks::sugarloaf(draw, part),
            Motif::BigBen => europe::big_ben(draw, part),
            Motif::Cathedral => landmarks::cathedral(draw, turn),
            Motif::Bosphorus => landmarks::bosphorus(draw, turn),
            Motif::Gate => europe::gate(draw, part),
            Motif::Sol => europe::sol(draw, part),
            Motif::Colosseum => europe::colosseum(draw, part),
            Motif::Canal => europe::canal(draw, part),
            Motif::Roo => kangaroo::jump(draw, part),
            Motif::Island => scenery::island(draw, turn),
            Motif::Peak => scenery::peak(draw, part),
            Motif::Flower => scenery::flower(draw, turn),
            Motif::Clock => scenery::clock(draw, part),
            Motif::Aurora => scenery::aurora(draw, turn),
            Motif::Tower => scenery::tower(draw, turn),
            Motif::Sail => scenery::sail(draw, turn),
            Motif::Bridge => scenery::bridge(draw, turn),
            Motif::Spire => scenery::spire(draw, turn),
            Motif::Ball => scenery::ball(draw, part),
        }
        &self.points
    }
}
