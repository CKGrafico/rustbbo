use crate::engine::pick::Target;
use crate::host::{Ctx, Event};

pub fn select(ctx: &mut Ctx, target: Target) {
    ctx.state.selected = Some(target);
    ctx.emit(Event::Selected(Some(target)));
}
