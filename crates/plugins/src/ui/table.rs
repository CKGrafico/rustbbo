use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::{Change, Kind, Ui, Widget};
use crate::color::Color;

/// The head of a column.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnLook {
    pub title: String,
    /// Whether it is against the right side, as numbers are.
    pub is_right: bool,
}

/// What is read in a cell.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellLook {
    pub text: String,
    pub color: Option<Color>,
}

/// Which column gives the rows their order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sorted {
    pub column: u32,
    pub is_descending: bool,
}

/// What a table shows. A touch picks one of its heads or, counting after them, one of its rows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableLook {
    pub columns: Vec<ColumnLook>,
    pub rows: Vec<Vec<CellLook>>,
    pub sorted: Option<Sorted>,
    /// How high its rows are together, when they scroll.
    pub height: Option<u32>,
    pub is_clickable: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Order {
    Number(f64),
    Text(String),
}

impl Order {
    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(one), Self::Number(other)) => one.total_cmp(other),
            (Self::Text(one), Self::Text(other)) => one.cmp(other),
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
        }
    }
}

/// What a column says of a row: a text or a number. A number goes on the right, and the rows are put in order by it.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    look: CellLook,
    order: Order,
}

impl Cell {
    /// With this colour: `Cell::from(sale.change).color(Color::RED)`.
    pub fn color(mut self, color: Color) -> Self {
        self.look.color = Some(color);
        self
    }

    /// Reads as this text and keeps its place in the order: `Cell::from(3).reads("+3")`.
    pub fn reads(mut self, text: impl ToString) -> Self {
        self.look.text = text.to_string();
        self
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        let order = Order::Text(text.to_lowercase());
        Self { look: CellLook { text, color: None }, order }
    }
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl From<&String> for Cell {
    fn from(text: &String) -> Self {
        text.clone().into()
    }
}

macro_rules! numbers {
    ($($number:ty),*) => {
        $(impl From<$number> for Cell {
            fn from(number: $number) -> Self {
                Self { look: CellLook { text: number.to_string(), color: None }, order: Order::Number(number as f64) }
            }
        })*
    };
}

numbers!(u8, u16, u32, u64, usize, i32, i64, f32, f64);

/// The columns of a table: `table.column("Price", |sale| sale.price)`.
#[derive(Debug)]
pub struct Table<'t, T> {
    rows: &'t [T],
    columns: Vec<ColumnLook>,
    cells: Vec<Vec<Cell>>,
}

impl<'t, T> Table<'t, T> {
    /// Adds a column with this title, and says what it has for each row: a text, a number or a `Cell`. The player clicks the title
    /// to put the rows in order.
    pub fn column<C: Into<Cell>>(&mut self, title: impl ToString, cell: impl Fn(&'t T) -> C) {
        let cells: Vec<Cell> = self.rows.iter().map(|row| cell(row).into()).collect();
        let is_right = !cells.is_empty() && cells.iter().all(|cell| matches!(cell.order, Order::Number(_)));
        self.columns.push(ColumnLook { title: title.to_string(), is_right });
        for (line, cell) in self.cells.iter_mut().zip(cells) {
            line.push(cell);
        }
    }
}

/// A table that has just been drawn.
#[derive(Debug)]
pub struct Tabled<'u> {
    widget: &'u mut Widget,
    clicked: Option<usize>,
}

impl Tabled<'_> {
    /// Its rows take this height together and scroll under the titles.
    pub fn height(self, pixels: u32) -> Self {
        if let Kind::Table(look) = &mut self.widget.kind {
            look.height = Some(pixels);
        }
        self
    }

    /// The place, in the list you gave, of the row the player has just clicked: `if let Some(at) = ui.table(…).clicked() { … }`.
    pub fn clicked(self) -> Option<usize> {
        if let Kind::Table(look) = &mut self.widget.kind {
            look.is_clickable = true;
        }
        self.clicked
    }
}

fn turned(sorted: Option<Sorted>, column: u32) -> Sorted {
    let is_same = sorted.filter(|sorted| sorted.column == column);
    Sorted { column, is_descending: is_same.is_some_and(|sorted| !sorted.is_descending) }
}

impl Ui<'_> {
    /// A table with a row for each thing, that the player puts in order by any column:
    /// `ui.table(&self.sales, |table| { table.column("Furni", |sale| &sale.name); table.column("Price", |sale| sale.price); })`.
    pub fn table<'t, T>(&mut self, rows: &'t [T], columns: impl FnOnce(&mut Table<'t, T>)) -> Tabled<'_> {
        let (id, change) = self.touched();
        let mut table = Table { rows, columns: Vec::new(), cells: rows.iter().map(|_| Vec::new()).collect() };
        columns(&mut table);
        let Table { columns, cells, .. } = table;
        let mut sorted = self.memory.sorted.get(&id).copied();
        let picked = if let Some(Change::Picked(index)) = change { Some(index) } else { None };
        let row = picked.and_then(|index| (index as usize).checked_sub(columns.len()));
        if let Some(column) = picked.filter(|_| row.is_none()) {
            self.memory.sorted.insert(id, turned(sorted, column));
            sorted = self.memory.sorted.get(&id).copied();
        }
        let mut lines: Vec<(usize, Vec<Cell>)> = cells.into_iter().enumerate().collect();
        if let Some(Sorted { column, is_descending }) = sorted.filter(|sorted| (sorted.column as usize) < columns.len()) {
            let at = column as usize;
            lines.sort_by(|(_, one), (_, other)| {
                let order = one[at].order.compare(&other[at].order);
                if is_descending { order.reverse() } else { order }
            });
        }
        let clicked = row.and_then(|row| lines.get(row)).map(|(place, _)| *place);
        let rows = lines.into_iter().map(|(_, line)| line.into_iter().map(|cell| cell.look).collect()).collect();
        let look = TableLook { columns, rows, sorted, height: None, is_clickable: false };
        let widget = self.put::<()>(id, Kind::Table(look), false).widget;
        Tabled { widget, clicked }
    }
}
