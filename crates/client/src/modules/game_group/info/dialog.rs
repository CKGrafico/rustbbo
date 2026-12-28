use ui::window::Window;

#[derive(Default)]
pub(super) struct Dialog {
    pub(super) window: Option<Window>,
    pub(super) placed: bool,
}

impl Dialog {
    pub(super) fn visible(&self) -> bool {
        self.window.as_ref().is_some_and(|w| w.visible)
    }

    pub(super) fn close(&mut self) {
        if let Some(w) = self.window.as_mut() {
            w.visible = false;
        }
    }

    pub(super) fn center(&mut self, screen: (i32, i32)) {
        if self.placed {
            return;
        }
        if let Some(w) = self.window.as_mut() {
            w.center(screen);
            self.placed = true;
        }
    }
}
