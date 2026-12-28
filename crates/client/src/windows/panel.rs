use ui::window::{Frame, Window};

pub const WHEEL_STEP: i32 = 21;
const CLOSE: &str = "header_button_close";

pub fn clicked(window: &Window, frame: &Frame, x: i32, y: i32) -> Option<Vec<String>> {
    if !window.accepts(frame, x, y) {
        return None;
    }
    Some(window.hit(x, y).filter(|_| !window.is_disabled_at(x, y)).unwrap_or_default())
}

pub fn has(path: &[String], name: &str) -> bool {
    path.iter().any(|p| p == name)
}

pub fn is_close(path: &[String]) -> bool {
    has(path, CLOSE)
}

pub fn wheel(window: &mut Window, steps: i32, x: i32, y: i32) {
    window.scroll_at(x, y, -steps * WHEEL_STEP);
}
