mod choice;
mod print;
mod texts;
mod views;

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use assets::image::Rgba;
use framework::{Manifest, Module, ModuleDef};
use ui::window::Window;

use self::choice::Click;
use self::print::Print;
use super::saving::{Outcome, Saving};
use crate::host::{Client, Ctx, Event, Frame, State};
use crate::imaging::canvas::Canvas;
use crate::imaging::picture_notice::{Picture, can_open_downloads, not_saved, open_downloads};
use crate::scene::screenshot::{Negative, Options, Purpose, Refusal};
use crate::windows::{WindowPainter, panel};

const VIEW: &str = "screenshot_window";
const PREVIEW: &str = "preview";
const STATUS: &str = "status";
const REFUSAL: &str = "refusal";
const SAVED: &str = "saved_row";
const NOTES: [&str; 3] = [STATUS, REFUSAL, SAVED];
const SAVE: &str = "save";
const FOLDER: &str = "folder";
const ROOM: (u32, u32) = (376, 280);
const MARGIN: i32 = 4;

enum Shot {
    Asked,
    Developing(Receiver<Print>),
    Ready(Arc<Rgba>),
    Refused,
}

struct View {
    window: Window,
    preview: Canvas,
    shot: Shot,
}

#[derive(Default)]
pub struct ScreenshotWindow {
    view: Option<View>,
    options: Options,
    saving: Saving,
}

impl ModuleDef<Client> for ScreenshotWindow {
    const MANIFEST: Manifest = Manifest::new("game_chat_screenshot_window")
        .views(views::VIEWS)
        .describe("The window to choose what a picture of the room shows and see it before saving it")
        .autoload(49)
        .layer(121);
}

fn develop(negative: Negative) -> Receiver<Print> {
    let (sender, print) = channel();
    platform::task::spawn("screenshot-preview", move || async move {
        let _ = sender.send(Print::develop(negative, ROOM));
    });
    print
}

impl View {
    fn open(state: &mut State) -> Option<Self> {
        let boot = state.boot.clone()?;
        let captions = texts::for_hotel(state.language_hotel()).captions();
        let mut window = state.views.window(VIEW, &boot.content.ui, &boot.gamedata.texts, &mut state.text, &captions)?;
        window.center(state.screen.size());
        state.ui.activate(window.id());
        Some(Self { window, preview: Canvas::new("screenshot"), shot: Shot::Asked })
    }

    fn turn_to(&mut self, note: &str) {
        for name in NOTES {
            self.window.show(name, name == note);
        }
        self.window.show(FOLDER, note == SAVED && can_open_downloads());
    }

    fn tell(&mut self, note: &str, text: impl Into<String>) {
        self.window.caption(note, text);
        self.turn_to(note);
    }

    fn end(&mut self, state: &State, outcome: Outcome) {
        match outcome {
            Outcome::Saved => self.turn_to(SAVED),
            Outcome::Lost => self.tell(REFUSAL, not_saved(Picture::Screenshot, state.language_hotel())),
        }
    }

    fn ask(&mut self, ctx: &mut Ctx, options: Options) {
        choice::mark(&mut self.window, &options);
        self.window.enable(SAVE, false);
        self.tell(STATUS, texts::for_hotel(ctx.state.language_hotel()).taking);
        self.shot = Shot::Asked;
        ctx.emit(Event::TakeScreenshot { options, purpose: Purpose::Show });
    }

    fn refuse(&mut self, state: &State, refusal: Refusal) {
        self.tell(REFUSAL, super::texts::for_hotel(state.language_hotel()).refusal(refusal));
        self.shot = Shot::Refused;
    }

    fn show(&mut self, state: &mut State, preview: Rgba) {
        let (width, height) = (preview.width as i32, preview.height as i32);
        if let Some(node) = self.window.node_mut(PREVIEW) {
            node.resize(width, height);
            node.rect.x = MARGIN + (ROOM.0 as i32 - width) / 2;
            node.rect.y = MARGIN + (ROOM.1 as i32 - height) / 2;
        }
        self.preview.show(&mut state.assets, preview);
    }

