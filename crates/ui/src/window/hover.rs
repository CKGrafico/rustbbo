use super::{KEEP_STATE, Window, hit};
use crate::desktop::Frame;
use crate::layout::Node;
use crate::skin::{Rect, State};
use crate::window::tree::Print;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shown {
    at: Option<(i32, i32)>,
    print: Print,
}

fn keeps_its_state(node: &Node) -> bool {
    matches!(node.state, State::Disabled | State::Selected) || node.has_tag(KEEP_STATE)
}

fn below(over: Option<&[usize]>, index: usize) -> Option<&[usize]> {
    over?.split_first().filter(|(first, _)| **first == index).map(|(_, rest)| rest)
}

fn wanted(node: &Node, over: Option<&[usize]>) -> State {
    match (node.state, over) {
        (State::Default | State::Hovering, Some([])) => State::Hovering,
        (State::Default | State::Hovering, _) => State::Default,
        (other, _) => other,
    }
}

fn is_shown(node: &Node, over: Option<&[usize]>) -> bool {
    keeps_its_state(node)
        || (node.state == wanted(node, over) && node.children.iter().enumerate().all(|(index, child)| is_shown(child, below(over, index))))
}

fn show(node: &mut Node, over: Option<&[usize]>) {
    if keeps_its_state(node) {
        return;
    }
    node.state = wanted(node, over);
    for (index, child) in node.children.iter_mut().enumerate() {
        show(child, below(over, index));
    }
}

impl Window {
    pub(super) fn track_hover(&mut self, frame: &Frame) {
        let (x, y) = frame.mouse;
        self.light((self.travel.is_none() && frame.receives(self.id, x, y)).then_some((x, y)));
    }

    pub fn light_in(&mut self, area: Rect, frame: &Frame) {
        let (x, y) = frame.mouse;
        self.light(frame.receives_in(area, x, y).then_some((x, y)));
    }

    fn light(&mut self, pointer: Option<(i32, i32)>) {
        let at = pointer.map(|(x, y)| (x - self.origin.0, y - self.origin.1));
        if self.shown == Some(Shown { at, print: self.root.print() }) {
            return;
        }
        let mut path = std::mem::take(&mut self.scratch);
        path.clear();
        let is_over = pointer.is_some_and(|point| hit::under_into(&self.root, self.origin, self.within(point), &mut path));
        let over = is_over.then_some(path.as_slice());
        if !is_shown(&self.root, over) {
            show(&mut self.root, over);
            self.relit = true;
        }
        self.scratch = path;
        self.lift_veils(pointer.map(|point| self.within(point)));
        self.shown = Some(Shown { at, print: self.root.print() });
    }

    pub fn take_relit(&mut self) -> bool {
        std::mem::take(&mut self.relit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::Pointer;
    use crate::layout::Layout;

    const ROWS: &str = r#"<layout><window><container x="0" y="0" width="100" height="60" params="0" style="0" name="rows"><children>
        <button x="0" y="0" width="100" height="20" params="1" style="0" name="row"/>
        <button x="0" y="20" width="100" height="20" params="1" style="0" name="row"/>
        <button x="0" y="40" width="100" height="20" params="1" style="0" name="row"/>
        </children></container></window></layout>"#;

    fn window() -> Window {
        Window::new(Layout::parse(ROWS, |_| None).unwrap().root)
    }

    fn drawn(window: &mut Window, frame: &mut Frame, mouse: (i32, i32)) -> [State; 3] {
        frame.begin();
        frame.mouse = mouse;
        window.pointer(frame);
        window.claim(frame, 0..0);
        frame.end();
        [0, 1, 2].map(|row| window.root.children[row].state)
    }

    #[test]
    fn only_the_element_under_the_pointer_is_lit() {
        let (mut window, mut frame) = (window(), Frame::default());
        let (lit, out) = (State::Hovering, State::Default);
        assert_eq!(drawn(&mut window, &mut frame, (10, 30)), [out, lit, out], "its brothers have the same name");
        assert_eq!(drawn(&mut window, &mut frame, (10, 50)), [out, out, lit]);
        assert_eq!(drawn(&mut window, &mut frame, (10, 90)), [out; 3]);
    }

    #[test]
    fn what_changes_under_a_still_pointer_is_lit_too() {
        let (mut window, mut frame) = (window(), Frame::default());
        let (lit, out) = (State::Hovering, State::Default);
        drawn(&mut window, &mut frame, (10, 30));
        window.replace_root(Layout::parse(ROWS, |_| None).unwrap().root);
        assert_eq!(drawn(&mut window, &mut frame, (10, 30)), [out, lit, out], "its content was built again");
        window.root.children.swap(0, 1);
        for (row, y) in [(0, 0), (1, 20)] {
            window.root.children[row].rect.y = y;
        }
        assert_eq!(drawn(&mut window, &mut frame, (10, 30)), [out, lit, out], "its rows changed places");
        window.origin = (0, 20);
        assert_eq!(drawn(&mut window, &mut frame, (10, 30)), [lit, out, out], "the window moved");
    }

    #[test]
    fn the_states_that_others_give_stay() {
        let (mut window, mut frame) = (window(), Frame::default());
        window.root.children[0].state = State::Pressed;
        window.root.children[1].state = State::Disabled;
        window.root.children[2].state = State::Selected;
        for y in [10, 30, 50] {
            assert_eq!(drawn(&mut window, &mut frame, (10, y)), [State::Pressed, State::Disabled, State::Selected]);
        }
        window.root.children[1].state = State::Hovering;
        window.root.children[1].tags.push(KEEP_STATE.into());
        assert_eq!(drawn(&mut window, &mut frame, (10, 90))[1], State::Hovering);
    }

    #[test]
    fn a_window_that_only_takes_an_area_is_lit_in_it_while_nothing_covers_it() {
        let (mut window, mut frame) = (window(), Frame::default());
        let area = Rect::new(0, 0, 100, 40);
        let mut lit = |mouse: (i32, i32), above: Option<Rect>| {
            for _ in 0..2 {
                frame.begin();
                frame.mouse = mouse;
                window.light_in(area, &frame);
                frame.claim_rect(area, Pointer::Arrow);
                above.into_iter().for_each(|above| frame.claim_rect(above, Pointer::Arrow));
                frame.end();
            }
            window.root.children.iter().position(|row| row.state == State::Hovering)
        };
        assert_eq!((lit((10, 30), None), lit((10, 50), None)), (Some(1), None), "the last row is out of the area");
        assert_eq!(lit((10, 30), Some(Rect::new(0, 20, 50, 20))), None);
    }

    #[test]
    fn a_covered_window_is_not_lit() {
        let (mut below, mut above, mut frame) = (window(), window(), Frame::default());
        for _ in 0..2 {
            frame.begin();
            frame.mouse = (10, 30);
            for window in [&mut below, &mut above] {
                window.pointer(&mut frame);
                window.claim(&mut frame, 0..0);
            }
            frame.end();
        }
        assert_eq!((below.root.children[1].state, above.root.children[1].state), (State::Default, State::Hovering));
    }
}
