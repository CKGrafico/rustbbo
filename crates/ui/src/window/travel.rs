use super::Window;
use crate::animation::easing::{Easing, lerp};
use crate::layout::{Going, Height, Node};
use crate::{tag, target};

const TRAVEL_MS: f64 = 320.0;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    name: Box<str>,
    y: i32,
    going: Going,
    is_pressable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places(Vec<Place>);

impl Places {
    fn of(&self, name: &str) -> Option<&Place> {
        self.0.iter().find(|place| *place.name == *name)
    }

    fn has_any_of(&self, other: &Places) -> bool {
        self.0.iter().any(|place| other.of(&place.name).is_some())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Traveller {
    name: Box<str>,
    from: Going,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Travel {
    list: Box<str>,
    began_ms: Option<f64>,
    travellers: Vec<Traveller>,
}

fn at(from: Going, part: f64) -> Going {
    let left = |whole: f64| lerp(whole, 0.0, part).round();
    Going {
        down: left(f64::from(from.down)) as i32,
        hidden: (f64::from(from.hidden) * (2.0 - 2.0 * part).min(1.0)).round() as u8,
        height: from.height,
    }
}

fn rows<'a>(root: &'a Node, list: &str) -> &'a [Node] {
    root.find(list).and_then(|list| list.find_tag(tag::ITEMLIST)).map_or(&[], |items| &items.children)
}

impl Window {
    pub fn places(&self, list: &str) -> Places {
        let place = |row: &Node| Place {
            name: row.name.clone(),
            y: row.rect.y + row.going.down,
            going: row.going,
            is_pressable: target::processes_input(row),
        };
        Places(rows(&self.root, list).iter().filter(|row| row.visible && !row.name.is_empty()).map(place).collect())
    }

    pub fn travel_from(&mut self, list: &str, before: &Places, first: Option<&str>) {
        self.travel = None;
        let after = self.places(list);
        if !after.has_any_of(before) {
            return;
        }
        let height = |place: &Place, old: &Place| match place.is_pressable {
            _ if first == Some(&*place.name) => Height::Top,
            true => old.going.height.max(Height::Above),
            false => old.going.height,
        };
        let from = |place: &Place| match before.of(&place.name) {
            Some(old) => Going { down: old.y - place.y, hidden: old.going.hidden, height: height(place, old) },
            None => Going { hidden: u8::MAX, ..Going::default() },
        };
        let travellers: Vec<Traveller> = after
            .0
            .iter()
            .map(|place| Traveller { name: place.name.clone(), from: from(place) })
            .filter(|traveller| (traveller.from.down, traveller.from.hidden) != (0, 0))
            .collect();
        if !travellers.is_empty() {
            self.travel = Some(Travel { list: list.into(), began_ms: None, travellers });
        }
    }

    pub fn travel(&mut self, now_ms: f64) {
        let Some(mut travel) = self.travel.take() else { return };
        let began = *travel.began_ms.get_or_insert(now_ms);
        let part = ((now_ms - began) / TRAVEL_MS).clamp(0.0, 1.0);
        let is_there = part >= 1.0;
        let Some(items) = self.root.find_mut(&travel.list).and_then(|list| list.find_tag_mut(tag::ITEMLIST)) else { return };
        for traveller in &travel.travellers {
            if let Some(row) = items.children.iter_mut().find(|row| row.name == traveller.name) {
                row.going = if is_there { Going::default() } else { at(traveller.from, Easing::EaseInOut.apply(part)) };
            }
        }
        self.travel = (!is_there).then_some(travel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Layout;
    use Height::{Above, Ground, Top};

    fn list(rows: &[&str]) -> Window {
        let row = |name: &&str| {
            let kind = if name.starts_with("card") { "region" } else { "container" };
            let params = if kind == "region" { 1 } else { 0 };
            format!(r#"<{kind} x="0" y="0" width="50" height="20" params="{params}" style="0" name="{name}"/>"#)
        };
        let rows: String = rows.iter().map(row).collect();
        let xml = format!(
            r#"<layout><window><container x="0" y="0" width="60" height="200" params="0" style="0" name="rows"><children>
            <itemlist_vertical x="0" y="0" width="50" height="200" params="0" style="0" name="list" tags="_ITEMLIST"><children>{rows}</children></itemlist_vertical>
            </children></container></window></layout>"#
        );
        let mut window = Window::new(Layout::parse(&xml, |_| None).unwrap().root);
        window.arrange();
        window
    }

    fn shown(window: &Window) -> Vec<(i32, u8, Height)> {
        window.places("rows").0.iter().map(|place| (place.y, place.going.hidden, place.going.height)).collect()
    }

    #[test]
    fn a_row_that_changes_place_goes_there_over_the_ones_that_make_room() {
        let before = list(&["on", "card:a", "card:b", "off", "card:c"]).places("rows");
        let mut window = list(&["on", "card:b", "off", "card:a", "card:c"]);
        window.travel_from("rows", &before, Some("card:a"));
        window.travel(1_000.0);
        assert_eq!(
            shown(&window),
            [(0, 0, Ground), (40, 0, Above), (60, 0, Ground), (20, 0, Top), (80, 0, Ground)],
            "all begin where they were"
        );
        window.travel(1_000.0 + TRAVEL_MS / 2.0);
        assert_eq!(shown(&window), [(0, 0, Ground), (30, 0, Above), (50, 0, Ground), (40, 0, Top), (80, 0, Ground)]);
        window.travel(1_000.0 + TRAVEL_MS);
        assert_eq!(shown(&window), [0, 20, 40, 60, 80].map(|y| (y, 0, Ground)));
        assert!(window.travel.is_none());
    }

    #[test]
    fn a_new_title_appears_when_there_is_room_and_a_card_goes_over_the_titles() {
        let before = list(&["off", "card:a", "card:b"]).places("rows");
        let mut window = list(&["on", "card:a", "off", "card:b"]);
        window.travel_from("rows", &before, Some("card:a"));
        window.travel(0.0);
        assert_eq!(shown(&window), [(0, 255, Ground), (20, 0, Ground), (0, 0, Ground), (40, 0, Above)]);
        window.travel(TRAVEL_MS / 2.0);
        assert_eq!(shown(&window)[0], (0, 255, Ground), "it waits for the others to make room");
        window.travel(TRAVEL_MS * 0.75);
        assert!((1..100).contains(&shown(&window)[0].1));
        let before = list(&["card:a", "off"]).places("rows");
        let mut window = list(&["off", "card:a"]);
        window.travel_from("rows", &before, Some("card:a"));
        window.travel(0.0);
        assert_eq!(shown(&window), [(20, 0, Ground), (0, 0, Top)]);
    }

    #[test]
    fn a_change_on_the_way_goes_on_from_what_is_seen() {
        let before = list(&["card:a", "card:b", "card:c"]).places("rows");
        let mut window = list(&["card:b", "card:c", "card:a"]);
        window.travel_from("rows", &before, Some("card:a"));
        window.travel(0.0);
        window.travel(TRAVEL_MS / 2.0);
        let half_way = window.places("rows");
        let mut again = list(&["card:b", "card:c", "card:a"]);
        again.travel_from("rows", &half_way, None);
        again.travel(500.0);
        assert_eq!(shown(&again), shown(&window));
    }

    #[test]
    fn another_page_is_there_at_once() {
        let before = list(&["card:a", "card:b"]).places("rows");
        let mut window = list(&["tab", "text"]);
        window.travel_from("rows", &before, Some("card:a"));
        window.travel(0.0);
        assert_eq!(shown(&window), [(0, 0, Ground), (20, 0, Ground)]);
    }
}
