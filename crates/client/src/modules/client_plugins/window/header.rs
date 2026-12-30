use markup::html::Element;
use plugins::color::Color;
use plugins::ui::{Kind, Style, TabHead, Widget};

use super::elements::{element, named, wide};
use super::measures::Measures;
use super::names::Name;
use super::style::{FRAME_PADDING, GAP};
use super::styled::dressed;
use super::tabs::Tabs;

const BLEED: (i32, i32) = (2, 3);
const EDGES: i32 = 2;
const TITLE: i32 = 32;
const ABOVE: i32 = 12;
const SIDE: i32 = 12;
const TAB: i32 = 31;
const TAB_GAP: i32 = 3;
const JOINT: i32 = 6;
const LEAST_TAB: i32 = 50;
const TAB_PADDING: i32 = 20;
const TAB_PICTURE: (i32, i32) = (40, 28);
const PICTURE_GAP: i32 = 5;
const PAPER: &str = "#e9e9e1";
const OTHER_TAB: &str = "#7f918f";

pub struct Header<'w> {
    title: &'w str,
    color: Option<Color>,
    style: Option<&'w Style>,
    inside: &'w [Widget],
}

pub fn split(widgets: &[Widget]) -> (Option<Header<'_>>, &[Widget]) {
    match widgets {
        [Widget { kind: Kind::Header { title, color, style, inside }, .. }, rest @ ..] => {
            (Some(Header { title, color: *color, style: style.as_deref(), inside }), rest)
        },
        _ => (None, widgets),
    }
}

pub fn first_tabs(widgets: &[Widget]) -> Option<(Tabs<'_>, &[Widget])> {
    match widgets {
        [Widget { id, kind: Kind::Tabs { heads, chosen, body }, .. }, after @ ..] => {
            Some((Tabs { id: *id, heads, chosen: *chosen, body }, after))
        }
        _ => None,
    }
}

pub fn only_tabs(widgets: &[Widget]) -> Option<Tabs<'_>> {
    first_tabs(widgets).filter(|(_, after)| after.is_empty()).map(|(tabs, _)| tabs)
}

pub fn open_tab(widgets: &[Widget]) -> Option<u32> {
    match split(widgets) {
        (Some(_), below) => first_tabs(below).map(|(tabs, _)| tabs.chosen),
        (None, below) => only_tabs(below).map(|tabs| tabs.chosen),
    }
}

fn at((left, top): (i32, i32), (width, height): (i32, i32), more: &str) -> String {
    format!("position: absolute; left: {left}px; top: {top}px; width: {width}px; height: {height}px; {more}")
}

impl Header<'_> {
    pub fn height(&self, has_tabs: bool) -> i32 {
        let words = if self.title.is_empty() && self.inside.is_empty() { 0 } else { TITLE + ABOVE };
        ABOVE + words + if has_tabs { TAB } else { 0 }
    }
}

