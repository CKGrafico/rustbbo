use std::borrow::Cow;

use plugins::ui::{Kind, Widget};
use render::Quad;
use ui::animation::easing::Easing;
use ui::layout::Node;
use ui::param::PARENT_CONTEXT;
use ui::skin::Rect;
use ui::window::{Context, Window};

use super::board::{Board, Hanging};
use super::strip::{CURVE, EAR_HEIGHT, Joint, Lean};
use crate::host::{Ctx, Frame};
use crate::modules::client_plugins::cover::Cover;
use crate::windows::view_panel::Panel;

const LOOSE_GAP: i32 = 4;
const GROWS_MS: f64 = 220.0;
const BACK: usize = 0;
const SHINE: usize = 1;
const CORNER: i32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    pub rect: Rect,
    pub ear: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub thing: Rect,
    pub bar: Option<Bar>,
    pub lean: Option<Lean>,
}

pub struct Popover {
    pub id: u32,
    pub frame: Panel,
    size: (i32, i32),
    growing: Growing,
}

#[derive(Debug, Clone)]
struct Growing {
    since: f64,
    whole: i32,
    parts: Vec<Rect>,
}

impl Growing {
    fn of(root: &Node, since: f64) -> Self {
        Self { since, whole: root.rect.h, parts: root.children.iter().map(|part| part.rect).collect() }
    }

    fn shape(&self, root: &mut Node, height: i32, now: f64) -> i32 {
        let shown = Easing::default().apply(((now - self.since) * 1000.0 / GROWS_MS).clamp(0.0, 1.0));
        let hidden = (f64::from(height) * (1.0 - shown)).round() as i32;
        let last = self.parts.len().saturating_sub(1);
        for (index, (part, whole)) in root.children.iter_mut().zip(&self.parts).enumerate() {
            match index {
                SHINE => {}
                _ if index == BACK || index == last => part.rect.h = whole.h - hidden,
                _ => part.rect.y = whole.y - hidden,
            }
        }
        if let Some(inside) = root.children.last_mut() {
            (inside.clipping, inside.blend) = (true, shown as f32);
        }
        root.rect.h = self.whole - hidden;
        hidden
    }
}

fn joined_to(bar: Bar, thing: Rect, (width, height): (i32, i32)) -> Option<(Joint, i32)> {
    let Bar { rect, ear } = bar;
    let (first, last) = (rect.x + ear + CURVE + CORNER, rect.x + rect.w - width - CURVE - CORNER);
    if rect.y < height || last < rect.x {
        return None;
    }
    let left = thing.x + (thing.w - width) / 2;
    if left >= first || (thing.x + thing.w > rect.x + width && first <= last) {
        return Some((Joint::Joined, left.max(first).min(last) - CURVE));
    }
    Some((Joint::Flush, rect.x))
}

fn beside(bar: Rect, lean: Lean, thing: Rect, (width, height): (i32, i32), screen: (i32, i32)) -> (i32, i32) {
    let left = match lean {
        Lean::Right => bar.x + bar.w + LOOSE_GAP,
        Lean::Left => bar.x - width - LOOSE_GAP,
    };
    let is_the_tab = thing.w > bar.w;
    let top = if is_the_tab { thing.y + thing.h } else { thing.y + (thing.h - height) / 2 };
    (left.min(screen.0 - width).max(0), top.min(screen.1 - height).max(0))
}

fn place(anchor: Anchor, size: (i32, i32), screen: (i32, i32)) -> (Joint, (i32, i32)) {
    let Anchor { thing, bar, lean } = anchor;
    if let Some((Bar { rect, .. }, lean)) = bar.zip(lean) {
        return (Joint::Loose, beside(rect, lean, thing, size, screen));
    }
    let is_far = |bar: &Bar| bar.ear > size.0 + CURVE && thing.x + thing.w > bar.rect.x + size.0;
    if let Some((bar, (joint, left))) = bar.filter(|bar| !is_far(bar)).and_then(|bar| Some((bar, joined_to(bar, thing, size)?))) {
        return (joint, (left, bar.rect.y - size.1));
    }
    let around = bar.map_or(thing, |bar| bar.rect);
    let tabs = bar.map_or(0, |bar| if bar.ear > 0 { EAR_HEIGHT } else { 0 });
    let above = around.y - tabs - size.1 - LOOSE_GAP;
    let top = if above >= 0 { above } else { around.y + around.h + LOOSE_GAP };
    (Joint::Loose, ((thing.x + (thing.w - size.0) / 2).min(screen.0 - size.0).max(0), top))
}

