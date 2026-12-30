use markup::html::Element;
use plugins::ui::{BarButtons, BarSeen, BarStyle, Scrollbar, Style, Widget};
use ui::arrange::AUTO_HIDE_SCROLL_BAR;
use ui::layout::Node;
use ui::paintwork::Toward;
use ui::scrollbar::{ACROSS, LEAST_LIFT, LIFT_LENGTH, VEILED};
use ui::skin::Rect;
use ui::tag;
use ui::window::DRAGS_ROWS;

use super::elements::{element, sized, wide};
use super::markup::ROWS;
use super::measures::Measures;
use super::paints::{BAR, work_of};
use super::style::{GAP, LIST_BAR};

const SLIM: i32 = 9;
const CLASSIC: i32 = 17;
const CLASSIC_BUTTON: i32 = 16;
const SLIM_SKIN: i32 = 100;
const THICKNESS: (u32, u32) = (3, 40);
const BESIDE: i32 = 6;
const LEAST_THUMB: i32 = 12;

fn thickness(bar: &Scrollbar) -> i32 {
    let usual = match bar.style {
        BarStyle::Slim => SLIM,
        BarStyle::Classic => CLASSIC,
        BarStyle::Hidden => return 0,
    };
    bar.width.map_or(usual, |width| width.clamp(THICKNESS.0, THICKNESS.1) as i32)
}

fn beside(bar: &Scrollbar) -> i32 {
    if bar.is_over || bar.style == BarStyle::Hidden { 0 } else { bar.gap.map_or(BESIDE, |gap| gap as i32) }
}

fn room(bar: &Scrollbar) -> i32 {
    if *bar == Scrollbar::new() {
        LIST_BAR
    } else if bar.is_over {
        0
    } else {
        thickness(bar) + beside(bar)
    }
}

fn button_length(bar: &Scrollbar) -> i32 {
    match &bar.buttons {
        BarButtons::Usual if bar.style == BarStyle::Classic => CLASSIC_BUTTON,
        BarButtons::Painted { length, .. } => *length as i32,
        BarButtons::Usual | BarButtons::Without => 0,
    }
}

fn skin(bar: &Scrollbar) -> &'static str {
    if bar.style == BarStyle::Classic || button_length(bar) > 0 { "skin-3" } else { "skin-100" }
}

struct Line {
    is_across: bool,
    thickness: i32,
}

impl Line {
    fn along(&self, from: i32, length: i32) -> Rect {
        if self.is_across { Rect::new(from, 0, length, self.thickness) } else { Rect::new(0, from, self.thickness, length) }
    }

    fn beside(&self, from: i32, size: i32, length: i32) -> Rect {
        if self.is_across { Rect::new(0, from, length, size) } else { Rect::new(from, 0, size, length) }
    }
}

fn put(node: &mut Node, at: Rect) {
    node.width_limits = (0, 0);
    node.height_limits = (0, 0);
    node.resize(at.w, at.h);
    node.rect = at;
}

fn paint(node: &mut Node, paint: Option<&Style>, toward: Option<Toward>, bar: &Scrollbar) {
    match paint {
        Some(paint) => node.paintwork = Some(work_of(paint, toward)),
        None if bar.style != BarStyle::Classic => node.style = SLIM_SKIN,
        None => {}
    }
}

