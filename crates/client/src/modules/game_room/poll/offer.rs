use proto::messages::{PollOffer, PollReject, PollStart};
use ui::window::Window;

use super::label;
use crate::host::Ctx;
use crate::windows::autosize;
use crate::windows::dialog::Dialog;
use crate::windows::path::{has, is_close};

const VIEW: &str = "poll_offer";
const HEADLINE: &str = "poll_offer_headline";
const SUMMARY: &str = "poll_offer_summary";
const SUMMARY_WRAPPER: &str = "poll_offer_summary_wrapper";
const OK: &str = "poll_offer_button_ok";
const LATER: &str = "poll_offer_button_later";
const CANCEL: &str = "poll_offer_button_cancel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    Started,
    Dismissed,
}

pub struct OfferDialog {
    poll_id: i32,
    pub dialog: Dialog,
    answered: bool,
}

impl OfferDialog {
    pub fn open(ctx: &mut Ctx, offer: PollOffer) -> Option<Self> {
        let mut window = Window::new(ctx.state.instantiate(VIEW)?);
        window.caption(HEADLINE, offer.headline);
        window.caption(SUMMARY, offer.summary);
        label(ctx, &mut window, OK, "ok");
        label(ctx, &mut window, CANCEL, "cancel");
        let height = |window: &Window| window.root.find(SUMMARY_WRAPPER).map_or(0, |wrapper| wrapper.rect.h);
        let shown = height(&window);
        let boot = ctx.state.boot.as_ref()?;
        autosize(&mut window, &boot.content.ui, &mut ctx.state.text);
        let grown = height(&window) - shown;
        let size = window.root.rect;
        window.root.resize(size.w, size.h + grown);
        window.arrange();
        Some(Self { poll_id: offer.id, dialog: Dialog::new(window), answered: false })
    }

    pub fn click(&mut self, ctx: &mut Ctx, path: &[String]) -> Option<Reply> {
        if self.answered {
            return None;
        }
        let reply = if has(path, OK) {
            ctx.post(&PollStart(self.poll_id));
            Reply::Started
        } else if has(path, CANCEL) || is_close(path) {
            ctx.post(&PollReject(self.poll_id));
            Reply::Dismissed
        } else if has(path, LATER) {
            Reply::Dismissed
        } else {
            return None;
        };
        self.answered = true;
        Some(reply)
    }
}
