use proto::messages::WiredRoomSettings;
use ui::layout::Node;
use ui::skin::State;

use super::super::shades::Shade;
use super::super::style::{Keeper, StyleKind};
use super::{Env, disable};
use crate::windows::path::has;

const MODIFY_OPTIONS: [i32; 3] = [1, 2, 3];
const READ_OPTIONS: [i32; 4] = [0, 1, 2, 3];
const NOT_CONTROLLER: i32 = 0;
const GUILD_MEMBER: i32 = 2;
const GUILD_ADMIN: i32 = 3;
const STYLE_TEXTS: &str = "wiredmenu.settings.preferences.wired_style";
const DEFAULT_TIMEZONE: &str = "UTC";
pub const TIMEZONE_PICKER: &str = "timezone_picker";
pub const STYLE_PICKER: &str = "wired_style_picker";

fn title(kind: StyleKind) -> (&'static str, &'static str) {
    match kind {
        StyleKind::Shaded(shade) => match shade {
            Shade::Dark => ("dark", "Dark"),
            Shade::Midnight => ("midnight", "Midnight"),
            Shade::Twilight => ("twilight", "Twilight"),
            Shade::Forest => ("forest", "Forest"),
            Shade::Rose => ("rose", "Rose"),
            Shade::Frost => ("frost", "Frost"),
            Shade::Crimson => ("crimson", "Crimson"),
            Shade::Holidays => ("holidays", "Holidays"),
        },
        _ => ("light", "Light"),
    }
}

fn modify_box(level: i32) -> String {
    format!("modify_{level}_checkbox")
}

fn read_box(level: i32) -> String {
    format!("read_{level}_checkbox")
}

fn selected(node: &Node, name: &str) -> bool {
    node.find(name).is_some_and(|n| n.state == State::Selected)
}

fn set_selected(node: &mut Node, name: &str, on: bool) {
    if let Some(n) = node.find_mut(name) {
        n.state = if on { State::Selected } else { State::Default };
    }
}

pub fn permission_view(modify: i32, read: i32, owner: bool) -> Vec<(String, bool, bool)> {
    let mut boxes: Vec<(String, bool, bool)> = MODIFY_OPTIONS
        .iter()
        .map(|&l| (modify_box(l), modify & (1 << l) != 0, !owner))
        .chain(READ_OPTIONS.iter().map(|&l| (read_box(l), read & (1 << l) != 0, !owner)))
        .collect();
    let mut force = |name: String| {
        if let Some(b) = boxes.iter_mut().find(|b| b.0 == name) {
            b.1 = true;
            b.2 = true;
        }
    };
    if modify & (1 << GUILD_MEMBER) != 0 {
        force(modify_box(GUILD_ADMIN));
    }
    if read & (1 << GUILD_MEMBER) != 0 {
        force(read_box(GUILD_ADMIN));
    }
    if read & (1 << NOT_CONTROLLER) != 0 {
        for l in READ_OPTIONS.into_iter().filter(|l| *l != NOT_CONTROLLER) {
            force(read_box(l));
        }
    }
    let modify_selected: Vec<i32> =
        MODIFY_OPTIONS.into_iter().filter(|&l| modify & (1 << l) != 0 || (l == GUILD_ADMIN && modify & (1 << GUILD_MEMBER) != 0)).collect();
    for l in modify_selected {
        force(read_box(l));
    }
    boxes
}

pub fn timezones(configured: Option<&str>, current: &str) -> Vec<String> {
    let list: Vec<&str> = match configured {
        Some(c) if !c.is_empty() => c.split(',').collect(),
        _ => vec![DEFAULT_TIMEZONE],
    };
    let mut out = Vec::with_capacity(list.len() + 1);
    if !current.is_empty() {
        out.push(current.to_string());
    }
    out.extend(list.into_iter().filter(|z| *z != current).map(str::to_string));
    out
}

pub fn target(path: &[String]) -> &str {
    let inner = path.last().map_or("", String::as_str);
    [TIMEZONE_PICKER, STYLE_PICKER].into_iter().find(|picker| has(path, picker)).unwrap_or(inner)
}

pub enum SettingsAction {
    ConfirmRollback,
    OpenMenu(&'static str),
    PreferencesChanged,
}

#[derive(Default)]
pub struct SettingsTab {
    modify_mask: Option<i32>,
    read_mask: Option<i32>,
    timezone: Option<String>,
    timezone_items: Vec<String>,
    requested: bool,
    locked: Vec<String>,
}

impl SettingsTab {
    pub fn ready(&self) -> bool {
        self.modify_mask.is_some() && self.read_mask.is_some() && self.timezone.is_some()
    }

