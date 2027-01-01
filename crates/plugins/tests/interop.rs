use plugins::prelude::*;
use plugins::testing::Client;

#[plugin]
struct Peer {
    #[skip]
    listed: usize,
    #[skip]
    called: bool,
    #[skip]
    opened: bool,
    #[skip]
    missing: bool,
    #[skip]
    saved: bool,
    #[skip]
    heard: Vec<String>,
    #[skip]
    timer: Timer,
}

#[events]
impl Events for Peer {
    fn plugin_message(&mut self, message: &PluginMessage) {
        self.heard.push(format!("{}:{}:{}", message.from, message.topic, message.payload));
    }
}

#[actions]
impl Peer {
    #[command("probe")]
    fn probe(&mut self) {
        self.listed = Plugins.installed().len();
        self.called = Plugins.invoke("robosort", "sort", "all");
        self.opened = Plugins.open("robosort", "Robosort");
        self.missing = Plugins.invoke("robosort", "nope", "");
        Plugins.post("ready", "1");
    }

    #[command("save")]
    fn save(&mut self) {
        self.saved = Plugins.invoke("notes", "save", "now");
    }

    #[command("repeat")]
    fn repeat(&mut self) {
        self.timer.every(Duration::from_secs(5), |_: &mut Self| {
            let _ = Plugins.invoke("robosort", "sort", "all");
        });
    }
}

fn robosort() -> PluginInfo {
    PluginInfo {
        id: "robosort".to_owned(),
        name: "Robosort".to_owned(),
        version: "1.0.0".to_owned(),
        author: "Someone".to_owned(),
        description: "Sorts the things of the room".to_owned(),
        category: "building".to_owned(),
        commands: vec![PluginCommand { name: "sort".to_owned(), help: "Sorts the things".to_owned(), usage: ":sort <words>".to_owned() }],
        windows: vec!["Robosort".to_owned()],
    }
}

#[test]
fn plugins_are_listed_and_can_be_invoked_opened_or_messaged() {
    let mut client = Client::with(Peer::default());
    client.has_plugin(robosort());
    client.command("probe");
    let peer = client.plugin();
    assert_eq!(peer.listed, 1);
    assert!(peer.called);
    assert!(peer.opened);
    assert!(!peer.missing);
    assert!(client.did(|| Plugins.invoke("robosort", "sort", "all")));
    assert!(client.did(|| Plugins.open("robosort", "Robosort")));
    let messages = client.plugin_messages();
    assert_eq!(messages.len(), 1);
    assert_eq!((messages[0].topic.as_str(), messages[0].payload.as_str()), ("ready", "1"));
    client.happens(PluginMessage { from: "other".to_owned(), topic: "done".to_owned(), payload: "2".to_owned() });
    assert_eq!(client.plugin().heard, ["other:done:2"]);
}

#[test]
fn another_plugin_call_is_answered_for_invoke() {
    let mut client = Client::with(Peer::default());
    client.plugin_call("notes", "save", "now");
    client.command("save");
    assert!(client.plugin().saved);
}

#[test]
#[should_panic(expected = "timer.automate")]
fn repeating_a_plugin_call_needs_automation() {
    let mut client = Client::with(Peer::default());
    client.has_plugin(robosort());
    client.command("repeat");
    client.wait(Duration::from_secs(5));
}
