use std::borrow::Cow;

use plugins::color::Color;

const PLATE: u8 = 0x3a;
const LIGHT: u32 = 150;
const DIGITS: usize = 6;
const UNDYED: [&str; 2] = [".slot-count", ".slot-digits"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Coat(Option<Color>);

pub(super) fn channels(color: Color) -> [u8; 3] {
    let [_, red, green, blue] = color.number().to_be_bytes();
    [red, green, blue]
}

pub(super) fn is_light(color: Color) -> bool {
    let [red, green, blue] = channels(color).map(u32::from);
    (red * 299 + green * 587 + blue * 114) / 1000 > LIGHT
}

pub(super) fn mixed(from: u8, to: u8, part: u8, whole: u8) -> u8 {
    let (from, to, part, whole) = (i32::from(from), i32::from(to), i32::from(part), i32::from(whole));
    (from + (to - from) * part / whole) as u8
}

fn grey_of(digits: &str) -> Option<u8> {
    let (first, rest) = digits.split_at_checked(2)?;
    (rest.len() == 4 && rest[..2] == *first && rest[2..] == *first).then(|| u8::from_str_radix(first, 16).ok()).flatten()
}

impl Coat {
    pub fn of(color: Option<Color>) -> Self {
        Self(color)
    }

    pub fn tone(self, grey: u8) -> Color {
        let Some(color) = self.0 else { return Color::rgb(grey, grey, grey) };
        let end = if is_light(color) { 0 } else { u8::MAX };
        let [red, green, blue] = channels(color).map(|channel| match grey.checked_sub(PLATE) {
            Some(over) => mixed(channel, end, over, u8::MAX - PLATE),
            None => mixed(0, channel, grey, PLATE),
        });
        Color::rgb(red, green, blue)
    }

    pub fn dye(self, css: &str) -> Cow<'_, str> {
        if self.0.is_none() {
            return Cow::Borrowed(css);
        }
        let mut dyed = String::with_capacity(css.len());
        for rule in css.split_inclusive('\n') {
            if UNDYED.iter().any(|kept| rule.starts_with(kept)) {
                dyed.push_str(rule);
                continue;
            }
            let mut pieces = rule.split('#');
            dyed.extend(pieces.next());
            for piece in pieces {
                dyed.push('#');
                match piece.get(..DIGITS).and_then(grey_of) {
                    Some(grey) => {
                        dyed.push_str(&format!("{:06x}", self.tone(grey).number()));
                        dyed.push_str(&piece[DIGITS..]);
                    }
                    None => dyed.push_str(piece),
                }
            }
        }
        Cow::Owned(dyed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: Coat = Coat(Some(Color::of(0x20_40_80)));
    const CREAM: Coat = Coat(Some(Color::of(0xF0_E0_C0)));

    #[test]
    fn a_bar_without_a_colour_keeps_its_greys() {
        assert!((0..=u8::MAX).all(|grey| Coat::default().tone(grey) == Color::rgb(grey, grey, grey)));
        assert!(matches!(Coat::default().dye(".fill { color: #3a3a3a; }"), Cow::Borrowed(_)));
    }

    #[test]
    fn the_plate_has_the_colour_and_the_rest_its_tones() {
        assert_eq!((BLUE.tone(PLATE).number(), BLUE.tone(0).number(), BLUE.tone(u8::MAX).number()), (0x20_40_80, 0, 0xFF_FFFF));
        assert_eq!(CREAM.tone(u8::MAX), Color::BLACK, "what is written on a light one is dark");
    }

    #[test]
    fn only_the_greys_of_a_style_are_dyed() {
        let dyed = BLUE.dye(".fill { background-color: #3a3a3aff; }\n.edge { background-color: #52b6e2ff; }\n.slot-digits { color: #ffffff; }\n");
        assert_eq!(dyed, ".fill { background-color: #204080ff; }\n.edge { background-color: #52b6e2ff; }\n.slot-digits { color: #ffffff; }\n");
    }
}
