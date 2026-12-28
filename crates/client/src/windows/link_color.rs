use ui::property;
use ui::window::Window;

const NORMAL: &str = "0xffffff";
const HIGHLIGHT: &str = "0xbae1f9";

pub fn hover(window: &mut Window, region: &str, label: &str, (x, y): (i32, i32)) {
    let over = window.rect_of(region).is_some_and(|area| area.contains(x, y));
    let color = if over { HIGHLIGHT } else { NORMAL };
    if let Some(label) = window.node_mut(label).filter(|label| label.var(property::TEXT_COLOR) != Some(color)) {
        label.set_text_color(color);
    }
}
