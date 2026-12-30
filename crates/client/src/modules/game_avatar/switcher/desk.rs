use std::collections::HashMap;

use proto::messages::{AccountAvatar, AvatarCreated, AvatarRoster, AvatarSwitchResult, CreationRefusal, HotLook, NameCheck, NameResult};

const PATIENCE: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    List,
    Looks,
    CheckName,
    Create,
    Switch,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Pending {
    operation: Operation,
    id: i32,
    until: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Selection,
    Creation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameProblem {
    TooShort,
    TooLong,
    Characters,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Loading,
    CheckingName,
    ChooseALook,
    OutOfSlots,
    EmailNotVerified,
    Error,
}

impl Status {
    pub fn is_warning(self) -> bool {
        self == Self::EmailNotVerified
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    List,
    Looks,
    CheckName(String),
    Create { request_id: i32, name: String, look: HotLook },
    Switch { request_id: i32, avatar_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameRules {
    pub least: usize,
    pub most: usize,
    pub allowed: String,
    pub beyond_ascii: bool,
}

impl NameRules {
    pub fn problem(&self, name: &str) -> Option<NameProblem> {
        let length = name.encode_utf16().count();
        if name.is_empty() {
            return None;
        }
        if length < self.least {
            return Some(NameProblem::TooShort);
        }
        if length > self.most {
            return Some(NameProblem::TooLong);
        }
        let last = if self.beyond_ascii { '\u{179}' } else { '\u{7f}' };
        let is_known = |letter: char| self.allowed.contains(letter) || (letter <= last && letter.is_alphanumeric());
        (!name.chars().all(is_known)).then_some(NameProblem::Characters)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Avatar(usize),
    Create,
    Closed,
}

#[derive(Debug, Default)]
pub struct Desk {
    pending: Option<Pending>,
    last_id: i32,
    names: HashMap<i32, String>,
    arriving: Option<String>,
    after_the_list: Option<Status>,
    pub page: Page,
    pub roster: Option<AvatarRoster>,
    pub looks: Option<Vec<HotLook>>,
    pub chosen: Option<usize>,
    pub name: String,
    pub refused: Option<NameProblem>,
    pub status: Option<Status>,
}

impl Desk {
    pub fn is_idle(&self) -> bool {
        self.pending.is_none()
    }

    pub fn is_committed(&self) -> bool {
        self.pending.is_some_and(|pending| matches!(pending.operation, Operation::Create | Operation::Switch))
    }

    pub fn is_naming(&self) -> bool {
        self.page == Page::Creation && !self.pending.is_some_and(|pending| pending.operation == Operation::Create)
    }

    pub fn tiles(&self) -> Vec<Tile> {
        let Some(roster) = &self.roster else { return Vec::new() };
        let avatars = (0..roster.avatars.len()).map(Tile::Avatar);
        let create = (roster.free > 0).then_some(Tile::Create);
        avatars.chain(create).chain(std::iter::repeat_n(Tile::Closed, roster.closed + roster.free.saturating_sub(1))).collect()
    }

    fn request(&mut self, operation: Operation, now: f64) -> Option<i32> {
        if self.pending.is_some() {
            return None;
        }
        self.last_id += 1;
        self.pending = Some(Pending { operation, id: self.last_id, until: now + PATIENCE });
        self.status = Some(if operation == Operation::CheckName { Status::CheckingName } else { Status::Loading });
        Some(self.last_id)
    }

    fn finish(&mut self, operation: Operation, id: Option<i32>) -> bool {
        self.pending.take_if(|pending| pending.operation == operation && id.is_none_or(|id| id == pending.id)).is_some()
    }

    pub fn list(&mut self, after: Option<Status>, now: f64) -> Option<Order> {
        self.after_the_list = after;
        self.request(Operation::List, now).map(|_| Order::List)
    }

    fn back_to_the_list(&mut self, after: Status, now: f64) -> Option<Order> {
        self.page = Page::Selection;
        self.list(Some(after), now)
    }

    fn fail(&mut self, operation: Operation, now: f64) -> Option<Order> {
        self.pending = None;
        let was_created = operation == Operation::Switch && self.arriving.take().is_some();
        if operation == Operation::Create || was_created {
            return self.back_to_the_list(Status::Error, now);
        }
        self.status = Some(Status::Error);
        None
    }

    pub fn tick(&mut self, now: f64) -> Option<Order> {
        let late = self.pending.filter(|pending| now >= pending.until)?;
        self.fail(late.operation, now)
    }

    pub fn listed(&mut self, roster: AvatarRoster) {
        if !self.finish(Operation::List, None) {
            return;
        }
        if roster.avatars.is_empty() {
            self.status = Some(Status::Error);
            return;
        }
        self.roster = Some(roster);
        self.status = self.after_the_list;
    }

    pub fn looked(&mut self, looks: Vec<HotLook>) {
        let known = |look: &HotLook| matches!(look.gender.as_str(), "M" | "m" | "F" | "f") && !look.figure.is_empty();
        let looks: Vec<HotLook> = looks.into_iter().filter(known).collect();
        let is_empty = looks.is_empty();
        if !is_empty {
            self.looks = Some(looks);
        }
        if self.finish(Operation::Looks, None) {
            self.status = is_empty.then_some(Status::Error);
        }
    }

    pub fn start_creating(&mut self, now: f64) -> Option<Order> {
        if !self.is_idle() {
            return None;
        }
        self.page = Page::Creation;
        self.chosen = None;
        self.refused = None;
        self.name.clear();
        self.status = None;
        if self.looks.is_some() {
            return None;
        }
        self.request(Operation::Looks, now).map(|_| Order::Looks)
    }

    pub fn cancel(&mut self) {
        if !self.is_committed() {
            self.pending = None;
            self.page = Page::Selection;
            self.status = None;
        }
    }

    pub fn choose(&mut self, look: usize) {
        if self.is_idle() {
            self.chosen = Some(look);
        }
    }

    pub fn write(&mut self, name: &str) {
        if self.name == name {
            return;
        }
        name.clone_into(&mut self.name);
        self.refused = None;
        if self.finish(Operation::CheckName, None) {
            self.status = None;
        }
    }

    pub fn problem(&self, rules: &NameRules) -> Option<NameProblem> {
        self.refused.or_else(|| rules.problem(&self.name))
    }

    pub fn confirm(&mut self, rules: &NameRules, now: f64) -> Option<Order> {
        if self.page != Page::Creation || !self.is_idle() || self.name.is_empty() || rules.problem(&self.name).is_some() {
            return None;
        }
        if self.chosen.is_none() {
            self.status = Some(Status::ChooseALook);
            return None;
        }
        self.request(Operation::CheckName, now).map(|_| Order::CheckName(self.name.clone()))
    }

    pub fn checked(&mut self, check: &NameCheck, now: f64) -> Option<Order> {
        if check.name != self.name || !self.finish(Operation::CheckName, None) {
            return None;
        }
        if check.result != NameResult::Ok {
            self.status = None;
            self.refused = Some(match check.result {
                NameResult::TooLong => NameProblem::TooLong,
                NameResult::Required | NameResult::TooShort => NameProblem::TooShort,
                _ => NameProblem::Refused,
            });
            return None;
        }
        let look = self.looks.as_ref()?.get(self.chosen?)?.clone();
        let request_id = self.request(Operation::Create, now)?;
        self.names.insert(request_id, self.name.clone());
        Some(Order::Create { request_id, name: self.name.clone(), look })
    }

    pub fn switch(&mut self, avatar_id: &str, now: f64) -> Option<Order> {
        self.request(Operation::Switch, now).map(|request_id| Order::Switch { request_id, avatar_id: avatar_id.to_owned() })
    }

    pub fn created(&mut self, created: AvatarCreated, now: f64) -> Option<Order> {
        let request_id = created.request_id?;
        let asked = self.names.get(&request_id)?;
        if created.avatar.as_ref().is_ok_and(|avatar| avatar.name != *asked) {
            return None;
        }
        self.names.remove(&request_id);
        if !self.finish(Operation::Create, Some(request_id)) {
            return None;
        }
        match created.avatar {
            Ok(AccountAvatar { id, .. }) => {
                self.arriving = Some(id.clone());
                return self.switch(&id, now);
            }
            Err(CreationRefusal::IdentityNotVerified) => self.status = Some(Status::EmailNotVerified),
            Err(CreationRefusal::InvalidName) => (self.status, self.refused) = (None, Some(NameProblem::Refused)),
            Err(CreationRefusal::TooManyAvatars | CreationRefusal::OutOfSlots) => return self.back_to_the_list(Status::OutOfSlots, now),
            Err(CreationRefusal::InvalidFigure) => {
                (self.looks, self.chosen) = (None, None);
                return self.request(Operation::Looks, now).map(|_| Order::Looks);
            }
            Err(CreationRefusal::Other) => self.status = Some(Status::Error),
        }
        None
    }

    pub fn switched(&mut self, result: AvatarSwitchResult, now: f64) -> Result<String, Option<Order>> {
        if !self.finish(Operation::Switch, Some(result.request_id)) {
            return Err(None);
        }
        result.ticket.ok_or_else(|| self.fail(Operation::Switch, now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> NameRules {
        NameRules { least: 3, most: 15, allowed: "_-=?!@:.,".into(), beyond_ascii: false }
    }

    fn avatar(id: &str, name: &str) -> AccountAvatar {
        AccountAvatar { id: id.into(), name: name.into(), figure: "hd-180-1".into() }
    }

    fn look(gender: &str) -> HotLook {
        HotLook { gender: gender.into(), figure: "hd-180-1".into() }
    }

    fn creating() -> Desk {
        let mut desk = Desk::default();
        assert_eq!(desk.start_creating(0.0), Some(Order::Looks));
        desk.looked(vec![look("M"), look("U"), look("f")]);
        desk.write("Lumo");
        desk
    }

    #[test]
    fn a_name_follows_the_rules_of_the_hotel() {
        let problem = |name: &str| rules().problem(name);
        assert_eq!((problem(""), problem("Lumo.2")), (None, None));
        assert_eq!((problem("ab"), problem("abcdefghijklmnop")), (Some(NameProblem::TooShort), Some(NameProblem::TooLong)));
        assert_eq!((problem("a b c"), problem("ni\u{f1}o")), (Some(NameProblem::Characters), Some(NameProblem::Characters)));
        assert_eq!(NameRules { beyond_ascii: true, ..rules() }.problem("ni\u{f1}o"), None);
    }

    #[test]
    fn the_roster_ends_with_one_place_to_create_and_the_empty_ones() {
        let mut desk = Desk::default();
        assert_eq!(desk.list(None, 0.0), Some(Order::List));
        assert_eq!((desk.status, desk.list(None, 0.0)), (Some(Status::Loading), None));
        desk.listed(AvatarRoster { avatars: vec![avatar("1", "Lumo")], free: 2, closed: 1 });
        assert_eq!((desk.tiles(), desk.status), (vec![Tile::Avatar(0), Tile::Create, Tile::Closed, Tile::Closed], None));
    }

    #[test]
    fn a_new_avatar_is_checked_created_and_entered() {
        let mut desk = creating();
        assert_eq!(desk.looks.as_ref().map(Vec::len), Some(2));
        assert_eq!((desk.confirm(&rules(), 1.0), desk.status), (None, Some(Status::ChooseALook)));
        desk.choose(1);
        assert_eq!(desk.confirm(&rules(), 1.0), Some(Order::CheckName("Lumo".into())));
        let check = NameCheck { name: "Lumo".into(), ..NameCheck::default() };
        let Some(Order::Create { request_id, look, .. }) = desk.checked(&check, 1.0) else { panic!("it is created") };
        assert_eq!((look.gender.as_str(), desk.is_naming(), desk.is_committed()), ("f", false, true));
        desk.cancel();
        assert_eq!(desk.page, Page::Creation);
        let created = AvatarCreated { avatar: Ok(avatar("8", "Lumo")), request_id: Some(request_id) };
        let Some(Order::Switch { request_id, avatar_id }) = desk.created(created, 1.0) else { panic!("it is entered") };
        assert_eq!(avatar_id, "8");
        let result = AvatarSwitchResult { request_id, ticket: Some("abc".into()) };
        assert_eq!(desk.switched(result, 1.0), Ok("abc".into()));
    }

    #[test]
    fn a_name_that_changes_while_it_is_checked_is_not_created() {
        let mut desk = creating();
        desk.choose(0);
        desk.confirm(&rules(), 1.0);
        desk.write("Lumo2");
        let check = NameCheck { name: "Lumo".into(), ..NameCheck::default() };
        assert_eq!((desk.checked(&check, 1.0), desk.is_idle(), desk.status), (None, true, None));
        desk.confirm(&rules(), 1.0);
        let taken = NameCheck { name: "Lumo2".into(), result: NameResult::InUse, ..NameCheck::default() };
        assert_eq!((desk.checked(&taken, 1.0), desk.problem(&rules())), (None, Some(NameProblem::Refused)));
    }

    #[test]
    fn what_is_not_answered_in_time_fails_and_a_created_avatar_goes_back_to_the_list() {
        let mut desk = Desk::default();
        desk.switch("4", 0.0);
        assert_eq!((desk.tick(14.0), desk.tick(15.0), desk.status), (None, None, Some(Status::Error)));
        let mut desk = creating();
        desk.choose(0);
        desk.confirm(&rules(), 1.0);
        desk.checked(&NameCheck { name: "Lumo".into(), ..NameCheck::default() }, 1.0);
        assert_eq!((desk.tick(16.0), desk.page), (Some(Order::List), Page::Selection));
        desk.listed(AvatarRoster { avatars: vec![avatar("1", "Lumo")], free: 0, closed: 0 });
        assert_eq!(desk.status, Some(Status::Error));
    }
}
