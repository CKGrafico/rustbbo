use plugins::prelude::*;
use plugins::testing::Client;

#[plugin]
struct Undo {
    #[skip]
    now: FloorPlan,
    #[skip]
    before: Vec<FloorPlan>,
    #[skip]
    after: Vec<FloorPlan>,
}

#[events]
impl Events for Undo {
    fn floor_plan(&mut self, change: &FloorPlanChange) {
        match change.why {
            FloorChange::Loaded => (self.before.clear(), self.after.clear()),
            FloorChange::Drawn => (self.before.push(self.now.clone()), self.after.clear()),
            _ => return,
        };
        self.now = change.plan.clone();
    }
}

#[actions]
impl Undo {
    #[key(Modifier::Ctrl, Key::Z)]
    fn undo(&mut self) {
        if let Some(plan) = self.before.pop() {
            self.after.push(std::mem::replace(&mut self.now, plan));
            FloorEditor.set_plan(&self.now);
        }
    }

    #[key(Modifier::Ctrl, Key::Y)]
    fn redo(&mut self) {
        if let Some(plan) = self.after.pop() {
            self.before.push(std::mem::replace(&mut self.now, plan));
            FloorEditor.set_plan(&self.now);
        }
    }

    #[command("larger")]
    fn larger(&mut self) {
        Page::FloorEditor.resize(1200, 800);
    }

    #[panel(Page::FloorEditor, "Measures")]
    fn measures(&mut self, ui: &mut Ui) {
        let height = FloorEditor.plan().and_then(|plan| plan.height((3, 4)));
        ui.text(format!("Height: {}", height.unwrap_or(0)));
        ui.text(format!("Width: {}", Page::FloorEditor.size().map_or(0, |(width, _)| width)));
    }
}

#[test]
fn a_stroke_is_undone_and_done_again() {
    let mut client = Client::with(Undo::default());
    client.draw_floor(|plan| plan.set_height((3, 4), 2));
    client.draw_floor(|plan| plan.set_height((3, 4), 5));
    let mut after = |modifier, key, height: u32| {
        client.press_with(modifier, key);
        assert!(client.open(Undo::MEASURES).shows(&format!("Height: {height}")));
    };
    after(Modifier::Ctrl, Key::Z, 2);
    after(Modifier::Ctrl, Key::Z, 0);
    after(Modifier::Ctrl, Key::Z, 0);
    after(Modifier::Ctrl, Key::Y, 2);
    after(Modifier::Ctrl, Key::Y, 5);
}

#[test]
fn drawing_again_forgets_what_was_undone_and_opening_it_forgets_everything() {
    let mut client = Client::with(Undo::default());
    client.draw_floor(|plan| plan.set_height((3, 4), 2));
    client.press_with(Modifier::Ctrl, Key::Z);
    client.draw_floor(|plan| plan.set_height((1, 1), 1));
    assert!(client.plugin().after.is_empty());
    client.close_page(Page::FloorEditor);
    client.open_page(Page::FloorEditor);
    assert!(client.plugin().before.is_empty());
}

#[test]
fn a_window_has_a_size_only_while_it_is_open() {
    let mut client = Client::with(Undo::default());
    client.command("larger");
    client.open_page(Page::FloorEditor);
    assert!(client.open(Undo::MEASURES).shows("Width: 400"));
    client.command("larger");
    assert!(client.open(Undo::MEASURES).shows("Width: 1200"));
}

#[plugin]
struct Leveller;

#[actions]
impl Leveller {
    #[command("raise")]
    fn raise(&mut self) {
        let Some(mut plan) = FloorEditor.plan() else { return };
        let tiles: Vec<Tile> = plan.tiles().collect();
        tiles.into_iter().for_each(|tile| plan.set_height(tile, 5));
        FloorEditor.set_plan(&plan);
    }

    #[panel(Page::FloorEditor, "Taken")]
    fn taken(&mut self, ui: &mut Ui) {
        ui.text(format!("{:?}", FloorEditor.taken()));
    }

    #[panel(Page::FloorEditor, "Heights")]
    fn heights(&mut self, ui: &mut Ui) {
        let height = |tile: Tile| FloorEditor.plan().and_then(|plan| plan.height(tile));
        let taken = FloorEditor.taken().first().copied().and_then(height);
        ui.text(format!("taken {taken:?}, free {:?}", height((0, 0).into())));
    }
}

#[test]
fn the_tiles_with_furni_are_known_and_stay_as_they_are() {
    let mut client = Client::with(Leveller);
    let tile = client.room_has("throne").tile.expect("it is on the floor");
    client.open_page(Page::FloorEditor);
    assert!(client.open(Leveller::TAKEN).shows(&format!("{:?}", [tile])));
    client.command("raise");
    assert!(client.open(Leveller::HEIGHTS).shows("taken Some(0), free Some(5)"));
}
