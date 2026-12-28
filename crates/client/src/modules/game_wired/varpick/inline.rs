use ui::layout::Node;
use ui::window::Caret;

use super::super::shades::ink;
use super::{INPUT, VariablePicker};

impl VariablePicker {
    pub(super) fn fill_input(&self, region: &mut Node, focused: bool) {
        if let Some(input) = region.find_mut(INPUT) {
            input.caption = self.text.clone();
            if focused {
                input.set_caret(Caret::Shown);
            }
            if let Some(palette) = self.palette {
                ink(input, palette.ink);
            }
        }
        if let Some(p) = region.find_mut("input_placeholder_text") {
            p.visible = self.text.is_empty();
            if let Some(palette) = self.palette {
                ink(p, palette.muted);
            }
        }
    }

    pub fn inline(&self, width: i32) -> Node {
        let Some(t) = self.templates.as_ref() else { return Node::default() };
        let mut node = t.inline.clone();
        let h = node.rect.h;
        node.resize(width, h);
        if let Some(c) = node.find_mut("collapsed_view") {
            c.visible = !self.expanded;
            if let Some(style) = self.border_style() {
                c.style = style;
            }
            if let Some(palette) = self.palette {
                c.background = false;
                c.color = Some(palette.field);
                if let Some(icon) = c.find_mut("down_icon") {
                    icon.color = Some(palette.arrow);
                }
            }
        }
        if self.expanded {
            node.take("input_field_region");
        } else if let Some(region) = node.find_mut("input_field_region") {
            self.fill_input(region, false);
        }
        node
    }
}
