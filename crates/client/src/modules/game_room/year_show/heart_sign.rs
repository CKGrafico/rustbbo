use proto::wire::Writer;
use ui::window::Window;

use super::stage::HEART_SIGN;
use crate::host::{Ctx, Event, Frame};
use crate::windows::WindowPainter;

const VIEW: &str = "heart_sign";
const ENABLED: &str = "avatar.signs.enabled";
const FROM_THE_BOTTOM: i32 = 132;
const COLOR: u32 = 0xFF2D_2A27;
const LIT: u32 = 0xFF48_A4CD;

pub struct HeartSign {
    window: Window,
}

impl HeartSign {
    pub fn open(ctx: &mut Ctx) -> Option<Self> {
        let is_enabled = ctx.state.boot.as_ref().is_some_and(|boot| boot.gamedata.variables.boolean(ENABLED));
        let root = ctx.state.instantiate(VIEW).filter(|_| is_enabled && !ctx.state.spectator.is_watching())?;
        Some(Self { window: Window::new(root) })
    }

    pub fn raise(&mut self, ctx: &mut Ctx, event: &Event) -> bool {
        match *event {
            Event::Hover { x, y } => {
                let is_lit = self.window.accepts(&ctx.state.ui, x as i32, y as i32);
                self.window.root.colorize(if is_lit { LIT } else { COLOR });
                false
            }
            Event::Click { x, y } if self.window.accepts(&ctx.state.ui, x as i32, y as i32) => {
                ctx.send("Sign", |w: &mut Writer| {
                    w.int(HEART_SIGN as i32);
                });
                true
            }
            _ => false,
        }
    }

    pub fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame) {
        let Some(boot) = ctx.state.boot.clone() else { return };
        let state = &mut *ctx.state;
        let (width, height) = state.screen.size();
        let across = f64::from(width - self.window.root.rect.w) / 2.0;
        self.window.origin = (across.round() as i32, height - FROM_THE_BOTTOM);
        WindowPainter::new(&boot.content.ui, &mut state.assets, &mut state.text, &mut frame.overlay)
            .window(&mut self.window, &mut state.ui);
    }
}
