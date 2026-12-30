use serde::{Deserialize, Serialize};

use super::{Icon, Kind, Response, SlotPicture, Ui, about};
use crate::objects::Look;

/// What an item of `ui.item` shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemLook {
    pub title: String,
    pub detail: String,
    pub picture: Option<SlotPicture>,
    pub is_active: bool,
}

impl Ui<'_> {
    /// One thing of a list: its name, a line about it, a picture, and on the right what can be done with it.
    /// `ui.item(&room.name, |ui| if ui.button("Go").clicked() { … }).detail("12 users").icon(image!("door.png"))`. It can be clicked
    /// whole, as a row.
    pub fn item(&mut self, title: impl ToString, controls: impl FnOnce(&mut Self)) -> Response<'_, about::Item> {
        let (id, change) = self.touched();
        let controls = self.inside(controls);
        let look = ItemLook { title: title.to_string(), ..ItemLook::default() };
        self.put(id, Kind::Item { look, controls }, change.is_some())
    }
}

impl Response<'_, about::Item> {
    fn shown(self, change: impl FnOnce(&mut ItemLook)) -> Self {
        if let Kind::Item { look, .. } = &mut self.widget.kind {
            change(look);
        }
        self
    }

    /// A line under its name, with small letters.
    pub fn detail(self, text: impl ToString) -> Self {
        self.shown(|look| look.detail = text.to_string())
    }

    /// A picture before its name: an image of yours of up to 40 by 40, `Icon::furni("throne")` or `Icon::badge("ADM")`.
    pub fn icon(self, icon: impl Into<Option<Icon>>) -> Self {
        self.shown(|look| look.picture = icon.into().map(SlotPicture::from))
    }

    /// The head of somebody before its name.
    pub fn head(self, look: &Look) -> Self {
        self.shown(|item| item.picture = Some(SlotPicture::Head(look.figure.clone())))
    }

    /// Lights it up, for the one that is chosen or in use.
    pub fn active(self, is_active: bool) -> Self {
        self.shown(|look| look.is_active = is_active)
    }
}
