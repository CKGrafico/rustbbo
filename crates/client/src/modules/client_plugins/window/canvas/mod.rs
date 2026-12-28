mod curve;
mod glides;
mod mask;
mod painting;
mod reading;
mod shapes;
mod view;

use plugins::room::Held;
use plugins::ui::{CanvasLook, CanvasTouch, Change, Gesture, Grip, Kind, Layer, PartValue, Point, Sight, Touch, Widget, figure_at};
use render::Quad;
use ui::layout::Node;
use ui::skin::Rect;

use self::glides::Glides;
use self::painting::{Easel, Progress, Shown, Sizes, comes_from_the_hotel, image_sizes, size_of};
use self::reading::{Read, Reader, figures};
use self::view::{Frame, View};
use super::names::Name;
use crate::engine::text::TextCache;
use crate::host::{Event, State};
use crate::modules::client_plugins::cover::Cover;
use crate::modules::client_plugins::desk::things::held;

const SLACK: i32 = 3;
const CURSOR_DISABLED: &str = "interactive_cursor_disabled";

pub struct Drawing {
    id: u32,
    name: Name,
    is_enabled: bool,
    look: CanvasLook,
    layers: Vec<Layer>,
    sight: Option<Sight>,
}

impl Drawing {
    fn of(id: u32, is_enabled: bool, name: Name, look: &mut CanvasLook) -> Self {
        let (layers, sight) = (std::mem::take(&mut look.layers), look.sight.take());
        Self { id, name, is_enabled, look: look.clone(), layers, sight }
    }
}

pub enum Reply {
    Taken,
    Told(Touch),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Key {
    view: View,
    dragged: Option<(u32, Point)>,
    assets: (u64, u64),
    text: u64,
}

struct Canvas {
    id: u32,
    name: String,
    is_enabled: bool,
    look: CanvasLook,
    layers: Vec<Read>,
    frame: Frame,
    images: Sizes,
    glides: Glides,
    waits_for_pictures: bool,
    view: View,
    told: Option<Sight>,
    is_told: bool,
    painted: Option<Key>,
    print: u64,
    quads: Vec<Quad>,
}

enum Hand {
    Drawing { id: u32, corner: (i32, i32), grip: Grip, over: Option<u32> },
    Moving { id: u32, last: (i32, i32) },
}

impl Hand {
    fn canvas(&self) -> u32 {
        match self {
            Self::Drawing { id, .. } | Self::Moving { id, .. } => *id,
        }
    }
}

#[derive(Default)]
pub struct Canvases {
    shown: Vec<Canvas>,
    hand: Option<Hand>,
    passing: Option<Touch>,
    hovered: Option<(u32, Point)>,
    pointed: Option<u32>,
    marked: Option<u32>,
    paintings: u64,
    easel: Easel,
}

pub fn take_drawings(widgets: &mut [Widget]) -> Vec<Drawing> {
    let mut drawings = Vec::new();
    for widget in widgets {
        match &mut widget.kind {
            Kind::Canvas(look) => drawings.push(Drawing::of(widget.id, widget.is_enabled, Name::Picture(widget.id), look)),
            Kind::View { parts, .. } => {
                for part in parts {
                    if let PartValue::Canvas(look) = &mut part.value {
                        drawings.push(Drawing::of(part.id, part.is_enabled && part.is_shown, Name::Widget(part.id), look));
                    }
                }
            }
            kind => drawings.extend(kind.inside_mut().into_iter().flat_map(|inside| take_drawings(inside))),
        }
    }
    drawings
}

impl Canvas {
    fn of(plugin: &Cover, drawing: Drawing, known: Option<Self>, reader: &mut Reader<'_>, now: f64) -> Self {
        let Drawing { id, name, is_enabled, look, layers: written, sight } = drawing;
        let known = match known {
            Some(known) if known.look == look && known.is_enabled == is_enabled && reader.knows(&known.layers, &written) => {
                return known.wanted(sight);
            }
            known => known,
        };
        let size = known.as_ref().map_or((look.width as i32, look.height as i32), |known| known.frame.size);
        let (mut before, view, told, quads, mut glides) =
            known.map(|known| (known.layers, known.view, known.told, known.quads, known.glides)).unwrap_or_default();
        let layers = reader.read(written, &mut before);
        glides.follow(figures(&layers), now);
        let (frame, images) = (Frame::of(&look, size, figures(&layers)), image_sizes(figures(&layers), plugin));
        let waits_for_pictures = figures(&layers).any(|figure| comes_from_the_hotel(&figure.shape));
        let name = name.to_string();
        let mut canvas = Self {
            id,
            name,
            is_enabled,
            look,
            layers,
            frame,
            images,
            glides,
            waits_for_pictures,
            view,
            told,
            is_told: false,
            painted: None,
            print: 0,
            quads,
        };
        canvas.view.stay_in_sight(&canvas.frame);
        canvas.wanted(sight)
    }

