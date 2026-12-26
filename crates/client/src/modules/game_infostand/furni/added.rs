use ui::layout::Node;
use ui::skin::Rect;
use ui::window::Window;

use super::{ELEMENTS, FurniStand, SPACERS};

const ROOM: &str = "added_room";
const SPACER: &str = "added_spacer";

pub(super) fn add_to(window: &mut Window) {
    let Some(list) = window.node_mut(ELEMENTS) else { return };
    let Some(spacer) = list.children.iter().find(|node| SPACERS.contains(&&*node.name)) else { return };
    let spacer = Node { name: SPACER.into(), visible: false, ..spacer.clone() };
    let room = Node { name: ROOM.into(), background: false, color: None, ..spacer.clone() };
    list.children.extend([spacer, room]);
}

pub(super) fn follow(window: &mut Window, height: i32) {
    let Some(room) = window.node_mut(ROOM) else { return };
    let shown = if room.visible { room.rect.h } else { 0 };
    if shown == height {
        return;
    }
    (room.visible, room.rect.h) = (height > 0, height);
    window.show(SPACER, height > 0);
    window.arrange();
    FurniStand::fit(window);
    window.arrange();
}

pub(super) fn given(window: &Window) -> Option<Rect> {
    window.root.find(ROOM).filter(|room| room.visible)?;
    window.rect_of(ROOM)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand() -> Window {
        let spacer = Node { name: SPACERS[0].into(), rect: Rect::new(0, 0, 170, 1), background: true, ..Node::default() };
        let list = Node {
            kind: "itemlist_vertical".into(),
            name: ELEMENTS.into(),
            rect: Rect::new(10, 10, 170, 1),
            children: vec![spacer],
            ..Node::default()
        };
        Window::new(Node { rect: Rect::new(0, 0, 190, 40), children: vec![list], ..Node::default() })
    }

    #[test]
    fn the_room_appears_and_goes_with_what_is_put_in_it() {
        let mut window = stand();
        add_to(&mut window);
        assert_eq!(given(&window), None);
        follow(&mut window, 60);
        assert_eq!(given(&window).map(|room| (room.w, room.h)), Some((170, 60)));
        assert!(window.root.find(SPACER).is_some_and(|spacer| spacer.visible));
        follow(&mut window, 0);
        assert_eq!(given(&window), None);
    }
}
