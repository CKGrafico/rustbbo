use markup::html::Element;
use plugins::ui::{CellLook, ColumnLook, TableLook};

use super::elements::{element, named, wide};
use super::measures::Measures;
use super::names::Name;
use super::notes::{Points, triangle};
use super::shares::{Asked, shares};
use super::style::LIST_BAR;

const EDGES: i32 = 2;
const CELL_PADDING: i32 = 16;
const LEAST_CELL: i32 = 34;
const TRIANGLE: i32 = 12;
const SLACK: i32 = 6;
const LINE: i32 = 22;

fn side(is_right: bool) -> &'static str {
    if is_right { "right" } else { "left" }
}

impl Measures<'_> {
    fn columns_of(&mut self, look: &TableLook, width: i32) -> Vec<i32> {
        let asked: Vec<Asked> = look
            .columns
            .iter()
            .enumerate()
            .map(|(at, column)| {
                let title = self.width_of(&column.title, "12", true) + TRIANGLE;
                let cells = look.rows.iter().filter_map(|row| row.get(at)).map(|cell| self.width_of(&cell.text, "12", false)).max();
                let wanted = cells.unwrap_or_default().max(title) + CELL_PADDING + SLACK;
                Asked { least: LEAST_CELL, wanted: Some(wanted), can_grow: !column.is_right }
            })
            .collect();
        let first_grows = asked.iter().position(|asked| asked.can_grow).unwrap_or_default();
        let mut rooms = shares(&asked.iter().map(|asked| Asked { can_grow: false, ..*asked }).collect::<Vec<_>>(), width);
        let spare = width - rooms.iter().sum::<i32>();
        if let Some(room) = rooms.get_mut(first_grows) {
            *room += spare;
        }
        rooms
    }

    fn head_cell(&self, id: u32, index: u32, column: &ColumnLook, (sorted, room): (Option<bool>, i32)) -> Element {
        let said = room - CELL_PADDING - if sorted.is_some() { TRIANGLE } else { 0 };
        let words = element("span", "words cell-words skin-3 weight-bold").with("params", "").with("overflow_replace", "...");
        let words = words.with("auto_size", side(column.is_right)).with("style", format!("width: {said}px")).saying(&*column.title);
        let region = named(element("ui-region", self.lit()), Name::Option(id, index));
        let mark = sorted.map(|is_descending| triangle(if is_descending { Points::Down } else { Points::Up }));
        let inside =
            wide(element("div", "table-cell table-head"), room).with("tags", "#bg").holding([Some(words), mark].into_iter().flatten());
        wide(region, room).holding([inside])
    }

    fn cell(&self, cell: &CellLook, column: &ColumnLook, room: i32) -> Element {
        let color = cell.color.map(|color| format!("; color: #{:06x}", color.number())).unwrap_or_default();
        let words = element("span", "words cell-words skin-3").with("params", "").with("overflow_replace", "...");
        let words = words.with("auto_size", side(column.is_right)).with("style", format!("width: {}px{color}", room - CELL_PADDING));
        wide(element("div", "table-cell"), room).holding([words.saying(&*cell.text)])
    }

    pub(super) fn table(&mut self, id: u32, look: &TableLook, width: i32) -> Element {
        let inner = width - EDGES;
        let is_scrolled = look.height.is_some_and(|height| height < look.rows.len() as u32 * LINE as u32);
        let room = if is_scrolled { inner - LIST_BAR } else { inner };
        let rooms = self.columns_of(look, room);
        let heads = (0..).zip(&look.columns).zip(&rooms).map(|((index, column), &room)| {
            let sorted = look.sorted.filter(|sorted| sorted.column == index).map(|sorted| sorted.is_descending);
            self.head_cell(id, index, column, (sorted, room))
        });
        let head = wide(element("div", "table-line table-head"), inner).holding(heads);
        let first = look.columns.len() as u32;
        let lines: Vec<Element> = (first..)
            .zip(&look.rows)
            .map(|(index, row)| {
                let cells = row.iter().zip(&look.columns).zip(&rooms).map(|((cell, column), &room)| self.cell(cell, column, room));
                let class = if (index - first).is_multiple_of(2) { "table-line" } else { "table-line table-other" };
                let line = wide(element("div", class), room).with("tags", "#bg").holding(cells);
                if look.is_clickable {
                    let region = element("ui-region", self.lit());
                    wide(named(region, Name::Option(id, index)), room).holding([line])
                } else {
                    line
                }
            })
            .collect();
        let lines = match look.height.filter(|_| is_scrolled) {
            Some(height) => vec![self.list(Name::Rows(id).to_string(), (inner, height as i32), vec![element("div", "").holding(lines)])],
            None => lines,
        };
        wide(element("div", "table"), width).holding([head]).holding(lines)
    }
}
