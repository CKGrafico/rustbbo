use markup::html::Element;

use super::super::click::Click;
use super::super::parts::{self, Mood, Push, Words};
use super::super::shelf::{Condition, Installed};
use super::super::window::DISCOVER_ICON;
use super::{Content, Sight};
use crate::content::localization::Params;
use crate::search::fuzzy::Query;

const BETWEEN: &str = " · ";
const UPDATES: &str = "updates";
const HINT: &str = "hint";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    Attention,
    On,
    Off,
}

impl Sight<'_> {
    fn group(&self, installed: &Installed) -> Group {
        match self.shelf.condition(installed) {
            Condition::Waiting | Condition::Paused(_) | Condition::Unusable(_) => Group::Attention,
            _ if installed.id().is_some_and(|id| self.problem_of(id).is_some()) => Group::Attention,
            Condition::On => Group::On,
            Condition::Off => Group::Off,
        }
    }

    fn is_searched(&self, query: &mut Query, installed: &Installed) -> bool {
        let Some(summary) = &installed.summary else { return self.search.trim().is_empty() };
        let about = &summary.about;
        query.find_in([about.name_in(self.language), &about.id], [&about.authors.join(" "), ""]).is_some()
    }

    fn updates(&self) -> Option<Element> {
        let texts = self.texts;
        let news: Vec<&Installed> = self.shelf.installed().iter().filter(|installed| self.shop.news(installed).is_some()).collect();
        let names: Vec<String> = news
            .iter()
            .filter_map(|installed| Some(format!("{} {}", self.name(installed.id()?), self.shop.news(installed)?.about.version)))
            .collect();
        if names.len() < 2 {
            return None;
        }
        let is_idle = news.iter().filter_map(|installed| installed.id()).any(|id| !self.is_busy_with(id));
        let every = is_idle.then(|| parts::button(&Click::UpdateAll, texts.update_all, Push::Main));
        Some(parts::strip(&texts.updates.fill_param("count", &names.len().to_string()), &names.join(BETWEEN), every).with("id", UPDATES))
    }

    fn installed_row(&self, content: &mut Content, installed: &Installed) -> Element {
        let texts = self.texts;
        let (note, mood) = self.note(installed);
        let Some(summary) = &installed.summary else {
            let file = installed.path.file_name().unwrap_or_default().to_string_lossy();
            return parts::row(Words::titled(&file).note(&note, mood), self.discard_button(installed));
        };
        let about = &summary.about;
        let condition = self.shelf.condition(installed);
        if condition == Condition::On {
            content.on.push(Click::Switch(about.id.clone()).name());
        }
        let (author, author_mood) = self.author(about);
        let words = Words::titled(about.name_in(self.language));
        let words = if note.is_empty() { words.note(&author, author_mood) } else { words.note(&note, mood) };
        let mut controls = self.controls(installed, summary);
        if !matches!(condition, Condition::Unusable(_)) {
            controls.push(parts::more(&about.id, texts.more));
        }
        parts::entry(&Click::Card(about.id.clone()), self.icons.of(&about.id), words, controls)
    }

    pub(super) fn installed(&self) -> Content {
        let texts = self.texts;
        let mut content = Content::default();
        if self.shelf.installed().is_empty() {
            let look = parts::button(&Click::Discover, texts.see_list, Push::Main);
            let detail = if self.shelf.is_for_developers() { texts.no_plugins_detail } else { texts.about_detail };
            let buttons = [vec![look], self.folder_button()].concat();
            content.elements.push(parts::empty(DISCOVER_ICON, texts.no_plugins, detail, buttons));
            return content;
        }
        let mut query = Query::new(self.search);
        let shown: Vec<&Installed> = self.shelf.installed().iter().filter(|installed| self.is_searched(&mut query, installed)).collect();
        if shown.is_empty() {
            let title = texts.nothing_found.fill_param("words", self.search.trim());
            let clear = parts::button(&Click::ClearFilters, texts.clear_filters, Push::Other);
            content.elements.push(parts::empty(DISCOVER_ICON, &title, texts.nothing_found_detail, vec![clear]));
            return content;
        }
        content.elements.extend(self.updates());
        for (group, title) in [(Group::Attention, texts.attention), (Group::On, texts.on_list), (Group::Off, texts.off_list)] {
            let own: Vec<&&Installed> = shown.iter().filter(|installed| self.group(installed) == group).collect();
            if own.is_empty() {
                continue;
            }
            content.elements.push(parts::section(title));
            for installed in own {
                let row = self.installed_row(&mut content, installed);
                content.elements.push(row);
            }
        }
        content.elements.push(parts::paragraph(if self.shelf.is_for_developers() { texts.folder_detail } else { texts.drop_file }).with("id", HINT));
        content
    }

    pub(super) fn discard_button(&self, installed: &Installed) -> Vec<Element> {
        let file = installed.path.file_name().filter(|_| !installed.is_folder()).map(|file| file.to_string_lossy().into_owned());
        file.map(|file| parts::button(&Click::Discard(file), self.texts.remove, Push::Other)).into_iter().collect()
    }

    pub(super) fn note(&self, installed: &Installed) -> (String, Mood) {
        let texts = self.texts;
        if let Some(problem) = installed.id().and_then(|id| self.problem_of(id)) {
            return (problem.into(), Mood::Worry);
        }
        match (self.shelf.condition(installed), self.shop.news(installed)) {
            (Condition::Waiting, _) => (texts.waiting.into(), Mood::News),
            (Condition::Paused(why) | Condition::Unusable(why), _) => (super::trouble(texts, why).into(), Mood::Worry),
            (_, Some(offer)) => (texts.news.fill_param("version", &offer.about.version), Mood::News),
            (Condition::On | Condition::Off, None) => (String::new(), Mood::Calm),
        }
    }
}