pub fn hanging(widgets: &[Widget]) -> Option<Hanging<'_>> {
    widgets.iter().enumerate().find_map(|(at, widget)| match &widget.kind {
        Kind::Popup(inside) => {
            let before = widgets[..at].iter().rev().find(|widget| !matches!(widget.kind, Kind::RightClick));
            Some(Hanging { id: widget.id, from: before.map(|before| before.id), inside })
        }
        kind => hanging(kind.inside()),
    })
}

pub fn right_clicks(widgets: &[Widget]) -> Vec<(u32, u32)> {
    let mut found: Vec<_> = widgets.iter().flat_map(|widget| right_clicks(widget.kind.inside())).collect();
    let pairs = widgets.windows(2).filter(|pair| matches!(pair[1].kind, Kind::RightClick));
    found.extend(pairs.map(|pair| (pair[0].id, pair[1].id)));
    found
}

fn takes_a_place(widget: &Widget) -> bool {
    !matches!(widget.kind, Kind::Popup(_) | Kind::RightClick | Kind::Frame(_) | Kind::Key(_))
}

fn drop_popups(widgets: &mut Vec<Widget>) {
    widgets.retain(takes_a_place);
    widgets.iter_mut().filter_map(|widget| widget.kind.inside_mut()).for_each(drop_popups);
}

fn all_take_a_place(widgets: &[Widget]) -> bool {
    widgets.iter().all(|widget| takes_a_place(widget) && all_take_a_place(widget.kind.inside()))
}

pub fn without_popups(widgets: &[Widget]) -> Cow<'_, [Widget]> {
    if all_take_a_place(widgets) {
        return Cow::Borrowed(widgets);
    }
    let mut left = widgets.to_vec();
    drop_popups(&mut left);
    Cow::Owned(left)
}

impl Popover {
    pub fn of(ctx: &mut Ctx, plugin: &Cover, board: &Board, anchor: Anchor, before: Option<Self>) -> Option<Self> {
        let id = board.hanging()?.id;
        let since = before.filter(|before| before.id == id).map_or(ctx.time(), |before| before.growing.since);
        let loose = board.hanging_popup(ctx, plugin, None)?.rect;
        let size = (loose.w, loose.h);
        let (joint, origin) = place(anchor, size, ctx.state.screen.size());
        let mut root = board.hanging_popup(ctx, plugin, Some((size, joint)))?;
        if let Some(held) = root.children.last_mut().and_then(|inside| inside.children.first_mut()) {
            held.params |= PARENT_CONTEXT;
        }
        let growing = Growing::of(&root, since);
        let frame = Panel::of(ctx, Window::new(root).in_context(Context::Popups)).anchored();
        let mut popover = Self { id, frame: frame.at(origin), size, growing };
        let (x, y) = ctx.state.ui.mouse;
        popover.frame.window.hover(x, y, false);
        Some(popover)
    }

    pub fn follow(&mut self, anchor: Anchor, screen: (i32, i32), now: f64) {
        let (_, (left, top)) = place(anchor, self.size, screen);
        let hidden = self.growing.shape(&mut self.frame.window.root, self.size.1, now);
        let grows_up = anchor.lean.is_none() && top < anchor.thing.y;
        self.frame.window.origin = (left, if grows_up { top + hidden } else { top });
    }

    pub fn path_at(&self, ctx: &Ctx, (x, y): (i32, i32)) -> Option<Vec<String>> {
        let window = &self.frame.window;
        (window.accepts(&ctx.state.ui, x, y) && !window.is_disabled_at(x, y)).then(|| window.hit(x, y)).flatten()
    }

