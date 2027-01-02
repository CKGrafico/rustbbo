use super::Told;
use crate::api::{PluginChange, PluginPlaceKind, PluginSearch, Plugins};

const PATIENCE: std::time::Duration = std::time::Duration::from_secs(20);

thread_local! {
    static ASKED: std::cell::Cell<Option<std::time::Duration>> = const { std::cell::Cell::new(None) };
}

fn answer(answer: crate::api::PluginAnswer) -> Told {
    match answer {
        crate::api::PluginAnswer::Waiting(progress) => Told::Later(progress),
        crate::api::PluginAnswer::Done(text) => Told::Fine(text),
        crate::api::PluginAnswer::Wrong(why) => Told::Wrong(why),
    }
}

pub(super) fn search(words: String) -> Told {
    let found = Plugins.search(&words);
    let has_installed_matches = !found.actions.is_empty();
    if should_wait(&found) {
        let now = crate::api::Clock.open_for();
        let asked = ASKED.get().unwrap_or(now);
        if now.saturating_sub(asked) < PATIENCE {
            ASKED.set(Some(asked));
            return Told::Later("looking for plugins in the shop".to_owned());
        }
        ASKED.set(None);
        return Told::Wrong("the shop of plugins does not answer".to_owned());
    }
    ASKED.set(None);
    let mut lines = Vec::new();
    if !found.actions.is_empty() {
        lines.push("Installed plugins:".to_owned());
        for action in found.actions {
            let places: Vec<String> = action
                .places
                .iter()
                .map(|place| match place.kind {
                    PluginPlaceKind::Command => format!("command :{}", place.name),
                    PluginPlaceKind::Menu => {
                        format!("menu \"{}\"{}", place.name, place.target.map_or_else(String::new, |target| format!(" ({})", target.as_text())))
                    }
                    PluginPlaceKind::Window => format!("window \"{}\"", place.name),
                    PluginPlaceKind::Panel => format!(
                        "panel \"{}\"{}",
                        place.name,
                        place.target.map_or_else(String::new, |target| format!(" ({})", target.as_text()))
                    ),
                })
                .collect();
            let parameters: Vec<String> = action
                .parameters
                .iter()
                .map(|parameter| {
                    format!("{}: {}{}", parameter.name, parameter.kind, if parameter.is_optional { " (optional)" } else { "" })
                })
                .collect();
            lines.push(format!(
                "- {}.{} ({}) [{}]: {} — {}{}",
                action.plugin,
                action.action,
                action.plugin_name,
                places.join(", "),
                action.help.trim(),
                if parameters.is_empty() { String::new() } else { format!("Parameters: {}", parameters.join(", ")) },
                ""
            ));
        }
    }
    let offers: Vec<_> = found.offers.into_iter().filter(|offer| !offer.installed).collect();
    if !offers.is_empty() {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push("In the shop, not installed:".to_owned());
        for offer in offers {
            let authors = offer.authors.join(", ");
            let category = offer.category.map(|category| format!(" [{category}]")).unwrap_or_default();
            lines.push(format!(
                "- {} ({}) by {}: {} (version {}){}",
                offer.name, offer.id, authors, offer.description, offer.version, category
            ));
        }
    }
    if !found.ready && has_installed_matches {
        lines.push(String::new());
        lines.push("The shop list is still loading; these installed-plugin matches are available now.".to_owned());
    }
    if lines.is_empty() {
        Told::Fine(format!("No installed plugin action or shop plugin matches \"{words}\"."))
    } else {
        Told::Fine(lines.join("\n"))
    }
}

fn should_wait(found: &PluginSearch) -> bool {
    !found.ready && found.actions.is_empty()
}

pub(super) fn run(plugin: String, action: String, words: Option<String>) -> Told {
    let words = words.unwrap_or_default();
    answer(Plugins.run(&plugin, &action, &words))
}

pub(super) fn read(plugin: String, action: String, given: Option<String>) -> Told {
    let given = given.unwrap_or_default();
    answer(Plugins.read(&plugin, &action, &given))
}

pub(super) fn touch(plugin: String, action: String, given: Option<String>, control: u32, change: String) -> Told {
    let given = given.unwrap_or_default();
    let change = match PluginChange::parse(&change) {
        Ok(change) => change,
        Err(why) => return Told::Wrong(why),
    };
    answer(Plugins.touch(&plugin, &action, &given, control, change))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{PluginAction, PluginPlace, PluginSearch};

    #[test]
    fn installed_matches_are_available_while_the_shop_is_loading() {
        let found = PluginSearch {
            ready: false,
            actions: vec![PluginAction {
                plugin: "furni-price".to_owned(),
                plugin_name: "Furni price".to_owned(),
                action: "quote".to_owned(),
                help: "Shows a furni price".to_owned(),
                places: vec![PluginPlace { kind: PluginPlaceKind::Command, name: "price".to_owned(), target: None }],
                parameters: Vec::new(),
            }],
            offers: Vec::new(),
        };
        assert!(!should_wait(&found));
        assert!(should_wait(&PluginSearch { actions: Vec::new(), ..found }));
    }

    #[test]
    fn touch_changes_are_typed_before_they_reach_the_client() {
        assert_eq!(PluginChange::parse("click"), Ok(PluginChange::Click));
        assert_eq!(PluginChange::parse("write Harbor"), Ok(PluginChange::Write("Harbor".to_owned())));
        assert_eq!(PluginChange::parse("pick 2"), Ok(PluginChange::Pick(2)));
        assert_eq!(PluginChange::parse("slide 0.5"), Ok(PluginChange::Slide(0.5)));
        assert!(PluginChange::parse("pick second").is_err());
    }
}
