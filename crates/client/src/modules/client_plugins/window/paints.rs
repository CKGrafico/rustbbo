use std::sync::Arc;

use plugins::color::Color;
use plugins::ui::{Kind, PictureFit, Scrollbar, Style, StyleLook};
use ui::layout::Node;
use ui::paintwork::{Corners, Edge, Fade, Fit, Look, Paintwork, Picture, Shadow, Toward};

use super::bars;

pub const PAINT: &str = "paint";
pub const BAR: &str = "bar_look";
const PICTURE: &str = "paint:";

pub fn name_of(image: &str) -> String {
    format!("{PICTURE}{image}")
}

pub fn images(kind: &Kind) -> Vec<&str> {
    let styles: Vec<&Style> = match kind {
        Kind::Box { look, .. } => vec![&look.style],
        Kind::Scrollbar(bar) | Kind::Barred { bar, .. } => bar.styles().collect(),
        _ => Vec::new(),
    };
    let mut images: Vec<&str> =
        styles.iter().flat_map(|style| style.looks()).filter_map(|look| Some(look.image.as_ref()?.0.file())).collect();
    images.sort_unstable();
    images.dedup();
    images
}

fn look_of(look: &StyleLook, toward: Option<Toward>) -> Look {
    let picture = look.image.as_ref().map(|(image, fit)| Picture {
        name: name_of(image.file()).into(),
        fit: match *fit {
            PictureFit::Stretched { edges } => Fit::Stretched { edges: edges as i32 },
            PictureFit::Repeated => Fit::Repeated,
            PictureFit::Centred => Fit::Centred,
        },
    });
    Look {
        colors: look.colors.iter().map(|color| color.number()).collect(),
        fade: if look.is_sideways { Fade::Sideways } else { Fade::Down },
        transparency: look.transparency,
        picture,
        edges: look
            .borders
            .map(|border| border.map_or(Edge::default(), |(color, width)| Edge { color: color.number(), width: width as i32 })),
        radii: look.radii.map(|radius| radius as i32),
        corners: if look.is_smooth { Corners::Smooth } else { Corners::Pixels },
        margins: look.insets.map(|pixels| pixels as i32),
        shadow: look.shadow.map(|(color, right, down)| Shadow { color: color.number(), by: (right, down) }),
        arrow: look.arrow.map(Color::number).zip(toward),
    }
}

pub fn work_of(paint: &Style, toward: Option<Toward>) -> Arc<Paintwork> {
    let [usual, hovered, pressed, disabled] = paint.looks().map(|look| look_of(look, toward));
    Arc::new(Paintwork { usual, hovered, pressed, disabled })
}

#[derive(Default)]
pub struct Paints {
    paints: Vec<Arc<Paintwork>>,
    bars: Vec<Scrollbar>,
}

impl Paints {
    pub fn keep(&mut self, paint: &Style) -> String {
        self.paints.push(work_of(paint, None));
        (self.paints.len() - 1).to_string()
    }

    pub fn keep_bar(&mut self, bar: &Scrollbar) -> String {
        let known = self.bars.iter().position(|known| known == bar);
        known
            .unwrap_or_else(|| {
                self.bars.push(bar.clone());
                self.bars.len() - 1
            })
            .to_string()
    }

    pub fn dress(&self, node: &mut Node) {
        fn told<'k, T>(node: &Node, name: &str, kept: &'k [T]) -> Option<&'k T> {
            kept.get(node.var(name)?.parse::<usize>().ok()?)
        }
        if let Some(paint) = told(node, PAINT, &self.paints) {
            node.paintwork = Some(Arc::clone(paint));
        }
        if let Some(bar) = told(node, BAR, &self.bars) {
            bars::dress(bar, node);
        }
        node.children.iter_mut().for_each(|child| self.dress(child));
    }
}

#[cfg(test)]
mod tests {
    use plugins::ui::{Image, Side};

    use super::*;

    #[test]
    fn a_paint_is_told_whole_in_each_of_its_states() {
        let paint = Style::from(Color::BLUE).round(4).border_on(Side::Top, Color::RED, 2).shadow(Color::BLACK, 1, 2).arrow(Color::WHITE);
        let paint = paint.hovered(|style| style.color(Color::GREEN)).disabled(|style| style.opacity(40));
        let work = work_of(&paint, Some(Toward::Up));
        assert_eq!(work.usual.edges[1], Edge { color: Color::RED.number(), width: 2 });
        assert_eq!((work.usual.radii, work.usual.arrow), ([4; 4], Some((0xFF_FFFF, Toward::Up))));
        assert_eq!((&work.hovered.colors[..], work.hovered.radii), (&[Color::GREEN.number()][..], [4; 4]));
        assert_eq!((&work.pressed, work.disabled.transparency), (&work.hovered, 60), "pressed it is still under the pointer");
    }

    #[test]
    fn the_pictures_of_every_part_are_known_once() {
        let picture = |file| Image::own(file);
        let bar =
            Scrollbar::new().thumb(picture("a.png")).track(Style::from(picture("b.png")).hovered(|style| style.image(picture("a.png"))));
        assert_eq!(images(&Kind::Scrollbar(Box::new(bar))), ["a.png", "b.png"]);
        assert!(images(&Kind::Separator).is_empty());
    }
}
