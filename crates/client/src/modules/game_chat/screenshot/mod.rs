mod saving;
mod texts;
pub mod window;

use framework::{Manifest, Module, ModuleDef};

use self::saving::Saving;
use crate::engine::pick::Target;
use crate::host::{Client, Ctx, Event, Frame, State};
use crate::imaging::picture_notice::{DOWNLOADS_LINK, open_downloads};
use crate::modules::game_avatar::render::{over_tint, tint_matrix};
use crate::scene::screenshot::{Cast, Options, Purpose};
use crate::session::notification::{Notification, NotificationStyle};
use crate::wired::effects::{EffectTarget, sprite_filter};

const BODY_LIBRARY: &str = "hh_human_body";
const SHADOWS: [&str; 2] = ["h_std_sd_1_0_0", "sh_std_sd_1_0_0"];
const BEFORE_THE_ROOM: i32 = -2;

#[derive(Default)]
pub struct ChatScreenshot {
    asked: Option<(Options, Purpose)>,
    saving: Saving,
}

impl ModuleDef<Client> for ChatScreenshot {
    const MANIFEST: Manifest = Manifest::new("game_chat_screenshot")
        .describe("Pictures of the whole room saved from the chat")
        .autoload(49)
        .layer(BEFORE_THE_ROOM);
}

fn unlit(state: &State, target: Target) -> Option<render::Filter> {
    let (affected, tint) = match target {
        Target::Furni(id) => (EffectTarget::Floor(id), None),
        Target::WallItem(id) => (EffectTarget::Wall(id), None),
        Target::Unit(index) => (EffectTarget::Unit(index), state.units.get(index).and_then(|unit| unit.look.composed.tint)),
    };
    let wired = state.wired_effects.look(affected).and_then(|look| sprite_filter(None, &look.highlight));
    match tint {
        Some(tint) => Some(over_tint(wired, tint_matrix(tint))),
        None => wired,
    }
}

fn cast(state: &State) -> Cast {
    let body = state.assets.peek(BODY_LIBRARY);
    let (chooser, holders, filters) = (&state.chooser, &state.holder_highlights, &state.furni_filters);
    let lit = chooser
        .hovered
        .into_iter()
        .chain(chooser.chosen)
        .chain(holders.floor.iter().chain(filters.floor.keys()).map(|&id| Target::Furni(id)))
        .chain(holders.wall.iter().chain(filters.wall.keys()).map(|&id| Target::WallItem(id)))
        .chain(holders.users.iter().map(|&index| Target::Unit(index)));
    Cast {
        avatars: state.units.map.iter().filter(|(_, unit)| unit.pet.is_none()).map(|(&index, _)| index).collect(),
        me: super::own_unit(state),
        shadows: SHADOWS.map(|name| body.and_then(|library| library.sprite(name)).map(|(tex, _)| tex)),
        unlit: lit.map(|target| (target, unlit(state, target))).collect(),
    }
}

fn tell(ctx: &mut Ctx, text: &'static str) {
    ctx.emit(Event::Notify(Notification::new(text, NotificationStyle::Info)));
}

impl Module<Client> for ChatScreenshot {
    fn event(&mut self, _ctx: &mut Ctx, event: &Event) {
        match event {
            &Event::TakeScreenshot { options, purpose } => self.asked = Some((options, purpose)),
            Event::RoomLeft => self.asked = None,
            Event::ClientLink(link) if link == DOWNLOADS_LINK => open_downloads(),
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _dt: f32) {
        match ctx.state.capture.screenshots.take(Purpose::Save) {
            Some(Ok(negative)) => self.saving.start(move || negative.develop()),
            Some(Err(refusal)) => {
                let texts = texts::for_hotel(ctx.state.language_hotel());
                tell(ctx, texts.refusal(refusal));
            }
            None => {}
        }
        self.saving.follow(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame) {
        let Some((options, purpose)) = self.asked.take() else { return };
        if ctx.state.room.is_none() {
            return;
        }
        frame.painter.record_owners();
        let cast = cast(ctx.state);
        ctx.state.capture.screenshots.aim(options, cast, purpose);
    }
}
