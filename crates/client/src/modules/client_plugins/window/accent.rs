use plugins::color::Color;

use super::coat::{channels, is_light, mixed};
use super::letters::Ground;

const FACE: u32 = 0x41_8D_B0;
const EDGE: u32 = 0x23_50_61;
const BAND: u32 = 0x10_3E_51;
const PALE: u32 = 0xC3_D8_DF;
const PALEST: u32 = 0xE4_F1_F6;
const WORDS: u32 = 0x39_7A_91;
const PAPER: Color = Color::of(0xE9_E9_E1);
const READABLE: f64 = 4.5;
const SHADES: u8 = 16;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Accent(Option<Color>);

fn towards(color: Color, end: u8, part: u8) -> Color {
    let [red, green, blue] = channels(color).map(|channel| mixed(channel, end, part, SHADES));
    Color::rgb(red, green, blue)
}

fn luminance(color: Color) -> f64 {
    let [red, green, blue] = channels(color).map(|channel| {
        let part = f64::from(channel) / 255.0;
        if part <= 0.040_45 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn contrast(one: Color, other: Color) -> f64 {
    let (one, other) = (luminance(one) + 0.05, luminance(other) + 0.05);
    one.max(other) / one.min(other)
}

impl Accent {
    pub fn of(color: Option<Color>) -> Self {
        Self(color)
    }

    fn or(self, usual: u32, own: impl FnOnce(Color) -> Color) -> u32 {
        self.0.map_or(usual, |color| own(color).number())
    }

    pub fn own_face(self) -> Option<u32> {
        self.0.map(Color::number)
    }

    pub fn face(self) -> u32 {
        self.own_face().unwrap_or(FACE)
    }

    pub fn ink(self) -> &'static str {
        if self.0.is_some_and(is_light) { "#000000" } else { "#ffffff" }
    }

    pub fn edge(self) -> u32 {
        self.or(EDGE, |color| towards(color, 0, 7))
    }

    pub fn band(self) -> u32 {
        self.or(BAND, |color| towards(color, 0, 9))
    }

    pub fn pale(self) -> u32 {
        self.or(PALE, |color| towards(color, u8::MAX, 11))
    }

    pub fn palest(self) -> u32 {
        self.or(PALEST, |color| towards(color, u8::MAX, 14))
    }

    pub fn words(self) -> u32 {
        self.or(WORDS, |color| {
            let mut shades = (0..=SHADES).map(|part| towards(color, 0, part));
            shades.find(|shade| contrast(*shade, PAPER) >= READABLE).unwrap_or(Color::BLACK)
        })
    }

    pub fn css(self, ground: Ground) -> Option<String> {
        self.0?;
        let filled = format!(".filled {{ --color: #{:06x}00; }}\n", self.face());
        let words = format!(".heading {{ color: #{0:06x}; }}\n.link {{ color: #{0:06x}; }}\n", self.words());
        Some(if ground == Ground::Window { filled + &words } else { filled })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: [u32; 6] = [0xC1_32_70, 0xFF_FF_FF, 0xFF_E0_00, 0x00_00_00, 0x4F_8A_33, 0x80_C0_FF];

    #[test]
    fn a_window_without_a_colour_of_its_own_is_as_the_client_draws_it() {
        let usual = Accent::default();
        assert_eq!((usual.face(), usual.edge(), usual.words(), usual.ink()), (FACE, EDGE, WORDS, "#ffffff"));
        assert_eq!((usual.own_face(), usual.css(Ground::Window)), (None, None));
    }

    #[test]
    fn the_words_can_be_read_whatever_the_colour() {
        for number in OWN {
            let accent = Accent::of(Some(Color::of(number)));
            assert!(contrast(Color::of(accent.words()), PAPER) >= READABLE, "a title of {number:06x}");
            let ink = if accent.ink() == "#000000" { Color::BLACK } else { Color::WHITE };
            assert!(contrast(ink, Color::of(accent.face())) >= 3.0, "what is written on {number:06x}");
        }
        assert_eq!(Accent::of(Some(Color::of(0x4F_00_33))).words(), 0x4F_00_33, "a dark one stays as it is");
    }
}
