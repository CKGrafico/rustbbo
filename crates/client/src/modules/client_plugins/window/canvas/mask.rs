use super::curve::Spot;
use super::shapes::{Brush, Ink};

const FULL: f32 = 255.0;
const PIECE: f32 = 16.0;
const PIXELS_AT_ONCE: usize = 8;
const EACH_PIECE: usize = 16;

#[derive(Default)]
pub struct Mask {
    corner: (i32, i32),
    size: (usize, usize),
    levels: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub from: Spot,
    pub to: Spot,
}

impl Bounds {
    pub fn around(points: impl IntoIterator<Item = Spot>, margin: f32) -> Self {
        let empty = Self { from: [f32::MAX; 2], to: [f32::MIN; 2] };
        let all = points.into_iter().fold(empty, |all, point| Self {
            from: [all.from[0].min(point[0]), all.from[1].min(point[1])],
            to: [all.to[0].max(point[0]), all.to[1].max(point[1])],
        });
        Self { from: all.from.map(|side| side - margin), to: all.to.map(|side| side + margin) }
    }
}

fn seen(pair: &[Spot], margin: f32, size: (i32, i32)) -> Option<[Spot; 2]> {
    let (from, to) = (pair[0], pair[1]);
    let (mut begins, mut ends) = (0.0f32, 1.0f32);
    for (side, size) in [(0, size.0 as f32), (1, size.1 as f32)] {
        let (start, away) = (from[side], to[side] - from[side]);
        if away.abs() < f32::EPSILON {
            if start < -margin || start > size + margin {
                return None;
            }
            continue;
        }
        let (one, other) = ((-margin - start) / away, (size + margin - start) / away);
        (begins, ends) = (begins.max(one.min(other)), ends.min(one.max(other)));
    }
    let at = |part: f32| [0, 1].map(|side| from[side] + (to[side] - from[side]) * part);
    (begins <= ends).then(|| [at(begins), at(ends)])
}

pub fn part(inside: f32) -> f32 {
    (inside + 0.5).clamp(0.0, 1.0)
}

pub fn to_segment(at: Spot, from: Spot, to: Spot) -> f32 {
    let (along, away) = ([to[0] - from[0], to[1] - from[1]], [at[0] - from[0], at[1] - from[1]]);
    let length = along[0] * along[0] + along[1] * along[1];
    let place = if length > 0.0 { ((away[0] * along[0] + away[1] * along[1]) / length).clamp(0.0, 1.0) } else { 0.0 };
    (away[0] - place * along[0]).hypot(away[1] - place * along[1])
}

pub fn in_a_circle(at: Spot, middle: Spot, radius: f32) -> f32 {
    radius - (at[0] - middle[0]).hypot(at[1] - middle[1])
}

pub fn in_a_box(at: Spot, bounds: Bounds, round: f32) -> f32 {
    let half = [0, 1].map(|side| (bounds.to[side] - bounds.from[side]) / 2.0);
    let round = round.min(half[0]).min(half[1]);
    let away = [0, 1].map(|side| (at[side] - bounds.from[side] - half[side]).abs() - half[side] + round);
    round - away[0].max(0.0).hypot(away[1].max(0.0)) - away[0].max(away[1]).min(0.0)
}

pub fn in_a_polygon(at: Spot, corners: &[Spot]) -> f32 {
    let (mut nearest, mut is_inside) = (f32::MAX, false);
    for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        nearest = nearest.min(to_segment(at, *from, *to));
        let crosses = (from[1] > at[1]) != (to[1] > at[1]);
        is_inside ^= crosses && at[0] < from[0] + (at[1] - from[1]) / (to[1] - from[1]) * (to[0] - from[0]);
    }
    if is_inside { nearest } else { -nearest }
}

impl Mask {
    pub fn begin(&mut self, brush: &mut Brush, bounds: Bounds) {
        let (width, height) = brush.size;
        let from = (bounds.from[0].floor().max(0.0) as i32, bounds.from[1].floor().max(0.0) as i32);
        let to = ((bounds.to[0].ceil() as i32).min(width), (bounds.to[1].ceil() as i32).min(height));
        let side = |from: i32, to: i32| usize::try_from(to - from).unwrap_or_default();
        let size = (side(from.0, to.0), side(from.1, to.1));
        let has_time = brush.has_time_for(size.0 * size.1 / PIXELS_AT_ONCE);
        (self.corner, self.size) = (from, if has_time { size } else { (0, 0) });
        self.levels.clear();
        self.levels.resize(self.size.0 * self.size.1, 0);
    }

    pub fn add(&mut self, brush: &mut Brush, bounds: Bounds, (steps, covered): (usize, impl Fn(Spot) -> f32)) {
        let clamp = |side: f32, corner: i32, most: usize| (side as i32 - corner).clamp(0, most as i32) as usize;
        let (left, right) =
            (clamp(bounds.from[0].floor(), self.corner.0, self.size.0), clamp(bounds.to[0].ceil(), self.corner.0, self.size.0));
        let (top, bottom) =
            (clamp(bounds.from[1].floor(), self.corner.1, self.size.1), clamp(bounds.to[1].ceil(), self.corner.1, self.size.1));
        if right <= left || bottom <= top || !brush.has_time_for((right - left) * (bottom - top) * steps) {
            return;
        }
        for row in top..bottom {
            let line = &mut self.levels[row * self.size.0..][left..right];
            let y = (self.corner.1 + row as i32) as f32 + 0.5;
            for (x, level) in (self.corner.0 + left as i32..).zip(line) {
                *level = (*level).max((covered([x as f32 + 0.5, y]) * FULL) as u8);
            }
        }
    }

