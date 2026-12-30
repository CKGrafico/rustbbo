use super::Window;
use crate::layout::Node;
use crate::scrollbar::{self, VEILED};
use crate::skin::Rect;

fn is_veiled(node: &Node) -> bool {
    scrollbar::is_scrollbar(node) && node.var(VEILED) == Some("true")
}

fn wanted(area: Rect, pointer: Option<(i32, i32)>) -> f32 {
    if pointer.is_some_and(|(x, y)| area.contains(x, y)) { 1.0 } else { 0.0 }
}

fn placed(node: &Node, origin: (i32, i32)) -> Rect {
    Rect::new(origin.0 + node.rect.x, origin.1 + node.rect.y, node.rect.w, node.rect.h)
}

fn is_settled(node: &Node, origin: (i32, i32), pointer: Option<(i32, i32)>) -> bool {
    let area = placed(node, origin);
    node.children
        .iter()
        .all(|child| if is_veiled(child) { child.blend == wanted(area, pointer) } else { is_settled(child, (area.x, area.y), pointer) })
}

fn blend(node: &mut Node, shown: f32) {
    node.blend = shown;
    node.children.iter_mut().for_each(|child| blend(child, shown));
}

fn settle(node: &mut Node, origin: (i32, i32), pointer: Option<(i32, i32)>) {
    let area = placed(node, origin);
    for child in &mut node.children {
        if is_veiled(child) { blend(child, wanted(area, pointer)) } else { settle(child, (area.x, area.y), pointer) }
    }
}

impl Window {
    pub(super) fn lift_veils(&mut self, pointer: Option<(i32, i32)>) {
        if self.lift.is_none() && !is_settled(&self.root, self.origin, pointer) {
            settle(&mut self.root, self.origin, pointer);
            self.relit = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::Frame;

    #[test]
    fn a_veiled_bar_is_seen_only_while_the_pointer_is_over_what_it_moves() {
        let bar = |veiled: &str| Node {
            kind: "scrollbar_vertical".into(),
            rect: Rect::new(90, 0, 10, 50),
            vars: std::iter::once((VEILED.into(), veiled.into())).collect(),
            children: vec![Node::default()],
            ..Node::default()
        };
        let holder = |y, veiled| Node { rect: Rect::new(0, y, 100, 50), children: vec![bar(veiled)], ..Node::default() };
        let root = Node { rect: Rect::new(0, 0, 100, 100), children: vec![holder(0, "true"), holder(50, "false")], ..Node::default() };
        let mut window = Window::new(root);
        let mut frame = Frame::default();
        let mut seen = |mouse| {
            frame.begin();
            frame.mouse = mouse;
            window.pointer(&mut frame);
            window.claim(&mut frame, 0..0);
            frame.end();
            [0, 1].map(|at| (window.root.children[at].children[0].blend, window.root.children[at].children[0].children[0].blend))
        };
        assert_eq!(seen((10, 80)), [(0.0, 0.0), (1.0, 1.0)]);
        assert_eq!(seen((10, 20)), [(1.0, 1.0); 2]);
        assert_eq!(seen((10, 500)), [(0.0, 0.0), (1.0, 1.0)]);
    }
}
