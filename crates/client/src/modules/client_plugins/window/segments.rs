use markup::html::Element;

use super::elements::{element, named, shape, sized};
use super::measures::Measures;
use super::names::Name;

const HEIGHT: i32 = 26;
const PADDING: i32 = 18;

impl Measures<'_> {
    pub fn segments_width(&mut self, options: &[String]) -> i32 {
        let widest = options.iter().map(|option| self.width_of(option, "12", true)).max().unwrap_or_default();
        (widest + PADDING) * options.len() as i32
    }

    pub(super) fn segments(&mut self, id: u32, label: &str, options: &[String], (chosen, width): (Option<u32>, i32)) -> Element {
        if options.is_empty() {
            return element("div", "");
        }
        let count = options.len() as i32;
        let part = (self.segments_width(options) / count).min((width - super::style::ROW_PADDING) / count);
        let whole = part * count;
        let track = shape("segments_track", "skin-3", "4", "0xffb7b7b7", "2");
        let track = track.with(
            "style",
            format!("position: absolute; left: 1px; top: 1px; width: {}px; height: {}px; --color: #f4f4f400", whole - 2, HEIGHT - 2),
        );
        let parts: Vec<Element> = (0..)
            .zip(options)
            .map(|(index, option)| {
                let is_chosen = chosen == Some(index);
                let face = is_chosen.then(|| {
                    let face = element("button", "skin-3 button-shiny-regular").with("name", "segment_chosen").with("params", "");
                    face.with(
                        "style",
                        format!(
                            "position: absolute; left: 0px; top: 0px; width: {part}px; height: {HEIGHT}px; --color: #{:06x}00",
                            self.accent.face()
                        ),
                    )
                });
                let color = if is_chosen { self.accent.ink() } else { "#444444" };
                let said = self.shortened(option, "12", part - 6);
                let words = element("span", "tab-words skin-3 weight-bold").with("params", "").with("auto_size", "center");
                let words = words
                    .with("style", format!("position: absolute; left: 3px; top: 4px; width: {}px; height: 18px; color: {color}", part - 6));
                let region = sized(named(element("ui-region", ""), Name::Option(id, index)), (part, HEIGHT));
                region.holding([face, Some(words.saying(&said))].into_iter().flatten())
            })
            .collect();
        let row = element("div", "segments").with("style", format!("width: {whole}px")).holding([track]).holding(parts);
        if label.is_empty() { row } else { self.setting(label, row, whole, width) }
    }
}
