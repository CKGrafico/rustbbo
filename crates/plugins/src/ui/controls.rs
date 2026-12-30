use std::hash::Hash;
use std::ops::RangeInclusive;

use super::{Canvas, CanvasLook, Change, Choice, Direction, Image, Kind, Named, Number, Response, Sketch, Slot, SlotLook, TextLook, Ui, about};
use crate::color::Color;
use crate::objects::Look;
use crate::room::FurniLook;

const NONE: &str = "None";

const DECIMALS: u32 = 2;

impl Ui<'_> {
    /// A paragraph.
    pub fn text(&mut self, text: impl ToString) -> Response<'_, about::Text> {
        let id = self.scope.next();
        self.put(id, Kind::Text { text: text.to_string(), look: TextLook::default() }, false)
    }

    /// Code, or anything whose letters have to be in columns, with letters of the same width in a dark box. Long lines go on below:
    /// `ui.code("cargo plugin dev")`. It is never translated.
    pub fn code(&mut self, text: impl ToString) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Code(text.to_string()), false);
    }

    /// The title of a section.
    pub fn title(&mut self, text: impl ToString) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Title(text.to_string()), false);
    }

    /// A line between two sections.
    pub fn separator(&mut self) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Separator, false);
    }

    /// Paints the frame of this window with a colour, instead of the one of the client: `ui.frame(Color::of(0xFF8D00))`. In
    /// `Panel::Bottom` it paints the whole bar, with its tabs, its buttons and its menus.
    pub fn frame(&mut self, color: Color) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Frame(color), false);
    }

    /// Gives the window a colour of its own: its frame, its open tab, its titles, its links and its main button.
    /// `ui.accent(Color::of(0xC13270))`. What is written on it is dark when the colour is light, and titles are darkened until they
    /// are easy to read. `ui.frame` paints only the frame.
    pub fn accent(&mut self, color: Color) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Accent(color), false);
    }

    /// When this value changes, the window passes from how it was to how it is now with a short fade, such as when it shows
    /// another page or takes other colours: `ui.fade_on_change(&self.page);`.
    pub fn fade_on_change(&mut self, value: impl Hash) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Fade(super::seed(value)), false);
    }

    /// An empty space of so many pixels.
    pub fn space(&mut self, pixels: u32) {
        let id = self.scope.next();
        self.put::<()>(id, Kind::Space(pixels), false);
    }

    /// A button: `if ui.button("Reset").clicked() { … }`.
    #[must_use = "ask it whether it was clicked"]
    pub fn button(&mut self, label: impl ToString) -> Response<'_, about::Button> {
        let (id, change) = self.touched();
        self.put(id, Kind::Button { label: label.to_string(), question: String::new() }, change.is_some())
    }

    /// A text that can be clicked.
    #[must_use = "ask it whether it was clicked"]
    pub fn link(&mut self, label: impl ToString) -> Response<'_> {
        let (id, change) = self.touched();
        self.put(id, Kind::Link(label.to_string()), change.is_some())
    }

    /// A switch that turns the value on and off.
    pub fn toggle(&mut self, label: impl ToString, value: &mut bool) -> Response<'_> {
        let (id, change) = self.touched();
        *value ^= change.is_some();
        self.put(id, Kind::Toggle { label: label.to_string(), is_on: *value }, change.is_some())
    }

    /// A field to write a text.
    pub fn input(&mut self, label: impl ToString, value: &mut String) -> Response<'_, about::Input> {
        let (id, change) = self.touched();
        let is_submitted = matches!(change, Some(Change::Submitted(_)));
        let is_touched = match change {
            Some(Change::Text(text)) => {
                *value = text;
                true
            }
            Some(Change::Submitted(text)) => std::mem::replace(value, text) != *value,
            _ => false,
        };
        let kind = Kind::Input {
            label: label.to_string(),
            value: value.clone(),
            placeholder: String::new(),
            longest: 0,
            lines: 1,
            is_secret: false,
        };
        Response { is_submitted, ..self.put(id, kind, is_touched) }
    }

    /// A slider for a number between two others.
    pub fn slider<N: Number>(&mut self, label: impl ToString, value: &mut N, range: RangeInclusive<N>) -> Response<'_, about::Slider> {
        let (id, change) = self.touched();
        let (least, most) = (range.start().to_f64(), range.end().to_f64());
        let is_touched = if let Some(Change::Number(number)) = change {
            *value = N::from_f64(number.max(least).min(most));
            true
        } else {
            false
        };
        self.put(id, Kind::Slider { label: label.to_string(), value: value.to_f64(), least, most, step: N::STEP }, is_touched)
    }

    /// A field to write a number between two others. It changes when the user presses Enter or leaves the field, and not with each
    /// digit.
    pub fn number<N: Number>(&mut self, label: impl ToString, value: &mut N, range: RangeInclusive<N>) -> Response<'_, about::Number> {
        let (id, change) = self.touched();
        let (least, most) = (range.start().to_f64(), range.end().to_f64());
        let is_touched = if let Some(Change::Number(number)) = change {
            *value = N::from_f64(number.max(least).min(most));
            true
        } else {
            false
        };
        let decimals = if N::STEP > 0.0 { 0 } else { DECIMALS };
        self.put(id, Kind::Number { label: label.to_string(), value: value.to_f64(), least, most, decimals, step: 0.0 }, is_touched)
    }

    /// A menu to pick one of an enum: yours with `#[derive(Choice)]`, or one of the client such as `Sound`.
    pub fn choice<T: Choice>(&mut self, label: impl ToString, value: &mut T) -> Response<'_> {
        let (id, options, chosen, is_touched) = self.chosen(value);
        self.put(id, Kind::Choice { label: label.to_string(), options, chosen }, is_touched)
    }

    /// Shows every value of an enum at once, to pick one. For more than four, `choice` is shorter.
    pub fn radio<T: Choice>(&mut self, label: impl ToString, value: &mut T) -> Response<'_> {
        let (id, options, chosen, is_touched) = self.chosen(value);
        self.put(id, Kind::Radio { label: label.to_string(), options, chosen }, is_touched)
    }

    /// Shows a few values of an enum side by side, as one button in parts: `ui.segments("View", &mut self.view)`. It is for two to
    /// four with short names, that the player changes often.
    pub fn segments<T: Choice>(&mut self, label: impl ToString, value: &mut T) -> Response<'_> {
        let (id, options, chosen, is_touched) = self.chosen(value);
        self.put(id, Kind::Segments { label: label.to_string(), options, chosen }, is_touched)
    }

    fn chosen<T: Choice>(&mut self, value: &mut T) -> (u32, Vec<String>, Option<u32>, bool) {
        let (id, change) = self.touched();
        let is_touched = pick(change, value, T::OPTIONS);
        let options = T::OPTIONS.iter().map(|option| option.label().into_owned()).collect();
        (id, options, place(value, T::OPTIONS), is_touched)
    }

    /// A menu to pick one of some texts that are only known while it runs, such as names. The value is the text.
    pub fn pick_text(&mut self, label: impl ToString, value: &mut String, options: &[String]) -> Response<'_> {
        let (id, change) = self.touched();
        let is_touched = pick(change, value, options);
        self.put(id, Kind::Choice { label: label.to_string(), options: options.to_vec(), chosen: place(value, options) }, is_touched)
    }

    /// A menu to pick one of some things that have a name, or none: `ui.pick("Effect", &mut self.effect, &Effect::all())`.
    pub fn pick<T: Named + Clone>(&mut self, label: impl ToString, value: &mut Option<T>, things: &[T]) -> Response<'_, about::Pick> {
        let (id, change) = self.touched();
        let is_touched = if let Some(Change::Picked(index)) = change {
            *value = (index as usize).checked_sub(1).and_then(|index| things.get(index)).cloned();
            true
        } else {
            false
        };
        let options = std::iter::once(NONE.to_owned()).chain(things.iter().map(|thing| thing.name().into_owned())).collect();
        let place = |value: &T| things.iter().position(|thing| thing.name() == value.name()).map(|index| index as u32 + 1);
        let chosen = value.as_ref().map_or(Some(0), place);
        self.put(id, Kind::Choice { label: label.to_string(), options, chosen }, is_touched)
    }

    /// A colour the user can change.
    pub fn color(&mut self, label: impl ToString, value: &mut Color) -> Response<'_> {
        let (id, change) = self.touched();
        let is_touched = if let Some(Change::Color(color)) = change {
            *value = color;
            true
        } else {
            false
        };
        self.put(id, Kind::Color { label: label.to_string(), value: *value }, is_touched)
    }

    /// A bar that fills up, from `0.0` to `1.0`.
    pub fn progress(&mut self, label: impl ToString, part: f32) -> Response<'_> {
        let id = self.scope.next();
        self.put(id, Kind::Progress { label: label.to_string(), part: part.clamp(0.0, 1.0) }, false)
    }

    /// A picture of the plugin, which can be clicked: `ui.image(image!("icon.png"))`.
    pub fn image(&mut self, image: Image) -> Response<'_, about::Picture> {
        let (id, change) = self.touched();
        self.put(id, Kind::Image(image), change.is_some())
    }

    /// An avatar with this look, which can be clicked: `ui.avatar(&user.look)`.
    pub fn avatar(&mut self, look: &Look) -> Response<'_, about::Avatar> {
        let (id, change) = self.touched();
        let kind = Kind::Avatar { figure: look.figure.clone(), facing: Direction::SouthEast, is_head: false };
        self.put(id, kind, change.is_some())
    }

    /// A square for one thing, such as those of a quick bar or of a bag: a furni, a badge, somebody or a picture of yours. The player
    /// clicks it with any button, leaves on it what goes with the pointer, or drags it to another. The number says which one it is:
    /// `if let Some(touch) = ui.slot(1).furni("throne").count(3).touched() { … }`.
    pub fn slot(&mut self, number: u32) -> Slot<'_> {
        let (id, change) = self.touched();
        self.put_slot(id, SlotLook { number, ..SlotLook::default() }, change)
    }

    /// A place of this width and height, in pixels, where you draw what you want and are told what the player does in it: a board,
    /// a map, a chart, an editor. `if let Some(touch) = ui.canvas(200, 100, |draw| { draw.circle((50, 50), 20).id(1); }).touched()
    /// { … }`.
    pub fn canvas(&mut self, width: u32, height: u32, draw: impl FnOnce(&mut Sketch)) -> Canvas<'_> {
        let (id, change) = self.touched();
        let layers = Sketch::draw(id, &self.memory.canvases, draw);
        self.put_canvas(id, CanvasLook { width, height, layers, ..CanvasLook::default() }, change)
    }

    /// The icon of a furni by its name in the furni list, which can be clicked.
    pub fn furni_icon(&mut self, name: impl ToString) -> Response<'_, about::Picture> {
        let (id, change) = self.touched();
        self.put(id, Kind::Furni { name: name.to_string() }, change.is_some())
    }

    /// A furni by its name in the furni list, as it is in the room: `ui.furni_view("throne", FurniLook::default())`.
    pub fn furni_view(&mut self, name: impl ToString, look: FurniLook) -> Response<'_, about::Picture> {
        let (id, change) = self.touched();
        self.put(id, Kind::FurniView { name: name.to_string(), look }, change.is_some())
    }

    /// A badge by its code, which can be clicked.
    pub fn badge(&mut self, code: impl ToString) -> Response<'_, about::Picture> {
        let (id, change) = self.touched();
        self.put(id, Kind::Badge { code: code.to_string() }, change.is_some())
    }
}

fn pick<T: Clone>(change: Option<Change>, value: &mut T, options: &[T]) -> bool {
    let Some(Change::Picked(index)) = change else { return false };
    let Some(picked) = options.get(index as usize) else { return false };
    *value = picked.clone();
    true
}

fn place<T: PartialEq>(value: &T, options: &[T]) -> Option<u32> {
    options.iter().position(|option| option == value).map(|index| index as u32)
}
