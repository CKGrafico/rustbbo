use plugin_host::Category;
use ui::layout::Node;
use ui::skin::{Rect, State as Look};
use ui::window::{Caret, Window};

use super::click::Click;
use super::pages::{Content, Page};
use super::parts::OWN_SETTINGS;
use super::texts::Texts;
use super::{NAME, SEARCH};
use crate::additions::PLUGINS_ICON;
use crate::host::{Ctx, State};
use crate::windows::lists;

const VIEW: &str = "plugins_window";
const PAGE: &str = "plugin_page";
pub const ROWS: &str = "rows";
const HINT: &str = "finder_hint";
const NAVIGATION: &str = "navigation";
const PAGE_TEMPLATE: &str = "page_template";
const PAGE_SELECTED: &str = "page_selected";
const PAGE_BADGE: &str = "page_badge";
const PAGE_COUNT: &str = "page_count";
const CATEGORIES_TITLE: &str = "categories_title";
const CATEGORY_TEMPLATE: &str = "category_template";
const CATEGORY_SELECTED: &str = "category_selected";
const MORE_MENU: &str = "more_menu";
pub const DISCOVER_ICON: &str = "reward_track_tasks_buy_from_catalogue";
pub const GUIDE_ICON: &str = "reward_track_frank_tips";
const DEVELOPERS_ICON: &str = "dialog_icons_keyboard";
const PAGE_PITCH: i32 = 46;
const CATEGORY_PITCH: i32 = 25;
const UNDER_THE_PAGES: i32 = 6;
const UNDER_THE_TITLE: i32 = 20;
const LAST_CATEGORY: i32 = 44;
const WIDTH: i32 = 720;
const HEIGHT: i32 = 651;
const LEAST_HEIGHT: i32 = 360;
const DESKTOP_MARGIN: i32 = 10;

struct Entry {
    click: Click,
    name: &'static str,
    icon: &'static str,
}

fn entries(texts: &Texts, is_for_developers: bool) -> Vec<Entry> {
    let entry = |click, name, icon| Entry { click, name, icon };
    let mut entries = vec![entry(Click::Discover, texts.discover, DISCOVER_ICON), entry(Click::Installed, texts.installed, PLUGINS_ICON)];
    if is_for_developers {
        entries.push(entry(Click::Catalogue, texts.developers, DEVELOPERS_ICON));
    }
    entries
}

fn picture(root: &mut Node, name: &str, asset: &str) {
    if let Some(node) = root.find_mut(name) {
        node.set_image(asset);
    }
}

fn caption(root: &mut Node, name: &str, text: &str) {
    if let Some(node) = root.find_mut(name) {
        node.caption = text.into();
    }
}

fn show(root: &mut Node, name: &str, is_shown: bool) {
    if let Some(node) = root.find_mut(name) {
        node.visible = is_shown;
    }
}

