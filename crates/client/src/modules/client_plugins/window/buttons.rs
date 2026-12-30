use markup::html::Element;
use plugins::ui::{ButtonLook, Weight, Widget};

use super::accent::Accent;
use super::elements::{element, named, wide};
use super::letters::Ground;
use super::measures::Measures;
use super::names::Name;
use super::pictures::BUSY;
use super::style::BUTTON_PADDING;

pub const HEIGHT: i32 = 28;
pub(super) const LEAST: i32 = 70;
const MARK: i32 = 20;
pub(super) const MARK_GAP: i32 = 5;
pub(super) const WORDS_HEIGHT: i32 = 18;
const DANGER: u32 = 0xCC_3B_30;
const DARK: &str = "#000000";

fn class_of(weight: Weight) -> &'static str {
    match weight {
        Weight::Usual => "push skin-3 button-shiny-regular",
        Weight::Main | Weight::Danger => "push skin-6 button-shiny-regular",
    }
}

fn dye_of(weight: Weight, accent: Accent) -> String {
    let dye = match weight {
        Weight::Usual => return String::new(),
        Weight::Main => accent.own_face(),
        Weight::Danger => Some(DANGER),
    };
    dye.map(|color| format!("; --color: #{color:06x}00")).unwrap_or_default()
}

fn ink_of(weight: Weight, accent: Accent, is_enabled: bool) -> &'static str {
    match (weight, is_enabled) {
        (Weight::Usual, true) => "#000000",
        (Weight::Usual, false) => "#8a8a8a",
        (Weight::Main, true) => accent.ink(),
        (Weight::Danger, true) => "#ffffff",
        (Weight::Main | Weight::Danger, false) => "#d8d8d8",
    }
}

impl Measures<'_> {
    pub fn card_dye(&self) -> String {
        let is_on_white = self.is_in_card && self.ground == Ground::Window;
        if is_on_white { format!("; --color: #{:06x}00", self.accent.palest()) } else { String::new() }
    }

    fn dye(&self, weight: Weight) -> String {
        if weight == Weight::Usual { self.card_dye() } else { dye_of(weight, self.accent) }
    }

    pub(super) fn mark_of(&self, look: &ButtonLook) -> Option<(i32, i32)> {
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
            .with("style", format!("width: {room}px{}", self.dye(look.weight)));
        let ink = ink_of(look.weight, self.accent, widget.is_enabled);
        let is_dark_on_light = look.weight == Weight::Main && self.accent.ink() == DARK;
        if mark.is_none() && !is_dark_on_light {
            return push.saying(&label);
        }
        let (mark_width, mark_height) = mark.unwrap_or_default();
        let words = self.width_of(&label, "13", false) + 6;
        let words = if label.is_empty() { 0 } else { words.min(room - taken - 8) };
        let left = (room - taken - words) / 2;
        let place = format!(
            "position: absolute; left: {left}px; top: {}px; width: {mark_width}px; height: {mark_height}px",
            (HEIGHT - mark_height) / 2
        );
        let picture = named(element("canvas", ""), Name::TabIcon(widget.id, 0)).with("params", "").with("style", place);
        let (letters, top) = self.ground.on_a_button();
        let place = format!(
            "position: absolute; left: {}px; top: {top}px; width: {words}px; height: {WORDS_HEIGHT}px; font-size: {letters}px; color: {ink}",
            left + taken
        );
        let said = (!label.is_empty()).then(|| element("span", "skin-3").with("params", "").with("style", place).saying(&label));
        wide(element("div", "push"), room).holding([Some(push), mark.map(|_| picture), said].into_iter().flatten())
    }
}
