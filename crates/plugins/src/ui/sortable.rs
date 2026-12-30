use super::{Change, Kind, Response, Ui};

impl Ui<'_> {
    /// Draws a list whose rows the player puts in another order by dragging them, and changes the order of yours:
    /// `ui.sortable(&mut self.steps, |ui, step| { ui.text(&step.name); })`. What the closure draws goes side by side, as in a row.
    /// It says `.changed()` when the order is another.
    pub fn sortable<T>(&mut self, things: &mut Vec<T>, mut row: impl FnMut(&mut Self, &mut T)) -> Response<'_> {
        let (id, change) = self.touched();
        let is_moved = match change {
            Some(Change::Moved { from, to }) => moved(things, from as usize, to as usize),
            _ => false,
        };
        let rows = self.scoped(id, |ui| {
            ui.inside(|ui| {
                for (index, thing) in things.iter_mut().enumerate() {
                    ui.id(index, |ui| _ = ui.row(|ui| row(ui, thing)));
                }
            })
        });
        self.put(id, Kind::Sortable(rows), is_moved)
    }
}

fn moved<T>(things: &mut Vec<T>, from: usize, to: usize) -> bool {
    if from == to || from.max(to) >= things.len() {
        return false;
    }
    let thing = things.remove(from);
    things.insert(to, thing);
    true
}
