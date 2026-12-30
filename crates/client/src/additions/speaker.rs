use ui::layout::Node;

use crate::host::State;

const LIGHT: &str = "plugin_signature";
const DARK: &str = "plugin_signature_dark";
const WORDS: &str = "signature_words";
const ICON: &str = "signature_icon";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaker {
    pub name: String,
    pub words: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Light,
    Dark,
}

impl Speaker {
    pub fn signature(&self, state: &mut State, ground: Ground) -> Option<Node> {
        let mut signature = state.instantiate(if ground == Ground::Dark { DARK } else { LIGHT })?;
        if let Some(words) = signature.find_mut(WORDS) {
            words.caption.clone_from(&self.words);
        }
        match &self.icon {
            Some(icon) => signature.find_mut(ICON)?.set_image(icon.as_str()),
            None => _ = signature.take(ICON),
        }
        Some(signature)
    }
}
