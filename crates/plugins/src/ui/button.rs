use serde::{Deserialize, Serialize};

use super::{Image, Kind, Response, about};

/// How much a button calls the eye.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weight {
    #[default]
    Usual,
    Main,
    Danger,
}

/// What a button has besides its words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonLook {
    pub weight: Weight,
    pub icon: Option<Image>,
    pub is_busy: bool,
}

impl Response<'_, about::Button> {
    fn dressed(self, change: impl FnOnce(&mut ButtonLook)) -> Self {
        if let Kind::Button { label, question } = &mut self.widget.kind {
            let (label, question) = (std::mem::take(label), std::mem::take(question));
            self.widget.kind = Kind::DressedButton { label, question, look: ButtonLook::default() };
        }
        if let Kind::DressedButton { look, .. } = &mut self.widget.kind {
            change(look);
        }
        self
    }

    /// In green, for what the player comes to do in this window. One is enough: `ui.button("Save").main()`.
    pub fn main(self) -> Self {
        self.dressed(|look| look.weight = Weight::Main)
    }

    /// In red, for what cannot be undone. It goes well with `.confirm("…")`.
    pub fn danger(self) -> Self {
        self.dressed(|look| look.weight = Weight::Danger)
    }

    /// Puts a small picture before its words, of up to 20 by 20. Without words it is a small square, and needs a `.tip("…")`:
    /// `ui.button("").icon(image!("trash.png")).tip("Delete")`.
    pub fn icon(self, image: Image) -> Self {
        self.dressed(|look| look.icon = Some(image))
    }

    /// While it is true, it says that it is working and cannot be clicked: `ui.button("Save").busy(self.is_saving)`.
    pub fn busy(self, is_busy: bool) -> Self {
        let mut button = self.dressed(|look| look.is_busy = is_busy);
        if is_busy {
            button.widget.is_enabled = false;
            button.is_touched = false;
        }
        button
    }
}
