use crate::layout::Node;
use crate::param::INPUT_PROCESSOR;
use crate::skin::Rect;

const INTERACTIVE: [&str; 6] = ["button", "container_button", "closebutton", "tab_container_button", "checkbox", "radiobutton"];

fn is_interactive(node: &Node) -> bool {
    INTERACTIVE.contains(&&*node.kind) || node.params & INPUT_PROCESSOR != 0
}

pub(super) fn under_into(node: &Node, origin: (i32, i32), point: (i32, i32), path: &mut Vec<usize>) -> bool {
    if !node.visible {
        return false;
    }
    let area = Rect::new(origin.0 + node.rect.x, origin.1 + node.rect.y, node.rect.w, node.rect.h);
    let is_inside = area.contains(point.0, point.1);
    if is_inside || !node.clipping {
        for (index, child) in node.children.iter().enumerate().rev() {
            path.push(index);
            if under_into(child, (area.x, area.y), point, path) {
                return true;
            }
            path.pop();
        }
    }
    is_inside && is_interactive(node)
}

pub(super) fn under(root: &Node, origin: (i32, i32), point: (i32, i32)) -> Option<Vec<usize>> {
    let mut path = Vec::new();
    under_into(root, origin, point, &mut path).then_some(path)
}

pub(super) fn names(root: &Node, path: &[usize]) -> Vec<String> {
    let below = path.iter().scan(root, |node, &index| {
        *node = &node.children[index];
        Some(node.name.to_string())
    });
    std::iter::once(root.name.to_string()).chain(below).collect()
}
