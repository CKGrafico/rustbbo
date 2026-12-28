use ui::window::Window;

use super::Wired;
use super::form::Control;
use super::style::StyleKind;
use crate::content::WIRED_SHADES;
use crate::host::{Ctx, State};

pub(super) fn load_layout(state: &State, kind: StyleKind) {
    let (StyleKind::Shaded(shade), Some(boot)) = (kind, state.boot.as_ref()) else { return };
    let index = shade.layout();
    let cell = &boot.content.ui.wired_styles.shades[index];
    if cell.get().is_none()
        && let Some(layout) = state.late_layout(WIRED_SHADES[index])
    {
        let _ = cell.set(layout);
    }
}

impl Wired {
    pub(super) fn follow_style(&mut self, ctx: &Ctx) {
        let wanted = ctx.state.wired_style.in_use(platform::clock::unix_millis());
        let Some(editor) = self.editor.as_mut().filter(|editor| editor.form.style.is_illumina() && editor.form.style != wanted) else {
            return;
        };
        load_layout(ctx.state, wanted);
        editor.form.style = wanted;
        for picker in editor.form.pickers_mut() {
            picker.set_palette(wanted.palette());
        }
        for control in &mut editor.form.controls {
            if let Control::Hierarchy(hierarchy) = control {
                hierarchy.close();
            }
        }
        self.window.iter_mut().chain(self.detached.iter_mut().flatten()).for_each(Window::crossfade);
        (self.menu_window, self.mode_menu, self.hierarchy_popup) = (None, None, None);
        self.dirty = true;
    }
}
