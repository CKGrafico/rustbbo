use markup::html::Element;
use plugins::ui::{NoteLook, Tone, Widget};

use super::elements::{element, named, wide};
use super::items::rimmed;
use super::letters::Ground;
use super::measures::{LEAST_LABEL, Measures};
use super::names::Name;
use super::style::{BOX_PADDING, GAP};

const EDGES: i32 = 2;
const PADDING: i32 = 16;
const TRIANGLE: [(i32, i32); 3] = [(0, 7), (1, 5), (2, 3)];

struct Paint {
    edge: &'static str,
    ground: &'static str,
    ink: &'static str,
}

fn paint_of(tone: Tone, ground: Ground) -> Paint {
    let paint = |edge, ground, ink| Paint { edge, ground, ink };
    match (ground, tone) {
        (Ground::Window, Tone::Info) => paint("#8fb9c900", "#d6e8ef00", "#1d4b5c"),
        (Ground::Window, Tone::Good) => paint("#93c29b00", "#d8ecda00", "#135c24"),
        (Ground::Window, Tone::Warning) => paint("#dcc27a00", "#fdf1cf00", "#6b4e00"),
        (Ground::Window, Tone::Danger) => paint("#dba79d00", "#fbe3de00", "#8c2413"),
        (Ground::Card, Tone::Info) => paint("#52b6e200", "#20425200", "#ffffff"),
        (Ground::Card, Tone::Good) => paint("#6ed65c00", "#25482500", "#ffffff"),
        (Ground::Card, Tone::Warning) => paint("#e0b84000", "#54451800", "#ffffff"),
        (Ground::Card, Tone::Danger) => paint("#e0675800", "#5a251d00", "#ffffff"),
    }
}

fn mark_as_wrong(drawn: &mut Element) {
    if let Some((_, class)) = drawn.attrs.iter_mut().find(|(name, _)| &**name == "class") {
        *class = format!("{class} wrong").into();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Points {
    Right,
    Down,
    Up,
}

pub fn triangle(points: Points) -> Element {
    let lines = TRIANGLE.map(|(at, long)| {
        let place = match points {
            Points::Down => format!("left: {at}px; top: {}px; width: {long}px; height: 1px", at + 2),
            Points::Up => format!("left: {at}px; top: {}px; width: {long}px; height: 1px", 4 - at),
            Points::Right => format!("left: {}px; top: {at}px; width: 1px; height: {long}px", at + 2),
        };
        element("div", "triangle-line").with("style", place)
    });
    element("div", "triangle").holding(lines)
}

impl Measures<'_> {
    pub(super) fn alert(&mut self, widget: &Widget, (tone, text, button): (Tone, &str, &str), width: i32) -> Element {
        let Paint { edge, ground, ink } = paint_of(tone, self.ground);
        let inner = width - EDGES - PADDING;
        let room = if button.is_empty() { 0 } else { self.button_width(button) };
        let is_beside = inner - room - GAP >= LEAST_LABEL;
        let words = element("p", if is_beside { "words share skin-3 wrap" } else { "words skin-3 wrap" });
        let words = words.with("params", "").with("style", format!("color: {ink}")).saying(text);
        let push = (!button.is_empty()).then(|| self.button(widget.id, button, room.min(inner)));
        let inside =
            element("div", if is_beside { "line alert" } else { "stack alert" }).holding([Some(words), push].into_iter().flatten());
        rimmed(edge, ground, width, inside)
    }

    pub(super) fn noted(&mut self, look: &NoteLook, inside: &[Widget], width: i32) -> Element {
        let mut drawn = self.all(inside, width);
        if look.is_wrong {
            drawn.iter_mut().for_each(mark_as_wrong);
        }
        let class = if look.is_wrong { "note under wrong-words skin-3 wrap" } else { "note under skin-3 wrap" };
        element("div", "tight").holding(drawn).holding([element("p", class).with("params", "").saying(&*look.text)])
    }

    pub(super) fn fold(&mut self, id: u32, (title, is_open): (&str, bool), inside: &[Widget], width: i32) -> Element {
        let words = element("p", "name share skin-3 weight-bold wrap").with("params", "").saying(title);
        let points = if is_open { Points::Down } else { Points::Right };
        let ground = wide(element("ui-border", "line fold-head fold skin-15"), width).with("tags", "#bg").with("params", "");
        let head = wide(named(element("ui-region", self.lit()), Name::Widget(id)), width);
        let head = head.holding([ground.holding([words, triangle(points)])]);
        let inside = is_open.then(|| element("div", "stack fold-inside").holding(self.all(inside, width - BOX_PADDING)));
        wide(element("ui-border", "fold skin-15"), width).holding([Some(head), inside].into_iter().flatten())
    }
}
