use markup::html::Element;
use plugins::ui::{BoxLook, Widget};

use super::elements::{element, named};
use super::measures::Measures;
use super::names::Name;
use super::paints::PAINT;

impl Measures<'_> {
    pub(super) fn boxed(&mut self, widget: &Widget, look: &BoxLook, inside: &[Widget], width: i32) -> Element {
        let width = look.width.map_or(width, |wanted| (wanted as i32).min(width));
        let padding = look.padding as i32;
        let was_part = self.is_part;
        self.is_part |= widget.is_whole;
        let inside = self.all(inside, (width - 2 * padding).max(1));
        self.is_part = was_part;
        let height = look.height.map_or_else(String::new, |height| format!(" height: {height}px;"));
        let middle = if look.is_in_the_middle { " justify-content: center;" } else { "" };
        let style = format!("display: flex; flex-direction: column; width: {width}px; padding: {padding}px; gap: 6px;{height}{middle}");
        let is_lit = !was_part && (widget.is_whole || look.style.looks().iter().any(|state| **state != look.style.usual));
        let holder = if is_lit { element("ui-region", "") } else { element("div", "") };
        let holder = if widget.is_whole && !was_part { named(holder, Name::Widget(widget.id)) } else { holder };
        let holder = if is_lit && !widget.is_whole { holder.with("interactive_cursor_disabled", "true") } else { holder };
        holder.with(PAINT, self.paints.keep(&look.style)).with("style", style).holding(inside)
    }
}
