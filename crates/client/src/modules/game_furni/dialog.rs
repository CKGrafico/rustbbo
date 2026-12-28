use ui::window::{Frame, Window};

use crate::host::{Event, State};
pub use crate::windows::dialog::fit_to_content;


pub struct Dialog {
    pub window: Window,
}

impl Dialog {
    pub fn new(window: Window) -> Self {
        Self { window }
    }

    pub fn open(mut window: Window, state: &mut State) -> Self {
        if let Some(boot) = state.boot.as_ref() {
            crate::windows::autosize(&mut window, &boot.content.ui, &mut state.text);
        }
        state.ui.activate(window.id());
        Self::new(window)
    }

    pub fn centered(mut window: Window, state: &mut State) -> Self {
        window.center(state.screen.size());
        Self::open(window, state)
    }

    pub fn from_view(state: &mut State, view: &str) -> Option<Self> {
        let window = Window::new(state.instantiate(view)?);
        Some(Self::centered(window, state))
    }

    pub fn fit(&mut self, state: &mut State) {
        if let Some(boot) = state.boot.as_ref() {
            crate::windows::autosize(&mut self.window, &boot.content.ui, &mut state.text);
        }
    }

    pub fn show_caption(&mut self, name: &str, text: &str) {
        if let Some(node) = self.window.node_mut(name) {
            node.set_caption(text);
        }
    }

    pub fn clicked(&mut self, frame: &Frame, event: &Event) -> Option<Vec<String>> {
        match *event {
            Event::Hover { x, y } => {
                self.window.hover(x as i32, y as i32, false);
                None
            }
            Event::Click { x, y } => {
                let (x, y) = (x as i32, y as i32);
                let reached = self.window.accepts(frame, x, y) && !self.window.is_disabled_at(x, y);
                reached.then(|| self.window.hit(x, y)).flatten()
            }
            _ => None,
        }
    }
}
