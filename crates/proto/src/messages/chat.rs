use super::preferences::BubbleWidth;
use crate::wire::{Reader, WireResult};

const NONE: i32 = -1;
const PLACE_BYTES: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChatLook {
    pub hides_name: bool,
    pub width: Option<BubbleWidth>,
    pub visibility: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chat {
    pub index: i32,
    pub text: String,
    pub gesture: i32,
    pub style: i32,
    pub tracking: i32,
    pub look: ChatLook,
    pub place: Option<(i32, i32)>,
}

impl Chat {
    pub fn parse_line(r: &mut Reader) -> WireResult<Self> {
        Ok(Self { index: r.int()?, text: r.string()?, gesture: r.int()?, style: r.int()?, ..Self::default() })
    }

    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        let mut chat = Self::parse_line(r)?;
        for _ in 0..r.int()? {
            r.str()?;
            r.str()?;
            r.bool()?;
        }
        chat.tracking = r.int()?;
        if r.remaining() > 0 {
            r.int()?;
        }
        if r.remaining() > 0 {
            chat.look.width = Some(r.int()?).filter(|width| *width != NONE).map(BubbleWidth::from_wire);
        }
        if r.remaining() > 0 {
            chat.look.hides_name = r.bool()?;
        }
        if r.remaining() >= PLACE_BYTES {
            let place = (r.int()?, r.int()?);
            let visibility = if r.remaining() > 0 { Some(r.int()?) } else { None };
            chat.look.visibility = visibility.filter(|color| *color != NONE);
            chat.place = Some(place).filter(|place| visibility.is_none() || *place != (NONE, NONE));
        }
        Ok(chat)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandItemReceived {
    pub giver_index: i32,
    pub item: i32,
}

impl HandItemReceived {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        Ok(Self { giver_index: r.int()?, item: r.int()? })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialSystemChat {
    pub user_index: i32,
    pub kind: i32,
}

impl SpecialSystemChat {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        Ok(Self { user_index: r.int()?, kind: r.int()? })
    }
}

pub fn parse_style_ids(r: &mut Reader) -> WireResult<Vec<i32>> {
    (0..r.int()?.max(0)).map(|_| r.int()).collect()
}

pub fn parse_style_change(r: &mut Reader) -> WireResult<(bool, i32)> {
    Ok((r.bool()?, r.int()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::Writer;

    fn heard(rest: impl FnOnce(&mut Writer)) -> Chat {
        let mut out = Vec::new();
        let mut w = Writer::begin(&mut out, 0);
        w.int(3).str("hi").int(0).int(5).int(1).str("a").str("b").bool(true).int(8);
        rest(&mut w);
        let body = w.finish();
        Chat::parse(&mut Reader::new(&out[body][6..])).expect("a line of chat")
    }

    #[test]
    fn a_line_says_how_and_where_its_bubble_is_shown() {
        let plain = heard(|_| {});
        assert_eq!((plain.index, plain.tracking, plain.look, plain.place), (3, 8, ChatLook::default(), None));
        let wired = heard(|w| _ = w.int(-1).int(2).bool(true).int(-1).int(-1).int(4));
        assert_eq!(wired.look, ChatLook { hides_name: true, width: Some(BubbleWidth::Thin), visibility: Some(4) });
        assert_eq!(wired.place, None);
        let placed = heard(|w| _ = w.int(-1).int(-1).bool(false).int(6).int(7).int(-1));
        assert_eq!((placed.look, placed.place), (ChatLook::default(), Some((6, 7))));
        assert_eq!(heard(|w| _ = w.int(-1).int(-1).bool(false).int(-1).int(-1)).place, Some((-1, -1)));
    }
}
