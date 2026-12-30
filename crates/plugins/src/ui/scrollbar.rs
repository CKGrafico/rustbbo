use serde::{Deserialize, Serialize};

use super::response::about;
use super::widget::{Kind, Widget};
use super::{Response, Style, Ui};

/// Which bar it is made from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[doc(hidden)]
pub enum BarStyle {
    #[default]
    Slim,
    Classic,
    Hidden,
}

/// The buttons at the ends of a bar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[doc(hidden)]
pub enum BarButtons {
    #[default]
    Usual,
    Without,
    Painted {
        length: u32,
        before: Box<Style>,
        after: Box<Style>,
    },
}

/// When a bar is seen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[doc(hidden)]
pub enum BarSeen {
    #[default]
    WhenNeeded,
    Always,
    WhileHovered,
}

/// The bar of what is scrolled. For all the window with `ui.scrollbar(Scrollbar::classic())`, or for one thing with
/// `ui.list(200, |ui| …).scrollbar(…)`. Each of its parts is painted as you want, and those you say nothing about stay as they were:
/// `Scrollbar::new().width(12).track(Color::WHITE).thumb(Style::new().color(Color::BLUE).round(6))`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scrollbar {
    #[doc(hidden)]
    pub style: BarStyle,
    #[doc(hidden)]
    pub width: Option<u32>,
    #[doc(hidden)]
    pub track: Option<Style>,
    #[doc(hidden)]
    pub thumb: Option<Style>,
    #[doc(hidden)]
    pub buttons: BarButtons,
    #[doc(hidden)]
    pub are_buttons_together: bool,
    #[doc(hidden)]
    pub thumb_length: Option<u32>,
    #[doc(hidden)]
    pub least_thumb: Option<u32>,
    #[doc(hidden)]
    pub ends: (u32, u32),
    #[doc(hidden)]
    pub gap: Option<u32>,
    #[doc(hidden)]
    pub is_before: bool,
    #[doc(hidden)]
    pub is_over: bool,
    #[doc(hidden)]
    pub seen: BarSeen,
}

impl Scrollbar {
    /// The thin one that the windows of plugins have when you say nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// The one of the client, with an arrow at each end, as in the editor of looks or in the catalogue.
    pub fn classic() -> Self {
        Self { style: BarStyle::Classic, ..Self::default() }
    }

    /// None: it is scrolled only with the wheel or by dragging what it has.
    pub fn hidden() -> Self {
        Self { style: BarStyle::Hidden, ..Self::default() }
    }

    /// How thick it is, from 3 to 40 pixels.
    pub fn width(self, pixels: u32) -> Self {
        Self { width: Some(pixels), ..self }
    }

    /// How the track is painted, where the thumb moves.
    pub fn track(self, style: impl Into<Style>) -> Self {
        Self { track: Some(style.into()), ..self }
    }

    /// How the thumb is painted, the part that is dragged.
    pub fn thumb(self, style: impl Into<Style>) -> Self {
        Self { thumb: Some(style.into()), ..self }
    }

    /// Two buttons of this length, painted alike: `.buttons(16, Style::new().color(Color::GREY).arrow(Color::WHITE))`.
    pub fn buttons(self, length: u32, style: impl Into<Style>) -> Self {
        let style = style.into();
        self.button_pair(length, style.clone(), style)
    }

    /// Two buttons of this length, each one with its style: the one that goes back and the one that goes on.
    pub fn button_pair(self, length: u32, before: impl Into<Style>, after: impl Into<Style>) -> Self {
        Self { buttons: BarButtons::Painted { length, before: Box::new(before.into()), after: Box::new(after.into()) }, ..self }
    }

    /// Takes away the arrows of `Scrollbar::classic()`.
    pub fn without_buttons(self) -> Self {
        Self { buttons: BarButtons::Without, ..self }
    }

    /// Puts both buttons together at the end.
    pub fn buttons_together(self) -> Self {
        Self { are_buttons_together: true, ..self }
    }

    /// A thumb that always has this length, instead of a longer one the more is seen.
    pub fn thumb_length(self, pixels: u32) -> Self {
        Self { thumb_length: Some(pixels), ..self }
    }

    /// The least the thumb measures, however much there is to scroll.
    pub fn least_thumb(self, pixels: u32) -> Self {
        Self { least_thumb: Some(pixels), ..self }
    }

    /// The empty pixels before the bar begins and after it ends.
    pub fn ends(self, before: u32, after: u32) -> Self {
        Self { ends: (before, after), ..self }
    }

    /// The empty pixels between the bar and what it scrolls.
    pub fn gap(self, pixels: u32) -> Self {
        Self { gap: Some(pixels), ..self }
    }

    /// On the left instead of on the right, or above instead of below in `ui.across`.
    pub fn before(self) -> Self {
        Self { is_before: true, ..self }
    }

    /// Over what it scrolls, without taking room from it.
    pub fn over(self) -> Self {
        Self { is_over: true, ..self }
    }

    /// Always there, also when there is nothing to scroll.
    pub fn always(self) -> Self {
        Self { seen: BarSeen::Always, ..self }
    }

    /// There only while the pointer is over what it scrolls.
    pub fn while_hovered(self) -> Self {
        Self { seen: BarSeen::WhileHovered, ..self }
    }

    #[doc(hidden)]
    pub fn styles_mut(&mut self) -> impl Iterator<Item = &mut Style> {
        let buttons =
            if let BarButtons::Painted { before, after, .. } = &mut self.buttons { Some([&mut **before, &mut **after]) } else { None };
        self.track.iter_mut().chain(&mut self.thumb).chain(buttons.into_iter().flatten())
    }

    #[doc(hidden)]
    pub fn styles(&self) -> impl Iterator<Item = &Style> {
        let buttons = if let BarButtons::Painted { before, after, .. } = &self.buttons { Some([&**before, &**after]) } else { None };
        self.track.iter().chain(&self.thumb).chain(buttons.into_iter().flatten())
    }
}

impl Ui<'_> {
    /// The bar of everything in the window that is scrolled and does not have its own.
    pub fn scrollbar(&mut self, bar: Scrollbar) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Scrollbar(Box::new(bar)), false);
    }

    /// Puts what it draws side by side in one line, which is moved to the sides with its bar, the wheel or by dragging it when it does
    /// not fit: `ui.across(|ui| for look in &self.looks { ui.avatar(look); })`.
    pub fn across(&mut self, view: impl FnOnce(&mut Self)) -> Response<'_, about::Across> {
        let id = self.scope.next();
        let inside = self.inside(view);
        self.put(id, Kind::Across(inside), false)
    }
}

impl<'u, About: about::Scrolled> Response<'u, About> {
    /// Gives it a bar of its own.
    pub fn scrollbar(self, bar: Scrollbar) -> Self {
        let Self { widget, is_touched, is_submitted, .. } = self;
        let (id, is_enabled) = (widget.id, widget.is_enabled);
        let around = Widget { is_enabled, ..Widget::new(id, Kind::Barred { bar: Box::new(bar), inside: Vec::with_capacity(1) }) };
        let inner = std::mem::replace(widget, around);
        let Kind::Barred { inside, .. } = &mut widget.kind else { unreachable!("it has just been put there") };
        inside.push(inner);
        Response { is_submitted, ..Response::new(&mut inside[0], is_touched) }
    }
}
