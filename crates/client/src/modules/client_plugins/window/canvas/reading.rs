use plugins::limits::{MOST_CORNERS, MOST_FIGURES, MOST_POINTS};
use plugins::phrases::Phrases;
use plugins::ui::{Figure, Layer, Point, Shape};

use crate::modules::client_plugins::window::tidy::shorten;

const FARTHEST: i32 = 100_000;
const LARGEST: u32 = 100_000;
const LARGEST_RADIUS: u32 = 4_000;
const THICKEST: u32 = 1_000;
const LONGEST_TEXT: usize = 500;

#[derive(Debug, Default)]
pub struct Read {
    written: Layer,
    figures: Vec<Figure>,
}

pub fn figures(layers: &[Read]) -> impl DoubleEndedIterator<Item = &Figure> {
    layers.iter().flat_map(|layer| &layer.figures)
}

fn near(point: &mut Point) {
    (point.x, point.y) = (point.x.clamp(-FARTHEST, FARTHEST), point.y.clamp(-FARTHEST, FARTHEST));
}

fn tidy(figure: &mut Figure) {
    near(&mut figure.at);
    figure.opacity = figure.opacity.min(100);
    match &mut figure.shape {
        Shape::Line { to, width } => {
            near(to);
            *width = (*width).clamp(1, THICKEST);
        }
        Shape::Path { points, width, fills_to, .. } => {
            points.truncate(MOST_POINTS);
            points.iter_mut().for_each(near);
            *width = (*width).clamp(1, THICKEST);
            *fills_to = fills_to.map(|y| y.clamp(-FARTHEST, FARTHEST));
        }
        Shape::Rect { width, height, round } => {
            (*width, *height, *round) = ((*width).min(LARGEST), (*height).min(LARGEST), (*round).min(LARGEST));
        }
        Shape::Circle { radius } => *radius = (*radius).min(LARGEST_RADIUS),
        Shape::Polygon(corners) => {
            corners.truncate(MOST_CORNERS);
            corners.iter_mut().for_each(near);
        }
        Shape::Text { text, .. } | Shape::FurniIcon(text) | Shape::Furni(text, _) | Shape::Badge(text) | Shape::ClientImage(text) => {
            shorten(text, LONGEST_TEXT)
        }
        Shape::Avatar { figure, .. } => shorten(figure, LONGEST_TEXT),
        _ => {}
    }
}

pub struct Reader<'p> {
    phrases: &'p Phrases,
    room: usize,
}

impl<'p> Reader<'p> {
    pub fn new(phrases: &'p Phrases) -> Self {
        Self { phrases, room: MOST_FIGURES }
    }

    pub fn knows(&mut self, layers: &[Read], written: &[Layer]) -> bool {
        let count = figures(layers).count();
        let is_known = count <= self.room && layers.iter().map(|layer| &layer.written).eq(written);
        self.room -= if is_known { count } else { 0 };
        is_known
    }

    pub fn read(&mut self, written: Vec<Layer>, before: &mut [Read]) -> Vec<Read> {
        let mut layers = Vec::with_capacity(written.len());
        for (at, written) in written.into_iter().enumerate() {
            let known = before.get_mut(at).filter(|known| known.written == written && known.figures.len() <= self.room);
            let layer = known.map(std::mem::take).unwrap_or_else(|| {
                let mut figures = written.figures();
                figures.truncate(self.room);
                figures.iter_mut().for_each(tidy);
                self.phrases.translate_figures(&mut figures);
                Read { written, figures }
            });
            self.room -= layer.figures.len();
            layers.push(layer);
        }
        layers
    }
}

#[cfg(test)]
mod tests {
    use plugins::ui::{Kind, Memory, Sketch, Ui};

    use super::*;

    fn written(draw: impl FnOnce(&mut Sketch)) -> Vec<Layer> {
        let mut widgets = Ui::draw(&mut Memory::default(), None, |ui| _ = ui.canvas(10, 10, draw));
        match widgets.pop().map(|widget| widget.kind) {
            Some(Kind::Canvas(look)) => look.layers,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_layer_that_has_not_changed_is_not_read_again() {
        let phrases = Phrases::default();
        let draw = |length: i32| {
            written(|draw| {
                draw.layer(1, |draw| _ = draw.circle((1, 1), 1));
                draw.layer(length, |draw| _ = draw.line((0, 0), (length, 0)));
            })
        };
        let mut before = Reader::new(&phrases).read(draw(5), &mut []);
        let address = before[0].figures.as_ptr();
        let now = Reader::new(&phrases).read(draw(9), &mut before);
        assert_eq!((now[0].figures.as_ptr(), now.len()), (address, 2));
        assert!(matches!(now[1].figures[0].shape, Shape::Line { to: Point { x: 9, .. }, .. }));
    }

    #[test]
    fn a_drawing_without_end_is_cut_and_its_numbers_are_sane() {
        let phrases = Phrases::default();
        let many = written(|draw| (0..MOST_FIGURES + 5).for_each(|_| _ = draw.circle((i32::MAX, i32::MIN), u32::MAX)));
        let mut reader = Reader::new(&phrases);
        let layers = reader.read(many.clone(), &mut []);
        assert_eq!(figures(&layers).count(), MOST_FIGURES);
        assert_eq!(figures(&layers).next().map(|figure| figure.at), Some(Point { x: FARTHEST, y: -FARTHEST }));
        assert_eq!(figures(&reader.read(many, &mut [])).count(), 0, "all the canvases of a view share the room");
        let corners = written(|draw| _ = draw.polygon((0..200).map(|at| (at, at))));
        let read = Reader::new(&phrases).read(corners, &mut []);
        assert!(matches!(&read[0].figures[0].shape, Shape::Polygon(corners) if corners.len() == MOST_CORNERS));
    }
}
