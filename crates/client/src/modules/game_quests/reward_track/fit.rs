use ui::layout::{Node, TOOL_TIP_CAPTION};
use ui::skin::Rect;

use super::tasks::{PREMIUM_OFFER, TABS};
use crate::content::UiContent;
use crate::engine::text::TextCache;
use crate::windows::{lists, text_height, text_width};

pub const LEAST_HEIGHT: i32 = 536;
pub const MARGIN: i32 = 8;
const LEAST_TAB: i32 = 64;
const USUAL_TAB: i32 = 88;
const TAB_PADDING: i32 = 18;
const TAB_TEXT_LEFT: i32 = 4;
const TIP_GAP: i32 = 9;
const PREMIUM: &str = "premium_tier_cont";
const PREMIUM_LABELS: &str = "premium_labels";
const PREMIUM_PICTURE: &str = "premium_image";
const PREMIUM_GIFT: &str = "reward_track_reward_gift_premium";
const PREMIUM_GIFT_WIDTH: i32 = 41;
const PREMIUM_LABELS_HEIGHT: i32 = 30;
const PREMIUM_GIFT_ROOM: i32 = 36;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room {
    Whole,
    Low,
}

fn change(root: &mut Node, name: &str, change: impl FnOnce(&mut Node)) {
    if let Some(node) = root.find_mut(name) {
        change(node);
    }
}

fn rect(root: &Node, name: &str) -> Rect {
    root.find(name).map(|node| node.rect).unwrap_or_default()
}

pub fn premium(root: &mut Node) {
    let Some(tier) = root.find_mut(PREMIUM).filter(|tier| tier.visible) else { return };
    let (bottom, labels) = (tier.rect.h, rect(tier, PREMIUM_LABELS));
    if labels.h <= PREMIUM_LABELS_HEIGHT {
        return;
    }
    let top = bottom - labels.h - 2;
    change(tier, PREMIUM_LABELS, |node| node.rect.y = top);
    change(tier, PREMIUM_PICTURE, |node| {
        node.visible = top >= PREMIUM_GIFT_ROOM;
        node.set_image(PREMIUM_GIFT);
        (node.rect.x, node.rect.y) = ((labels.w - PREMIUM_GIFT_WIDTH).div_euclid(2), 0);
    });
}

pub fn premium_tip(root: &mut Node) {
    let Some(offer) = root.find_mut(PREMIUM_OFFER) else { return };
    let (height, button) = (offer.rect.h, rect(offer, "get_premium_btn").x);
    change(offer, "premium_tip", |tip| {
        tip.rect.w = button - tip.rect.x - TIP_GAP;
        tip.rect.y = (height - tip.rect.h).div_euclid(2);
    });
}

