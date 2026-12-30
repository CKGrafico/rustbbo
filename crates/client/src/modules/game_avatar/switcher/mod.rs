mod desk;
mod views;
mod window;

use framework::{Manifest, Module, ModuleDef};
use proto::messages::{
    AvatarCreated, AvatarManagementState, AvatarRoster, AvatarSwitchResult, CheckUserName, CreateAvatar, GetAvatarRoster, GetHotLooks,
    NameCheck, ProfileVisibility, SwitchAvatar, parse_hot_looks,
};
use proto::wire::{Reader, WireResult};

use self::desk::{Desk, Order, Tile};
use self::window::{Click, SwitcherWindow, classify, rules};
use crate::host::{Client, Ctx, Event, Exit, Focus, Frame};

const NAME: &str = "game_avatar_switcher";
const FIELD: &str = "name";
const LOOKS: i8 = 20;

#[derive(Default)]
pub struct AvatarSwitcher {
    desk: Desk,
    window: Option<SwitcherWindow>,
}

impl ModuleDef<Client> for AvatarSwitcher {
    const MANIFEST: Manifest = Manifest::new(NAME)
        .views(views::VIEWS)
        .describe("Window to choose another avatar of the account or to create a new one")
        .deps(&["game_avatar"])
        .autoload(62)
        .layer(118)
        .packets(&["AvatarManagementState", "AvatarRoster", "AvatarCreated", "AvatarSwitchResult", "CheckUserNameResult", "HotLooks"]);
}

impl AvatarSwitcher {
    fn open(&mut self, ctx: &mut Ctx) {
        if let Some(window) = &self.window {
            return ctx.state.ui.activate(window.dialog.window.id());
        }
        self.window = SwitcherWindow::open(ctx);
        if self.window.is_some() {
            self.desk = Desk::default();
            let order = self.desk.list(None, ctx.time());
            self.send(ctx, order);
        }
    }

    fn close(&mut self, ctx: &mut Ctx) {
        self.window = None;
        self.desk = Desk::default();
        ctx.state.focus.take_if(|focus| focus.owner == NAME);
    }

    fn send(&mut self, ctx: &mut Ctx, order: Option<Order>) {
        self.window.iter_mut().for_each(SwitcherWindow::touch);
        let Some(order) = order else { return };
        match order {
            Order::List => ctx.post(&GetAvatarRoster),
            Order::Looks => ctx.post(&GetHotLooks(LOOKS)),
            Order::CheckName(name) => ctx.post(&CheckUserName(name)),
            Order::Create { request_id, name, look } => {
                let is_public = self.window.as_ref().is_some_and(SwitcherWindow::is_public);
                let profile = if is_public { ProfileVisibility::Public } else { ProfileVisibility::Hidden };
                ctx.state.focus.take_if(|focus| focus.owner == NAME);
                ctx.post(&CreateAvatar { name, gender: look.gender.to_uppercase(), figure: look.figure, profile, request_id });
            }
            Order::Switch { request_id, avatar_id } => ctx.post(&SwitchAvatar { request_id, avatar_id }),
        }
    }

    fn press_tile(&mut self, ctx: &mut Ctx, index: usize) {
        if !self.desk.is_idle() {
            return;
        }
        let order = match self.desk.tiles().get(index) {
            Some(Tile::Avatar(at)) => {
                let avatar = self.desk.roster.as_ref().and_then(|roster| roster.avatars.get(*at)).cloned();
                let Some(avatar) = avatar else { return };
                if ctx.state.me.as_ref().is_some_and(|me| me.name == avatar.name) {
                    return self.close(ctx);
                }
                self.desk.switch(&avatar.id, ctx.time())
            }
            Some(Tile::Create) => {
                self.window.iter_mut().for_each(|window| window.set_public(false));
                self.desk.start_creating(ctx.time())
            }
            Some(Tile::Closed) | None => return,
        };
        self.send(ctx, order);
    }

    fn click(&mut self, ctx: &mut Ctx, click: Click) {
        if self.desk.is_committed() {
            return;
        }
        let mut order = None;
        match click {
            Click::Close => return self.close(ctx),
            Click::Cancel => self.desk.cancel(),
            Click::Confirm => {
                let Some(boot) = ctx.state.boot.as_ref() else { return };
                order = self.desk.confirm(&rules(&boot.gamedata), ctx.time());
            }
            Click::Name => ctx.state.focus = Some(Focus::new(NAME, FIELD, self.desk.name.clone())),
            Click::Public => self.window.iter_mut().for_each(|window| window.set_public(!window.is_public())),
            Click::Tile(index) => return self.press_tile(ctx, index),
            Click::Look(index) => self.desk.choose(index),
        }
        self.send(ctx, order);
    }

    fn handle(&mut self, ctx: &mut Ctx, name: &str, r: &mut Reader) -> WireResult<()> {
        let now = ctx.time();
        let order = match name {
            "AvatarManagementState" => {
                if !AvatarManagementState::parse(r)?.is_available {
                    self.close(ctx);
                }
                return Ok(());
            }
            _ if self.window.is_none() => return Ok(()),
            "AvatarRoster" => {
                self.desk.listed(AvatarRoster::parse(r)?);
                None
            }
            "HotLooks" => {
                self.desk.looked(parse_hot_looks(r)?);
                None
            }
            "CheckUserNameResult" => self.desk.checked(&NameCheck::parse(r)?, now),
            "AvatarCreated" => self.desk.created(AvatarCreated::parse(r)?, now),
            _ => match self.desk.switched(AvatarSwitchResult::parse(r)?, now) {
                Ok(ticket) => {
                    self.close(ctx);
                    ctx.state.settings.ticket = Some(ticket);
                    ctx.state.exit = Some(Exit::SwitchAvatar);
                    return Ok(());
                }
                Err(order) => order,
            },
        };
        self.send(ctx, order);
        Ok(())
    }
}

impl Module<Client> for AvatarSwitcher {
    fn packet(&mut self, ctx: &mut Ctx, name: &str, r: &mut Reader) {
        if let Err(error) = self.handle(ctx, name, r) {
            log::warn!("{name}: {error}");
        }
    }

    fn event(&mut self, ctx: &mut Ctx, event: &Event) {
        if let Event::OpenAvatarSwitcher = event {
            return self.open(ctx);
        }
        let Some(window) = &mut self.window else { return };
        match *event {
            Event::Hover { x, y } => window.hover(ctx.state, x as i32, y as i32),
            Event::Click { x, y } => {
                if let Some(click) = window.dialog.clicked(&ctx.state.ui, x as i32, y as i32).and_then(|path| classify(&path)) {
                    self.click(ctx, click);
                }
            }
            Event::Submit { ref focus } if focus.is(NAME, FIELD) => self.click(ctx, Click::Confirm),
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _: f32) {
        if self.window.is_none() {
            return;
        }
        let typed = ctx.state.focus.as_ref().filter(|focus| focus.is(NAME, FIELD)).map(|focus| focus.text.clone());
        if let Some(typed) = typed.filter(|typed| *typed != self.desk.name && self.desk.is_naming()) {
            self.desk.write(&typed);
            self.window.iter_mut().for_each(SwitcherWindow::touch);
        }
        if let Some(order) = self.desk.tick(ctx.time()) {
            self.send(ctx, Some(order));
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame) {
        let focused = ctx.state.focus.as_ref().is_some_and(|focus| focus.is(NAME, FIELD));
        if let Some(window) = &mut self.window {
            window.draw(ctx, frame, &self.desk, focused);
        }
    }
}