impl Measures<'_> {
    fn tab_picture(&self, head: &TabHead) -> Option<(i32, i32)> {
        let (width, height) = (self.picture)(head.icon.as_ref()?.file())?;
        Some((width.min(TAB_PICTURE.0), height.min(TAB_PICTURE.1)))
    }

    fn tab_room(&mut self, head: &TabHead) -> i32 {
        let words = if head.title.is_empty() { 0 } else { self.width_of(&head.title, "12", true) };
        let picture = self.tab_picture(head).map_or(0, |(width, _)| width);
        let gap = if words > 0 && picture > 0 { PICTURE_GAP } else { 0 };
        (words + gap + picture + TAB_PADDING).max(LEAST_TAB)
    }

    fn joined_tabs(&mut self, tabs: &Tabs, (bottom, width): (i32, i32)) -> Vec<Element> {
        let count = tabs.heads.len() as i32;
        let rooms: Vec<i32> = tabs.heads.iter().map(|head| self.tab_room(head)).collect();
        let free = width - 2 * SIDE - TAB_GAP * (count - 1).max(0);
        let whole: i32 = rooms.iter().sum();
        let mut left = SIDE;
        let mut drawn = Vec::with_capacity(tabs.heads.len());
        for ((index, head), wanted) in (0..).zip(tabs.heads).zip(rooms) {
            let room = if whole > free { wanted * free / whole.max(1) } else { wanted };
            let is_chosen = index == tabs.chosen;
            let paint = self.tab_paint(is_chosen);
            let color = if is_chosen { PAPER } else { OTHER_TAB };
            let height = if is_chosen { TAB + JOINT } else { TAB - 1 };
            let face = element("ui-border", "skin-15").with("name", "header_tab").with("params", "");
            let mut inside = Vec::new();
            if paint.is_none() {
                inside.push(face.with("style", at((0, 0), (room, height), &format!("--color: {color}00"))));
                inside.push(element("div", "").with("style", at((0, height - 8), (room, 8), &format!("background-color: {color}ff"))));
            }
            let picture = self.tab_picture(head);
            let mut from = TAB_PADDING / 2;
            if let Some((width, height)) = picture {
                from = if head.title.is_empty() { (room - width) / 2 } else { from };
                let canvas = named(element("canvas", ""), Name::TabIcon(tabs.id, index)).with("params", "");
                inside.push(canvas.with("style", at((from, (TAB - height) / 2 + 1), (width, height), "")));
                from += width + PICTURE_GAP;
            }
            let said = self.shortened(&head.title, "12", room - from - 6);
            if !said.is_empty() {
                let ink = if is_chosen { "#000000" } else { "#ffffff" };
                let words = element("span", "tab-words skin-3 weight-bold").with("params", "");
                let place = at((from, 7), (room - from - 4, 18), &format!("color: {ink}"));
                let words = if picture.is_none() { words.with("auto_size", "center") } else { words };
                let place = if picture.is_none() { at((4, 7), (room - 8, 18), &format!("color: {ink}")) } else { place };
                inside.push(words.with("style", place).saying(&said));
            }
            let region = named(element("ui-region", ""), Name::Option(tabs.id, index));
            let region = dressed(region.with("style", at((left, bottom - TAB), (room, height), "")).holding(inside), paint);
            let tip = if head.tip.is_empty() && said != head.title { &head.title } else { &head.tip };
            drawn.push(if tip.is_empty() { region } else { region.with("title", tip.as_str()) });
            left += room + TAB_GAP;
        }
        drawn
    }

    pub(super) fn header(&mut self, header: &Header, tabs: Option<&Tabs>, width: i32) -> Element {
        let (width, height) = (width - EDGES, header.height(tabs.is_some()));
        let color = header.color.map_or(self.accent.band(), Color::number);
        let ground = if header.style.is_some() { String::new() } else { format!("background-color: #{color:06x}ff") };
        let place = at((-BLEED.0, -BLEED.1), (width, height + BLEED.1), &ground);
        let mut inside = Vec::new();
        if !header.title.is_empty() {
            let words = element("span", "skin-3 weight-bold").with("params", "").with("auto_size", "center");
            let place = at((SIDE, ABOVE), (width - 2 * SIDE, TITLE), "font-size: 28px; color: #ffffff");
            inside.push(words.with("style", place).saying(header.title));
        }
        if !header.inside.is_empty() {
            let room = self.snug_of(header.inside).min(width / 2);
            let controls = wide(element("div", "tight"), room).holding(self.all(header.inside, room));
            let holder = element("div", "")
                .with("style", format!("position: absolute; left: {}px; top: {ABOVE}px; width: {room}px", width - SIDE - room));
            inside.push(holder.holding([controls]));
        }
        if let Some(tabs) = tabs {
            inside.extend(self.joined_tabs(tabs, (height + BLEED.1, width)));
        }
        let band = element("div", "").with("id", "plugin_header").with("style", place).holding(inside);
        dressed(band, header.style.map(|style| self.paints.keep(style)))
    }

    pub(super) fn under_header(
        &mut self,
        (body, after): (&[Widget], &[Widget]),
        (room, height): (i32, Option<i32>),
        name: String,
    ) -> Vec<Element> {
        let width = if height.is_some() { room - self.bar_room() } else { room };
        let inside = [self.all(body, width), self.all(after, width)].concat();
        match height {
            Some(height) => vec![self.list(name, (room, height), inside)],
            None => inside,
        }
    }
}

pub const TOP_GAP: i32 = GAP;
const _: () = assert!(FRAME_PADDING > 2 * BLEED.0);

#[cfg(test)]
mod tests {
    use plugins::ui::{Memory, Ui};

    use super::*;

    fn drawn(view: impl FnOnce(&mut Ui)) -> Vec<Widget> {
        Ui::draw(&mut Memory::default(), None, view)
    }

    fn tabs(ui: &mut Ui) {
        ui.tab("Hats", |ui| _ = ui.text("One"));
        ui.tab("Shoes", |ui| _ = ui.text("Two"));
    }

    #[test]
    fn the_tabs_after_a_header_are_joined_to_it_also_when_something_follows_them() {
        let widgets = drawn(|ui| {
            _ = ui.header("Closet", |_| {}).color(Color::BLUE);
            tabs(ui);
            ui.title("Saved");
        });
        let (header, below) = split(&widgets);
        let header = header.expect("a header");
        let (joined, after) = first_tabs(below).expect("its tabs");
        assert_eq!((header.title, header.color, joined.heads.len(), after.len()), ("Closet", Some(Color::BLUE), 2, 1));
        assert_eq!(open_tab(&widgets), Some(0));
        assert!(header.height(true) > header.height(false));
    }

    #[test]
    fn without_a_header_the_tabs_are_of_the_window_only_when_they_are_alone() {
        assert_eq!(open_tab(&drawn(tabs)), Some(0));
        let followed = drawn(|ui| {
            tabs(ui);
            ui.title("Saved");
        });
        assert!(split(&followed).0.is_none() && open_tab(&followed).is_none());
    }
}
