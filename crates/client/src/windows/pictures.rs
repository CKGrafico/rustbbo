use render::{DrawList, Quad, TexRect};
use ui::paintwork::Fit;
use ui::skin::Rect;

use super::slices::Scale9;

pub fn fitted(tex: TexRect, dest: Rect, fit: Fit, mut push: impl FnMut(Quad)) {
    let (wide, high) = (i32::from(tex.w), i32::from(tex.h));
    if dest.w <= 0 || dest.h <= 0 || wide == 0 || high == 0 {
        return;
    }
    let mut piece = |(x, y): (i32, i32), from: (i32, i32), (w, h): (i32, i32)| {
        let part = [from.0, from.1, w, h].map(|side| u16::try_from(side).unwrap_or_default());
        if let Some(part) = tex.sub(part[0], part[1], part[2], part[3]).filter(|part| part.w > 0 && part.h > 0) {
            push(Quad::sprite(part, x as f32, y as f32, false));
        }
    };
    match fit {
        Fit::Stretched { edges } => {
            let edge = edges.clamp(0, (wide.min(high) - 1) / 2) as u16;
            let mut drawn = DrawList::default();
            let split = Scale9 { left: edge, top: edge, width: tex.w - 2 * edge, height: tex.h - 2 * edge };
            split.draw(&mut drawn, tex, dest.x as f32, dest.y as f32, dest.w as f32, dest.h as f32);
            drawn.quads.into_iter().for_each(push);
        }
        Fit::Repeated => {
            for y in (0..dest.h).step_by(high as usize) {
                for x in (0..dest.w).step_by(wide as usize) {
                    piece((dest.x + x, dest.y + y), (0, 0), (wide.min(dest.w - x), high.min(dest.h - y)));
                }
            }
        }
        Fit::Centred => {
            let (w, h) = (wide.min(dest.w), high.min(dest.h));
            piece((dest.x + (dest.w - w) / 2, dest.y + (dest.h - h) / 2), ((wide - w) / 2, (high - h) / 2), (w, h));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEX: TexRect = TexRect { page: 0, x: 0, y: 0, w: 8, h: 6 };

    fn drawn(dest: Rect, fit: Fit) -> Vec<[f32; 4]> {
        let mut found = Vec::new();
        fitted(TEX, dest, fit, |quad| found.push([quad.origin[0], quad.origin[1], quad.axis_x[0], quad.axis_y[1]]));
        found
    }

    #[test]
    fn a_picture_is_stretched_by_its_middle() {
        let pieces = drawn(Rect::new(0, 0, 20, 30), Fit::Stretched { edges: 2 });
        assert_eq!((pieces.len(), pieces[4]), (9, [2.0, 2.0, 16.0, 26.0]));
        assert_eq!(drawn(Rect::new(0, 0, 20, 30), Fit::Stretched { edges: 0 }), [[0.0, 0.0, 20.0, 30.0]]);
    }

    #[test]
    fn a_picture_is_repeated_as_far_as_the_edge() {
        let pieces = drawn(Rect::new(0, 0, 20, 7), Fit::Repeated);
        assert_eq!((pieces.len(), pieces[5]), (6, [16.0, 6.0, 4.0, 1.0]));
    }

    #[test]
    fn a_picture_in_the_middle_is_as_it_is_and_cut_when_it_does_not_fit() {
        assert_eq!(drawn(Rect::new(10, 10, 20, 10), Fit::Centred), [[16.0, 12.0, 8.0, 6.0]]);
        assert_eq!(drawn(Rect::new(0, 0, 4, 4), Fit::Centred), [[0.0, 0.0, 4.0, 4.0]]);
    }
}