pub fn rows(root: &mut Node, list: &str, ui: &UiContent, text: &mut TextCache) {
    let Some(items) = lists::items_mut(root, list) else { return };
    for row in &mut items.children {
        let Some(description) = row.find_mut("task_description") else { continue };
        let (needed, height) = (text_height(ui, text, description), description.rect.h);
        if needed <= height {
            continue;
        }
        let more = needed + 4 - height;
        description.rect.h += more;
        let (width, height) = (row.rect.w, row.rect.h);
        row.resize(width, height + more);
        for (name, by) in [("loading_bar", more), ("task_progress_txt", more), ("task_image", more / 2), ("task_reward", more / 2)] {
            change(row, name, |node| node.rect.y += by);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Tabs {
    beside_the_title: bool,
    area: Rect,
    widths: Vec<i32>,
}

fn tabs(texts: &[i32], spacing: i32, header: i32, title_end: i32, room: Room) -> Tabs {
    let wanted: Vec<i32> = texts.iter().map(|text| LEAST_TAB.max(text + TAB_PADDING)).collect();
    let gaps = (wanted.len() as i32 - 1).max(0) * spacing;
    let (end, whole) = (header - 14, wanted.iter().sum::<i32>() + gaps);
    let beside_the_title = room == Room::Low && title_end + 12 + whole <= end;
    let width = if beside_the_title { whole } else { end - 14 };
    let usual: Vec<i32> = wanted.iter().map(|&wanted| wanted.max(USUAL_TAB)).collect();
    let widths = if !beside_the_title && usual.iter().sum::<i32>() + gaps <= width {
        usual
    } else {
        let least = LEAST_TAB * wanted.len() as i32 + gaps;
        let part = if whole > width { f64::from(width - least) / f64::from(whole - least) } else { 1.0 };
        wanted.iter().map(|wanted| LEAST_TAB + (f64::from(wanted - LEAST_TAB) * part).floor() as i32).collect()
    };
    let (x, y) = if beside_the_title { (end - whole, 14) } else { (14, 58) };
    Tabs { beside_the_title, area: Rect::new(x, y, width, 30), widths }
}

pub fn tasks(root: &mut Node, room: Room, ui: &UiContent, text: &mut TextCache) {
    let Some(list) = root.find_mut("task_list") else { return };
    let end = |rect: Rect| rect.x + rect.w;
    let title_end = end(rect(list, "tasks_title")).max(end(rect(list, "tasks_completion_txt")));
    let Some(header) = list.find_mut("header") else { return };
    let width = header.rect.w;
    let Some(selection) = header.find_mut(TABS) else { return };
    let texts =
        selection.children.iter().map(|tab| tab.find("button_text").map_or(0, |label| text_width(ui, text, label))).collect::<Vec<_>>();
    let spacing = selection.var("spacing").and_then(|spacing| spacing.parse().ok()).unwrap_or(0);
    let tabs = tabs(&texts, spacing, width, title_end, room);
    selection.rect = tabs.area;
    let mut x = 0;
    for ((tab, &width), &wide) in selection.children.iter_mut().zip(&tabs.widths).zip(&texts) {
        tab.resize(width, tab.rect.h);
        tab.rect.x = x;
        x += width + spacing;
        let mut tip = None;
        if let Some(label) = tab.find_mut("button_text") {
            (label.rect.x, label.rect.w) = (TAB_TEXT_LEFT, width - 2 * TAB_TEXT_LEFT);
            if wide > label.rect.w {
                tip = Some(label.caption.clone());
                label.vars.insert("auto_size".into(), "none".into());
                label.vars.insert("overflow_replace".into(), "...".into());
            }
        }
        if let Some(tip) = tip {
            tab.vars.insert(TOOL_TIP_CAPTION.into(), tip.into());
        }
    }
    let height = if tabs.beside_the_title { 57 } else { 95 };
    header.rect.h = height;
    let top = if tabs.beside_the_title { height } else { height - 1 };
    let bottom = rect(list, "reward_info").y - 8;
    change(list, "tasks", |tasks| tasks.resize(tasks.rect.w, bottom - top));
    change(list, "tasks", |tasks| tasks.rect.y = top);
}

pub fn details(root: &mut Node, room: Room) {
    let Some(info) = root.find_mut("task_info") else { return };
    let is_low = room == Room::Low;
    let end = rect(info, "task_hint_border").y - 8;
    let top = if is_low { 32 } else { 35 };
    let header = if is_low { (end - top - 150).clamp(61, 127) } else { 128 };
    change(info, "task_info_header", |node| node.rect.h = header);
    change(info, "task_info_img", |picture| {
        let zoom = if is_low { "1" } else { "2" };
        picture.vars.insert("zoom_x".into(), zoom.into());
        picture.vars.insert("zoom_y".into(), zoom.into());
        picture.rect = if is_low { Rect::new(16, (header - 50).div_euclid(2), 52, 50) } else { Rect::new(23, 23, 104, 100) };
    });
    let middle = (header - 61).div_euclid(2);
    change(info, "task_info_name_region", |name| (name.rect.x, name.rect.y) = if is_low { (78, middle + 8) } else { (137, 35) });
    change(info, "task_info_description", |text| {
        text.rect = if is_low { Rect::new(78, middle + 29, 528, header - middle - 29) } else { Rect::new(137, 59, 469, 63) };
    });
    let (y, height) = if is_low { (header, end - header) } else { (127, 200) };
    change(info, "task_levels", |levels| (levels.rect.y, levels.rect.h) = (y, height));
    let height = if is_low { height - top } else { 150 };
    change(info, "levels", |levels| {
        levels.resize(levels.rect.w, height);
        levels.rect.y = top;
    });
    if let Some(items) = lists::items_mut(info, "levels") {
        items.vars.insert("spacing".into(), if height < 105 { "4" } else { "9" }.into());
    }
}

pub fn hint(root: &mut Node) {
    let Some(border) = root.find_mut("task_hint_border") else { return };
    let button = border.find("hint_redirect_btn").filter(|button| button.visible).map(|button| button.rect.x - 10);
    let end = button.unwrap_or(border.rect.w - 16);
    change(border, "task_hint_text", |text| text.rect.w = end - text.rect.x);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_tabs_keep_their_usual_width_and_go_beside_the_title_in_a_low_window() {
        let whole = tabs(&[50, 70, 60], 7, 444, 232, Room::Whole);
        assert_eq!((whole.widths, whole.area.x, whole.area.y), (vec![88, 88, 88], 14, 58));
        let low = tabs(&[20, 30, 20], 7, 444, 200, Room::Low);
        assert_eq!((low.beside_the_title, low.widths, low.area.x), (true, vec![64, 64, 64], 224));
    }

    #[test]
    fn long_tabs_share_what_there_is() {
        let long = tabs(&[182, 182, 82], 7, 444, 200, Room::Whole);
        assert!(long.widths.iter().sum::<i32>() + 14 <= long.area.w && long.widths[0] > long.widths[2]);
    }
}
