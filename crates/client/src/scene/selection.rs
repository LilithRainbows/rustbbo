use crate::engine::pick::Target;
use crate::host::{Ctx, Event};

pub fn select(ctx: &mut Ctx, target: Target) {
    ctx.state.selected = Some(target);
    ctx.state.selection_from_user_chooser = false;
    ctx.emit(Event::Selected(Some(target)));
}
