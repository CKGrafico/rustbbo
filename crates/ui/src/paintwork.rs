use std::ops::Range;
use std::sync::Arc;

use crate::layout::Node;
use crate::shape::inset;
use crate::skin::{Rect, State};

const PASSES: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Edge {
    pub color: u32,
    pub width: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Corners {
    #[default]
    Pixels,
    Smooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Fade {
    #[default]
    Down,
    Sideways,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fit {
    Stretched { edges: i32 },
    Repeated,
    Centred,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Picture {
    pub name: Arc<str>,
    pub fit: Fit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shadow {
    pub color: u32,
    pub by: (i32, i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Toward {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Look {
    pub colors: Vec<u32>,
    pub fade: Fade,
    pub transparency: u8,
    pub picture: Option<Picture>,
    pub edges: [Edge; 4],
    pub radii: [i32; 4],
    pub corners: Corners,
    pub margins: [i32; 4],
    pub shadow: Option<Shadow>,
    pub arrow: Option<(u32, Toward)>,
    pub ink: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Paintwork {
    pub usual: Look,
    pub hovered: Look,
    pub pressed: Look,
    pub focused: Look,
    pub disabled: Look,
}

fn has(node: &Node, state: State) -> bool {
    node.visible && (node.state == state || node.children.iter().any(|child| has(child, state)))
}

impl Paintwork {
    pub fn look(&self, node: &Node) -> &Look {
        if node.state == State::Disabled {
            &self.disabled
        } else if has(node, State::Pressed) {
            &self.pressed
        } else if self.focused != self.usual && node.shows_caret() {
            &self.focused
        } else if has(node, State::Hovering) {
            &self.hovered
        } else {
            &self.usual
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Ink {
    color: u32,
    alpha: f32,
}

fn mixed(from: u32, to: u32, part: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |mixed, shift| {
        let [from, to] = [from, to].map(|color| ((color >> shift) & 255) as f32);
        mixed | (((from + (to - from) * part).round() as u32) << shift)
    })
}

fn over(under: Ink, above: Ink, part: f32) -> Ink {
    let (below, above_alpha) = (under.alpha * (1.0 - part), above.alpha * part);
    let alpha = below + above_alpha;
    if alpha <= 0.0 { Ink { color: 0, alpha: 0.0 } } else { Ink { color: mixed(under.color, above.color, above_alpha / alpha), alpha } }
}

pub trait Canvas {
    fn fill(&mut self, rect: Rect, color: u32, alpha: f32);
}

struct Brush<'a, C> {
    look: &'a Look,
    area: Rect,
    edges: [i32; 4],
    radii: [i32; 4],
    canvas: &'a mut C,
}

impl Look {
    pub fn place(&self, rect: Rect) -> Rect {
        let [left, top, right, bottom] = self.margins;
        Rect::new(rect.x + left, rect.y + top, (rect.w - left - right).max(0), (rect.h - top - bottom).max(0))
    }

    pub fn shown(&self) -> f32 {
        f32::from(100 - self.transparency.min(100)) / 100.0
    }

    pub fn within_edges(&self, rect: Rect) -> Rect {
        let area = self.place(rect);
        let [left, top, right, bottom] = self.edges.map(|edge| edge.width.max(0));
        Rect::new(area.x + left, area.y + top, (area.w - left - right).max(0), (area.h - top - bottom).max(0))
    }

    pub fn ground(&self, rect: Rect, canvas: &mut impl Canvas) {
        let area = self.place(rect);
        if area.w <= 0 || area.h <= 0 {
            return;
        }
        let half = area.w.min(area.h) / 2;
        let radii = self.radii.map(|radius| radius.clamp(0, half));
        if let Some(Shadow { color, by }) = self.shadow {
            let cast = Look { colors: vec![color], corners: self.corners, ..Look::default() };
            let area = Rect::new(area.x + by.0, area.y + by.1, area.w, area.h);
            Brush { look: &cast, area, edges: [0; 4], radii, canvas }.paint();
        }
        let edges = self.edges.map(|edge| edge.width.clamp(0, half));
        Brush { look: self, area, edges, radii, canvas }.paint();
    }

    pub fn arrow(&self, rect: Rect, canvas: &mut impl Canvas) {
        let area = self.place(rect);
        let Some((color, toward)) = self.arrow else { return };
        let is_upright = matches!(toward, Toward::Up | Toward::Down);
        let (across, along) = if is_upright { (area.w, area.h) } else { (area.h, area.w) };
        let deep = ((across - 1) / 4).min(along - 4).max(1);
        let from = (along - deep) / 2;
        for step in 0..deep {
            let half = if matches!(toward, Toward::Up | Toward::Left) { step } else { deep - 1 - step };
            let long = across % 2 + 2 * half + 2 - 2 * (across % 2);
            let start = (across - long) / 2;
            let row = if is_upright {
                Rect::new(area.x + start, area.y + from + step, long, 1)
            } else {
                Rect::new(area.x + from + step, area.y + start, 1, long)
            };
            canvas.fill(row, color, self.shown());
        }
    }
}

impl<C: Canvas> Brush<'_, C> {
    fn paint(&mut self) {
        let (w, h) = (self.area.w, self.area.h);
        let ([left, top, right, bottom], [a, b, c, d]) = (self.edges, self.radii);
        let columns = (a.max(d).max(left), w - b.max(c).max(right));
        let rows = (a.max(b).max(top), h - c.max(d).max(bottom));
        let [left_ink, top_ink, right_ink, bottom_ink] = self.look.edges.map(|edge| Ink { color: edge.color, alpha: 1.0 });
        let (wide, high) = (columns.1 - columns.0, rows.1 - rows.0);
        self.put(Rect::new(columns.0, 0, wide, top), top_ink);
        self.put(Rect::new(columns.0, h - bottom, wide, bottom), bottom_ink);
        self.put(Rect::new(0, rows.0, left, high), left_ink);
        self.put(Rect::new(w - right, rows.0, right, high), right_ink);
        self.inside(Rect::new(columns.0, top, wide, h - top - bottom));
        self.inside(Rect::new(left, rows.0, columns.0 - left, high));
        self.inside(Rect::new(columns.1, rows.0, w - right - columns.1, high));
        for corner in 0..4 {
            let across = if corner == 0 || corner == 3 { 0..columns.0 } else { columns.1..w };
            let down = if corner < 2 { 0..rows.0 } else { rows.1..h };
            self.corner(corner, across, down);
        }
    }

    fn put(&mut self, rect: Rect, ink: Ink) {
        let alpha = ink.alpha * self.look.shown();
        if rect.w > 0 && rect.h > 0 && alpha > 0.0 {
            self.canvas.fill(Rect::new(self.area.x + rect.x, self.area.y + rect.y, rect.w, rect.h), ink.color, alpha);
        }
    }

    fn ink_at(&self, at: i32) -> Ink {
        let colors = &self.look.colors;
        let Some(&first) = colors.first() else { return Ink { color: 0, alpha: 0.0 } };
        let long = if self.look.fade == Fade::Down { self.area.h } else { self.area.w };
        let spot = (at as f32 + 0.5) / long.max(1) as f32 * (colors.len() - 1) as f32;
        let before = (spot as usize).min(colors.len() - 1);
        let from = colors.get(before).copied().unwrap_or(first);
        let to = colors.get(before + 1).copied().unwrap_or(from);
        Ink { color: mixed(from, to, spot - before as f32), alpha: 1.0 }
    }

    fn inside(&mut self, rect: Rect) {
        if rect.w <= 0 || rect.h <= 0 || self.look.colors.is_empty() {
            return;
        }
        if self.look.colors.len() == 1 {
            self.put(rect, self.ink_at(0));
            return;
        }
        let is_down = self.look.fade == Fade::Down;
        let (from, to) = if is_down { (rect.y, rect.y + rect.h) } else { (rect.x, rect.x + rect.w) };
        let mut start = from;
        while start < to {
            let ink = self.ink_at(start);
            let end = (start + 1..to).find(|&at| self.ink_at(at) != ink).unwrap_or(to);
            let band = if is_down { Rect::new(rect.x, start, rect.w, end - start) } else { Rect::new(start, rect.y, end - start, rect.h) };
            self.put(band, ink);
            start = end;
        }
    }

    fn covered(&self, (x, y): (i32, i32), radii: (i32, i32)) -> f32 {
        let (wide, high) = radii;
        if x < 0 || y < 0 {
            return 0.0;
        }
        if wide <= 0 || high <= 0 || x >= wide || y >= high {
            return 1.0;
        }
        if self.look.corners == Corners::Pixels && wide == high {
            return if x >= inset(y, 0, 2 * wide, wide) { 1.0 } else { 0.0 };
        }
        let across = 1.0 - (x as f32 + 0.5) / wide as f32;
        let down = 1.0 - (y as f32 + 0.5) / high as f32;
        let part = ((1.0 - across.hypot(down)) * wide.min(high) as f32 + PASSES).clamp(0.0, 1.0);
        if self.look.corners == Corners::Smooth { part } else { part.round() }
    }

    fn corner(&mut self, corner: usize, across: Range<i32>, down: Range<i32>) {
        let (w, h) = (self.area.w, self.area.h);
        let (is_left, is_top) = (corner == 0 || corner == 3, corner < 2);
        let (side, end) = (if is_left { 0 } else { 2 }, if is_top { 1 } else { 3 });
        let (beside, above) = (self.edges[side], self.edges[end]);
        let radius = self.radii[corner];
        let [beside_ink, above_ink] = [side, end].map(|side| Ink { color: self.look.edges[side].color, alpha: 1.0 });
        for y in down {
            let mut run: Option<(i32, Ink)> = None;
            for x in across.clone() {
                let away = (if is_left { x } else { w - 1 - x }, if is_top { y } else { h - 1 - y });
                let within = (away.0 - beside, away.1 - above);
                let edge = if (2 * away.0 + 1) * above < (2 * away.1 + 1) * beside { beside_ink } else { above_ink };
                let face = self.ink_at(if self.look.fade == Fade::Down { y } else { x });
                let inner = if beside == 0 && above == 0 { 1.0 } else { self.covered(within, (radius - beside, radius - above)) };
                let mut ink = over(edge, face, inner);
                ink.alpha *= self.covered(away, (radius, radius));
                if let Some((from, before)) = run.filter(|(_, before)| *before != ink) {
                    self.put(Rect::new(from, y, x - from, 1), before);
                    run = None;
                }
                run = run.or(Some((x, ink)));
            }
            if let Some((from, ink)) = run {
                self.put(Rect::new(from, y, across.end - from, 1), ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (i32, i32) = (20, 30);

    struct Pixels(Vec<Vec<Ink>>);

    impl Canvas for Pixels {
        fn fill(&mut self, rect: Rect, color: u32, alpha: f32) {
            for y in rect.y..rect.y + rect.h {
                for x in rect.x..rect.x + rect.w {
                    self.0[y as usize][x as usize] = over(self.0[y as usize][x as usize], Ink { color, alpha: 1.0 }, alpha);
                }
            }
        }
    }

    fn painted(look: &Look) -> Vec<Vec<Ink>> {
        let mut pixels = Pixels(vec![vec![Ink { color: 0, alpha: 0.0 }; SIZE.0 as usize]; SIZE.1 as usize]);
        look.ground(Rect::new(0, 0, SIZE.0, SIZE.1), &mut pixels);
        pixels.0
    }

    fn color(look: &Look, (x, y): (usize, usize)) -> Option<u32> {
        let ink = painted(look)[y][x];
        (ink.alpha > 0.0).then_some(ink.color)
    }

    fn plain(color: u32) -> Look {
        Look { colors: vec![color], ..Look::default() }
    }

    #[test]
    fn what_happens_inside_happens_to_what_is_around() {
        let work = Paintwork { usual: plain(1), hovered: plain(2), pressed: plain(3), focused: plain(4), disabled: plain(5) };
        let inside = |state| Node { children: vec![Node { state, ..Node::default() }], ..Node::default() };
        let shown = |node: &Node| work.look(node).colors[0];
        assert_eq!([State::Default, State::Hovering, State::Pressed].map(|state| shown(&inside(state))), [1, 2, 3]);
        assert_eq!(shown(&Node { state: State::Disabled, ..inside(State::Pressed) }), 5);
        let mut field = inside(State::Hovering);
        field.children[0].kind = "input".into();
        field.children[0].vars.insert(crate::property::CARET.into(), "true".into());
        assert_eq!(shown(&field), 4);
    }

    #[test]
    fn a_plain_colour_fills_all_but_its_margins() {
        let look = Look { margins: [1, 2, 3, 4], ..plain(7) };
        let seen = painted(&look).iter().flatten().filter(|ink| ink.alpha > 0.0).count();
        assert_eq!(seen, 16 * 24);
        assert_eq!([(0, 5), (1, 2), (16, 25), (17, 25)].map(|at| color(&look, at)), [None, Some(7), Some(7), None]);
    }

    #[test]
    fn every_side_has_its_edge_and_every_corner_its_radius() {
        let edge = |color| Edge { color, width: 2 };
        let look = Look { edges: [edge(1), edge(2), edge(3), edge(4)], radii: [6, 0, 0, 0], ..plain(9) };
        assert_eq!([(0, 15), (10, 0), (19, 15), (10, 29), (10, 15)].map(|at| color(&look, at)), [1, 2, 3, 4, 9].map(Some));
        assert_eq!((color(&look, (0, 0)), color(&look, (19, 0)).is_some()), (None, true));
    }

    #[test]
    fn a_round_corner_without_soft_edges_has_only_whole_pixels() {
        let look = |corners| Look { radii: [8; 4], corners, edges: [Edge { color: 5, width: 1 }; 4], ..plain(9) };
        let is_whole =
            |look: &Look| painted(look).iter().flatten().all(|ink| ink.alpha == 0.0 || (ink.alpha == 1.0 && [5, 9].contains(&ink.color)));
        assert!(is_whole(&look(Corners::Pixels)) && !is_whole(&look(Corners::Smooth)));
        let whole = painted(&look(Corners::Smooth));
        let is_mirrored = |at: (usize, usize)| whole[at.1][at.0] == whole[at.1][19 - at.0] && whole[at.1][at.0] == whole[29 - at.1][at.0];
        assert!((0..8).all(|x| (0..8).all(|y| is_mirrored((x, y)))));
    }

    #[test]
    fn colours_pass_one_into_another_down_or_sideways() {
        let down = Look { colors: vec![0, 0xFF_FFFF, 0], ..Look::default() };
        let light = |at| color(&down, at).unwrap_or_default() & 255;
        assert!(light((3, 0)) < 20 && light((3, 15)) > 230 && light((3, 29)) < 20 && light((0, 7)) == light((19, 7)));
        let sideways = Look { fade: Fade::Sideways, colors: vec![0, 0xFF_FFFF], ..Look::default() };
        assert_eq!(color(&sideways, (4, 0)), color(&sideways, (4, 29)));
        assert!(color(&sideways, (0, 0)) < color(&sideways, (19, 0)));
    }

    #[test]
    fn a_shadow_is_under_what_casts_it() {
        let look = Look { margins: [0, 0, 2, 2], shadow: Some(Shadow { color: 3, by: (2, 2) }), ..plain(9) };
        assert_eq!([(5, 5), (19, 29), (0, 29)].map(|at| color(&look, at)), [Some(9), Some(3), None]);
    }

    #[test]
    fn arrows_are_even_and_point_where_they_are_told() {
        for (toward, size) in [(Toward::Up, 17), (Toward::Down, 14), (Toward::Left, 16), (Toward::Right, 9)] {
            let mut pixels = Pixels(vec![vec![Ink { color: 0, alpha: 0.0 }; size]; size]);
            Look { arrow: Some((8, toward)), ..Look::default() }.arrow(Rect::new(0, 0, size as i32, size as i32), &mut pixels);
            let is_upright = matches!(toward, Toward::Up | Toward::Down);
            let seen = |x: usize, y: usize| pixels.0[if is_upright { y } else { x }][if is_upright { x } else { y }].alpha > 0.0;
            let rows: Vec<usize> = (0..size).map(|y| (0..size).filter(|&x| seen(x, y)).count()).filter(|&count| count > 0).collect();
            assert!((0..size).all(|y| (0..size).all(|x| seen(x, y) == seen(size - 1 - x, y))), "{toward:?}");
            let grows = matches!(toward, Toward::Up | Toward::Left);
            assert!(rows.windows(2).all(|pair| (pair[0] < pair[1]) == grows), "{toward:?} {rows:?}");
        }
    }

    #[test]
    fn what_is_too_small_is_painted_without_going_out() {
        let look = Look { radii: [50; 4], edges: [Edge { color: 1, width: 40 }; 4], ..plain(9) };
        assert!(painted(&look)[15][10].alpha > 0.0);
        look.ground(Rect::new(0, 0, 1, 1), &mut Pixels(vec![vec![Ink { color: 0, alpha: 0.0 }]]));
        look.ground(Rect::new(0, 0, 0, 5), &mut Pixels(Vec::new()));
    }
}
