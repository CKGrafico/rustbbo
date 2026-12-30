use serde::{Deserialize, Serialize};

use super::{Kind, Response, Ui, Widget, about};

/// What a box of `ui.alert` is about, which gives it its colour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    /// Something to know or to do, in blue.
    #[default]
    Info,
    /// Something that has gone well, in green.
    Good,
    /// Something to be careful with, in yellow.
    Warning,
    /// Something that is wrong, in red.
    Danger,
}

/// The line under a control.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteLook {
    pub text: String,
    pub is_wrong: bool,
}

impl Ui<'_> {
    /// A box of colour with something the player should read: `ui.alert(Tone::Warning, "You are missing 3 furni")`.
    pub fn alert(&mut self, tone: Tone, text: impl ToString) -> Response<'_, about::Alert> {
        let (id, change) = self.touched();
        self.put(id, Kind::Alert { tone, text: text.to_string(), button: String::new() }, change.is_some())
    }
}

impl Response<'_, about::Alert> {
    /// A button inside of it, for what can be done about it: `if ui.alert(Tone::Danger, "…").button("Try again").clicked() { … }`.
    pub fn button(self, label: impl ToString) -> Self {
        if let Kind::Alert { button, .. } = &mut self.widget.kind {
            *button = label.to_string();
        }
        self
    }
}

impl<'u, About: about::Noted> Response<'u, About> {
    fn noted(self, look: NoteLook) -> Self {
        let Self { widget, is_touched, is_submitted, .. } = self;
        let (id, is_enabled) = (widget.id, widget.is_enabled);
        let around = Widget { is_enabled, ..Widget::new(id, Kind::Noted { look, inside: Vec::with_capacity(1) }) };
        let inner = std::mem::replace(widget, around);
        let Kind::Noted { inside, .. } = &mut widget.kind else { unreachable!("it has just been put there") };
        inside.push(inner);
        Response { is_submitted, ..Response::new(&mut inside[0], is_touched) }
    }

    /// A line under it, always there, that says how to use it: `ui.number("Pause", …).help("In milliseconds")`.
    pub fn help(self, text: impl ToString) -> Self {
        self.noted(NoteLook { text: text.to_string(), is_wrong: false })
    }

    /// While the condition is true, paints it red and says under it what is wrong and how to put it right:
    /// `ui.input("Name", &mut self.name).error_if(is_taken, "There is one with this name. Choose another")`.
    pub fn error_if(self, condition: bool, text: impl ToString) -> Self {
        if condition { self.noted(NoteLook { text: text.to_string(), is_wrong: true }) } else { self }
    }
}
