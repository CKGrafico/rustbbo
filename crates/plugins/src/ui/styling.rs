use serde::{Deserialize, Serialize};

use super::response::about;
use super::widget::{Image, Kind, Widget};
use super::{Response, Ui};
use crate::color::Color;

/// A side of something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// On the left.
    Left,
    /// At the top.
    Top,
    /// On the right.
    Right,
    /// At the bottom.
    Bottom,
}

/// How a picture fills what it paints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[doc(hidden)]
pub enum PictureFit {
    Stretched { edges: u32 },
    Repeated,
    Centred,
}

/// How something is painted in one of its states.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[doc(hidden)]
pub struct StyleLook {
    pub colors: Vec<Color>,
    pub is_sideways: bool,
    pub transparency: u8,
    pub image: Option<(Image, PictureFit)>,
    pub borders: [Option<(Color, u32)>; 4],
    pub radii: [u32; 4],
    pub is_smooth: bool,
    pub insets: [u32; 4],
    pub shadow: Option<(Color, i32, i32)>,
    pub arrow: Option<Color>,
    pub ink: Option<Color>,
}

/// How a box, a control or a part of a scroll bar is painted, with what CSS has: colours that pass one into another, a picture, borders, round
/// corners, margins, a shadow, and how all that changes under the pointer. A colour or a picture alone is a style too:
/// `.thumb(Color::RED)`, `.thumb(image!("thumb.png"))`.
///
/// `Style::new().color(Color::RED).round(6).hovered(|style| style.color(Color::ORANGE))`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Style {
    #[doc(hidden)]
    pub usual: StyleLook,
    #[doc(hidden)]
    pub hovered: Option<Box<StyleLook>>,
    #[doc(hidden)]
    pub pressed: Option<Box<StyleLook>>,
    #[doc(hidden)]
    pub focused: Option<Box<StyleLook>>,
    #[doc(hidden)]
    pub chosen: Option<Box<StyleLook>>,
    #[doc(hidden)]
    pub disabled: Option<Box<StyleLook>>,
}

impl From<Color> for Style {
    fn from(color: Color) -> Self {
        Self::new().color(color)
    }
}

impl From<Image> for Style {
    fn from(image: Image) -> Self {
        Self::new().image(image)
    }
}

impl Style {
    /// Nothing yet: it is transparent.
    pub fn new() -> Self {
        Self::default()
    }

    /// One colour.
    pub fn color(self, color: Color) -> Self {
        self.fade([color])
    }

    /// Colours that pass one into another from top to bottom: `.fade([Color::WHITE, Color::GREY])`.
    pub fn fade(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.usual.colors = colors.into_iter().collect();
        self.usual.is_sideways = false;
        self
    }

    /// Colours that pass one into another from left to right.
    pub fn fade_sideways(self, colors: impl IntoIterator<Item = Color>) -> Self {
        let mut style = self.fade(colors);
        style.usual.is_sideways = true;
        style
    }

    /// How much it is seen, from 0 to 100.
    pub fn opacity(mut self, percent: u8) -> Self {
        self.usual.transparency = 100 - percent.min(100);
        self
    }

    /// A picture of yours over its colour, stretched to fill it.
    pub fn image(mut self, image: Image) -> Self {
        self.usual.image = Some((image, PictureFit::Stretched { edges: 0 }));
        self
    }

    fn fit(mut self, fit: PictureFit) -> Self {
        if let Some((_, how)) = &mut self.usual.image {
            *how = fit;
        }
        self
    }

    /// Stretches only the middle of the picture: these pixels of each side stay as they are, so its corners and its edges look right in
    /// any size.
    pub fn stretch_middle(self, edges: u32) -> Self {
        self.fit(PictureFit::Stretched { edges })
    }

    /// Repeats the picture instead of stretching it.
    pub fn repeated(self) -> Self {
        self.fit(PictureFit::Repeated)
    }

    /// Leaves the picture as it is, in the middle: for the mark of a thumb or the arrow of a button.
    pub fn centred(self) -> Self {
        self.fit(PictureFit::Centred)
    }

    /// A border of this colour and this many pixels.
    pub fn border(mut self, color: Color, pixels: u32) -> Self {
        self.usual.borders = [Some((color, pixels)); 4];
        self
    }

    /// The border of one side.
    pub fn border_on(mut self, side: Side, color: Color, pixels: u32) -> Self {
        self.usual.borders[side as usize] = Some((color, pixels));
        self
    }

    /// How round its corners are, in pixels.
    pub fn round(self, pixels: u32) -> Self {
        self.round_each([pixels; 4])
    }

    /// How round each corner is, clockwise from the one at the top left.
    pub fn round_each(mut self, pixels: [u32; 4]) -> Self {
        self.usual.radii = pixels;
        self
    }

    /// Draws its round corners with soft edges, and not with whole pixels as the client does.
    pub fn smooth(mut self) -> Self {
        self.usual.is_smooth = true;
        self
    }

    /// The empty pixels around it. It can be clicked there too.
    pub fn inset(self, pixels: u32) -> Self {
        self.inset_each([pixels; 4])
    }

    /// The empty pixels on the left, at the top, on the right and at the bottom.
    pub fn inset_each(mut self, pixels: [u32; 4]) -> Self {
        self.usual.insets = pixels;
        self
    }

