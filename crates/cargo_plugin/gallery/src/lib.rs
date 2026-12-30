mod pages;

use plugins::prelude::*;

const SOURCE: &str = include_str!("pages.rs");
const CODE_HEIGHT: u32 = 242;
const INDENT: &str = "        ";

#[derive(Debug, Clone, Copy, PartialEq, Choice)]
pub enum View {
    List,
    Icons,
    Plan,
}

#[derive(Debug)]
pub struct Sale {
    name: &'static str,
    price: i32,
    change: i32,
}

#[plugin]
pub struct Gallery {
    #[skip]
    #[default(vec!["Greet".to_owned(), "Wait".to_owned(), "Dance".to_owned()])]
    steps: Vec<String>,
    #[skip]
    #[default(vec![
        Sale { name: "Throne", price: 120, change: 4 },
        Sale { name: "Lamp", price: 45, change: -2 },
        Sale { name: "Rug", price: 12, change: 0 },
    ])]
    sales: Vec<Sale>,
    #[skip]
    new: String,
    #[skip]
    #[default("Garden")]
    name: String,
    #[skip]
    #[default(800)]
    pause: u32,
    #[skip]
    #[default(40)]
    light: u8,
    #[skip]
    #[default(View::Icons)]
    view: View,
    #[skip]
    is_on: bool,
    #[skip]
    is_saving: bool,
    #[skip]
    #[default("Garden")]
    chosen: String,
    #[skip]
    said: String,
    #[skip]
    #[default(Color::of(0x418DB0))]
    color: Color,
}

fn code_of(page: &str) -> String {
    let start = format!("fn {page}(&mut self, ui: &mut Ui) {{\n");
    let body = SOURCE.split_once(&start).and_then(|(_, rest)| rest.split_once("\n    }\n")).map_or("", |(body, _)| body);
    body.lines().map(|line| line.strip_prefix(INDENT).unwrap_or(line)).collect::<Vec<_>>().join("\n")
}

#[events]
impl Events for Gallery {
    fn started(&mut self) {
        Self::GALLERY.open();
    }
}

#[actions]
impl Gallery {
    /// Opens every control of a window, with its code.
    #[window("Gallery", width = 700)]
    #[command("gallery")]
    fn gallery(&mut self, ui: &mut Ui) {
        ui.accent(self.color);
        self.page(ui, ("Buttons", "buttons", image!("buttons.png")), Self::buttons);
        self.page(ui, ("Fields", "fields", image!("fields.png")), Self::fields);
        self.page(ui, ("Choices", "choices", image!("choices.png")), Self::choices);
        self.page(ui, ("Lists", "lists", image!("lists.png")), Self::lists);
        self.page(ui, ("Tables", "tables", image!("tables.png")), Self::tables);
        self.page(ui, ("Words", "words", image!("words.png")), Self::words);
        self.page(ui, ("Messages", "messages", image!("messages.png")), Self::messages);
        self.page(ui, ("Drawings", "drawings", image!("drawings.png")), Self::drawings);
        self.page(ui, ("Colours", "colours", image!("colours.png")), Self::colours);
    }
}

impl Gallery {
    fn page(&mut self, ui: &mut Ui, (title, method, icon): (&str, &str, Image), draw: fn(&mut Self, &mut Ui)) {
        ui.tab(title, |ui| {
            draw(self, ui);
            ui.title("Code");
            let code = code_of(method);
            ui.list(CODE_HEIGHT, |ui| {
                ui.code(&code);
            });
            if ui.button("Copy the code").clicked() {
                Clipboard.write(&code);
                self.said = format!("Copied: {title}");
            }
        })
        .icon(icon);
    }
}

#[cfg(test)]
mod tests {
    use plugins::testing::Client;

    use super::*;

    const PAGES: [(&str, &str); 9] = [
        ("Buttons", "ui.button(\"Save\")"),
        ("Fields", ".submitted()"),
        ("Choices", "ui.segments("),
        ("Lists", "ui.sortable("),
        ("Tables", "ui.table("),
        ("Words", "ui.rich("),
        ("Messages", "ui.alert("),
        ("Drawings", "ui.canvas("),
        ("Colours", "ui.color("),
    ];

    #[test]
    fn every_page_shows_its_controls_and_their_code() {
        let mut client = Client::with(Gallery::default());
        for (page, code) in PAGES {
            assert!(client.open(Gallery::GALLERY).tab(page).shows(code), "{page}");
            client.open(Gallery::GALLERY).click("Copy the code");
        }
        assert_eq!(client.done().iter().filter(|done| done.starts_with("Clipboard")).count(), PAGES.len());
    }
}
