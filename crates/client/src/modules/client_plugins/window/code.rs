use markup::html::Element;
use render::DrawList;

use super::elements::{element, named, sized};
use super::items::rimmed;
use super::measures::Measures;
use super::names::Name;
use crate::engine::text::{FontFace, Style, TextCache};

const SIZE: u16 = 14;
const CELL: i32 = 7;
const LINE: i32 = 17;
const PADDING: i32 = 20;
const LEAST_COLUMNS: usize = 12;
const HANGING: usize = 4;
const KEYWORDS: [&str; 24] = [
    "as", "break", "const", "continue", "else", "enum", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "mut",
    "pub", "return", "self", "struct", "true", "use", "while",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ink {
    Plain,
    Keyword,
    Text,
    Number,
    Type,
    Comment,
}

impl Ink {
    fn color(self) -> u32 {
        match self {
            Self::Plain => 0xD8_E6_EC,
            Self::Keyword => 0x7C_C4_E0,
            Self::Text => 0xF2_C3_6B,
            Self::Number => 0xC4_B0_F0,
            Self::Type => 0x8F_D6_A8,
            Self::Comment => 0x82_99_A2,
        }
    }

    fn of_word(word: &str) -> Self {
        match word.chars().next() {
            Some(first) if first.is_ascii_digit() => Self::Number,
            Some(first) if first.is_uppercase() => Self::Type,
            _ if KEYWORDS.contains(&word) => Self::Keyword,
            _ => Self::Plain,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    at: (i32, i32),
    text: String,
    ink: Ink,
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

fn end_of_text(rest: &str) -> usize {
    let mut is_escaped = false;
    let end = rest.char_indices().skip(1).find(|&(_, letter)| {
        let ends = letter == '"' && !is_escaped;
        is_escaped = letter == '\\' && !is_escaped;
        ends
    });
    end.map_or(rest.len(), |(at, _)| at + 1)
}

fn inks(line: &str) -> Vec<(&str, Ink)> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let (end, ink) = if rest.starts_with("//") {
            (rest.len(), Ink::Comment)
        } else if first == '"' {
            (end_of_text(rest), Ink::Text)
        } else if is_of_a_word(first) {
            let end = rest.find(|letter| !is_of_a_word(letter)).unwrap_or(rest.len());
            (end, Ink::of_word(&rest[..end]))
        } else {
            (
                rest.find(|letter| is_of_a_word(letter) || letter == '"' || letter == '/').filter(|&at| at > 0).unwrap_or(first.len_utf8()),
                Ink::Plain,
            )
        };
        let (own, after) = rest.split_at(end);
        found.push((own, ink));
        rest = after;
    }
    found
}

fn cut(letters: &[(char, Ink)], room: usize) -> usize {
    if letters.len() <= room {
        return letters.len();
    }
    (1..=room).rev().find(|&at| can_break(letters, at)).unwrap_or(room)
}

fn can_break(letters: &[(char, Ink)], at: usize) -> bool {
    let before_a_call = matches!(letters[at..], [('.', Ink::Plain), (first, Ink::Plain), ..] if first.is_alphabetic());
    letters[at - 1].0 == ' ' || (before_a_call && letters[at - 1].0 == ')')
}

fn columns(width: i32) -> usize {
    usize::try_from(width / CELL).unwrap_or_default().max(LEAST_COLUMNS)
}

fn lines(text: &str, width: i32) -> Vec<(usize, Vec<(char, Ink)>)> {
    let columns = columns(width);
    let mut shown = Vec::new();
    for line in text.lines() {
        let indent = line.chars().take_while(|letter| *letter == ' ').count().min(columns / 2);
        let letters: Vec<(char, Ink)> =
            inks(line.trim_start()).into_iter().flat_map(|(part, ink)| part.chars().map(move |c| (c, ink))).collect();
        let (mut rest, mut left) = (&letters[..], indent);
        loop {
            let (own, after) = rest.split_at(cut(rest, columns - left));
            shown.push((left, own.to_vec()));
            if after.is_empty() {
                break;
            }
            (rest, left) = (after, (indent + HANGING).min(columns / 2));
        }
    }
    shown
}

pub fn runs(text: &str, width: i32) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for ((left, letters), row) in lines(text, width).into_iter().zip(0..) {
        for part in letters.chunk_by(|(_, one), (_, other)| one == other).scan(left as i32, |column, part| {
            let at = *column;
            *column += part.len() as i32;
            Some((at, part))
        }) {
            let (column, part) = part;
            runs.push(Run { at: (column * CELL, row * LINE), text: part.iter().map(|(letter, _)| letter).collect(), ink: part[0].1 });
        }
    }
    runs
}

pub fn draw(cache: &mut TextCache, out: &mut DrawList, runs: &[Run]) {
    for Run { at: (x, y), text, ink } in runs.iter().filter(|run| !run.text.trim().is_empty()) {
        cache.draw(out, Style::new(FontFace::UbuntuMono, SIZE, ink.color()), *x as f32, *y as f32, text);
    }
}

impl Measures<'_> {
    pub(super) fn code(&self, id: u32, text: &str, width: i32) -> Element {
        let room = width - PADDING;
        let size = (room, lines(text, room).len().max(1) as i32 * LINE);
        let picture = sized(named(element("canvas", ""), Name::Picture(id)), size).with("params", "");
        rimmed("#00000000", "#1d2b3100", width, element("div", "code").holding([picture]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(text: &str, columns: i32) -> Vec<String> {
        let lines = lines(text, columns * CELL).into_iter();
        lines.map(|(left, letters)| " ".repeat(left) + &letters.iter().map(|(letter, _)| letter).collect::<String>()).collect()
    }

    #[test]
    fn each_part_of_a_line_has_its_colour() {
        let line = r#"if x == Color::RED { "a \" b" } // 12"#;
        let of = |wanted: Ink| inks(line).into_iter().filter(|(_, ink)| *ink == wanted).map(|(part, _)| part).collect::<Vec<_>>();
        assert_eq!((of(Ink::Keyword), of(Ink::Text), of(Ink::Comment)), (vec!["if"], vec![r#""a \" b""#], vec!["// 12"]));
        assert_eq!((of(Ink::Type), inks("0..=100")[0]), (vec!["Color", "RED"], ("0", Ink::Number)));
        for odd in ["\"open", "a / b", "ñ/", "{:+}", ""] {
            assert_eq!(inks(odd).iter().map(|(part, _)| *part).collect::<String>(), odd, "nothing is lost");
        }
    }

    #[test]
    fn a_long_line_goes_on_below_a_little_further_in() {
        assert_eq!(shown("  let name = first + second;\nend", 20), ["  let name = first ", "      + second;", "end"]);
        assert_eq!(shown("abcdefghijklmnopqrstuvwxyz", 12), ["abcdefghijkl", "    mnopqrst", "    uvwxyz"]);
        assert_eq!(shown("a\n\nb", 12), ["a", "", "b"]);
        assert_eq!(shown("if ui.button(1).main().clicked() {", 24), ["if ui.button(1).main()", "    .clicked() {"]);
        assert_eq!(shown("\"it is (a).b c\"", 12), ["\"it is ", "    (a).b c\""], "a text is only cut at its spaces");
    }

    #[test]
    fn the_letters_are_in_columns() {
        let runs = runs("ab \"c\"\n  1", 140);
        let places: Vec<_> = runs.iter().map(|run| (run.at, run.text.as_str())).collect();
        assert_eq!(places, [((0, 0), "ab "), ((3 * CELL, 0), "\"c\""), ((2 * CELL, LINE), "1")]);
    }
}