    fn follow(&mut self, state: &mut State) {
        match state.capture.screenshots.take(Purpose::Show) {
            Some(Ok(negative)) => self.shot = Shot::Developing(develop(negative)),
            Some(Err(refusal)) => self.refuse(state, refusal),
            None => {}
        }
        if let Shot::Developing(print) = &self.shot
            && let Ok(Print { whole, preview }) = print.try_recv()
        {
            let texts = texts::for_hotel(state.language_hotel());
            self.tell(STATUS, texts.measures(whole.width, whole.height));
            self.window.enable(SAVE, true);
            self.shot = Shot::Ready(whole);
            self.show(state, preview);
        }
        if let Shot::Ready(whole) = &self.shot
            && self.preview.is_lost(&state.assets)
        {
            let preview = print::preview(whole, ROOM);
            self.show(state, preview);
        }
    }
}

impl ScreenshotWindow {
    fn open(&mut self, ctx: &mut Ctx) {
        if ctx.state.room.is_none() {
            return;
        }
        if let Some(view) = &self.view {
            ctx.state.ui.activate(view.window.id());
            return;
        }
        self.view = View::open(ctx.state);
        self.ask(ctx);
    }

    fn close(&mut self, state: &mut State) {
        if let Some(mut view) = self.view.take() {
            view.preview.clear(&mut state.assets);
        }
    }

    fn ask(&mut self, ctx: &mut Ctx) {
        if let Some(view) = self.view.as_mut() {
            view.ask(ctx, self.options);
        }
    }

    fn click(&mut self, ctx: &mut Ctx, click: Click) {
        match click {
            Click::Close => self.close(ctx.state),
            Click::Layer(layer) if layer == self.options.layer => {}
            Click::Layer(layer) => {
                self.options.layer = layer;
                self.ask(ctx);
            }
            Click::Detail(detail) if detail.matters(&self.options) => {
                detail.turn(&mut self.options);
                self.ask(ctx);
            }
            Click::Detail(_) => {}
            Click::Again => self.ask(ctx),
            Click::Folder => open_downloads(),
            Click::Save => {
                if let Some(View { shot: Shot::Ready(whole), .. }) = &self.view {
                    let whole = Arc::clone(whole);
                    self.saving.write(move || whole);
                }
            }
        }
    }
}

impl Module<Client> for ScreenshotWindow {
    fn event(&mut self, ctx: &mut Ctx, event: &Event) {
        match *event {
            Event::OpenScreenshots => self.open(ctx),
            Event::RoomLeft => self.close(ctx.state),
            Event::Click { x, y } => {
                let Some(view) = self.view.as_ref() else { return };
                let path = panel::clicked(&view.window, &ctx.state.ui, x as i32, y as i32);
                if let Some(click) = path.and_then(|path| Click::of(&path)) {
                    self.click(ctx, click);
                }
            }
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _: f32) {
        let outcome = self.saving.follow(ctx);
        if let Some(view) = self.view.as_mut() {
            view.follow(ctx.state);
            if let Some(outcome) = outcome.filter(|_| matches!(view.shot, Shot::Ready(_))) {
                view.end(ctx.state, outcome);
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame) {
        let Some(view) = self.view.as_mut() else { return };
        let state = &mut *ctx.state;
        let Some(boot) = state.boot.as_ref() else { return };
        view.window.keep_inside(state.ui.desktop);
        let preview: Vec<_> = view.preview.quad(&mut state.assets).into_iter().collect();
        WindowPainter::new(&boot.content.ui, &mut state.assets, &mut state.text, &mut frame.overlay)
            .with_bitmaps(&[(PREVIEW, &preview)])
            .window(&mut view.window, &mut state.ui);
    }
}
