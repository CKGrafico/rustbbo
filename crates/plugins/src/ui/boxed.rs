use super::response::about;
use super::widget::{BoxLook, Kind};
use super::{Response, Style, Ui};
use crate::color::Color;

const COLOR: Color = Color::of(0xE3_E3_E3);
const RADIUS: u32 = 5;
const PADDING: u32 = 8;

fn usual() -> BoxLook {
    BoxLook { style: Style::from(COLOR).round(RADIUS), padding: PADDING, width: None, height: None, is_in_the_middle: false }
}

impl Ui<'_> {
    /// A box of the colour you want with what you draw inside, for whatever has no control of its own: a card, a shelf, a place for
    /// something. `ui.boxed(|ui| { ui.text("Empty"); }).color(Color::of(0xCACACA)).border(Color::BLACK).round(8)`. It is as wide as
    /// there is room and as tall as what it has, unless you say so, and it can be clicked
    /// whole.
    pub fn boxed(&mut self, view: impl FnOnce(&mut Self)) -> Response<'_, about::Boxed> {
        let (id, change) = self.touched();
        let inside = self.scoped(id, |ui| ui.inside(view));
        self.put(id, Kind::Box { look: Box::new(usual()), inside }, change.is_some())
    }
}

impl Response<'_, about::Boxed> {
    fn shape(self, change: impl FnOnce(&mut BoxLook)) -> Self {
        if let Kind::Box { look, .. } = &mut self.widget.kind {
            change(look);
        }
        self
    }

    /// Its colour.
    pub fn color(self, color: Color) -> Self {
        self.shape(|look| look.style.usual.colors = vec![color])
    }

    /// A thin line of this colour around it.
    pub fn border(self, color: Color) -> Self {
        self.shape(|look| look.style.usual.borders = [Some((color, 1)); 4])
    }

    /// How round its corners are, in pixels. With 0 they are square.
    pub fn round(self, pixels: u32) -> Self {
        self.shape(|look| look.style.usual.radii = [pixels; 4])
    }

    /// How it is painted, with everything else a box can have: colours that pass one into another, a picture, a border on each side, a
    /// shadow, and how it changes under the pointer. It takes the place of its colour, its border and its corners.
    pub fn style(self, style: impl Into<Style>) -> Self {
        self.shape(|look| look.style = style.into())
    }

    /// The empty space between its edge and what it has.
    pub fn padding(self, pixels: u32) -> Self {
        self.shape(|look| look.padding = pixels)
    }

    /// How wide it is, in pixels.
    pub fn width(self, pixels: u32) -> Self {
        self.shape(|look| look.width = Some(pixels))
    }

    /// How tall it is, in pixels.
    pub fn height(self, pixels: u32) -> Self {
        self.shape(|look| look.height = Some(pixels))
    }

    /// Puts what it has in the middle from top to bottom, when it is taller.
    pub fn middle(self) -> Self {
        self.shape(|look| look.is_in_the_middle = true)
    }
}
