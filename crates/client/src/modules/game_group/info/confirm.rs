use ui::layout::Node;
use ui::window::Window;

use crate::windows::question;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmed {
    Kick { group_id: i32, user_id: i32, block: bool },
    Deactivate { group_id: i32 },
}

pub struct Confirm {
    pub window: Window,
    pub action: Confirmed,
    pub placed: bool,
}

impl Confirm {
    pub fn new(template: &Node, title: &str, summary: &str, action: Confirmed) -> Self {
        Self { window: question::window(template, title, summary), action, placed: false }
    }
}
