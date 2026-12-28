use plugins::ui::Point;
use render::{Clip, Quad, TexRect};

use super::view::View;
use crate::modules::client_plugins::overlay::line;

const MOST_QUADS: usize = 60_000;
const MOST_ROWS: usize = 200_000;
const MOST_PIXELS: usize = 4_000_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub color: u32,
    pub opacity: f32,
}

pub struct Brush<'q> {
    pub view: View,
    white: TexRect,
    pub size: (i32, i32),
    rows: usize,
    pixels: usize,
    out: &'q mut Vec<Quad>,
}

fn is_seen(quad: &Quad, (width, height): (i32, i32)) -> bool {
    let along = |side: usize| {
        let ends = [0.0, quad.axis_x[side], quad.axis_y[side], quad.axis_x[side] + quad.axis_y[side]].map(|end| quad.origin[side] + end);
        ends.into_iter().fold((f32::MAX, f32::MIN), |(least, most), end| (least.min(end), most.max(end)))
    };
    let ((left, right), (top, bottom)) = (along(0), along(1));
    left < width as f32 && top < height as f32 && right > 0.0 && bottom > 0.0
}

impl<'q> Brush<'q> {
    pub fn new(view: View, white: TexRect, size: (i32, i32), out: &'q mut Vec<Quad>) -> Self {
        Self { view, white, size, rows: MOST_ROWS, pixels: MOST_PIXELS, out }
    }

    pub fn push(&mut self, quad: Quad) {
        if self.out.len() < MOST_QUADS && is_seen(&quad, self.size) {
            let around = Clip::Rect { x: 0.0, y: 0.0, w: self.size.0 as f32, h: self.size.1 as f32 };
            self.out.push(quad.clip(quad.clip.within(around)));
        }
    }

    fn paint(&mut self, quad: Quad, ink: Ink) {
        self.push(quad.tint(ink.color, u8::MAX).opacity(ink.opacity));
    }

    pub fn has_time_for(&mut self, pixels: usize) -> bool {
        let left = self.pixels.checked_sub(pixels);
        self.pixels = left.unwrap_or(self.pixels);
        left.is_some()
    }

    pub fn block(&mut self, (x, y): (i32, i32), (width, height): (i32, i32), ink: Ink) {
        if width > 0 && height > 0 {
            self.paint(Quad::sprite(self.white, x as f32, y as f32, false).scaled(width as f32, height as f32), ink);
        }
    }

    pub fn rect(&mut self, corner: Point, (width, height): (u32, u32), ink: Ink) {
        let size = (width as i32 * self.view.zoom, height as i32 * self.view.zoom);
        self.block(self.view.on_screen(corner), size, ink);
    }

    pub fn frame(&mut self, corner: Point, (width, height): (u32, u32), ink: Ink) {
        let ((x, y), edge) = (self.view.on_screen(corner), self.view.zoom);
        let (width, height) = (width as i32 * edge, height as i32 * edge);
        self.block((x, y), (width, edge.min(height)), ink);
        self.block((x, y + height - edge), (width, if height > edge { edge } else { 0 }), ink);
        let sides = height - 2 * edge;
        self.block((x, y + edge), (edge.min(width), sides), ink);
        self.block((x + width - edge, y + edge), (if width > edge { edge } else { 0 }, sides), ink);
    }

    pub fn line(&mut self, from: Point, to: Point, width: u32, ink: Ink) {
        let half = self.view.zoom as f32 / 2.0;
        let middle = |(x, y): (i32, i32)| [x as f32 + half, y as f32 + half];
        let ends = (middle(self.view.on_screen(from)), middle(self.view.on_screen(to)));
        self.paint(line(self.white, ends.0, ends.1, (width as i32 * self.view.zoom) as f32), ink);
    }

    fn rows(&mut self, top: i32, bottom: i32) -> std::ops::Range<i32> {
        let (top, bottom) = (top.max(0), bottom.min(self.size.1));
        let count = usize::try_from(bottom - top).unwrap_or_default().min(self.rows);
        self.rows -= count;
        top..top + count as i32
    }

    fn span(&mut self, y: i32, from: f64, to: f64, ink: Ink) {
        let edge = |x: f64| (x - 0.5).ceil().clamp(-1.0, f64::from(self.size.0) + 1.0) as i32;
        let (from, to) = (edge(from), edge(to));
        self.block((from, y), (to - from, 1), ink);
    }

    pub fn disc(&mut self, middle: Point, radius: u32, ink: Ink) {
        self.ring(middle, radius, 0, ink);
    }

    pub fn ring(&mut self, middle: Point, radius: u32, hole: u32, ink: Ink) {
        let (x, y) = self.view.on_screen(middle);
        let (outside, inside) = (radius as i32 * self.view.zoom, hole as i32 * self.view.zoom);
        let half = |radius: i32, away: f64| (f64::from(radius).powi(2) - away * away).max(0.0).sqrt();
        let across = f64::from(x);
        for row in self.rows(y - outside, y + outside) {
            let away = f64::from(row - y) + 0.5;
            let (far, near) = (half(outside, away), half(inside, away));
            if near > 0.0 {
                self.span(row, across - far, across - near, ink);
                self.span(row, across + near, across + far, ink);
            } else {
                self.span(row, across - far, across + far, ink);
            }
        }
    }

