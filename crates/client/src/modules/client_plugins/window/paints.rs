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

fn styles(kind: &Kind) -> Vec<&Style> {
    match kind {
        Kind::Box { look, .. } => vec![&look.style],
        Kind::Header { style: Some(style), .. } | Kind::TabStyle(style) => vec![&**style],
        Kind::Scrollbar(bar) | Kind::Barred { bar, .. } => bar.styles().collect(),
        _ => Vec::new(),
    }
}

pub fn images_of<'s>(styles: impl IntoIterator<Item = &'s Style>) -> Vec<&'s str> {
    let looks = styles.into_iter().flat_map(Style::told);
    let mut images: Vec<&str> = looks.filter_map(|look| Some(look.image.as_ref()?.0.file())).collect();
    images.sort_unstable();
    images.dedup();
    images
}

pub fn images(kind: &Kind) -> Vec<&str> {
    images_of(styles(kind))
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
        ink: look.ink.map(Color::number),
    }
}

pub fn work_of(style: &Style, toward: Option<Toward>) -> Arc<Paintwork> {
    let (looks, of) = (style.looks(), |look| look_of(look, toward));
    Arc::new(Paintwork {
        usual: of(looks.usual),
        hovered: of(looks.hovered),
        pressed: of(looks.pressed),
        focused: of(looks.focused),
        disabled: of(looks.disabled),
    })
}

fn still(look: &StyleLook) -> Arc<Paintwork> {
    let look = look_of(look, None);
    Arc::new(Paintwork { usual: look.clone(), hovered: look.clone(), pressed: look.clone(), focused: look.clone(), disabled: look })
}

#[derive(Default)]
pub struct Paints {
    paints: Vec<Arc<Paintwork>>,
    bars: Vec<Scrollbar>,
}

impl Paints {
    fn number_of(&mut self, work: Arc<Paintwork>) -> String {
        self.paints.push(work);
        (self.paints.len() - 1).to_string()
    }

    pub fn keep(&mut self, style: &Style) -> String {
        self.number_of(work_of(style, None))
    }

    pub fn keep_chosen(&mut self, style: &Style) -> String {
        self.number_of(still(style.looks().chosen))
    }

    pub fn keep_disabled(&mut self, style: &Style) -> String {
        self.number_of(still(style.looks().disabled))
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
            node.dynamic = None;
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
