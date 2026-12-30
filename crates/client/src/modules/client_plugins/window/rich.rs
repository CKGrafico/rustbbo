use std::fmt::Write;

use markup::html::Element;
use plugins::ui::{Piece, Widget};
use ui::html::StyleSheet;
use ui::paint::Align;

use super::elements::{element, named, sized};
use super::letters::Ground;
use super::measures::Measures;
use super::names::Name;
use crate::content::UiContent;
use crate::engine::text::TextCache;
use crate::windows::rich_html::RichText;

const LETTERS: &str = "12";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inks {
    pub ground: Ground,
    pub links: u32,
}

impl Inks {
    fn words(self) -> &'static str {
        if self.ground == Ground::Window { "#000000" } else { "#ffffff" }
    }

    fn links(self) -> String {
        if self.ground == Ground::Window { format!("#{:06x}", self.links) } else { self.words().to_owned() }
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>")
}

pub fn html_of(pieces: &[Piece], inks: Inks) -> String {
    let mut html = format!("<font color=\"{}\">", inks.words());
    for (index, piece) in pieces.iter().enumerate() {
        let mut words = escaped(&piece.text);
        for (is_so, tag) in [(piece.is_bold, "b"), (piece.is_italic, "i"), (piece.is_link, "u")] {
            if is_so {
                words = format!("<{tag}>{words}</{tag}>");
            }
        }
        let color = piece.color.map(|color| format!("#{:06x}", color.number())).or_else(|| piece.is_link.then(|| inks.links()));
        if let Some(color) = color {
            words = format!("<font color=\"{color}\">{words}</font>");
        }
        if piece.is_link {
            words = format!("<a href=\"{index}\">{words}</a>");
        }
        html.push_str(&words);
    }
    let _ = write!(html, "</font>");
    html
}

pub fn laid(ui: &UiContent, text: &mut TextCache, pieces: &[Piece], inks: Inks, width: Option<i32>) -> RichText {
    let node = inks.ground.words("", LETTERS, false);
    RichText::new(ui, text, &node, &html_of(pieces, inks), Some(&StyleSheet::default()), width.map(f64::from))
}

pub fn placed(rich: RichText, widget: &Widget, width: i32) -> RichText {
    if widget.is_centred { rich.aligned(Align::Center, width) } else { rich }
}

impl Measures<'_> {
    pub fn inks(&self) -> Inks {
        Inks { ground: self.ground, links: self.accent.words() }
    }

    pub fn rich_width(&mut self, pieces: &[Piece]) -> i32 {
        let inks = self.inks();
        laid(self.ui, self.text, pieces, inks, None).width()
    }

    pub(super) fn rich(&mut self, widget: &Widget, pieces: &[Piece], width: i32) -> Element {
        let inks = self.inks();
        let size = (width, laid(self.ui, self.text, pieces, inks, Some(width)).height());
        let picture = sized(named(element("canvas", ""), Name::Picture(widget.id)), size).with("params", "");
        let has_links = pieces.iter().any(|piece| piece.is_link);
        let around = if has_links { "ui-region" } else { "div" };
        sized(named(element(around, ""), Name::Widget(widget.id)), size).with("interactive_cursor_disabled", "true").holding([picture])
    }
}

#[cfg(test)]
mod tests {
    use plugins::color::Color;

    use super::*;

    const INKS: Inks = Inks { ground: Ground::Window, links: 0x39_7A_91 };

    #[test]
    fn what_a_plugin_writes_is_never_a_tag() {
        let html = html_of(&[Piece { text: "<a href=\"9\">a & b</a>".into(), ..Piece::default() }], INKS);
        let parsed = ui::html::parse(&html, None);
        assert_eq!((parsed.text.as_str(), parsed.links.len()), ("<a href=\"9\">a & b</a>", 0));
    }

    #[test]
    fn each_piece_keeps_its_look_and_a_link_says_which_one_it_is() {
        let piece = |text: &str| Piece { text: text.into(), ..Piece::default() };
        let pieces = [
            Piece { is_bold: true, color: Some(Color::of(0xCC_00_00)), ..piece("Pip") },
            piece(" sells a "),
            Piece { is_link: true, ..piece("Throne") },
        ];
        let html = html_of(&pieces, INKS);
        assert!(html.contains("<font color=\"#cc0000\"><b>Pip</b></font> sells a "), "{html}");
        let parsed = ui::html::parse(&html, None);
        assert_eq!((parsed.text.as_str(), parsed.links.len(), parsed.links[0].href.as_str()), ("Pip sells a Throne", 1, "2"));
    }
}
