use plugins::prelude::*;
use plugins::testing::Client;

#[derive(Debug, Clone, Copy, PartialEq, Choice)]
enum View {
    List,
    Icons,
}

struct Sale {
    name: &'static str,
    price: i32,
}

const SALES: [Sale; 3] = [Sale { name: "Throne", price: 120 }, Sale { name: "Lamp", price: 45 }, Sale { name: "Rug", price: 9 }];

#[plugin]
struct Stall {
    #[default(vec!["Greet".to_owned(), "Wait".to_owned(), "Sing".to_owned()])]
    steps: Vec<String>,
    #[default(View::List)]
    view: View,
    name: String,
    #[skip]
    used: String,
    #[skip]
    chosen: Option<usize>,
    #[skip]
    is_saving: bool,
}

#[actions]
impl Stall {
    #[command("stall")]
    #[window("Stall")]
    fn panel(&mut self, ui: &mut Ui) {
        if ui.button("Save").main().busy(self.is_saving).clicked() {
            self.is_saving = true;
        }
        for name in ["Garden", "Cafe"] {
            let mut is_used = false;
            let is_whole = ui.item(name, |ui| is_used = ui.button("Use").clicked()).detail("6 KB").clicked();
            if is_used || is_whole {
                self.used = format!("{name} {}", if is_used { "button" } else { "row" });
            }
        }
        if ui.alert(Tone::Danger, "The list could not be loaded").button("Try again").clicked() {
            self.used = "again".into();
        }
        ui.segments("View", &mut self.view);
        ui.input("Name", &mut self.name).error_if(self.name == "Cafe", "There is one with this name");
        ui.sortable(&mut self.steps, |ui, step| {
            ui.text(step).bold();
        });
        let clicked = ui
            .table(&SALES, |table| {
                table.column("Furni", |sale| sale.name);
                table.column("Price", |sale| sale.price);
            })
            .clicked();
        self.chosen = clicked.or(self.chosen);
        ui.fold("Advanced", |ui| {
            ui.text("Seldom needed");
        });
    }
}

#[test]
fn what_an_item_an_alert_and_a_busy_button_have_is_clicked_by_its_name() {
    let mut client = Client::with(Stall::default());
    client.open(Stall::PANEL).row("Cafe").click("Use");
    assert_eq!(client.plugin().used, "Cafe button");
    client.open(Stall::PANEL).click("Garden");
    assert_eq!(client.plugin().used, "Garden row");
    client.open(Stall::PANEL).click("Try again").click("Save");
    assert_eq!(client.plugin().used, "again");
    assert!(!client.open(Stall::PANEL).is_enabled("Save"));
}

#[test]
fn a_field_says_what_is_wrong_and_a_part_of_a_button_is_picked() {
    let mut client = Client::with(Stall::default());
    client.open(Stall::PANEL).write("Name", "Cafe").pick("View", "Icons");
    assert!(client.open(Stall::PANEL).shows("There is one with this name"));
    client.open(Stall::PANEL).write("Name", "Garden");
    assert!(!client.open(Stall::PANEL).shows("There is one with this name"));
    assert_eq!(client.plugin().view, View::Icons);
}

#[test]
fn rows_are_dragged_and_a_section_is_opened() {
    let mut client = Client::with(Stall::default());
    client.open(Stall::PANEL).move_row("Greet", 2);
    assert_eq!(client.plugin().steps, ["Wait", "Sing", "Greet"]);
    assert!(!client.open(Stall::PANEL).shows("Seldom needed"));
    client.open(Stall::PANEL).click("Advanced");
    assert!(client.open(Stall::PANEL).shows("Seldom needed"));
}

#[test]
fn a_row_of_a_table_is_the_same_one_in_any_order() {
    let mut client = Client::with(Stall::default());
    client.open(Stall::PANEL).click("Price").click("Rug");
    assert_eq!(client.plugin().chosen, Some(2));
    client.open(Stall::PANEL).click("Price").click("Throne");
    assert_eq!(client.plugin().chosen, Some(0));
}
