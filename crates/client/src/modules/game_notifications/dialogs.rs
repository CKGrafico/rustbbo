use ui::layout::Node;
use ui::window::{CLOSE_BUTTON, Window};

use super::incoming::{LinkTarget, Popup};
use crate::content::help::NotificationLayouts;

const MESSAGE_PADDING: i32 = 20;
const ILLUSTRATION: &str = "illustration";
const ACTION: &str = "action";
const LINK: &str = "link";
const CRITICAL_COLOR: u32 = 0xC42F3D;
const MESSAGE: &str = "message";
const MESSAGES: &str = "notifications_border";
const CLOSE: &str = "close";
const CLOSE_BUTTONS: [&str; 2] = [CLOSE, CLOSE_BUTTON];

pub fn closes(path: &[String]) -> bool {
    path.iter().any(|p| CLOSE_BUTTONS.contains(&p.as_str()))
}

pub struct Motd {
    pub window: Window,
    messages: Vec<String>,
    pub placed: bool,
}

impl Motd {
    pub fn new(layouts: &NotificationLayouts, messages: Vec<String>, signature: Option<Node>) -> Self {
        let mut root = layouts.motd.root.clone();
        if let Some(signature) = signature {
            let height = signature.rect.h;
            root.resize(root.rect.w, root.rect.h + height);
            if let Some(content) = holder_of(&mut root, MESSAGES) {
                content.children.iter_mut().filter(|child| [MESSAGES, CLOSE].contains(&&*child.name)).for_each(|child| child.rect.y += height);
                content.children.push(signature);
            }
        }
        Self { window: Window::new(root), messages, placed: false }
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

fn holder_of<'a>(node: &'a mut Node, name: &str) -> Option<&'a mut Node> {
    if node.children.iter().any(|child| *child.name == *name) {
        return Some(node);
    }
    node.children.iter_mut().find_map(|child| holder_of(child, name))
}

pub struct PopupDialog {
    pub window: Window,
    pub placed: bool,
    pub picture: Option<String>,
    link: Option<LinkTarget>,
}

impl PopupDialog {
    pub fn new(layouts: &NotificationLayouts, popup: &Popup, signature: Option<Node>) -> Self {
        let mut root = layouts.popup.root.clone();
        root.set_caption(&popup.title);
        if let Some(n) = root.find_mut(MESSAGE) {
            n.caption = popup.message.clone();
        }
        if let (Some(signature), Some(lines)) = (signature, holder_of(&mut root, MESSAGE)) {
            lines.children.push(signature);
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
            n.set_image(popup.image.clone());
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
        let Some(row) = holder_of(&mut self.window.root, ILLUSTRATION) else { return };
        row.height_limits.0 = height;
        if let Some(picture) = row.find_mut(ILLUSTRATION) {
            (picture.rect.w, picture.rect.h) = (width, height);
        }
        self.window.arrange();
    }
}
