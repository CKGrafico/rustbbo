use plugins::ui::{Change, Touch};
use ui::layout::Node;

use super::super::names::Name;
use super::{Board, Outcome, Places};

const HELD_EDGE: u32 = 0xFF52_B6E2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Line {
    top: i32,
    height: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorting {
    id: u32,
    from: usize,
    pressed: i32,
    lines: Vec<Line>,
    is_left: bool,
}

fn index_of(row: &Node) -> Option<usize> {
    if let Some(Name::Sorted(_, index)) = Name::parse(&row.name) { usize::try_from(index).ok() } else { None }
}

impl Sorting {
    fn dragged_to(&self, pointer: i32) -> i32 {
        let (first, last) = (self.lines[0].top, self.lines[self.lines.len() - 1]);
        let own = self.lines[self.from];
        (own.top + pointer - self.pressed).clamp(first, last.top + last.height - own.height)
    }

    fn place(&self, pointer: i32) -> usize {
        let own = self.lines[self.from];
        let (top, bottom) = (self.dragged_to(pointer), self.dragged_to(pointer) + own.height);
        let middle = |line: &Line| line.top + line.height / 2;
        let above = self.lines[..self.from].iter().filter(|line| middle(line) < top).count();
        let below = self.lines[self.from + 1..].iter().filter(|line| middle(line) < bottom).count();
        above + below
    }

    fn tops(&self, pointer: i32) -> Vec<i32> {
        let (to, own) = (self.place(pointer), self.lines[self.from]);
        let gap = self.lines.get(1).map_or(0, |second| second.top - self.lines[0].top - self.lines[0].height);
        let by = own.height + gap;
        let shifted = self.lines.iter().enumerate().map(|(index, line)| match index {
            _ if index == self.from => self.dragged_to(pointer),
            _ if index > self.from && index <= to => line.top - by,
            _ if index < self.from && index >= to => line.top + by,
            _ => line.top,
        });
        shifted.collect()
    }
}

impl Board {
    pub fn is_sorting(&self) -> bool {
        self.sorting.is_some()
    }

    pub(super) fn hold_row(&mut self, places: &dyn Places, (id, row): (u32, u32), y: i32) {
        let Some(list) = places.node_of(&Name::Rows(id).to_string()).filter(|_| self.find(id).is_some_and(|widget| widget.is_enabled))
        else {
            return;
        };
        let lines: Vec<Line> = list.children.iter().map(|line| Line { top: line.rect.y, height: line.rect.h }).collect();
        let from = row as usize;
        self.sorting = (from < lines.len()).then_some(Sorting { id, from, pressed: y, lines, is_left: false });
    }

    pub(super) fn leave_row(&mut self, y: i32) -> Option<Outcome> {
        let sorting = self.sorting.as_mut()?;
        sorting.is_left = true;
        let to = sorting.place(y);
        let change = Change::Moved { from: sorting.from as u32, to: to as u32 };
        (to != sorting.from).then_some(Outcome::Touched(Touch { id: sorting.id, change }))
    }

    pub(super) fn forget_rows(&mut self) {
        let count = |id| self.find(id).map_or(0, |widget| widget.kind.inside().len());
        if self.sorting.as_ref().is_some_and(|sorting| sorting.is_left || count(sorting.id) != sorting.lines.len()) {
            self.sorting = None;
        }
    }

    pub fn place_rows(&mut self, root: &mut Node, pointer: i32) {
        let Some(sorting) = &self.sorting else { return };
        let Some(list) = root.find_mut(&Name::Rows(sorting.id).to_string()) else { return };
        let tops = if sorting.is_left { sorting.lines.iter().map(|line| line.top).collect() } else { sorting.tops(pointer) };
        for row in &mut list.children {
            let Some((index, &top)) = index_of(row).and_then(|index| Some((index, tops.get(index)?))) else { continue };
            row.rect.y = top;
            if let Some(rim) = row.children.first_mut().filter(|_| !sorting.is_left && index == sorting.from) {
                rim.color = Some(HELD_EDGE);
            }
        }
        if sorting.is_left {
            list.children.sort_by_key(index_of);
            self.sorting = None;
        } else {
            list.children.sort_by_key(|row| (index_of(row) == Some(sorting.from), index_of(row)));
        }
    }
}

#[cfg(test)]
mod tests {
    use plugins::ui::{Kind, Widget};
    use ui::skin::Rect;

    use super::*;

    const STEPS: u32 = 4;

    fn root() -> Node {
        let row = |(index, top, height)| Node {
            name: Name::Sorted(STEPS, index).to_string().into(),
            rect: Rect::new(0, top, 100, height),
            ..Node::default()
        };
        let rows = [(0, 0, 20), (1, 24, 40), (2, 68, 20)].map(row).into();
        let list = Node { name: Name::Rows(STEPS).to_string().into(), children: rows, ..Node::default() };
        Node { children: vec![list], ..Node::default() }
    }

    struct Seen(Node);

    impl Places for Seen {
        fn rect_of(&self, _: &str) -> Option<Rect> {
            None
        }

        fn node_of(&self, name: &str) -> Option<&Node> {
            self.0.find(name)
        }
    }

    fn holding(row: u32) -> Board {
        let rows = (10..13).map(|id| Widget::new(id, Kind::Row(Vec::new()))).collect();
        let mut board = Board { widgets: vec![Widget::new(STEPS, Kind::Sortable(rows))], ..Board::new() };
        board.hold_row(&Seen(root()), (STEPS, row), 100);
        board
    }

    fn places(root: &Node) -> Vec<(usize, i32)> {
        root.children[0].children.iter().filter_map(|row| Some((index_of(row)?, row.rect.y))).collect()
    }

    fn moved(board: &mut Board, y: i32) -> Option<(u32, u32)> {
        match board.leave_row(y) {
            Some(Outcome::Touched(Touch { id: STEPS, change: Change::Moved { from, to } })) => Some((from, to)),
            _ => None,
        }
    }

    #[test]
    fn the_others_make_room_for_the_row_that_is_dragged_and_it_goes_in_front() {
        let (mut board, mut root) = (holding(0), root());
        board.place_rows(&mut root, 135);
        assert_eq!(places(&root), [(1, 0), (2, 68), (0, 35)]);
        board.place_rows(&mut root, 900);
        assert_eq!(places(&root), [(1, 0), (2, 44), (0, 68)], "it does not leave its list");
        assert_eq!(moved(&mut board, 900), Some((0, 2)));
    }

    #[test]
    fn a_row_goes_up_and_one_that_is_left_where_it_was_changes_nothing() {
        assert_eq!(moved(&mut holding(2), 40), Some((2, 0)));
        let (mut board, mut root) = (holding(1), root());
        board.place_rows(&mut root, 103);
        assert_eq!(places(&root), [(0, 0), (2, 68), (1, 27)]);
        assert_eq!(moved(&mut board, 103), None);
        board.place_rows(&mut root, 103);
        assert_eq!((places(&root), board.is_sorting()), (vec![(0, 0), (1, 24), (2, 68)], false));
    }

    #[test]
    fn a_list_that_changes_while_a_row_is_dragged_lets_it_go() {
        let mut board = holding(0);
        board.forget_rows();
        assert!(board.is_sorting());
        board.widgets = vec![Widget::new(STEPS, Kind::Sortable(Vec::new()))];
        board.forget_rows();
        assert!(!board.is_sorting());
    }
}
