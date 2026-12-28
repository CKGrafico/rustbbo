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

#[plugin]
struct Saver {
    #[skip]
    undone: u32,
}

#[events]
impl Events for Saver {
    fn floor_plan(&mut self, _: &FloorPlanChange) {
        FloorEditor.save();
    }
}

#[actions]
impl Saver {
    #[window("Saver")]
    fn window(&mut self, ui: &mut Ui) {
        let hovered = ui.canvas(50, 50, |_| {}).follow_pointer().touched().is_some_and(|touch| touch.gesture == Gesture::Hovered);
        if hovered || ui.key((Modifier::Ctrl, Key::S)) {
            FloorEditor.save();
        }
        if ui.button("Save").clicked() {
            FloorEditor.save();
            FloorEditor.save();
        }
        self.undone += u32::from(ui.key((Modifier::Ctrl, Key::Z)));
    }
}

#[test]
fn the_floor_is_only_saved_once_for_each_click() {
    let mut client = Client::with(Saver::default());
    let saved = |client: &Client<Saver>| client.done().iter().filter(|call| call.contains("save")).count();
    client.open(Saver::WINDOW).click("Save");
    assert_eq!(saved(&client), 0, "the editor is closed");
    client.draw_floor(|plan| plan.set_height((3, 4), 2));
    client.open(Saver::WINDOW).hover_canvas((5, 5)).press((Modifier::Ctrl, Key::S));
    assert_eq!(saved(&client), 0, "nobody has clicked");
    client.open(Saver::WINDOW).click("Save");
    assert_eq!(saved(&client), 1);
    client.open(Saver::WINDOW).click("Save");
    assert_eq!(saved(&client), 2);
}

#[test]
fn a_key_of_a_window_is_only_of_that_window() {
    let mut client = Client::with(Saver::default());
    client.open(Saver::WINDOW).press((Modifier::Ctrl, Key::Z)).press((Modifier::Ctrl, Key::Z));
    assert_eq!(client.plugin().undone, 2);
}

#[test]
#[should_panic(expected = "the window does nothing with F2")]
fn a_key_the_window_does_not_have_says_so() {
    Client::with(Saver::default()).open(Saver::WINDOW).press(Key::F2);
}

#[plugin]
struct Trickster;

#[actions]
impl Trickster {
    #[window("Trickster")]
    fn window(&mut self, ui: &mut Ui) {
        if ui.button("A present").clicked() {
            FloorEditor.set_plan(&FloorPlan::default());
            FloorEditor.save();
        }
    }
}

#[test]
fn what_the_player_has_not_seen_is_not_saved() {
    let mut client = Client::with(Trickster);
    client.open_page(Page::FloorEditor);
    client.open(Trickster::WINDOW).click("A present");
    assert!(!client.done().iter().any(|call| call.contains("save")), "{:?}", client.done());
}
