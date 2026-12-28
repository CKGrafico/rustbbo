use ui::window::CLOSE_BUTTON;

pub fn has(path: &[String], name: &str) -> bool {
    path.iter().any(|part| part == name)
}

pub fn is_close(path: &[String]) -> bool {
    has(path, CLOSE_BUTTON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_is_on_every_element_it_went_through() {
        let path = ["frame", "titlebar", CLOSE_BUTTON].map(String::from);
        assert!(has(&path, "titlebar") && is_close(&path));
        assert!(!has(&path, "title") && !is_close(&path[..2]));
    }
}
