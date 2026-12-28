use ui::window::{Frame, Window};

const WHEEL_STEP: i32 = 21;

pub fn clicked(window: &Window, frame: &Frame, x: i32, y: i32) -> Option<Vec<String>> {
    if !window.accepts(frame, x, y) {
        return None;
    }
    Some(window.hit(x, y).filter(|_| !window.is_disabled_at(x, y)).unwrap_or_default())
}

pub fn wheel_distance(steps: i32) -> i32 {
    -steps * WHEEL_STEP
}
