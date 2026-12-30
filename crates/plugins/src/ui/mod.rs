//! The interface of a plugin. A view is a method that draws it from top to bottom, and runs again when something changes.

mod arrange;
mod boxed;
mod button;
mod canvas;
mod choice;
mod clothes;
mod controls;
mod icon;
mod item;
mod named;
mod note;
mod number;
mod quick;
mod response;
mod rich;
mod scrollbar;
mod slot;
mod sortable;
mod styling;
mod table;
mod view;
mod widget;

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use self::quick::Quick;
use std::rc::Rc;

use self::canvas::Shelf;

#[doc(hidden)]
pub use self::canvas::Layer;
pub use self::button::{ButtonLook, Weight};
pub use self::canvas::{Canvas, CanvasLook, CanvasTouch, Drawn, Figure, Gesture, Point, Shape, Sight, Sketch, Whole};
#[cfg(any(not(target_family = "wasm"), feature = "host"))]
#[doc(hidden)]
pub use self::canvas::{Grip, figure_at};
pub use self::choice::Choice;
pub use self::icon::Icon;
#[doc(hidden)]
pub use self::choice::words;
pub use self::item::ItemLook;
pub use self::named::Named;
pub use self::note::{NoteLook, Tone};
pub use self::number::Number;
pub use self::response::{Response, Tab, about};
pub use self::rich::{Piece, Rich, Said};
pub use self::scrollbar::{BarButtons, BarSeen, BarStyle, Scrollbar};
pub use self::slot::{Slot, SlotTouch};
pub use self::styling::{Looks, PictureFit, Side, Style, StyleLook, Styled};
pub use self::table::{Cell, CellLook, ColumnLook, Sorted, Table, TableLook, Tabled};
#[doc(hidden)]
pub use self::view::Parts;
pub use self::view::{ButtonPart, CanvasPart, FieldPart, ImagePart, MenuPart, SectionPart, TextPart, TogglePart, ViewFile};
pub use self::widget::{
    AvatarPose, AvatarSize, BoxLook, Change, Image, Kind, Part, PartValue, SlotLook, SlotPicture, TabHead, TextLook, Touch, Widget, number_text,
};
pub use crate::room::Direction;

const SCOPED: u32 = 1 << 31;

/// What a view remembers between two drawings.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct Memory {
    tabs: BTreeMap<u32, u32>,
    open_folds: BTreeSet<u32>,
    sorted: BTreeMap<u32, Sorted>,
    canvases: Shelf,
}

#[derive(Debug, Clone, Copy, Default)]
struct Scope {
    seed: u32,
    next: u32,
}

fn seed(of: impl Hash) -> u32 {
    let mut hasher = Quick::default();
    of.hash(&mut hasher);
    hasher.finish() as u32 | SCOPED
}

#[derive(Debug, Clone, Default)]
struct Scopes(Rc<std::cell::Cell<Scope>>);

impl Scopes {
    fn next(&self) -> u32 {
        let Scope { seed: own, next } = self.0.get();
        self.0.set(Scope { seed: own, next: next + 1 });
        if own == 0 { next } else { seed((own, next)) }
    }

    fn inside(&self, key: impl Hash) -> Scope {
        Scope { seed: seed((self.0.get().seed, key)), next: 0 }
    }
}

/// Where a view draws.
pub struct Ui<'a> {
    widgets: Vec<Widget>,
    scope: Scopes,
    is_enabled: bool,
    touch: Option<Touch>,
    memory: &'a mut Memory,
    wanted: Option<String>,
}

impl<'a> Ui<'a> {
    #[doc(hidden)]
    pub fn draw(memory: &'a mut Memory, touch: Option<Touch>, view: impl FnOnce(&mut Self)) -> Vec<Widget> {
        memory.canvases.next();
        let mut ui = Self { widgets: Vec::new(), scope: Scopes::default(), is_enabled: true, touch, memory, wanted: None };
        view(&mut ui);
        ui.widgets
    }

    fn touched(&mut self) -> (u32, Option<Change>) {
        let id = self.scope.next();
        let touch = self.touch.take_if(|touch| touch.id == id);
        (id, touch.filter(|_| self.is_enabled).map(|touch| touch.change))
    }

    fn put<About>(&mut self, id: u32, kind: Kind, is_touched: bool) -> Response<'_, About> {
        let at = self.widgets.len();
        self.widgets.push(Widget { is_enabled: self.is_enabled, ..Widget::new(id, kind) });
        Response::new(&mut self.widgets[at], is_touched)
    }

    fn put_slot(&mut self, id: u32, look: SlotLook, change: Option<Change>) -> Slot<'_> {
        let at = self.widgets.len();
        self.widgets.push(Widget { is_enabled: self.is_enabled, ..Widget::new(id, Kind::Slot(look)) });
        Slot::new(&mut self.widgets[at], change)
    }

    fn put_canvas(&mut self, id: u32, look: CanvasLook, change: Option<Change>) -> Canvas<'_> {
        let at = self.widgets.len();
        self.widgets.push(Widget { is_enabled: self.is_enabled, ..Widget::new(id, Kind::Canvas(look)) });
        let Widget { tip, kind: Kind::Canvas(look), .. } = &mut self.widgets[at] else { unreachable!("it has just been put there") };
        Canvas::new(look, Some(tip), change)
    }

    fn inside(&mut self, view: impl FnOnce(&mut Self)) -> Vec<Widget> {
        let outside = std::mem::take(&mut self.widgets);
        view(self);
        std::mem::replace(&mut self.widgets, outside)
    }

    fn scoped<'u, R>(&'u mut self, key: impl Hash, view: impl FnOnce(&'u mut Self) -> R) -> R {
        let scopes = self.scope.clone();
        let outside = scopes.0.replace(scopes.inside(key));
        let result = view(self);
        scopes.0.set(outside);
        result
    }
}

#[cfg(test)]
mod tests;
