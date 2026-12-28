use ui::layout::Node;
use ui::window::{CLOSE_BUTTON, Window};

use super::incoming::{LinkTarget, Popup};
use crate::content::help::NotificationLayouts;

const MESSAGE_PADDING: i32 = 20;
const ILLUSTRATION: &str = "illustration";
const ACTION: &str = "action";
const LINK: &str = "link";
const CRITICAL_COLOR: u32 = 0xC42F3D;
const CLOSE_BUTTONS: [&str; 2] = ["close", CLOSE_BUTTON];

pub fn closes(path: &[String]) -> bool {
    path.iter().any(|p| CLOSE_BUTTONS.contains(&p.as_str()))
}

pub struct Motd {
    pub window: Window,
    messages: Vec<String>,
    pub placed: bool,
}

impl Motd {
    pub fn new(layouts: &NotificationLayouts, messages: Vec<String>) -> Self {
        Self { window: Window::new(layouts.motd.root.clone()), messages, placed: false }
    }

    pub fn fill(&mut self, layouts: &NotificationLayouts, mut text_height: impl FnMut(&Node) -> i32) {
        let items: Vec<Node> = self
            .messages
            .iter()
            .scan(0, |y, message| {
                let mut item = layouts.motd_item.root.clone();
                let mut height = item.rect.h;
                if let Some(text) = item.find_mut("message_text") {
                    text.caption = message.clone();
                    height = text_height(text) + MESSAGE_PADDING;
                    text.rect.h = height - 2 * text.rect.y;
                }
                item.rect.y = *y;
                item.rect.h = height;
                *y += height;
                Some(item)
            })
            .collect();
        if let Some(list) = self.window.node_mut("message_list") {
            list.children = items;
        }
        self.window.arrange();
    }
}

fn row_of_picture(node: &mut Node) -> Option<&mut Node> {
    if node.children.iter().any(|child| &*child.name == ILLUSTRATION) {
        return Some(node);
    }
    node.children.iter_mut().find_map(row_of_picture)
}

pub struct PopupDialog {
    pub window: Window,
    pub placed: bool,
    pub picture: Option<String>,
    link: Option<LinkTarget>,
}

impl PopupDialog {
    pub fn new(layouts: &NotificationLayouts, popup: &Popup) -> Self {
        let mut root = layouts.popup.root.clone();
        root.set_caption(&popup.title);
        if let Some(n) = root.find_mut("message") {
            n.caption = popup.message.clone();
        }
        if popup.is_critical {
            root.color = Some(CRITICAL_COLOR);
        }
        if let Some(link) = &popup.link {
            let shown = match link.target {
                LinkTarget::Client(_) => ACTION,
                LinkTarget::Web(_) => LINK,
            };
            if let Some(n) = root.find_mut(shown) {
                n.visible = true;
                n.set_caption(&link.caption);
            }
        }
        if let Some(n) = root.find_mut(ILLUSTRATION) {
            n.vars.insert("asset_uri".into(), popup.image.clone().into());
        }
        let mut window = crate::windows::modal::window(root);
        window.arrange();
        Self { window, placed: false, picture: Some(popup.image.clone()), link: popup.link.as_ref().map(|link| link.target.clone()) }
    }

    pub fn followed(&self, path: &[String]) -> Option<&LinkTarget> {
        self.link.as_ref().filter(|_| path.iter().any(|name| name == ACTION || name == LINK))
    }

    pub fn show_picture(&mut self, (width, height): (i32, i32)) {
        self.picture = None;
        let Some(row) = row_of_picture(&mut self.window.root) else { return };
        row.height_limits.0 = height;
        if let Some(picture) = row.find_mut(ILLUSTRATION) {
            (picture.rect.w, picture.rect.h) = (width, height);
        }
        self.window.arrange();
    }
}