    pub fn create(&mut self, env: &mut Env) {
        if !self.requested {
            self.requested = true;
            env.send("WiredGetRoomSettings", |_| {});
        }
    }

    pub fn on_settings(&mut self, s: WiredRoomSettings) {
        self.modify_mask = Some(s.modify_permission_mask);
        self.read_mask = Some(s.read_permission_mask);
        self.timezone = Some(s.timezone);
    }

    pub fn initialize(&mut self, env: &Env, node: &mut Node) {
        self.update_permissions(env, node);
        self.update_preferences(env, node);
        self.update_timezone(env, node);
        self.update_buttons(env, node);
        self.update_style(env, node);
    }

    pub fn permissions_updated(&self, env: &Env, node: &mut Node) {
        self.update_buttons(env, node);
    }

    pub fn update_preferences(&self, env: &Env, node: &mut Node) {
        let p = &env.preferences;
        set_selected(node, "preference_toolbar_checkbox", p.menu_button);
        set_selected(node, "preference_inspect_button_checkbox", p.inspect_button);
        set_selected(node, "preference_playtest_checkbox", p.play_test);
        set_selected(node, "preference_all_notifications_checkbox", p.show_all_notifications);
    }

    fn update_buttons(&self, env: &Env, node: &mut Node) {
        disable(node, "reload_room_btn", !env.write);
        disable(node, "roll_back_btn", !env.owner_or_staff);
    }

    fn update_timezone(&mut self, env: &Env, node: &mut Node) {
        let current = self.timezone.clone().unwrap_or_default();
        self.timezone_items = timezones(env.variable("wired.timezones").as_deref(), &current);
        if let Some(menu) = node.find_mut(TIMEZONE_PICKER) {
            ui::dropmenu::populate(menu, self.timezone_items.clone());
            if !self.timezone_items.is_empty() {
                ui::dropmenu::select(menu, 0);
            }
        }
        let enabled = node.find("timezone_container").is_some_and(|c| c.state != State::Disabled);
        disable(node, TIMEZONE_PICKER, self.timezone_items.len() < 2 || !enabled);
    }

    fn update_style(&self, env: &Env, node: &mut Node) {
        let preference = env.wired_style();
        let named = |kind: StyleKind| {
            let (key, name) = title(kind);
            env.loc_or(&format!("{STYLE_TEXTS}.{key}"), name)
        };
        let usual = named(preference.usual(env.epoch_ms));
        let mut items = vec![env.loc_with_default(&format!("{STYLE_TEXTS}.default"), "Default (%name%)", &[("name", &usual)])];
        items.extend(preference.keeper.choices().map(named));
        let index = preference.keeper.choices().position(|kind| Some(kind) == preference.chosen).map_or(0, |i| i + 1);
        if let Some(menu) = node.find_mut(STYLE_PICKER) {
            ui::dropmenu::populate(menu, items);
            ui::dropmenu::select(menu, index);
        }
    }

    fn update_permissions(&mut self, env: &Env, node: &mut Node) {
        let view = permission_view(self.modify_mask.unwrap_or(0), self.read_mask.unwrap_or(0), env.owner_or_staff);
        for c in ["modify_settings_container", "read_settings_container", "timezone_container"] {
            disable(node, c, !env.owner_or_staff);
        }
        for (name, on, locked) in &view {
            if *locked && env.owner_or_staff {
                disable(node, name, true);
            }
            if let Some(n) = node.find_mut(name) {
                n.state = match (on, locked) {
                    (true, _) => State::Selected,
                    (false, true) => State::Disabled,
                    (false, false) => State::Default,
                };
            }
        }
        self.locked = view.into_iter().filter(|(_, _, locked)| *locked).map(|(name, _, _)| name).collect();
    }

    fn send_settings(&self, env: &mut Env) {
        let (modify, read, zone) = (self.modify_mask.unwrap_or(0), self.read_mask.unwrap_or(0), self.timezone.clone().unwrap_or_default());
        env.send("WiredSetRoomSettings", |w| {
            w.int(modify).int(read).str(&zone);
        });
    }