    fn wanted(mut self, sight: Option<Sight>) -> Self {
        self.is_told = sight.is_some();
        if let Some(sight) = sight.filter(|_| sight != self.told) {
            self.view = View::seen(&sight);
            self.view.stay_in_sight(&self.frame);
            self.told = Some(sight);
        }
        self
    }

    fn measure(&mut self, size: (i32, i32)) {
        if self.frame.size != size {
            self.frame = Frame::of(&self.look, size, figures(&self.layers));
            self.view.stay_in_sight(&self.frame);
            self.painted = None;
        }
    }

    fn news(&mut self) -> Option<Touch> {
        let sight = self.view.sight(self.frame.size);
        if !self.is_told || self.told == Some(sight) || self.frame.size == (0, 0) {
            return None;
        }
        self.told = Some(sight);
        Some(Touch { id: self.id, change: Change::Seen(sight) })
    }

    fn over(&self, point: Point, without: Option<u32>, text: &mut TextCache) -> Option<u32> {
        figure_at(figures(&self.layers), point, without, |shape| size_of(shape, &self.images, text))
    }

    fn is_draggable(&self, id: Option<u32>) -> bool {
        id.is_some() && figures(&self.layers).any(|figure| figure.id == id && figure.is_draggable)
    }
}

impl Canvases {
    pub fn show(&mut self, plugin: &Cover, drawings: Vec<Drawing>, now: f64) {
        let mut before = std::mem::take(&mut self.shown);
        let mut reader = Reader::new(plugin.phrases());
        for drawing in drawings {
            let known = before.iter().position(|canvas| canvas.id == drawing.id).map(|at| before.swap_remove(at));
            self.shown.push(Canvas::of(plugin, drawing, known, &mut reader, now));
        }
        let is_there = |id: u32| self.shown.iter().any(|canvas| canvas.id == id && canvas.is_enabled);
        self.hand.take_if(|hand| !is_there(hand.canvas()));
        self.hovered.take_if(|(id, _)| !is_there(*id));
        self.passing.take_if(|touch| !is_there(touch.id));
    }

