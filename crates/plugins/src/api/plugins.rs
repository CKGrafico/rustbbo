use serde::{Deserialize, Serialize};

/// One command of another plugin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginCommand {
    /// How it is written after the colon, such as `"sort"`.
    pub name: String,
    /// What it does.
    pub help: String,
    /// How it is written with its arguments, such as `:sort <words>`.
    pub usage: String,
}

/// A plugin that is running, with what another plugin can discover and use of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginInfo {
    /// Its identifier in the package, such as `"robosort"`.
    pub id: String,
    /// Its name in the language of the player.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Its authors, joined by commas.
    pub author: String,
    /// What it does, in the language of the player: the short description of its package.
    pub description: String,
    /// What it is for, such as `"building"`, or empty when it does not say.
    pub category: String,
    /// The commands it listens to, with what each one does and how it is written.
    pub commands: Vec<PluginCommand>,
    /// The titles of the windows it opens.
    pub windows: Vec<String>,
}

/// Other plugins of the player.
#[plugin_macros::calls(Plugins)]
pub trait PluginsHost {
    /// The plugins that are running, with what they do: their description, commands, usage and windows.
    fn installed(&mut self) -> Vec<PluginInfo>;

    /// Runs the command `command` of another plugin, as if the player had written `:command words`.
    #[needs(Plugins)]
    fn invoke(&mut self, plugin: &str, command: &str, words: &str) -> bool;

    /// Opens a window of another plugin by its title.
    #[needs(Plugins)]
    fn open(&mut self, plugin: &str, window: &str) -> bool;

    /// Sends a message to every running plugin that may hear it, with this topic and data.
    #[needs(Plugins)]
    fn post(&mut self, topic: &str, payload: &str);
}
