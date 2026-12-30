use crate::messages::Outgoing;
use crate::messages::users::empty_message;
use crate::wire::{Reader, WireResult, Writer};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountAvatar {
    pub id: String,
    pub name: String,
    pub figure: String,
}

impl AccountAvatar {
    fn parse(r: &mut Reader) -> WireResult<Self> {
        Ok(Self { id: r.string()?, name: r.string()?, figure: r.string()? })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AvatarRoster {
    pub avatars: Vec<AccountAvatar>,
    pub free: usize,
    pub closed: usize,
}

impl AvatarRoster {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        let avatars = (0..r.int()?.max(0)).map(|_| AccountAvatar::parse(r)).collect::<WireResult<_>>()?;
        let free = r.int()?.max(0) as usize;
        r.int()?;
        let closed = if r.remaining() > 0 { r.int()?.max(0) as usize } else { 0 };
        Ok(Self { avatars, free, closed })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationRefusal {
    TooManyAvatars,
    OutOfSlots,
    InvalidName,
    InvalidFigure,
    IdentityNotVerified,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarCreated {
    pub avatar: Result<AccountAvatar, CreationRefusal>,
    pub request_id: Option<i32>,
}

impl AvatarCreated {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        let avatar = AccountAvatar::parse(r)?;
        let request_id = if r.remaining() > 0 { Some(r.int()?) } else { None };
        let is_an_id = !avatar.id.starts_with('0') && !avatar.id.is_empty() && avatar.id.bytes().all(|digit| digit.is_ascii_digit());
        let refusal = match avatar.id.as_str() {
            "-1" => CreationRefusal::TooManyAvatars,
            "-2" => CreationRefusal::OutOfSlots,
            "-3" => CreationRefusal::InvalidName,
            "-4" => CreationRefusal::InvalidFigure,
            "-5" => CreationRefusal::IdentityNotVerified,
            _ => CreationRefusal::Other,
        };
        Ok(Self { avatar: if is_an_id { Ok(avatar) } else { Err(refusal) }, request_id })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarSwitchResult {
    pub request_id: i32,
    pub ticket: Option<String>,
}

impl AvatarSwitchResult {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        let (request_id, status, value) = (r.int()?, r.string()?, r.string()?);
        Ok(Self { request_id, ticket: (status == "OK" && !value.is_empty()).then_some(value) })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarManagementState {
    pub avatar_id: String,
    pub is_available: bool,
}

impl AvatarManagementState {
    pub fn parse(r: &mut Reader) -> WireResult<Self> {
        Ok(Self { avatar_id: r.string()?, is_available: r.bool()? })
    }
}

empty_message!(GetAvatarRoster);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileVisibility {
    Hidden,
    Public,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateAvatar {
    pub name: String,
    pub gender: String,
    pub figure: String,
    pub profile: ProfileVisibility,
    pub request_id: i32,
}

impl Outgoing for CreateAvatar {
    const NAME: &'static str = "CreateAvatar";
    fn write(&self, w: &mut Writer) {
        w.str(&self.name).str(&self.gender).str(&self.figure).str("");
        w.bool(self.profile == ProfileVisibility::Public).int(self.request_id);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchAvatar {
    pub request_id: i32,
    pub avatar_id: String,
}

impl Outgoing for SwitchAvatar {
    const NAME: &'static str = "SwitchAvatar";
    fn write(&self, w: &mut Writer) {
        w.int(self.request_id).str(&self.avatar_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read<T>(write: impl FnOnce(&mut Writer), parse: impl FnOnce(&mut Reader) -> WireResult<T>) -> T {
        let mut out = Vec::new();
        let mut w = Writer::begin(&mut out, 0);
        write(&mut w);
        w.finish();
        parse(&mut Reader::new(&out[6..])).expect("a whole message")
    }

    #[test]
    fn the_roster_may_come_without_the_closed_slots() {
        let short = |w: &mut Writer| {
            w.int(1).str("7").str("Lumo").str("hd-180-1").int(2).int(9);
        };
        let roster = read(short, AvatarRoster::parse);
        assert_eq!((roster.avatars.len(), roster.avatars[0].name.as_str(), roster.free, roster.closed), (1, "Lumo", 2, 0));
        let whole = |w: &mut Writer| {
            w.int(0).int(1).int(9).int(3);
        };
        assert_eq!(read(whole, AvatarRoster::parse), AvatarRoster { avatars: Vec::new(), free: 1, closed: 3 });
    }

    #[test]
    fn a_created_avatar_has_an_id_and_a_refused_one_its_reason() {
        let created = |id: &str| {
            let id = id.to_owned();
            read(
                move |w| {
                    w.str(&id).str("Lumo").str("").int(4);
                },
                AvatarCreated::parse,
            )
        };
        assert_eq!((created("12").avatar.map(|avatar| avatar.id), created("12").request_id), (Ok("12".into()), Some(4)));
        assert_eq!(created("-3").avatar, Err(CreationRefusal::InvalidName));
        assert_eq!((created("012").avatar, created("").avatar), (Err(CreationRefusal::Other), Err(CreationRefusal::Other)));
    }

    #[test]
    fn a_switch_only_works_with_its_ticket() {
        let result = |status: &'static str, value: &'static str| {
            read(
                move |w| {
                    w.int(3).str(status).str(value);
                },
                AvatarSwitchResult::parse,
            )
        };
        assert_eq!(result("OK", "abc").ticket.as_deref(), Some("abc"));
        assert_eq!((result("OK", "").ticket, result("ERROR", "abc").ticket), (None, None));
    }
}
