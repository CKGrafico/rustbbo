use super::{Context, Window, press};
use crate::layout::Node;
use crate::param::BOUND_TO_PARENT;
use crate::scrollbar;
use crate::target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moving {
    target: Vec<usize>,
    grab: (i32, i32),
}

impl Moving {
    pub(super) fn is_of_the_window(&self) -> bool {
        self.target.is_empty()
    }
}

fn slides_inside(root: &Node, pressed: &[usize], target: &[usize]) -> bool {
    !target.is_empty() && target == pressed && scrollbar::at_path(root, target).params & BOUND_TO_PARENT != 0
}

impl Window {
    pub(super) fn begin_move(&self, pressed: &[usize], mouse: (i32, i32)) -> Option<Moving> {
        if self.anchored {
            return None;
        }
        let target = target::drag_target(&self.root, pressed).filter(|at| !slides_inside(&self.root, pressed, at))?;
        let target = if self.context == Context::Modal { target } else { Vec::new() };
        let at = press::rect_at(&self.root, self.origin, &target)?;
        Some(Moving { target, grab: (mouse.0 - at.x, mouse.1 - at.y) })
    }

    pub(super) fn follow(&mut self, moving: &Moving, mouse: (i32, i32)) {
        let to = (mouse.0 - moving.grab.0, mouse.1 - moving.grab.1);
        let Some((&last, holder)) = moving.target.split_last() else {
            let origin = (to.0 - self.root.rect.x, to.1 - self.root.rect.y);
            self.moved = (self.moved.0 + origin.0 - self.origin.0, self.moved.1 + origin.1 - self.origin.1);
            self.origin = origin;
            return;
        };
        let Some(area) = press::rect_at(&self.root, self.origin, holder) else { return };
        let Some(rect) = scrollbar::at_path(&self.root, holder).children.get(last).map(|part| part.rect) else { return };
        let x = (to.0 - area.x).min(area.w - rect.w).max(0);
        let y = (to.1 - area.y).min(area.h - rect.h).max(0);
        if (x, y) != (rect.x, rect.y) {
            let part = scrollbar::at_path_mut(&mut self.root, &moving.target);
            (part.rect.x, part.rect.y) = (x, y);
        }
    }

    pub fn is_moving(&self) -> bool {
        self.moving.is_some()
    }

    pub fn take_move(&mut self) -> Option<(i32, i32)> {
        Some(std::mem::take(&mut self.moved)).filter(|&by| by != (0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::Frame;
    use crate::layout::{Layout, Node};
    use crate::skin::Rect;

    const FRAME: &str = r#"<layout><window><frame x="10" y="10" width="100" height="80" params="32769" style="0" name="frame"><children>
        <header x="0" y="0" width="100" height="20" params="257" style="0" name="titlebar"/>
        <button x="10" y="40" width="40" height="20" params="1" style="0" name="ok"/>
        </children></frame></window></layout>"#;

    fn frame_node() -> Node {
        Layout::parse(FRAME, |_| None).unwrap().root
    }

    fn pressed_at(point: (i32, i32)) -> Frame {
        let mut frame = Frame::default();
        (frame.down, frame.pressed, frame.mouse) = (true, Some(point), point);
        frame
    }

    fn drag(window: &mut Window, from: (i32, i32), path: &[(i32, i32)]) {
        let mut frame = pressed_at(from);
        window.pointer(&mut frame);
        frame.pressed = None;
        for &mouse in path {
            frame.mouse = mouse;
            window.pointer(&mut frame);
        }
        frame.down = false;
        frame.mouse = (500, 500);
        window.pointer(&mut frame);
    }

    #[test]
    fn a_window_follows_the_pointer_by_its_title_until_it_is_released() {
        let mut window = Window::new(frame_node());
        drag(&mut window, (20, 15), &[(50, 25), (70, 45)]);
        assert_eq!((window.bounds().x, window.bounds().y, window.is_moving()), (60, 40, false));
        assert_eq!((window.take_move(), window.take_move()), (Some((50, 30)), None));
        drag(&mut window, (75, 85), &[(200, 200)]);
        assert_eq!((window.bounds().x, window.bounds().y), (60, 40), "a button does not drag");
    }

    #[test]
    fn the_handle_of_a_slider_leaves_its_window_where_it_is() {
        let slider = r#"<layout><window><container x="0" y="50" width="100" height="20" params="1" style="0" name="slider"><children>
            <container_button x="0" y="0" width="20" height="20" params="33073" style="0" name="slider_button"/>
            </children></container></window></layout>"#;
        let mut frame = frame_node();
        frame.children.push(Layout::parse(slider, |_| None).unwrap().root);
        let mut window = Window::new(frame.clone());
        drag(&mut window, (15, 65), &[(60, 75)]);
        assert_eq!((window.origin, window.take_move()), ((0, 0), None));
        drag(&mut window, (20, 15), &[(50, 25)]);
        assert_eq!(window.origin, (30, 10), "its title still drags it");
        let backdrop = Node { rect: Rect::new(0, 0, 300, 200), children: vec![frame], ..Node::default() };
        let mut modal = Window::new(backdrop).in_context(Context::Modal);
        drag(&mut modal, (15, 65), &[(60, 75)]);
        assert_eq!((modal.root.children[0].rect.x, modal.root.children[0].rect.y), (10, 10));
    }

    #[test]
    fn a_window_held_at_the_edge_comes_back_with_the_pointer() {
        let mut window = Window::new(frame_node());
        let mut frame = pressed_at((20, 15));
        for (mouse, x) in [((20, 15), 10), ((500, 15), 200), ((60, 15), 50)] {
            frame.mouse = mouse;
            window.pointer(&mut frame);
            window.keep_inside((300, 200));
            frame.pressed = None;
            assert_eq!(window.bounds().x, x);
        }
    }

    #[test]
    fn an_anchored_window_stays_and_a_modal_one_moves_over_its_backdrop() {
        let mut anchored = Window::new(frame_node());
        anchored.anchored = true;
        drag(&mut anchored, (20, 15), &[(50, 25)]);
        assert_eq!(anchored.origin, (0, 0));
        let backdrop = Node { rect: Rect::new(0, 0, 300, 200), children: vec![frame_node()], ..Node::default() };
        let mut modal = Window::new(backdrop).in_context(Context::Modal);
        drag(&mut modal, (20, 15), &[(50, 25)]);
        assert_eq!((modal.origin, modal.root.children[0].rect.x, modal.root.children[0].rect.y), ((0, 0), 40, 20));
        drag(&mut modal, (50, 25), &[(900, 900)]);
        assert_eq!((modal.root.children[0].rect.x, modal.root.children[0].rect.y), (200, 120), "it is kept over the backdrop");
    }
}