    /// A shadow this many pixels to the right and down. Leave room for it with `.inset(…)`.
    pub fn shadow(mut self, color: Color, right: i32, down: i32) -> Self {
        self.usual.shadow = Some((color, right, down));
        self
    }

    /// The colour of what is written in it.
    pub fn ink(mut self, color: Color) -> Self {
        self.usual.ink = Some(color);
        self
    }

    /// The arrow of a button of a bar, which points where the button goes.
    pub fn arrow(mut self, color: Color) -> Self {
        self.usual.arrow = Some(color);
        self
    }

    fn state(&self, change: impl FnOnce(Self) -> Self) -> Option<Box<StyleLook>> {
        Some(Box::new(change(Self { usual: self.usual.clone(), ..Self::default() }).usual))
    }

    /// What changes while the pointer is over it. It starts from how it is so far, so say it at the end.
    pub fn hovered(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        self.hovered = self.state(change);
        self
    }

    /// What changes while it is pressed or dragged. When you do not say it, it is as under the pointer.
    pub fn pressed(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        self.pressed = self.state(change);
        self
    }

    /// What changes when there is nothing to do with it, as in a bar that has nothing to scroll.
    pub fn disabled(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        self.disabled = self.state(change);
        self
    }

    /// What changes in a field while it is being written.
    pub fn focused(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        self.focused = self.state(change);
        self
    }

    /// What changes in the open tab, or in the row of a list that is `active`. When you do not say it, it is as under the pointer.
    pub fn chosen(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        self.chosen = self.state(change);
        self
    }

    #[doc(hidden)]
    pub fn looks(&self) -> Looks<'_> {
        let hovered = self.hovered.as_deref().unwrap_or(&self.usual);
        Looks {
            usual: &self.usual,
            hovered,
            pressed: self.pressed.as_deref().unwrap_or(hovered),
            focused: self.focused.as_deref().unwrap_or(&self.usual),
            chosen: self.chosen.as_deref().unwrap_or(hovered),
            disabled: self.disabled.as_deref().unwrap_or(&self.usual),
        }
    }

    #[doc(hidden)]
    pub fn told(&self) -> impl Iterator<Item = &StyleLook> {
        let states = [&self.hovered, &self.pressed, &self.focused, &self.chosen, &self.disabled];
        std::iter::once(&self.usual).chain(states.into_iter().flatten().map(|look| &**look))
    }

    #[doc(hidden)]
    pub fn told_mut(&mut self) -> impl Iterator<Item = &mut StyleLook> {
        let states = [&mut self.hovered, &mut self.pressed, &mut self.focused, &mut self.chosen, &mut self.disabled];
        std::iter::once(&mut self.usual).chain(states.into_iter().flatten().map(|look| &mut **look))
    }
}

/// How something is painted in each of its states.
#[derive(Debug, Clone, Copy)]
#[doc(hidden)]
pub struct Looks<'s> {
    pub usual: &'s StyleLook,
    pub hovered: &'s StyleLook,
    pub pressed: &'s StyleLook,
    pub focused: &'s StyleLook,
    pub chosen: &'s StyleLook,
    pub disabled: &'s StyleLook,
}

/// What has a style.
#[doc(hidden)]
pub trait Styled {}

impl Styled for about::Any {}
impl Styled for about::Button {}
impl Styled for about::Input {}
impl Styled for about::Number {}
impl Styled for about::Slider {}
impl Styled for about::Pick {}
impl Styled for about::Item {}
impl Styled for about::Alert {}
impl Styled for about::Avatar {}
impl Styled for about::Picture {}
impl Styled for about::List {}
impl Styled for about::Clothes {}
impl Styled for about::Across {}

impl<About: Styled> Response<'_, About> {
    /// Paints it as you say, instead of as the client does: `ui.button("Go").style(Style::new().color(Color::RED).ink(Color::WHITE))`.
    /// In a field it is its box, and in anything else all of it.
    pub fn style(self, style: impl Into<Style>) -> Self {
        let Self { widget, is_touched, is_submitted, .. } = self;
        let (id, is_enabled) = (widget.id, widget.is_enabled);
        let around =
            Widget { is_enabled, ..Widget::new(id, Kind::Styled { style: Box::new(style.into()), inside: Vec::with_capacity(1) }) };
        let inner = std::mem::replace(widget, around);
        let Kind::Styled { inside, .. } = &mut widget.kind else { unreachable!("it has just been put there") };
        inside.push(inner);
        Response { is_submitted, ..Response::new(&mut inside[0], is_touched) }
    }
}

impl Response<'_, about::Header> {
    /// Paints the band as you say, with its title in the colour of `Style::ink`.
    pub fn style(self, style: impl Into<Style>) -> Self {
        if let Kind::Header { style: chosen, .. } = &mut self.widget.kind {
            *chosen = Some(Box::new(style.into()));
        }
        self
    }
}

impl Ui<'_> {
    /// Paints every tab of the window as you say. `Style::chosen` is for the open one.
    pub fn tab_style(&mut self, style: impl Into<Style>) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::TabStyle(Box::new(style.into())), false);
    }
}
