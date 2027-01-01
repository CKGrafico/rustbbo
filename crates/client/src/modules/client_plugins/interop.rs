use plugins::actions::Argument;
use plugins::events::PluginMessage;
use plugins::permission::Permission;

use super::Plugins;
use super::places::Trigger;
use super::running::Cause;
use crate::host::Ctx;

impl Plugins {
    pub(super) fn invoked(&mut self, ctx: &mut Ctx, plugin: &str, command: &str, words: &str, depth: u8) {
        let Some(index) = self.index_of(plugin) else { return };
        if !self.running[index].is_well() {
            return;
        }
        let actions = self.running[index].triggered(&Trigger::Command(command.to_owned()));
        if actions.is_empty() {
            return;
        }
        self.running[index].set_invoke_depth(depth.saturating_add(1));
        for (action, place) in actions {
            let given = Argument::Words(words.to_owned());
            if place.is_none_or(|place| self.running[index].offer(ctx, action, place, given.clone()).is_shown) {
                self.act_by(ctx, index, action, given, Cause::Player);
            }
        }
        self.running[index].set_invoke_depth(0);
    }

    pub(super) fn open_named(&mut self, ctx: &mut Ctx, plugin: &str, window: &str) {
        let Some(index) = self.index_of(plugin) else { return };
        if !self.running[index].is_well() {
            return;
        }
        let action = self.running[index]
            .windows_titled()
            .into_iter()
            .find(|(_, title)| title == window)
            .map(|(action, _)| action)
            .or_else(|| self.running[index].windows().find(|(_, name)| *name == window).map(|(action, _)| action));
        if let Some(action) = action {
            self.open(ctx, index, action, Argument::Nothing);
        }
    }

    pub(super) fn posted(&mut self, ctx: &mut Ctx, from: &str, topic: &str, payload: &str) {
        let message = PluginMessage { from: from.to_owned(), topic: topic.to_owned(), payload: payload.to_owned() };
        self.tell_those(ctx, message.into(), |plugin| plugin.about().id != from && plugin.needs(Permission::Plugins));
    }
}
