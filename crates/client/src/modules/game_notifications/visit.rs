use render::Quad;
use ui::layout::Node;
use ui::property;
use ui::skin::Rect;
use ui::window::Window;

use crate::content::UiContent;
use crate::engine::assets::AssetStore;
use crate::engine::text::TextCache;
use crate::session::notification::Visit;
use crate::windows::text_width;

pub const VIEW: &str = "new_feature_notification_promo";
const ICON: &str = "visit_icon";
const BORDER: &str = "border";
const CANCEL: &str = "cancel_link_region";
const NAME: &str = "desc";
const COUNTDOWN: &str = "countdown";
const JOIN: &str = "join";
const ICON_AREA: Rect = Rect { x: 8, y: 8, w: 20, h: 18 };
const NAME_LEFT: i32 = 33;
const LEAST_LEFT: i32 = 86;
const NAME_GAP: i32 = 4;
const COUNTDOWN_WIDTH: i32 = 49;
const COUNTDOWN_FROM_THE_RIGHT: i32 = 73;
const LEAST_WIDTH: i32 = 192;
const JOIN_GAP: i32 = 26;
const CANCEL_FROM_THE_RIGHT: i32 = 18;
const COUNTDOWN_COLOR: &str = "0xffdb71";
const JOIN_COLOR: &str = "0xbae1f9";

pub struct VisitNotice {
    pub visit: Visit,
    icon: String,
    drawn: Option<Quad>,
    seconds: Option<i64>,
}

fn style(node: &mut Node, values: &[(&str, &str)]) {
    node.vars.extend(values.iter().map(|&(name, value)| (name.into(), value.into())));
}

fn left(seconds: i64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub fn link(room_id: i32) -> String {
    format!("navigator/goto/{room_id}")
}

impl VisitNotice {
    pub fn new(visit: Visit, icon: String) -> Self {
        Self { visit, icon, drawn: None, seconds: None }
    }

    pub fn fill(root: &mut Node, (city, join): (&str, &str), swipe_away: &str, ui: &UiContent, text: &mut TextCache) {
        let Some(border) = root.find_mut(BORDER) else { return };
        if let Some(cancel) = border.find_mut(CANCEL) {
            cancel.tags.push(swipe_away.into());
            cancel.visible = true;
        }
        let Some(name) = border.find_mut(NAME) else { return };
        style(name, &[("word_wrap", "false"), ("underline", "false"), ("bold", "true")]);
        name.width_limits = (0, 0);
        name.rect.x = NAME_LEFT;
        name.set_caption(city);
        name.rect.w = text_width(ui, text, name);
        let mut countdown = Node { name: COUNTDOWN.into(), ..name.clone() };
        style(&mut countdown, &[(property::TEXT_COLOR, COUNTDOWN_COLOR)]);
        countdown.rect.w = COUNTDOWN_WIDTH;
        let mut visit = Node { name: JOIN.into(), ..name.clone() };
        style(&mut visit, &[("underline", "true"), (property::TEXT_COLOR, JOIN_COLOR)]);
        visit.set_caption(join);
        visit.rect.w = text_width(ui, text, &visit);
        visit.rect.x = LEAST_LEFT.max(name.rect.x + name.rect.w + NAME_GAP) + COUNTDOWN_WIDTH;
        let width = LEAST_WIDTH.max(visit.rect.x + visit.rect.w + JOIN_GAP);
        let icon = Node { name: ICON.into(), kind: "bitmap".into(), rect: ICON_AREA, ..Node::default() };
        border.children.extend([icon, countdown, visit]);
        border.rect.w = width;
        if let Some(cancel) = border.find_mut(CANCEL) {
            cancel.rect.x = width - CANCEL_FROM_THE_RIGHT;
        }
        root.rect.w = width;
    }

    pub fn refresh(&mut self, window: &mut Window, now_ms: i64, is_inside: bool) -> bool {
        let seconds = (self.visit.begins_at_ms - now_ms + 999).div_euclid(1000);
        if seconds <= 0 {
            return false;
        }
        let width = window.root.rect.w;
        let join = window.rect_of(JOIN).map_or(0, |rect| rect.x - window.origin.0);
        if window.root.find(JOIN).is_some_and(|node| node.visible == is_inside) || self.seconds.is_none() {
            window.show(JOIN, !is_inside);
            if let Some(countdown) = window.node_mut(COUNTDOWN) {
                countdown.rect.x = if is_inside { width - COUNTDOWN_FROM_THE_RIGHT } else { join - COUNTDOWN_WIDTH };
            }
        }
        if self.seconds.replace(seconds) != Some(seconds) {
            window.caption(COUNTDOWN, left(seconds));
        }
        true
    }

    pub fn image(&mut self, assets: &AssetStore) -> (&'static str, &[Quad]) {
        self.drawn = assets.peek_image(&self.icon).map(|tex| Quad::sprite(tex, 0.0, 0.0, false));
        (ICON, self.drawn.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_is_told_in_minutes_and_seconds() {
        assert_eq!((left(300), left(61), left(5)), ("05:00".into(), "01:01".into(), "00:05".into()));
    }
}
