use plugins::prelude::*;

use super::Gallery;

impl Gallery {
    pub fn buttons(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            if ui.button("Save").main().busy(self.is_saving).clicked() {
                self.is_saving = true;
                Clock.after(Duration::from_secs(2), |plugin: &mut Self| plugin.is_saving = false);
            }
            if ui.button("Delete").danger().confirm("Delete it?").clicked() {
                self.said = "Deleted".into();
            }
            if ui.button("Draw").icon(image!("drawings.png")).clicked() {
                self.said = "Drawing".into();
            }
        });
    }

    pub fn fields(&mut self, ui: &mut Ui) {
        if ui.input("Add a step", &mut self.new).help("Press Enter to add it").submitted() && !self.new.is_empty() {
            self.steps.push(std::mem::take(&mut self.new));
        }
        let is_taken = self.name == "Garden";
        ui.input("Name", &mut self.name).longest(20).error_if(is_taken, "There is one with this name. Choose another");
        ui.number("Pause", &mut self.pause, 100..=5000).step(100.0).help("In milliseconds");
        ui.slider("Light", &mut self.light, 0..=100);
    }

    pub fn choices(&mut self, ui: &mut Ui) {
        ui.segments("View", &mut self.view);
        ui.choice("In a menu", &mut self.view);
        ui.toggle("Turn when placing", &mut self.is_on);
        ui.fold("Advanced", |ui| {
            ui.radio("All at once", &mut self.view);
        });
    }

    pub fn lists(&mut self, ui: &mut Ui) {
        for (name, furni) in [("Garden", "plant_small_cactus"), ("Palace", "throne")] {
            let mut is_used = false;
            let item = ui.item(name, |ui| is_used = ui.button("Choose").clicked());
            item.detail("6 KB").icon(Icon::furni(furni)).active(self.chosen == name);
            if is_used {
                self.chosen = name.into();
            }
        }
        ui.sortable(&mut self.steps, |ui, step| {
            ui.text(step);
        });
    }

    pub fn tables(&mut self, ui: &mut Ui) {
        let clicked = ui.table(&self.sales, |table| {
            table.column("Furni", |sale| sale.name);
            table.column("Price", |sale| sale.price);
            table.column("Today", |sale| {
                let color = if sale.change < 0 { Color::RED } else { Color::GREEN };
                Cell::from(sale.change).reads(format!("{:+}", sale.change)).color(color)
            });
        });
        if let Some(row) = clicked.clicked() {
            self.said = self.sales[row].name.into();
        }
    }

    pub fn words(&mut self, ui: &mut Ui) {
        ui.title("A title");
        ui.text("A paragraph");
        ui.text("With small letters").small();
        ui.rich(|line| {
            line.text("Pip").bold();
            line.text(" sells a ");
            if line.link("Throne").clicked() {
                self.said = "Throne".into();
            }
            line.text(" for ");
            line.text("120 credits").bold().color(Color::ORANGE);
        });
    }

    pub fn messages(&mut self, ui: &mut Ui) {
        ui.alert(Tone::Info, "Click on a tile");
        ui.alert(Tone::Good, "The room is ready");
        ui.alert(Tone::Warning, "You are missing 3 furni");
        if ui.alert(Tone::Danger, "The list could not be loaded").button("Try again").clicked() {
            self.said = "Trying again".into();
        }
        ui.progress("Placing", 0.6);
    }

    pub fn drawings(&mut self, ui: &mut Ui) {
        ui.canvas(300, 90, |draw| {
            draw.rect((0, 0), (300, 90)).color(Color::WHITE);
            draw.path([(10, 70), (80, 40), (150, 55), (220, 20), (290, 30)]).color(Color::BLUE).width(3).smooth();
            draw.circle((220, 20), 6).color(Color::ORANGE).id(1).draggable();
        });
    }

    pub fn colours(&mut self, ui: &mut Ui) {
        ui.accent(self.color);
        ui.color("Colour of this window", &mut self.color);
        ui.text("It paints the frame, the open tab, the titles, the links and the main button").small();
    }
}