pub fn dress(bar: &Scrollbar, holder: &mut Node) {
    let is_across = ui::scrollbar::is_across(holder);
    let (whole, long) = if is_across { (holder.rect.h, holder.rect.w) } else { (holder.rect.w, holder.rect.h) };
    let line = Line { is_across, thickness: thickness(bar) };
    let taken = if bar.is_over { 0 } else { line.thickness + if is_across || bar.is_before { beside(bar) } else { 0 } };
    let (list_at, bar_at) = if bar.is_before { (taken, 0) } else { (0, whole - line.thickness) };
    if let Some(list) = holder.find_tag_mut(tag::ITEMLIST) {
        put(list, line.beside(list_at, whole - taken, long));
    }
    let is_always = bar.seen == BarSeen::Always;
    if is_always {
        holder.vars.insert(AUTO_HIDE_SCROLL_BAR.into(), "false".into());
    }
    let Some(node) = holder.find_tag_mut(tag::SCROLLBAR) else { return };
    let ends = (bar.ends.0 as i32, bar.ends.1 as i32);
    let length = (long - ends.0 - ends.1).max(1);
    let mut at = line.beside(bar_at, line.thickness, length);
    if is_across {
        at.x = ends.0
    } else {
        at.y = ends.0
    }
    put(node, at);
    let mut tell = |name: &str, value: String| _ = node.vars.insert(name.into(), value.into());
    if is_always {
        tell(AUTO_HIDE_SCROLL_BAR, "false".to_owned());
    }
    if bar.seen == BarSeen::WhileHovered {
        tell(VEILED, "true".to_owned());
    }
    if let Some(length) = bar.thumb_length {
        tell(LIFT_LENGTH, length.to_string());
    }
    tell(LEAST_LIFT, bar.least_thumb.map_or(LEAST_THUMB, |least| least as i32).to_string());
    let button = button_length(bar).min(length / 3);
    let (before_at, track_at) = if bar.are_buttons_together { (length - 2 * button, 0) } else { (0, button) };
    let toward = if is_across { (Toward::Left, Toward::Right) } else { (Toward::Up, Toward::Down) };
    let (before, after) =
        if let BarButtons::Painted { before, after, .. } = &bar.buttons { (Some(&**before), Some(&**after)) } else { (None, None) };
    for (name, from, dress, toward) in [("decrement", before_at, before, toward.0), ("increment", length - button, after, toward.1)] {
        let Some(node) = node.find_mut(name) else { continue };
        put(node, line.along(from, button));
        node.visible = button > 0;
        if dress.is_some() {
            paint(node, dress, Some(toward), bar);
        }
    }
    let Some(track) = node.find_mut("slider_track") else { return };
    put(track, line.along(track_at, length - 2 * button));
    paint(track, bar.track.as_ref(), None, bar);
    if let Some(thumb) = track.find_mut("slider_bar") {
        put(thumb, line.along(0, length - 2 * button));
        paint(thumb, bar.thumb.as_ref(), None, bar);
    }
}

impl Measures<'_> {
    pub fn bar_room(&self) -> i32 {
        room(&self.bar)
    }

    pub(super) fn with_bar<R>(&mut self, bar: &Scrollbar, draw: impl FnOnce(&mut Self) -> R) -> R {
        let usual = std::mem::replace(&mut self.bar, bar.clone());
        let drawn = draw(self);
        self.bar = usual;
        drawn
    }

    pub(super) fn scrolled(&mut self, name: String, (width, height): (i32, i32), inside: Vec<Element>) -> Element {
        let rows = element("div", "stack").with("id", ROWS).with("style", format!("width: {}px; flex-shrink: 0", width - self.bar_room()));
        let list = element("ui-scrollable-itemlist-vertical", skin(&self.bar)).with("id", name).with(DRAGS_ROWS, "true");
        let list = if self.bar == Scrollbar::new() { list } else { list.with(BAR, self.paints.keep_bar(&self.bar)) };
        sized(list, (width, height)).holding([rows.holding(inside)])
    }

    pub(super) fn across(&mut self, name: String, widgets: &[Widget], width: i32) -> Element {
        let rooms: Vec<i32> = widgets.iter().map(|widget| self.snug(widget).max(1)).collect();
        let whole = rooms.iter().sum::<i32>() + GAP * (rooms.len() as i32 - 1).max(0);
        let mut cells = Vec::with_capacity(widgets.len());
        for (widget, room) in widgets.iter().zip(rooms) {
            cells.push(wide(element("div", ""), room).holding([self.widget(widget, room)]));
        }
        let line = element("div", "cells").with("id", ROWS).with("style", format!("width: {whole}px; flex-shrink: 0"));
        let thick = if self.bar.is_over { 1 } else { thickness(&self.bar).max(1) };
        let list = wide(element("ui-itemlist-horizontal", "skin-100"), width).with("tags", tag::ITEMLIST).with(ACROSS, "true");
        let bar = element("ui-scrollbar-horizontal", skin(&self.bar)).with("tags", tag::SCROLLBAR).with(ACROSS, "true");
        let holder = element("div", "").with("id", name).with(DRAGS_ROWS, "true").with(ACROSS, "true");
        let holder = holder.with(BAR, self.paints.keep_bar(&self.bar));
        let holder = holder.with("style", format!("width: {width}px; gap: {}px", beside(&self.bar)));
        holder.holding([list.holding([line.holding(cells)]), sized(bar, (width, thick))])
    }
}