    pub fn click(&mut self, env: &mut Env, node: &mut Node, name: &str) -> Option<SettingsAction> {
        if node.find(name).is_some_and(|n| n.state == State::Disabled) || self.locked.iter().any(|l| l == name) {
            return None;
        }
        let toggle = |node: &mut Node| {
            let on = !selected(node, name);
            set_selected(node, name, on);
            on
        };
        if let Some(level) = name.strip_prefix("modify_").and_then(|r| r.strip_suffix("_checkbox")).and_then(|l| l.parse::<i32>().ok()) {
            let on = toggle(node);
            let m = self.modify_mask.get_or_insert(0);
            if on {
                *m |= 1 << level
            } else {
                *m &= !(1 << level)
            }
            self.after_permissions(env, node);
            return None;
        }
        if let Some(level) = name.strip_prefix("read_").and_then(|r| r.strip_suffix("_checkbox")).and_then(|l| l.parse::<i32>().ok()) {
            let on = toggle(node);
            let m = self.read_mask.get_or_insert(0);
            if on {
                *m |= 1 << level
            } else {
                *m &= !(1 << level)
            }
            self.after_permissions(env, node);
            return None;
        }
        match name {
            "preference_toolbar_checkbox"
            | "preference_inspect_button_checkbox"
            | "preference_playtest_checkbox"
            | "preference_all_notifications_checkbox" => {
                toggle(node);
                Some(SettingsAction::PreferencesChanged)
            }
            "reload_room_btn" => {
                env.send("WiredUpdateRoom", |w| {
                    w.bool(false);
                });
                None
            }
            "roll_back_btn" => Some(SettingsAction::ConfirmRollback),
            TIMEZONE_PICKER => Some(SettingsAction::OpenMenu(TIMEZONE_PICKER)),
            STYLE_PICKER => Some(SettingsAction::OpenMenu(STYLE_PICKER)),
            _ => None,
        }
    }

    fn after_permissions(&mut self, env: &mut Env, node: &mut Node) {
        self.update_permissions(env, node);
        self.update_timezone(env, node);
        self.send_settings(env);
    }

    pub fn picked(&mut self, env: &mut Env, node: &mut Node, menu: &str, index: usize) -> bool {
        match menu {
            TIMEZONE_PICKER => {
                if let Some(m) = node.find_mut(TIMEZONE_PICKER) {
                    ui::dropmenu::select(m, index);
                }
                self.timezone = Some(self.timezone_items.get(index).cloned().unwrap_or_default());
                self.send_settings(env);
                false
            }
            STYLE_PICKER => {
                if let Some(m) = node.find_mut(STYLE_PICKER) {
                    ui::dropmenu::select(m, index);
                }
                true
            }
            _ => false,
        }
    }

    pub fn preferences(node: &Node, current: &proto::messages::WiredPreferences, keeper: Keeper) -> proto::messages::WiredPreferences {
        let style = node.find(STYLE_PICKER).and_then(ui::dropmenu::selection).unwrap_or(0);
        proto::messages::WiredPreferences {
            menu_button: selected(node, "preference_toolbar_checkbox"),
            inspect_button: selected(node, "preference_inspect_button_checkbox"),
            play_test: selected(node, "preference_playtest_checkbox"),
            whisper_disabled: current.whisper_disabled,
            show_all_notifications: selected(node, "preference_all_notifications_checkbox"),
            ui_style: style.checked_sub(1).and_then(|index| keeper.choices().nth(index)).map(|kind| kind.name().to_owned()).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_on_any_piece_of_a_picker_opens_it() {
        let path = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        assert_eq!(target(&path(&["frame", TIMEZONE_PICKER, "_DROPLIST_REGION"])), TIMEZONE_PICKER);
        assert_eq!(target(&path(&["frame", STYLE_PICKER])), STYLE_PICKER);
        assert_eq!(target(&path(&["frame", "roll_back_btn"])), "roll_back_btn");
    }

    #[test]
    fn wider_permissions_lock_the_ones_they_include() {
        let view = permission_view(1 << GUILD_MEMBER, 1 << NOT_CONTROLLER, true);
        let get = |name: &str| view.iter().find(|b| b.0 == name).map(|b| (b.1, b.2));
        assert_eq!(get("modify_2_checkbox"), Some((true, false)));
        assert_eq!(get("modify_3_checkbox"), Some((true, true)));
        assert_eq!(get("modify_1_checkbox"), Some((false, false)));
        assert_eq!(get("read_0_checkbox"), Some((true, false)));
        assert_eq!(get("read_3_checkbox"), Some((true, true)));
        assert!(permission_view(0, 0, false).iter().all(|b| b.2));
    }

    #[test]
    fn the_room_timezone_leads_the_configured_list() {
        assert_eq!(timezones(Some("A,B,C"), "B"), ["B", "A", "C"]);
        assert_eq!(timezones(None, ""), ["UTC"]);
        assert_eq!(timezones(Some(""), "X"), ["X", "UTC"]);
    }
}
