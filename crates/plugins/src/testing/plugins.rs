use crate::api::{PluginCommand, PluginInfo};
use crate::events::PluginMessage;
use crate::program::Program;

use super::Client;

impl<P: Program> Client<P> {
    /// Another plugin that is running, with its commands and windows.
    pub fn has_plugin(&mut self, plugin: PluginInfo) {
        self.world().plugins.push(plugin);
    }

    /// Another plugin answers this call, so `Plugins.invoke(plugin, command, words)` returns true.
    pub fn plugin_call(&mut self, plugin: &str, command: &str, words: &str) {
        let mut world = self.world();
        world.plugin_calls.push((plugin.to_owned(), command.to_owned(), words.to_owned()));
        if let Some(info) = world.plugins.iter_mut().find(|info| info.id == plugin) {
            if !info.commands.iter().any(|known| known.name == command) {
                info.commands.push(PluginCommand { name: command.to_owned(), ..PluginCommand::default() });
            }
        } else {
            world.plugins.push(PluginInfo {
                id: plugin.to_owned(),
                commands: vec![PluginCommand { name: command.to_owned(), ..PluginCommand::default() }],
                ..PluginInfo::default()
            });
        }
    }

    /// The messages the plugin sent with `Plugins.post`.
    pub fn plugin_messages(&self) -> Vec<PluginMessage> {
        self.world().plugin_messages.clone()
    }
}
