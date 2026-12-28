use ui::layout::Node;
use ui::tag;
use ui::window::{CLOSE_BUTTON, Window};

pub const OK: &str = "_alert_button_ok";
pub const CANCEL: &str = "_alert_button_cancel";
pub const CUSTOM: &str = "_alert_button_custom";
pub const BUTTONS: &str = "_alert_button_list";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Ok,
    Cancel,
}

pub fn answer(path: &[String]) -> Option<Answer> {
    path.iter().find_map(|part| match part.as_str() {
        OK => Some(Answer::Ok),
        CANCEL | CLOSE_BUTTON => Some(Answer::Cancel),
        _ => None,
    })
}

pub fn root(template: &Node, title: &str, summary: &str) -> Node {
    let mut root = template.clone();
    root.set_caption(title);
    if let Some(text) = root.find_tag_mut(tag::DESCRIPTION) {
        text.caption = summary.to_owned();
    }
    root
}

pub fn window(template: &Node, title: &str, summary: &str) -> Window {
    let mut window = Window::new(root(template, title, summary));
    window.arrange();
    window
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_answered_with_its_buttons_or_closing_it() {
        let answered = |name: &str| answer(&["_alert_frame", BUTTONS, name].map(String::from));
        assert_eq!([OK, CANCEL, CLOSE_BUTTON, CUSTOM].map(answered), [Some(Answer::Ok), Some(Answer::Cancel), Some(Answer::Cancel), None]);
    }

    #[test]
    fn a_question_has_its_title_and_its_summary() {
        let text = Node { tags: vec![tag::DESCRIPTION.into()], ..Node::default() };
        let asked = root(&Node { children: vec![text], ..Node::default() }, "Leave", "Are you sure?");
        assert_eq!((asked.caption.as_str(), asked.children[0].caption.as_str()), ("Leave", "Are you sure?"));
    }
}
