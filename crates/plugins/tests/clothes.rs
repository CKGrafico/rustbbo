use plugins::prelude::*;
use plugins::testing::Client;

#[plugin]
struct FittingRoom {
    #[default(Look::new("hd-180-1.ch-210-66", Gender::Male))]
    look: Look,
    #[skip]
    changes: u32,
}

#[actions]
impl FittingRoom {
    #[window("Fitting room")]
    fn room(&mut self, ui: &mut Ui) {
        ui.header("Try it on", |ui| {
            if ui.button("Undress").clicked() {
                self.look.take_off(LookPart::Shirt);
            }
        });
        for (title, part) in [("Hats", LookPart::Hat), ("Shirts", LookPart::Shirt)] {
            ui.tab(title, |ui| {
                self.changes += u32::from(ui.garments(part, &mut self.look).height(150).changed());
                self.changes += u32::from(ui.garment_colors(part, &mut self.look).changed());
            });
        }
    }
}

fn garment(part: LookPart, number: u32, colors: &[u32]) -> Garment {
    Garment { part, number, colors: colors.to_vec() }
}

#[test]
fn what_is_chosen_goes_on_the_look_and_nothing_else_changes() {
    let mut client = Client::with(FittingRoom::default());
    client.open(FittingRoom::ROOM).wear(garment(LookPart::Hat, 1002, &[70]));
    client.open(FittingRoom::ROOM).tab("Shirts").wear(garment(LookPart::Shirt, 220, &[61, 62]));
    let plugin = client.plugin();
    assert_eq!((plugin.look.figure.as_str(), plugin.changes), ("hd-180-1.ha-1002-70.ch-220-61-62", 2));
    assert!(client.done().iter().all(|done| !done.starts_with("Me.")), "the avatar stays as it is");
}

#[test]
#[should_panic(expected = "no clothes for Shoes")]
fn only_the_parts_that_are_shown_can_be_worn() {
    Client::with(FittingRoom::default()).open(FittingRoom::ROOM).wear(garment(LookPart::Shoes, 290, &[]));
}

#[test]
fn a_header_has_its_title_and_what_is_beside_it() {
    let mut client = Client::with(FittingRoom::default());
    assert!(client.open(FittingRoom::ROOM).shows("Try it on"));
    client.open(FittingRoom::ROOM).click("Undress");
    assert_eq!(client.plugin().look.figure, "hd-180-1");
}