    pub fn stroke(&mut self, brush: &mut Brush, points: &[Spot], width: f32) {
        let half = width / 2.0;
        for pair in points.windows(2) {
            let Some(pair) = seen(pair, half + 1.0, brush.size) else { continue };
            let away = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
            let pieces = (away[0].hypot(away[1]) / PIECE).ceil().max(1.0);
            let at = |piece: f32| [0, 1].map(|side| pair[0][side] + away[side] * piece / pieces);
            for piece in 0..pieces as usize {
                if !brush.has_time_for(EACH_PIECE) {
                    return;
                }
                let (from, to) = (at(piece as f32), at(piece as f32 + 1.0));
                self.add(brush, Bounds::around([from, to], half + 1.0), (1, |spot| part(half - to_segment(spot, from, to))));
            }
        }
    }

    pub fn paint(&self, brush: &mut Brush, ink: Ink, shade: impl Fn(f32) -> f32) {
        if self.size.0 == 0 {
            return;
        }
        for (y, line) in (self.corner.1..).zip(self.levels.chunks_exact(self.size.0)) {
            let opacity = ink.opacity * shade(y as f32 + 0.5);
            let mut at = 0;
            while at < line.len() {
                let level = line[at];
                let length = line[at..].iter().take_while(|other| **other == level).count();
                if level > 0 && opacity > 0.0 {
                    let ink = Ink { opacity: opacity * f32::from(level) / FULL, ..ink };
                    brush.block((self.corner.0 + at as i32, y), (length as i32, 1), ink);
                }
                at += length;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use render::{Quad, TexRect};

    use super::*;
    use crate::modules::client_plugins::window::canvas::view::View;

    const INK: Ink = Ink { color: 0xFF_0000, opacity: 1.0 };

    fn painted(draw: impl FnOnce(&mut Mask, &mut Brush)) -> Vec<Quad> {
        let mut quads = Vec::new();
        let mut brush = Brush::new(View::default(), TexRect::default(), (100, 100), &mut quads);
        let mut mask = Mask::default();
        draw(&mut mask, &mut brush);
        mask.paint(&mut brush, INK, |_| 1.0);
        quads
    }

    fn amount(quads: &[Quad]) -> f32 {
        quads.iter().map(|quad| quad.axis_x[0] * quad.axis_y[1] * quad.opacity).sum()
    }

    #[test]
    fn a_smooth_circle_covers_what_a_circle_does() {
        let bounds = Bounds::around([[50.0, 50.0]], 21.0);
        let quads = painted(|mask, brush| {
            mask.begin(brush, bounds);
            mask.add(brush, bounds, (1, |at| part(in_a_circle(at, [50.0, 50.0], 20.0))));
        });
        assert!((amount(&quads) - 1256.6).abs() < 8.0, "{}", amount(&quads));
        assert!(quads.iter().any(|quad| quad.opacity > 0.1 && quad.opacity < 0.9), "its edge is soft");
    }

    #[test]
    fn a_line_with_corners_is_as_thick_everywhere() {
        let points = [[10.0, 50.0], [50.0, 10.0], [90.0, 50.0]];
        let quads = painted(|mask, brush| {
            mask.begin(brush, Bounds::around(points, 3.0));
            mask.stroke(brush, &points, 3.0);
        });
        let length = 2.0 * 40.0f32.hypot(40.0);
        assert!((amount(&quads) - length * 3.0).abs() < 14.0, "{}", amount(&quads));
        assert!(quads.iter().all(|quad| quad.opacity <= 1.0));
    }

    #[test]
    fn a_box_has_round_corners_and_what_is_out_of_sight_is_not_painted() {
        let bounds = Bounds { from: [10.0, 10.0], to: [50.0, 30.0] };
        assert!(in_a_box([10.5, 10.5], bounds, 6.0) < 0.0 && in_a_box([10.5, 20.0], bounds, 6.0) > 0.0);
        assert!((in_a_box([30.0, 20.0], bounds, 6.0) - 10.0).abs() < 0.01);
        let away = Bounds { from: [200.0, 200.0], to: [260.0, 260.0] };
        assert!(
            painted(|mask, brush| {
                mask.begin(brush, away);
                mask.add(brush, away, (1, |_| 1.0));
            })
            .is_empty()
        );
    }

    #[test]
    fn only_what_is_seen_of_a_line_is_drawn() {
        let length = seen(&[[-1e6, 50.0], [1e6, 50.0]], 2.0, (100, 100)).map(|pair| pair[1][0] - pair[0][0]);
        assert!(length.is_some_and(|length| (length - 104.0).abs() < 1.0), "{length:?}");
        assert_eq!(seen(&[[-50.0, -9.0], [150.0, -9.0]], 2.0, (100, 100)), None);
        assert_eq!(seen(&[[300.0, 0.0], [400.0, 100.0]], 2.0, (100, 100)), None);
    }

    #[test]
    fn a_polygon_knows_its_inside() {
        let corners = [[0.0, 0.0], [20.0, 0.0], [0.0, 20.0]];
        assert!(in_a_polygon([4.0, 4.0], &corners) > 3.0 && in_a_polygon([19.0, 19.0], &corners) < -10.0);
    }
}