    pub fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame, pictures: &[(&str, &[Quad])], prints: &[(&str, u64)]) {
        self.frame.draw_printed(ctx, frame, pictures, prints);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (i32, i32) = (1000, 600);
    const BAR: Rect = Rect { x: 200, y: 500, w: 460, h: 52 };

    const SIZE: (i32, i32) = (160, 200);

    fn over(thing: i32, ear: i32) -> (Joint, (i32, i32)) {
        place(Anchor { thing: Rect::new(thing, 506, 40, 40), bar: Some(Bar { rect: BAR, ear }), lean: None }, SIZE, SCREEN)
    }

    #[test]
    fn it_grows_from_the_bar_over_its_slot_and_never_leaves_it() {
        assert_eq!(over(400, 100), (Joint::Joined, (340 - CURVE, 300)));
        assert_eq!(over(610, 100), (Joint::Joined, (660 - 160 - CORNER - 2 * CURVE, 300)));
    }

    #[test]
    fn it_covers_the_tab_of_the_bar_whole_or_stays_beside_it() {
        assert_eq!(over(240, 100), (Joint::Flush, (200, 300)));
        assert_eq!(over(330, 100), (Joint::Joined, (300 + CORNER, 300)));
        assert_eq!(over(300, 0), (Joint::Joined, (240 - CURVE, 300)));
    }

    #[test]
    fn without_room_above_it_goes_loose_below() {
        let bar = Bar { rect: Rect { y: 60, ..BAR }, ear: 0 };
        let high = Anchor { thing: Rect::new(400, 66, 40, 40), bar: Some(bar), lean: None };
        assert_eq!(place(high, SIZE, SCREEN), (Joint::Loose, (340, 116)));
        let button = Anchor { thing: Rect::new(980, 300, 20, 20), bar: None, lean: None };
        assert_eq!(place(button, SIZE, SCREEN), (Joint::Loose, (840, 96)), "it stays in the screen");
    }

    #[test]
    fn it_comes_out_of_the_side_of_an_upright_bar_where_there_is_room() {
        let from = |x: i32, thing: Rect, lean| {
            let bar = Bar { rect: Rect::new(x, 50, 52, 500), ear: 0 };
            place(Anchor { thing, bar: Some(bar), lean: Some(lean) }, SIZE, SCREEN).1
        };
        assert_eq!(from(10, Rect::new(16, 300, 40, 40), Lean::Right), (66, 220));
        assert_eq!(from(900, Rect::new(906, 60, 40, 40), Lean::Left), (736, 0), "it stays in the screen");
        assert_eq!(from(10, Rect::new(10, 29, 120, 30), Lean::Right), (66, 59), "the tab is not covered");
    }

    #[test]
    fn it_grows_from_its_foot_with_the_joint_below() {
        let part = |y, h| Node { rect: Rect::new(0, y, 160, h), ..Node::default() };
        let mut root = Node { children: vec![part(0, 206), part(1, 1), part(200, 6), part(0, 200)], ..part(0, 206) };
        let growing = Growing::of(&root, 1.0);
        assert_eq!(growing.shape(&mut root, 200, 1.0), 200);
        assert_eq!((root.rect.h, root.children[2].rect.y, root.children[3].rect.h), (6, 0, 0));
        let hidden = growing.shape(&mut root, 200, 1.05);
        assert!((1..200).contains(&hidden) && root.children[0].rect.h == 206 - hidden);
        assert_eq!(growing.shape(&mut root, 200, 2.0), 0);
        assert_eq!((root.rect.h, root.children[2].rect.y, root.children[3].rect.h), (206, 200, 200));
    }

    #[test]
    fn a_right_click_is_of_what_is_before_it() {
        let text = |id| Widget::new(id, Kind::Separator);
        let mark = |id| Widget::new(id, Kind::RightClick);
        let popup = Widget::new(6, Kind::Popup(vec![text(7)]));
        let widgets = [Widget::new(1, Kind::Row(vec![text(2), mark(3)])), mark(4), popup];
        assert_eq!(right_clicks(&widgets), [(2, 3), (1, 4)]);
        assert_eq!(hanging(&widgets).and_then(|found| found.from), Some(1));
        assert_eq!(*without_popups(&widgets), [Widget::new(1, Kind::Row(vec![text(2)]))]);
    }

    #[test]
    fn a_popup_hangs_from_what_is_before_it_and_takes_no_place() {
        let text = |id| Widget::new(id, Kind::Separator);
        let popup = Widget::new(3, Kind::Popup(vec![text(4)]));
        let widgets = [text(1), Widget::new(5, Kind::Row(vec![text(2), popup]))];
        let found = hanging(&widgets).expect("the popup");
        assert_eq!((found.id, found.from, found.inside.len()), (3, Some(2), 1));
        assert_eq!(*without_popups(&widgets), [text(1), Widget::new(5, Kind::Row(vec![text(2)]))]);
    }
}