    pub fn has(&self, id: u32) -> bool {
        self.shown.iter().any(|canvas| canvas.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    fn press(&mut self, state: &mut State, id: u32, corner: (i32, i32), at: (i32, i32)) -> Option<Reply> {
        let canvas = self.shown.iter().find(|canvas| canvas.id == id && canvas.is_enabled)?;
        let point = canvas.view.to_drawing((at.0 - corner.0, at.1 - corner.1));
        let over = canvas.over(point, None, &mut state.text);
        if over.is_none() && canvas.look.drags_to_move {
            self.hand = Some(Hand::Moving { id, last: at });
            return Some(Reply::Taken);
        }
        let mut grip = Grip::new(point, over, canvas.is_draggable(over));
        let touch = grip.pressed(held(state.modifiers));
        self.hand = Some(Hand::Drawing { id, corner, grip, over });
        Some(Reply::Told(Touch { id, change: Change::Canvas(touch) }))
    }

    fn go(&mut self, state: &mut State, at: (i32, i32), corner_of: impl Fn(u32) -> Option<(i32, i32)>) -> Option<Reply> {
        let hand = self.hand.as_mut()?;
        let id = hand.canvas();
        let canvas = self.shown.iter_mut().find(|canvas| canvas.id == id)?;
        match hand {
            Hand::Moving { last, .. } => {
                let last = std::mem::replace(last, at);
                canvas.view.move_by((at.0 - last.0, at.1 - last.1), &canvas.frame);
            }
            Hand::Drawing { corner, grip, over, .. } => {
                *corner = corner_of(id).unwrap_or(*corner);
                let point = canvas.view.to_drawing((at.0 - corner.0, at.1 - corner.1));
                grip.go(point, SLACK / canvas.view.zoom);
                *over = canvas.over(point, grip.held(), &mut state.text);
            }
        }
        Some(Reply::Taken)
    }

    fn pass(&mut self, state: &mut State, at: (i32, i32), under: Option<(u32, (i32, i32))>) {
        let there = under.and_then(|(id, corner)| {
            let canvas = self.shown.iter().find(|canvas| canvas.id == id && canvas.is_enabled)?;
            let point = canvas.view.to_drawing((at.0 - corner.0, at.1 - corner.1));
            Some((canvas, point, canvas.over(point, None, &mut state.text)))
        });
        self.pointed = there.as_ref().and_then(|(canvas, _, over)| over.map(|_| canvas.id));
        let now = there.filter(|(canvas, ..)| canvas.look.follows_pointer).map(|(canvas, point, over)| (canvas.id, point, over));
        let keys = held(state.modifiers);
        match (self.hovered, now) {
            (before, Some((id, point, over))) if before != Some((id, point)) => {
                self.hovered = Some((id, point));
                self.passing = Some(told(Gesture::Hovered, (id, point), over, keys));
            }
            (Some(before), None) => {
                self.hovered = None;
                self.passing = Some(told(Gesture::Left, before, None, keys));
            }
            _ => {}
        }
    }

    fn turn(&mut self, state: &mut State, steps: i32, at: (i32, i32), (id, corner): (u32, (i32, i32))) -> Option<Reply> {
        let canvas = self.shown.iter_mut().find(|canvas| canvas.id == id && canvas.is_enabled)?;
        let at = (at.0 - corner.0, at.1 - corner.1);
        if canvas.look.follows_wheel {
            let point = canvas.view.to_drawing(at);
            let over = canvas.over(point, None, &mut state.text);
            return Some(Reply::Told(told(Gesture::Wheel(steps), (id, point), over, held(state.modifiers))));
        }
        (canvas.frame.most_zoom > 1).then(|| {
            canvas.view.zoom_at(steps, at, &canvas.frame);
            Reply::Taken
        })
    }

    fn let_go(&mut self, state: &State) -> Option<Reply> {
        match self.hand.take()? {
            Hand::Moving { .. } => Some(Reply::Taken),
            Hand::Drawing { id, grip, over, .. } => {
                if let Some((figure, by)) = grip.dragged()
                    && let Some(canvas) = self.shown.iter_mut().find(|canvas| canvas.id == id)
                {
                    canvas.glides.leave(figure, by, state.ui.time);
                    canvas.painted = None;
                }
                let touch = grip.released(over, held(state.modifiers));
                Some(Reply::Told(Touch { id, change: Change::Canvas(touch) }))
            }
        }
    }

    pub fn follow(
        &mut self,
        state: &mut State,
        event: &Event,
        under: Option<(u32, Rect)>,
        rect_of: impl Fn(u32) -> Option<Rect>,
    ) -> Option<Reply> {
        let under = under.map(|(id, rect)| (id, (rect.x, rect.y)));
        match *event {
            Event::Press { x, y } => {
                let (id, corner) = under?;
                self.press(state, id, corner, (x as i32, y as i32))
            }
            Event::MiddlePress { x, y } if self.hand.is_none() => {
                let (id, _) = under?;
                self.shown.iter().find(|canvas| canvas.id == id && canvas.is_enabled && canvas.frame.can_change())?;
                self.hand = Some(Hand::Moving { id, last: (x as i32, y as i32) });
                Some(Reply::Taken)
            }
            Event::Hover { x, y } => {
                let at = (x as i32, y as i32);
                if self.hand.is_some() {
                    return self.go(state, at, |id| rect_of(id).map(|rect| (rect.x, rect.y)));
                }
                self.pass(state, at, under);
                None
            }
            Event::Release { .. } => self.let_go(state),
            Event::MiddleRelease if matches!(self.hand, Some(Hand::Moving { .. })) => self.let_go(state),
            Event::Wheel { steps, x, y } => self.turn(state, steps, (x as i32, y as i32), under?),
            Event::RightClick { x, y } => {
                let (id, corner) = under?;
                let canvas = self.shown.iter().find(|canvas| canvas.id == id && canvas.is_enabled)?;
                let point = canvas.view.to_drawing((x as i32 - corner.0, y as i32 - corner.1));
                let over = canvas.over(point, None, &mut state.text);
                Some(Reply::Told(told(Gesture::RightClicked, (id, point), over, held(state.modifiers))))
            }
            _ => None,
        }
    }

    pub fn news(&mut self, state: &State) -> Option<Touch> {
        if let Some(Hand::Drawing { id, grip, over, .. }) = &mut self.hand
            && let Some(touch) = grip.news(*over, held(state.modifiers))
        {
            return Some(Touch { id: *id, change: Change::Canvas(touch) });
        }
        if matches!(self.hand, Some(Hand::Moving { .. })) {
            return None;
        }
        self.passing.take().or_else(|| self.shown.iter_mut().find_map(Canvas::news))
    }

    pub fn measure(&mut self, root: &Node) {
        self.marked = None;
        for canvas in &mut self.shown {
            if let Some(node) = root.find(&Name::Widget(canvas.id).to_string()) {
                canvas.measure((node.rect.w, node.rect.h));
            }
        }
    }

    pub fn turns_cursor(&mut self) -> bool {
        std::mem::replace(&mut self.marked, self.pointed) != self.pointed
    }

    pub fn point(&self, root: &mut Node) {
        for canvas in &self.shown {
            if let Some(node) = root.find_mut(&Name::Widget(canvas.id).to_string()) {
                let is_plain = self.pointed != Some(canvas.id);
                node.vars.insert(CURSOR_DISABLED.into(), is_plain.to_string().into());
            }
        }
    }

    pub fn paint(&mut self, state: &mut State, plugin: &Cover) {
        let dragged = match &self.hand {
            Some(Hand::Drawing { id, grip, .. }) => grip.dragged().map(|dragged| (*id, dragged)),
            _ => None,
        };
        let now = state.ui.time;
        for canvas in &mut self.shown {
            let dragged = dragged.filter(|(id, _)| *id == canvas.id).map(|(_, dragged)| dragged);
            let arrivals = if canvas.waits_for_pictures { state.assets.arrivals() } else { 0 };
            let assets = (state.assets.epoch(), arrivals);
            let key = Key { view: canvas.view, dragged, assets, text: state.text.epoch() };
            if canvas.painted == Some(key) {
                continue;
            }
            let is_going = canvas.glides.are_going(now);
            let Canvas { layers, frame, images, view, is_enabled, quads, glides, .. } = canvas;
            let shown = Shown { layers, images, view: *view, size: frame.size, is_enabled: *is_enabled, dragged, glides, now };
            let progress = self.easel.paint(state, plugin, &shown, quads);
            canvas.images.extend(self.easel.sizes.drain());
            self.paintings += 1;
            canvas.print = self.paintings;
            canvas.painted = (progress == Progress::Done && !is_going).then_some(key);
        }
    }

    pub fn prints(&self) -> impl Iterator<Item = (&str, u64)> {
        self.shown.iter().map(|canvas| (canvas.name.as_str(), canvas.print))
    }

    pub fn bitmaps(&self) -> impl Iterator<Item = (&str, &[Quad])> {
        self.shown.iter().map(|canvas| (canvas.name.as_str(), canvas.quads.as_slice()))
    }
}

fn told(gesture: Gesture, (id, at): (u32, Point), over: Option<u32>, keys: Held) -> Touch {
    Touch { id, change: Change::Canvas(CanvasTouch::passing(gesture, at, over, keys)) }
}

#[cfg(test)]
mod tests {
    use plugin_host::{About, Package};
    use plugins::color::Color;
    use plugins::phrases::Phrases;
    use plugins::ui::Ui;

    use super::*;
    use crate::engine::Engine;
    use crate::host::Settings;

    const RECT: Rect = Rect { x: 100, y: 50, w: 200, h: 100 };

    fn canvases(change: impl FnOnce(&mut CanvasLook)) -> (Canvases, u32) {
        let mut memory = plugins::ui::Memory::default();
        let mut widgets = Ui::draw(&mut memory, None, |ui| {
            ui.canvas(200, 100, |draw| {
                draw.rect((0, 0), (20, 20)).color(Color::RED).id(7).draggable();
                draw.rect((50, 0), (20, 20)).id(8);
            });
        });
        let mut drawing = take_drawings(&mut widgets).pop().unwrap();
        change(&mut drawing.look);
        drawing.sight = drawing.look.sight.take();
        let (id, plugin) = (drawing.id, Cover::new(Package::empty(About::default()), "en"));
        let canvas = Canvas::of(&plugin, drawing, None, &mut Reader::new(&Phrases::default()), 0.0);
        (Canvases { shown: vec![canvas], ..Canvases::default() }, id)
    }

    struct Hotel {
        engine: Engine,
        canvases: Canvases,
        id: u32,
    }

    impl Hotel {
        fn with(change: impl FnOnce(&mut CanvasLook)) -> Self {
            let (canvases, id) = canvases(change);
            Self { engine: Engine::new(Settings::default(), |_| {}), canvases, id }
        }

        fn tell(&mut self, event: Event) -> Option<Reply> {
            let id = self.id;
            let is_over = |x: f32, y: f32| RECT.contains(x as i32, y as i32);
            let under = match event {
                Event::Press { x, y } | Event::MiddlePress { x, y } | Event::Hover { x, y } | Event::Wheel { x, y, .. } => is_over(x, y),
                _ => false,
            };
            self.canvases.follow(&mut self.engine.state, &event, under.then_some((id, RECT)), |_| Some(RECT))
        }

        fn touch(&mut self, event: Event) -> Option<CanvasTouch> {
            told_in(self.tell(event))
        }

        fn news(&mut self) -> Option<CanvasTouch> {
            let touch = self.canvases.news(&self.engine.state)?;
            told_in(Some(Reply::Told(touch)))
        }

        fn view(&self) -> View {
            self.canvases.shown[0].view
        }
    }

    fn told_in(reply: Option<Reply>) -> Option<CanvasTouch> {
        match reply? {
            Reply::Told(Touch { change: Change::Canvas(touch), .. }) => Some(touch),
            _ => None,
        }
    }

    #[test]
    fn what_can_be_dragged_goes_with_the_pointer_and_is_told_when_it_is_left() {
        let mut hotel = Hotel::with(|_| {});
        let pressed = hotel.touch(Event::Press { x: 110.0, y: 60.0 }).unwrap();
        assert_eq!((pressed.gesture, pressed.id, pressed.at), (Gesture::Pressed, Some(7), (10, 10).into()));
        assert!(matches!(hotel.tell(Event::Hover { x: 160.0, y: 60.0 }), Some(Reply::Taken)));
        assert_eq!(hotel.news(), None);
        let left = hotel.touch(Event::Release { x: 160.0, y: 60.0 }).unwrap();
        assert_eq!((left.dropped(), left.over), (Some((7, (50, 0).into())), Some(8)));
        assert!(hotel.tell(Event::Release { x: 160.0, y: 60.0 }).is_none());
    }

    #[test]
    fn the_points_of_a_stroke_are_told_together_in_each_frame() {
        let mut hotel = Hotel::with(|_| {});
        hotel.tell(Event::Press { x: 200.0, y: 100.0 });
        for x in [201.0, 205.0, 420.0] {
            hotel.tell(Event::Hover { x, y: 100.0 });
        }
        let news = hotel.news().unwrap();
        assert_eq!((news.gesture, news.path.len(), news.at), (Gesture::Dragged, 3, (320, 50).into()));
        assert_eq!(hotel.news(), None);
    }

    #[test]
    fn the_plugin_is_told_the_pixels_of_its_drawing_however_it_is_seen() {
        let mut hotel = Hotel::with(|look| look.most_zoom = 4);
        for _ in 0..3 {
            assert!(matches!(hotel.tell(Event::Wheel { steps: 1, x: 110.0, y: 60.0 }), Some(Reply::Taken)));
        }
        assert_eq!(hotel.view().zoom, 4);
        hotel.tell(Event::MiddlePress { x: 200.0, y: 100.0 });
        hotel.tell(Event::Hover { x: 170.0, y: 100.0 });
        hotel.tell(Event::MiddleRelease);
        assert_eq!(hotel.view().shift, (-60, -30));
        assert_eq!(hotel.touch(Event::Press { x: 101.0, y: 51.0 }).map(|touch| touch.at), Some((15, 7).into()));
    }

    #[test]
    fn a_movable_drawing_is_dragged_where_there_is_nothing_and_only_there() {
        let mut hotel = Hotel::with(|look| (look.is_movable, look.drags_to_move) = (true, true));
        assert!(matches!(hotel.tell(Event::Press { x: 250.0, y: 120.0 }), Some(Reply::Taken)));
        hotel.tell(Event::Hover { x: 260.0, y: 125.0 });
        assert!(matches!(hotel.tell(Event::Release { x: 260.0, y: 125.0 }), Some(Reply::Taken)));
        assert_eq!(hotel.view().shift, (10, 5));
        assert_eq!(hotel.touch(Event::Press { x: 115.0, y: 60.0 }).and_then(|touch| touch.id), Some(7));
    }

    #[test]
    fn the_pointer_and_the_wheel_are_only_told_to_who_asks() {
        let mut quiet = Hotel::with(|_| {});
        assert!(quiet.tell(Event::Hover { x: 110.0, y: 60.0 }).is_none() && quiet.news().is_none());
        assert!(quiet.tell(Event::Wheel { steps: 1, x: 110.0, y: 60.0 }).is_none(), "the window scrolls");
        let mut hotel = Hotel::with(|look| (look.follows_pointer, look.follows_wheel) = (true, true));
        hotel.tell(Event::Hover { x: 110.0, y: 60.0 });
        assert_eq!(hotel.news().map(|touch| (touch.gesture, touch.over)), Some((Gesture::Hovered, Some(7))));
        hotel.tell(Event::Hover { x: 10.0, y: 60.0 });
        assert_eq!(hotel.news().map(|touch| touch.gesture), Some(Gesture::Left));
        hotel.tell(Event::Hover { x: 5.0, y: 60.0 });
        assert_eq!(hotel.news(), None);
        let turned = hotel.touch(Event::Wheel { steps: -1, x: 110.0, y: 60.0 });
        assert_eq!(turned.map(|touch| touch.gesture), Some(Gesture::Wheel(-1)));
    }

    #[test]
    fn how_it_is_seen_is_told_once_and_obeyed() {
        let mut hotel = Hotel::with(|look| (look.most_zoom, look.sight) = (4, Some(Sight::default())));
        let news = |hotel: &mut Hotel| hotel.canvases.news(&hotel.engine.state).map(|touch| touch.change);
        let first = Sight { width: 200, height: 100, ..Sight::default() };
        assert_eq!((news(&mut hotel), news(&mut hotel)), (Some(Change::Seen(first)), None));
        hotel.tell(Event::Wheel { steps: 1, x: 100.0, y: 50.0 });
        let larger = Sight { zoom: 2, ..first };
        assert_eq!((news(&mut hotel), news(&mut hotel)), (Some(Change::Seen(larger)), None));
        let canvas = hotel.canvases.shown.pop().unwrap().wanted(Some(larger)).wanted(Some(Sight { corner: (10, 5).into(), ..larger }));
        assert_eq!(canvas.view, View { zoom: 2, shift: (-20, -10) });
        hotel.canvases.shown.push(canvas);
        assert_eq!(news(&mut hotel), None, "it is as the plugin said");
    }

    #[test]
    fn a_canvas_that_goes_away_lets_go_of_the_pointer() {
        let mut hotel = Hotel::with(|_| {});
        hotel.tell(Event::Press { x: 110.0, y: 60.0 });
        hotel.canvases.shown.clear();
        assert!(hotel.tell(Event::Hover { x: 160.0, y: 60.0 }).is_none());
    }
}