#[cfg(test)]
mod tests {
    use plugins::color::Color;

    use super::*;

    fn part(name: &str, children: Vec<Node>) -> Node {
        Node { name: name.into(), children, ..Node::default() }
    }

    fn holder() -> Node {
        let track = part("slider_track", vec![part("slider_bar", Vec::new())]);
        let bar = Node {
            tags: vec![tag::SCROLLBAR.into()],
            ..part("bar", vec![part("decrement", Vec::new()), track, part("increment", Vec::new())])
        };
        let list = Node { tags: vec![tag::ITEMLIST.into()], ..part("list", Vec::new()) };
        Node { rect: Rect::new(0, 0, 200, 100), children: vec![list, bar], ..Node::default() }
    }

    fn dressed(bar: &Scrollbar) -> impl Fn(&str) -> Rect + use<> {
        let mut holder = holder();
        dress(bar, &mut holder);
        move |name| holder.find(name).expect("a part").rect
    }

    #[test]
    fn the_room_for_the_bar_is_the_one_it_takes() {
        let usual = Scrollbar::new;
        let rooms =
            [usual(), Scrollbar::classic(), Scrollbar::hidden(), usual().width(12), usual().width(900), usual().over(), usual().gap(1)];
        assert_eq!(rooms.each_ref().map(room), [LIST_BAR, CLASSIC + BESIDE, 0, 12 + BESIDE, 40 + BESIDE, 0, SLIM + 1]);
    }

    #[test]
    fn each_part_has_its_place() {
        let bar = Scrollbar::new().width(10).buttons(12, Color::RED).ends(3, 5);
        let at = dressed(&bar);
        assert_eq!((at("list"), at("bar")), (Rect::new(0, 0, 190, 100), Rect::new(190, 3, 10, 92)));
        let parts = ["decrement", "slider_track", "increment"].map(|name| (at(name).y, at(name).h));
        assert_eq!(parts, [(0, 12), (12, 68), (80, 12)]);
        let at = dressed(&bar.buttons_together().before());
        assert_eq!((at("list"), at("bar").x), (Rect::new(16, 0, 184, 100), 0));
        assert_eq!(["decrement", "slider_track", "increment"].map(|name| at(name).y), [68, 0, 80]);
        assert_eq!(dressed(&Scrollbar::new().over())("list").w, 200);
    }

    #[test]
    fn only_the_parts_that_were_told_are_painted() {
        let mut holder = holder();
        dress(&Scrollbar::classic().thumb(Color::RED).without_buttons().always(), &mut holder);
        let is_painted = ["slider_track", "slider_bar", "increment"].map(|name| holder.find(name).expect("a part").paintwork.is_some());
        assert_eq!(is_painted, [false, true, false]);
        assert!(!holder.find("increment").expect("a part").visible);
        assert_eq!(holder.var(AUTO_HIDE_SCROLL_BAR), Some("false"));
    }
}
