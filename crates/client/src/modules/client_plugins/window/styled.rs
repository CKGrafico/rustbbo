use markup::html::{Content, Element};
use plugins::ui::{ButtonLook, Kind, Widget};

use super::buttons::{HEIGHT, LEAST, MARK_GAP, WORDS_HEIGHT};
use super::elements::{element, named, wide};
use super::measures::Measures;
use super::names::Name;
use super::paints::PAINT;
use super::style::BUTTON_PADDING;

const SURFACES: [&str; 8] = ["setting", "tall", "box", "plate", "alert", "code", "fold", "table"];
const FIELDS: [&str; 2] = ["field", "edge"];

pub fn dressed(element: Element, paint: Option<String>) -> Element {
    match paint {
        Some(paint) => element.with(PAINT, paint),
        None => element,
    }
}

fn first<'e>(element: &'e mut Element, is_it: &impl Fn(&Element) -> bool) -> Option<&'e mut Element> {
    if is_it(element) {
        return Some(element);
    }
    let children = element.children.iter_mut().filter_map(|child| if let Content::Element(child) = child { Some(child) } else { None });
    children.into_iter().find_map(|child| first(child, is_it))
}

fn has_one_of(element: &Element, classes: &[&str]) -> bool {
    element.classes().any(|class| classes.contains(&class))
}

pub fn put_on(drawn: &mut Element, paint: &str) {
    let ways: [&dyn Fn(&Element) -> bool; 4] = [
        &|element| has_one_of(element, &FIELDS),
        &|element| has_one_of(element, &SURFACES),
        &|element| &*element.tag == "ui-region",
        &|_| true,
    ];
    for is_it in ways {
        if let Some(found) = first(drawn, &is_it) {
            found.attrs.push((PAINT.into(), paint.into()));
            return;
        }
    }
}

impl Measures<'_> {
    pub(super) fn is_styled(&self, widget: &Widget) -> bool {
        self.styles.contains_key(&widget.id)
    }

    pub(super) fn paint_of(&mut self, widget: &Widget) -> Option<String> {
        let style = self.styles.get(&widget.id)?;
        let is_active = matches!(&widget.kind, Kind::Item { look, .. } if look.is_active);
        Some(if !widget.is_enabled {
            self.paints.keep_disabled(style)
        } else if is_active {
            self.paints.keep_chosen(style)
        } else {
            self.paints.keep(style)
        })
    }

    pub(super) fn tab_paint(&mut self, is_chosen: bool) -> Option<String> {
        let style = self.tab_style?;
        Some(if is_chosen { self.paints.keep_chosen(style) } else { self.paints.keep(style) })
    }

    pub(super) fn styled_button(&mut self, widget: &Widget, label: &str, look: &ButtonLook, width: i32) -> Element {
        let mark = self.mark_of(look);
        let taken = mark.map_or(0, |(width, _)| width + if label.is_empty() { 0 } else { MARK_GAP });
        let label = if label.is_empty() { String::new() } else { self.shortened(label, "13", width - BUTTON_PADDING - taken) };
        let room = if mark.is_some() { self.dressed_width(&label, look) } else { self.button_width(&label).max(LEAST) }.min(width);
        let words = if label.is_empty() { 0 } else { (self.width_of(&label, "13", false) + 6).min(room - taken - 8) };
        let left = (room - taken - words) / 2;
        let picture = mark.map(|(width, height)| {
            let place =
                format!("position: absolute; left: {left}px; top: {}px; width: {width}px; height: {height}px", (HEIGHT - height) / 2);
            named(element("canvas", ""), Name::TabIcon(widget.id, 0)).with("params", "").with("style", place)
        });
        let (letters, top) = self.ground.on_a_button();
        let said = (!label.is_empty()).then(|| {
            let place = format!(
                "position: absolute; left: {}px; top: {top}px; width: {words}px; height: {WORDS_HEIGHT}px; font-size: {letters}px; color: #000000",
                left + taken
            );
            element("span", "skin-3").with("params", "").with("style", place).saying(&label)
        });
        wide(named(element("ui-region", "push"), Name::Widget(widget.id)), room).holding(picture.into_iter().chain(said))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_goes_on_the_field_and_then_on_the_surface_of_the_control() {
        let painted = |mut drawn: Element| {
            put_on(&mut drawn, "3");
            first(&mut drawn, &|element| element.has_attr(PAINT)).map(|element| element.attr("class").unwrap_or_default().to_owned())
        };
        let field = || element("div", "field skin-3");
        assert_eq!(painted(element("div", "setting skin-15").holding([field()])).as_deref(), Some("field skin-3"));
        assert_eq!(painted(element("div", "").holding([element("div", "tall skin-15")])).as_deref(), Some("tall skin-15"));
        assert_eq!(painted(element("div", "around").holding([element("ui-region", "picture")])).as_deref(), Some("picture"));
        assert_eq!(painted(element("div", "around")).as_deref(), Some("around"));
    }
}
