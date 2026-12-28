use proto::messages::WiredPreferences;

use super::env::{Env, notify};
use super::{NOTIFICATION_ICON, WiredMenu};
use crate::host::{Ctx, Event};
use crate::modules::game_wired::style::{Keeper, Preference};

impl WiredMenu {
    pub(super) fn follow_ui_style(ctx: &mut Ctx, ui_style: &str) {
        let release = ctx.state.boot.as_ref().map_or("", |boot| boot.protocol.hello.release.as_str());
        let keeper = Keeper::of_release(release);
        let name = match keeper {
            Keeper::Hotel => Some(ui_style),
            Keeper::Client => ctx.state.options.wired_style.as_deref(),
        };
        let preference = Preference::new(keeper, name);
        if std::mem::replace(&mut ctx.state.wired_style, preference) != preference {
            ctx.emit(Event::WiredStyleChanged);
        }
    }

    pub(super) fn apply_preferences(&mut self, ctx: &mut Ctx, mut p: WiredPreferences) {
        if ctx.state.wired_style.keeper == Keeper::Client {
            let kept = std::mem::replace(&mut p.ui_style, ctx.state.preferences.wired.ui_style.clone());
            ctx.state.options.wired_style = Some(kept).filter(|name| !name.is_empty());
        }
        Self::follow_ui_style(ctx, &p.ui_style);
        ctx.state.preferences.wired = p.clone();
        ctx.emit(Event::WiredMenuButtonChanged);
        ctx.send("WiredSetPreferences", |w| p.write(w));
        if p.play_test != self.play_test {
            self.play_test = p.play_test;
            let mut env = menu_env!(self, ctx);
            let state = if p.play_test { "enabled" } else { "disabled" };
            let text = env.loc(&format!("wiredmenu.settings.preferences.notification.playtest.{state}"));
            notify(&mut env, text, NOTIFICATION_ICON, Some("wiredmenu/open/settings"));
        }
    }
}