    pub fn polygon(&mut self, at: Point, corners: &[Point], ink: Ink) {
        let corners: Vec<(i32, i32)> = corners.iter().map(|corner| self.view.on_screen(at + *corner)).collect();
        if let [a, b, c, d] = corners[..]
            && (a.0 + c.0, a.1 + c.1) == (b.0 + d.0, b.1 + d.1)
        {
            let axis = |to: (i32, i32)| [(to.0 - a.0) as f32, (to.1 - a.1) as f32];
            let quad = Quad { axis_x: axis(b), axis_y: axis(d), ..Quad::sprite(self.white, a.0 as f32, a.1 as f32, false) };
            return self.paint(quad, ink);
        }
        let heights = corners.iter().map(|corner| corner.1);
        let (Some(top), Some(bottom)) = (heights.clone().min(), heights.max()) else { return };
        let mut crossed: Vec<f64> = Vec::new();
        for row in self.rows(top, bottom) {
            let y = f64::from(row) + 0.5;
            crossed.clear();
            crossed.extend(corners.iter().zip(corners.iter().cycle().skip(1)).filter_map(|(from, to)| {
                let (above, below) = (f64::from(from.1), f64::from(to.1));
                let part = (y - above) / (below - above);
                ((above > y) != (below > y)).then(|| f64::from(from.0) + part * f64::from(to.0 - from.0))
            }));
            crossed.sort_by(f64::total_cmp);
            for pair in crossed.as_chunks::<2>().0 {
                self.span(row, pair[0], pair[1], ink);
            }
        }
    }

    pub fn outline(&mut self, at: Point, corners: &[Point], ink: Ink) {
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            self.line(at + *from, at + *to, 1, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: Ink = Ink { color: 0xFF_0000, opacity: 1.0 };

    fn drawn(zoom: i32, draw: impl FnOnce(&mut Brush)) -> Vec<Quad> {
        let mut out = Vec::new();
        draw(&mut Brush::new(View { zoom, shift: (0, 0) }, TexRect::default(), (100, 100), &mut out));
        out
    }

    fn area(quads: &[Quad]) -> f32 {
        quads.iter().map(|quad| (quad.axis_x[0] * quad.axis_y[1] - quad.axis_x[1] * quad.axis_y[0]).abs()).sum()
    }

    fn points(corners: &[(i32, i32)]) -> Vec<Point> {
        corners.iter().map(|&corner| corner.into()).collect()
    }

    #[test]
    fn a_tile_is_one_quad_and_any_other_shape_goes_by_rows() {
        let tile = points(&[(0, 8), (16, 0), (32, 8), (16, 16)]);
        assert_eq!(drawn(1, |brush| brush.polygon((0, 0).into(), &tile, INK)).len(), 1);
        let triangle = points(&[(0, 0), (20, 0), (0, 20)]);
        let quads = drawn(1, |brush| brush.polygon((0, 0).into(), &triangle, INK));
        assert_eq!(quads.len(), 19, "half a pixel of the last row is not seen");
        assert!((area(&quads) - 200.0).abs() <= 20.0, "{}", area(&quads));
        assert_eq!(area(&drawn(2, |brush| brush.polygon((0, 0).into(), &tile, INK))), 1024.0);
    }

    #[test]
    fn a_circle_is_round_and_its_border_leaves_a_hole() {
        let disc = area(&drawn(1, |brush| brush.disc((50, 50).into(), 20, INK)));
        assert!((disc - 1256.6).abs() < 25.0, "{disc}");
        let ring = area(&drawn(1, |brush| brush.ring((50, 50).into(), 20, 19, INK)));
        assert!((ring - 122.5).abs() < 25.0, "{ring}");
    }

    #[test]
    fn the_border_of_a_rectangle_never_paints_a_pixel_twice() {
        for (size, painted) in [((10, 10), 36.0), ((1, 5), 5.0), ((5, 1), 5.0), ((1, 1), 1.0), ((2, 2), 4.0)] {
            assert_eq!(area(&drawn(1, |brush| brush.frame((0, 0).into(), size, INK))), painted, "{size:?}");
        }
    }

    #[test]
    fn what_is_out_of_sight_costs_nothing_and_there_is_an_end() {
        let circle = |brush: &mut Brush| (0..5_000).for_each(|_| brush.disc((50, 50).into(), 2_000, INK));
        assert!(drawn(1, circle).len() <= MOST_QUADS);
        assert!(drawn(1, |brush| brush.rect((200, 200).into(), (50, 50), INK)).is_empty());
        assert!(drawn(1, |brush| brush.disc((50, -500).into(), 100, INK)).is_empty());
    }
}
