use markup::html::Element;
use plugins::ui::{ButtonLook, Weight, Widget};

use super::elements::{element, named, wide};
use super::measures::Measures;
use super::names::Name;
use super::pictures::BUSY;
use super::style::BUTTON_PADDING;

pub const HEIGHT: i32 = 28;
const LEAST: i32 = 70;
const MARK: i32 = 20;
const MARK_GAP: i32 = 5;
const WORDS_TOP: i32 = 5;
const WORDS_HEIGHT: i32 = 18;

fn class_of(weight: Weight) -> &'static str {
    match weight {
        Weight::Usual => "push skin-3 button-shiny-regular",
        Weight::Main | Weight::Danger => "push skin-6 button-shiny-regular",
    }
}

fn dye_of(weight: Weight) -> &'static str {
    if weight == Weight::Danger { "; --color: #cc3b3000" } else { "" }
}

fn ink_of(weight: Weight, is_enabled: bool) -> &'static str {
    match (weight, is_enabled) {
        (Weight::Usual, true) => "#000000",
        (Weight::Usual, false) => "#8a8a8a",
        (Weight::Main | Weight::Danger, true) => "#ffffff",
        (Weight::Main | Weight::Danger, false) => "#d8d8d8",
    }
}

impl Measures<'_> {
    fn mark_of(&self, look: &ButtonLook) -> Option<(i32, i32)> {
        if look.is_busy {
            return Some((BUSY, BUSY));
        }
        let (width, height) = (self.picture)(look.icon.as_ref()?.file())?;
        Some((width.min(MARK), height.min(MARK)))
    }

    pub fn dressed_width(&mut self, label: &str, look: &ButtonLook) -> i32 {
        let mark = self.mark_of(look).map(|(width, _)| width);
        if label.is_empty() {
            return HEIGHT.max(mark.unwrap_or_default() + 8);
        }
        (self.button_width(label) + mark.map_or(0, |width| width + MARK_GAP)).max(LEAST)
    }

    pub(super) fn dressed_button(&mut self, widget: &Widget, label: &str, look: &ButtonLook, width: i32) -> Element {
        let mark = self.mark_of(look);
        let taken = mark.map_or(0, |(width, _)| width + if label.is_empty() { 0 } else { MARK_GAP });
        let label = if label.is_empty() { String::new() } else { self.shortened(label, "13", width - BUTTON_PADDING - taken) };
        let room = self.dressed_width(&label, look).min(width);
        let push = named(element("button", class_of(look.weight)), Name::Widget(widget.id))
            .with("style", format!("width: {room}px{}", dye_of(look.weight)));
        let Some((mark_width, mark_height)) = mark else { return push.saying(&label) };
        let words = self.width_of(&label, "13", false) + 6;
        let words = if label.is_empty() { 0 } else { words.min(room - taken - 8) };
        let left = (room - taken - words) / 2;
        let place = format!(
            "position: absolute; left: {left}px; top: {}px; width: {mark_width}px; height: {mark_height}px",
            (HEIGHT - mark_height) / 2
        );
        let picture = named(element("canvas", ""), Name::TabIcon(widget.id, 0)).with("params", "").with("style", place);
        let ink = ink_of(look.weight, widget.is_enabled);
        let place = format!(
            "position: absolute; left: {}px; top: {WORDS_TOP}px; width: {words}px; height: {WORDS_HEIGHT}px; font-size: 13px; color: {ink}",
            left + taken
        );
        let said = (!label.is_empty()).then(|| element("span", "skin-3").with("params", "").with("style", place).saying(&label));
        wide(element("div", "push"), room).holding([Some(push), Some(picture), said].into_iter().flatten())
    }
}
