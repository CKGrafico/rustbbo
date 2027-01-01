use plugins::api::{PluginInfo, PluginsHost};

use super::Desk;
use crate::host::Event;

const MOST_INVOCATIONS: u32 = 20;
const HIGHEST_DEPTH: u8 = 4;
const LONGEST_WORDS: usize = 2048;
const LONGEST_WINDOW: usize = 80;
const LONGEST_PAYLOAD: usize = 4096;

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.len() <= 64 && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn is_topic(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.'))
}

impl Desk<'_, '_> {
    fn refuse(&mut self, why: &str) -> bool {
        self.kept.diary.trouble(&self.package.about.id, why, self.ctx.time());
        false
    }

    fn spent(&self) -> bool {
        self.kept.invoke_depth >= HIGHEST_DEPTH || self.kept.invocations >= MOST_INVOCATIONS
    }
}

impl PluginsHost for Desk<'_, '_> {
    fn installed(&mut self) -> Vec<PluginInfo> {
        self.ctx.state.plugin_peers.clone()
    }

    fn invoke(&mut self, plugin: &str, command: &str, words: &str) -> bool {
        let (plugin, command, words) = (plugin.trim(), command.trim(), words.trim());
        if !is_name(plugin) || !is_name(command) || words.len() > LONGEST_WORDS {
            return self.refuse("it asks another plugin for a command that is not a name or for words that are too long");
        }
        if self.spent() {
            return self.refuse("it asks other plugins to run commands too many times or in too deep a chain");
        }
        let known = self.ctx.state.plugin_peers.iter().any(|info| info.id == plugin && info.commands.iter().any(|name| name.name == command));
        if !known {
            let why = format!("it cannot run :{command} in {plugin}: that plugin or command is not running");
            return self.refuse(&why);
        }
        self.kept.invocations += 1;
        let depth = self.kept.invoke_depth;
        self.ctx.emit(Event::PluginInvoke { plugin: plugin.to_owned(), command: command.to_owned(), words: words.to_owned(), depth });
        true
    }

    fn open(&mut self, plugin: &str, window: &str) -> bool {
        let (plugin, window) = (plugin.trim(), window.trim());
        if !is_name(plugin) || window.is_empty() || window.len() > LONGEST_WINDOW {
            return self.refuse("it asks another plugin for a window that is not a name");
        }
        if self.spent() {
            return self.refuse("it asks other plugins to run commands too many times or in too deep a chain");
        }
        let known = self.ctx.state.plugin_peers.iter().any(|info| info.id == plugin && info.windows.iter().any(|title| title == window));
        if !known {
            let why = format!("it cannot open {window} in {plugin}: that plugin or window is not running");
            return self.refuse(&why);
        }
        self.kept.invocations += 1;
        self.ctx.emit(Event::PluginOpen { plugin: plugin.to_owned(), window: window.to_owned() });
        true
    }

    fn post(&mut self, topic: &str, payload: &str) {
        if !is_topic(topic) || payload.len() > LONGEST_PAYLOAD {
            self.refuse("it sends a message with a topic that is not a name or with a payload that is too long");
            return;
        }
        if self.spent() {
            self.refuse("it asks other plugins to run commands too many times or in too deep a chain");
            return;
        }
        self.kept.invocations += 1;
        self.ctx.emit(Event::PluginPost { from: self.package.about.id.clone(), topic: topic.to_owned(), payload: payload.to_owned() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_names_and_topics_are_lowercase_words() {
        assert!(is_name("robosort") && is_name("easy-build") && is_name("plugin_1"));
        assert!(!is_name("Robosort") && !is_name(":sort") && !is_name("") && !is_name(&"a".repeat(65)));
        assert!(is_topic("room.ready") && is_topic("x-1_2"));
        assert!(!is_topic("Room") && !is_topic("a b") && !is_topic(""));
    }
}