fn taken(navigation: &mut Node, name: &str) -> Option<Node> {
    let at = navigation.children.iter().position(|child| &*child.name == name)?;
    Some(navigation.children.remove(at))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    pub category: Option<Category>,
    pub name: &'static str,
    pub count: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Navigation {
    pub shelves: Vec<Shelf>,
    pub chosen: Option<Category>,
    pub updates: usize,
}

pub struct ManagerWindow {
    pub window: Window,
    pages: i32,
    category: Node,
    shown: Navigation,
    settings: Option<Settings>,
}

struct Settings {
    body: Node,
    revision: u32,
}

impl ManagerWindow {
    pub fn open(state: &mut State, texts: &Texts, is_for_developers: bool) -> Option<Self> {
        let boot = state.boot.clone()?;
        let captions = [
            (VIEW, texts.title.to_string()),
            ("page_title", texts.title.to_string()),
            ("page_summary", texts.discover_note.to_string()),
            (HINT, texts.search.to_string()),
            (CATEGORIES_TITLE, texts.categories_title.to_string()),
            ("settings_name", texts.options.to_string()),
        ];
        let mut window = state.views.window(VIEW, &boot.content.ui, &boot.gamedata.texts, &mut state.text, &captions)?;
        window.show(MORE_MENU, false);
        let entries = entries(texts, is_for_developers);
        let navigation = window.node_mut(NAVIGATION)?;
        let page = taken(navigation, PAGE_TEMPLATE)?;
        let category = taken(navigation, CATEGORY_TEMPLATE)?;
        navigation.children.extend((0..).zip(&entries).map(|(index, entry)| {
            let mut node = page.clone();
            node.name = entry.click.name().into();
            node.rect.y += index * PAGE_PITCH;
            caption(&mut node, "page_name", entry.name);
            picture(&mut node, "page_image", entry.icon);
            show(&mut node, PAGE_BADGE, false);
            node
        }));
        let pages = page.rect.y + entries.len() as i32 * PAGE_PITCH;
        let mut view = Self { window, pages, category, shown: Navigation::default(), settings: None };
        view.navigate(Navigation::default());
        view.fit(state.screen.size());
        view.window.center(state.screen.size());
        state.ui.activate(view.window.id());
        Some(view)
    }

    pub fn fit(&mut self, desktop: (i32, i32)) {
        let height = (desktop.1 - DESKTOP_MARGIN).clamp(LEAST_HEIGHT, HEIGHT);
        if self.window.root.rect.h == height {
            return;
        }
        self.window.root.resize(WIDTH, height);
        self.window.arrange();
        self.place_categories();
    }

    pub fn navigate(&mut self, shown: Navigation) {
        if self.shown != shown {
            self.shown = shown;
            self.place_categories();
        }
        let updates = self.shown.updates;
        if let Some(entry) = self.window.root.find_mut(&Click::Installed.name()) {
            show(entry, PAGE_BADGE, updates > 0);
            caption(entry, PAGE_COUNT, &updates.to_string());
        }
        self.window.show(CATEGORIES_TITLE, !self.shown.shelves.is_empty());
    }

    fn place_categories(&mut self) {
        let top = self.pages + UNDER_THE_PAGES;
        let Some(navigation) = self.window.root.find_mut(NAVIGATION) else { return };
        navigation.children.retain(|child| !matches!(Click::of(&[child.name.to_string()]), Some(Click::Category(_))));
        if let Some(title) = navigation.find_mut(CATEGORIES_TITLE) {
            title.rect.y = top;
        }
        let last = navigation.rect.h - LAST_CATEGORY;
        let places = (0..).map(|index| top + UNDER_THE_TITLE + index * CATEGORY_PITCH).take_while(|y| y + CATEGORY_PITCH <= last);
        let rows: Vec<Node> = places
            .zip(&self.shown.shelves)
            .map(|(y, shelf)| {
                let mut node = self.category.clone();
                node.name = Click::Category(shelf.category).name().into();
                node.rect.y = y;
                caption(&mut node, "category_name", shelf.name);
                caption(&mut node, "category_count", &shelf.count.map(|count| count.to_string()).unwrap_or_default());
                show(&mut node, CATEGORY_SELECTED, shelf.category == self.shown.chosen);
                node
            })
            .collect();
        navigation.children.extend(rows);
    }

    pub fn turn(&mut self, list: &Page) {
        self.settings = None;
        let chosen = match list {
            Page::Discover => Click::Discover,
            Page::Settings => Click::Settings,
            Page::Installed | Page::Plugin(_) => Click::Installed,
        };
        for click in [Click::Installed, Click::Discover, Click::Catalogue, Click::Settings] {
            if let Some(mark) = self.window.node_at_mut(&[&click.name(), PAGE_SELECTED]) {
                mark.visible = click == chosen;
            }
        }
        if let Some(items) = lists::items_mut(&mut self.window.root, ROWS) {
            items.scroll = 0;
        }
    }

    pub fn scroll(&mut self) -> i32 {
        lists::items_mut(&mut self.window.root, ROWS).map(|items| items.scroll).unwrap_or_default()
    }

    pub fn scroll_to(&mut self, scroll: i32) {
        if let Some(items) = lists::items_mut(&mut self.window.root, ROWS) {
            items.scroll = scroll;
        }
        self.window.arrange();
    }

    pub fn fill(&mut self, ctx: &mut Ctx, content: &Content) {
        let Some(boot) = ctx.state.boot.clone() else { return };
        let mut page = match ctx.state.views.filled(PAGE, content.elements.clone(), &boot.content.ui, &mut ctx.state.text) {
            Ok(page) => page,
            Err(e) => return log::error!("the page of the plugins: {e}"),
        };
        for name in &content.on {
            if let Some(switch) = page.find_mut(name) {
                switch.state = Look::Selected;
            }
        }
        if let Some(menu) = page.find_mut(&Click::Sort.name()) {
            ui::dropmenu::select(menu, content.sort);
        }
        if let Some(items) = lists::items_mut(&mut self.window.root, ROWS) {
            items.children = page.children;
        }
        self.seat_settings();
        self.window.arrange();
    }

    pub fn show_settings(&mut self, body: &Node, revision: u32) {
        if self.settings.as_ref().is_some_and(|settings| settings.revision == revision) {
            return;
        }
        self.settings = Some(Settings { body: body.clone(), revision });
        self.seat_settings();
        self.window.arrange();
    }

    fn seat_settings(&mut self) {
        let Some((settings, seat)) = self.settings.as_ref().zip(self.window.root.find_mut(OWN_SETTINGS)) else { return };
        seat.rect.h = settings.body.rect.h;
        seat.children = vec![settings.body.clone()];
    }

    pub fn more_menu(&self, opener: &str, options: Vec<String>) -> Option<(Node, Rect)> {
        let at = self.window.rect_of(opener)?;
        let mut menu = self.window.root.find(MORE_MENU)?.clone();
        menu.items = options;
        let place = Rect::new(at.x + at.w - menu.rect.w, at.y, menu.rect.w, at.h);
        Some((menu, place))
    }

    pub fn write_search(&mut self, state: &State, words: &str) {
        let editing = state.focus.as_ref().filter(|focus| focus.is(NAME, SEARCH));
        self.window.write(&[SEARCH], words, Caret::when(editing.is_some()));
        self.window.show(HINT, words.is_empty() && editing.is_none());
    }
}
