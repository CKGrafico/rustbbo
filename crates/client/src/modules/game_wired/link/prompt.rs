use ui::layout::localize;
use ui::window::{Context, Window};

use crate::content::UiContent;
use crate::engine::text::TextCache;
use crate::host::{Boot, Ctx, Frame};
use crate::windows::dialog::Dialog;
use crate::windows::path::has;
use crate::windows::{WindowPainter, autosize, question};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    DeleteNetwork,
    ReceiveLocalInfo,
}

impl Question {
    fn texts(self) -> (&'static str, &'static str) {
        match self {
            Self::DeleteNetwork => ("${wiredlink.delete.title}", "${wiredlink.delete.confirm}"),
            Self::ReceiveLocalInfo => ("${wiredlink.receive.local.title}", "${wiredlink.receive.local.info}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Accepted,
    Closed,
}

fn answer(path: &[String]) -> Option<Answer> {
    match question::answer(path) {
        Some(question::Answer::Ok) => Some(Answer::Accepted),
        Some(question::Answer::Cancel) => Some(Answer::Closed),
        None => has(path, "close_button").then_some(Answer::Closed),
    }
}

pub struct Prompt {
    pub question: Question,
    dialog: Dialog,
}

impl Prompt {
    pub fn new(boot: &Boot, text: &mut TextCache, question: Question) -> Self {
        let ui: &UiContent = &boot.content.ui;
        let (title, summary) = question.texts();
        let localized = |key: &str| localize(key, |k| boot.gamedata.texts.get(k));
        let template = match question {
            Question::DeleteNetwork => &ui.confirm.root,
            Question::ReceiveLocalInfo => &ui.alert.root,
        };
        let mut root = question::root(template, &localized(title), &localized(summary));
        if question == Question::ReceiveLocalInfo
            && let Some(list) = root.find_mut(question::BUTTONS)
        {
            list.children.retain(|c| ![question::CANCEL, question::CUSTOM].contains(&&*c.name));
        }
        let mut window = Window::new(root).in_context(Context::Popups);
        window.arrange();
        autosize(&mut window, ui, text);
        Self { question, dialog: Dialog::new(window) }
    }

    pub fn click(&self, ctx: &Ctx, x: i32, y: i32) -> Option<Answer> {
        answer(&self.dialog.clicked(&ctx.state.ui, x, y)?)
    }

    pub fn draw(&mut self, ctx: &mut Ctx, ui: &UiContent, frame: &mut Frame) {
        self.dialog.place(ctx);
        let state = &mut *ctx.state;
        WindowPainter::new(ui, &mut state.assets, &mut state.text, &mut frame.overlay).window(&mut self.dialog.window, &mut state.ui);
    }
}
