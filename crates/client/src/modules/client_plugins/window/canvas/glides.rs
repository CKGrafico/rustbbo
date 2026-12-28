use ahash::AHashMap;
use plugins::ui::{Figure, Point};
use ui::animation::easing::ease_out_cubic;

const GLIDES_S: f64 = 0.16;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Going {
    at: Point,
    away: Point,
    since: f64,
}

impl Going {
    fn left(&self, now: f64) -> Point {
        let left = 1.0 - ease_out_cubic(((now - self.since) / GLIDES_S).clamp(0.0, 1.0));
        let part = |side: i32| (f64::from(side) * left).round() as i32;
        Point { x: part(self.away.x), y: part(self.away.y) }
    }
}

#[derive(Debug, Default)]
pub struct Glides(AHashMap<u32, Going>);

impl Glides {
    pub fn follow<'f>(&mut self, figures: impl Iterator<Item = &'f Figure>, now: f64) {
        let before = std::mem::take(&mut self.0);
        for figure in figures.filter(|figure| figure.glides) {
            let Some(id) = figure.id else { continue };
            self.0.entry(id).or_insert_with(|| match before.get(&id) {
                Some(known) if known.at == figure.at => *known,
                Some(known) => Going { at: figure.at, away: known.at + known.left(now) - figure.at, since: now },
                None => Going { at: figure.at, away: Point::default(), since: now },
            });
        }
    }

    pub fn leave(&mut self, id: u32, by: Point, now: f64) {
        if let Some(going) = self.0.get_mut(&id) {
            (going.away, going.since) = (by, now);
        }
    }

    pub fn offset(&self, figure: &Figure, now: f64) -> Point {
        let going = figure.id.filter(|_| figure.glides).and_then(|id| self.0.get(&id));
        going.map_or(Point::default(), |going| going.left(now))
    }

    pub fn are_going(&self, now: f64) -> bool {
        self.0.values().any(|going| going.away != Point::default() && now - going.since < GLIDES_S)
    }
}

#[cfg(test)]
mod tests {
    use plugins::ui::{Kind, Memory, Ui};

    use super::*;

    fn at(x: i32) -> Vec<Figure> {
        let mut widgets = Ui::draw(&mut Memory::default(), None, |ui| _ = ui.canvas(9, 9, |draw| _ = draw.circle((x, 0), 3).id(1).glide()));
        match widgets.pop().map(|widget| widget.kind) {
            Some(Kind::Canvas(look)) => look.figures(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn what_changes_place_goes_there_little_by_little() {
        let mut glides = Glides::default();
        glides.follow(at(100).iter(), 1.0);
        assert!(!glides.are_going(1.0), "it appears in its place");
        let there = at(20);
        glides.follow(there.iter(), 2.0);
        let x = |glides: &Glides, now| there[0].at.x + glides.offset(&there[0], now).x;
        assert_eq!((x(&glides, 2.0), x(&glides, 2.0 + GLIDES_S)), (100, 20));
        let middle = x(&glides, 2.05);
        assert!(middle > 20 && middle < 100, "{middle}");
        glides.follow(at(60).iter(), 2.05);
        assert_eq!(60 + glides.offset(&at(60)[0], 2.05).x, middle, "it goes on from where it was");
        assert!(glides.are_going(2.1) && !glides.are_going(2.05 + GLIDES_S));
    }

    #[test]
    fn what_was_dragged_goes_on_from_where_it_was_left() {
        let mut glides = Glides::default();
        glides.follow(at(10).iter(), 1.0);
        glides.leave(1, (33, 5).into(), 3.0);
        glides.follow(at(40).iter(), 3.0);
        assert_eq!(glides.offset(&at(40)[0], 3.0), (3, 5).into());
    }
}
