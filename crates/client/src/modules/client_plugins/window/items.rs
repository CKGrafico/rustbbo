use std::borrow::Cow;

use markup::html::Element;
use plugins::ui::{ItemLook, Kind, Widget};
use ui::window::DRAGS_ROWS;

use super::elements::{element, named, wide};
use super::letters::Ground;
use super::measures::{LEAST_LABEL, Measures};
use super::names::Name;
use super::pictures::ICON;
use super::style::GAP;

const EDGES: i32 = 2;
const PADDING: i32 = 16;
const GRIP: i32 = 14;
const SORTED_PADDING: i32 = 13;
const GRIP_DOTS: [(i32, i32); 6] = [(3, 0), (7, 0), (3, 5), (7, 5), (3, 10), (7, 10)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    Plain,
    Active,
}

pub fn rimmed(edge: &str, ground: &str, width: i32, inside: Element) -> Element {
    let ground =
        element("ui-border", "rim-ground skin-15").with("tags", "#bg").with("style", format!("--color: {ground}")).holding([inside]);
    let edge = element("ui-border", "rim skin-15").with("tags", "#edge").with("style", format!("width: {width}px; --color: {edge}"));
    edge.with("params", "").holding([ground.with("params", "")])
}

impl Measures<'_> {
    pub fn lit(&self) -> &'static str {
        if self.ground == Ground::Window { "dynamic-surface" } else { "dynamic-surface-dark" }
    }

    fn tint(&self, tint: Tint) -> (Cow<'static, str>, Cow<'static, str>) {
        match (self.ground, tint) {
            (Ground::Window, Tint::Plain) => ("#c4c4bd00".into(), "#ffffff00".into()),
            (Ground::Window, Tint::Active) => {
                (format!("#{:06x}00", self.accent.face()).into(), format!("#{:06x}00", self.accent.palest()).into())
            }
            (Ground::Card, Tint::Plain) => ("#6b6b6b00".into(), "#4a4a4a00".into()),
            (Ground::Card, Tint::Active) => ("#52b6e200".into(), "#20425200".into()),
        }
    }

    fn in_a_card<R>(&mut self, draw: impl FnOnce(&mut Self) -> R) -> R {
        let before = std::mem::replace(&mut self.is_in_card, true);
        let drawn = draw(self);
        self.is_in_card = before;
        drawn
    }

    pub fn controls_width(&mut self, controls: &[Widget]) -> i32 {
        self.in_a_card(|measures| {
            let widths = controls.iter().map(|control| measures.wanted(control).unwrap_or_else(|| measures.least(control)));
            widths.sum::<i32>() + GAP * (controls.len() as i32 - 1).max(0)
        })
    }

    pub(super) fn item(&mut self, widget: &Widget, look: &ItemLook, controls: &[Widget], width: i32) -> Element {
        let inner = width - EDGES - PADDING;
        let picture = look.picture.is_some().then(|| {
            let canvas = named(element("canvas", "item-picture"), Name::Picture(widget.id));
            canvas.with("params", "")
        });
        let taken = if picture.is_some() { ICON + GAP } else { 0 };
        let needed = self.controls_width(controls);
        let is_beside = inner - taken - needed - GAP >= LEAST_LABEL;
        let line = |class: &str, text: &str| element("p", class).with("params", "").saying(text);
        let title = line("name skin-3 weight-bold wrap", &look.title);
        let detail = (!look.detail.is_empty()).then(|| line("note skin-3 wrap", &look.detail));
        let words = element("div", "share").holding([Some(title), detail].into_iter().flatten());
        let room = if is_beside { needed } else { inner };
        let controls = (!controls.is_empty()).then(|| {
            let drawn = self.in_a_card(|measures| measures.row(controls, room));
            wide(element("div", "firm"), room).holding([drawn])
        });
        let (beside, below) = if is_beside { (controls, None) } else { (None, controls) };
        let first = element("div", "line").holding(picture.into_iter().chain([words]).chain(beside));
        let inside = element("div", "stack item").holding([Some(first), below].into_iter().flatten());
        let (edge, ground) = self.tint(if look.is_active { Tint::Active } else { Tint::Plain });
        let is_styled = self.is_styled(widget);
        let card = if is_styled { wide(element("div", "rim"), width).holding([inside]) } else { rimmed(&edge, &ground, width, inside) };
        if !widget.is_whole {
            return card;
        }
        let region = element("ui-region", &format!("whole-area {}", self.lit()));
        wide(named(region, Name::Widget(widget.id)), width).holding([card])
    }

    pub(super) fn sortable(&mut self, id: u32, rows: &[Widget], width: i32) -> Element {
        let room = width - EDGES - SORTED_PADDING - GRIP - GAP;
        let (edge, ground) = self.tint(Tint::Plain);
        let rows: Vec<Element> = (0..)
            .zip(rows)
            .map(|(index, row)| {
                let dots = GRIP_DOTS.map(|(left, top)| element("div", "grip-dot").with("style", format!("left: {left}px; top: {top}px")));
                let grip = named(element("ui-region", "grip"), Name::Grip(id, index)).with(DRAGS_ROWS, "false").holding(dots);
                let inside: &[Widget] = if matches!(row.kind, Kind::Row(_)) { row.kind.inside() } else { std::slice::from_ref(row) };
                let drawn = self.in_a_card(|measures| measures.row(inside, room));
                let line = element("div", "line sorted").holding([grip, wide(element("div", ""), room).holding([drawn])]);
                named(wide(element("div", ""), width), Name::Sorted(id, index)).holding([rimmed(&edge, &ground, width, line)])
            })
            .collect();
        named(element("div", "sortable"), Name::Rows(id)).holding(rows)
    }
}
