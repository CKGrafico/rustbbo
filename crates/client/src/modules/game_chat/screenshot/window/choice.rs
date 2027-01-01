use ui::window::Window;

use crate::scene::screenshot::{Extent, Layer, Options};
use crate::windows::path::{has, is_close};

const PALE: f32 = 0.4;

pub const LAYERS: [(&str, Layer); 4] =
    [("layer_all", Layer::All), ("layer_room", Layer::NoAvatars), ("layer_avatars", Layer::Avatars), ("layer_me", Layer::Me)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Me,
    Shadows,
    Background,
    View,
    Cropped,
}

pub const DETAILS: [(&str, Detail); 5] = [
    ("has_me", Detail::Me),
    ("has_shadows", Detail::Shadows),
    ("has_background", Detail::Background),
    ("is_view", Detail::View),
    ("is_cropped", Detail::Cropped),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    Close,
    Layer(Layer),
    Detail(Detail),
    Again,
    Save,
    Folder,
}

impl Detail {
    pub fn matters(self, options: &Options) -> bool {
        match self {
            Self::Me => matches!(options.layer, Layer::All | Layer::Avatars),
            Self::Shadows => options.layer != Layer::NoAvatars,
            Self::Background | Self::View | Self::Cropped => true,
        }
    }

    pub fn is_on(self, options: &Options) -> bool {
        match self {
            Self::Me => !options.hides_me,
            Self::Shadows => !options.hides_shadows,
            Self::Background => options.has_background,
            Self::View => options.extent == Extent::View,
            Self::Cropped => options.crops,
        }
    }

    pub fn turn(self, options: &mut Options) {
        match self {
            Self::Me => options.hides_me = !options.hides_me,
            Self::Shadows => options.hides_shadows = !options.hides_shadows,
            Self::Background => options.has_background = !options.has_background,
            Self::View => options.extent = if options.extent == Extent::View { Extent::Room } else { Extent::View },
            Self::Cropped => options.crops = !options.crops,
        }
    }
}

impl Click {
    pub fn of(path: &[String]) -> Option<Self> {
        if is_close(path) {
            return Some(Self::Close);
        }
        let layer = LAYERS.iter().find(|(name, _)| has(path, name)).map(|&(_, layer)| Self::Layer(layer));
        let detail = || DETAILS.iter().find(|(name, _)| has(path, name)).map(|&(_, detail)| Self::Detail(detail));
        let button = || {
            [("again", Self::Again), ("save", Self::Save), ("folder", Self::Folder)]
                .into_iter()
                .find(|(name, _)| has(path, name))
                .map(|(_, click)| click)
        };
        layer.or_else(detail).or_else(button)
    }
}

pub fn mark(window: &mut Window, options: &Options) {
    for (name, layer) in LAYERS {
        window.select(&format!("{name}_mark"), options.layer == layer);
    }
    for (name, detail) in DETAILS {
        window.select(&format!("{name}_mark"), detail.is_on(options));
        let blend = if detail.matters(options) { 1.0 } else { PALE };
        for part in window.node_mut(name).into_iter().flat_map(|row| &mut row.children) {
            part.blend = blend;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_detail_goes_and_comes_back() {
        for (_, detail) in DETAILS {
            let mut options = Options::default();
            let before = detail.is_on(&options);
            detail.turn(&mut options);
            assert_ne!(detail.is_on(&options), before, "{detail:?}");
            detail.turn(&mut options);
            assert_eq!(options, Options::default(), "{detail:?}");
        }
    }

    #[test]
    fn what_changes_nothing_cannot_be_chosen() {
        let matters = |detail: Detail, layer| detail.matters(&Options { layer, ..Options::default() });
        assert!(matters(Detail::Me, Layer::All) && matters(Detail::Me, Layer::Avatars));
        assert!(!matters(Detail::Me, Layer::Me) && !matters(Detail::Me, Layer::NoAvatars));
        assert!(matters(Detail::Shadows, Layer::Me) && !matters(Detail::Shadows, Layer::NoAvatars));
    }

    #[test]
    fn a_click_is_known_by_the_row_it_goes_through() {
        let click = |names: &[&str]| Click::of(&names.iter().map(|&name| name.to_owned()).collect::<Vec<_>>());
        assert_eq!(click(&["layer_me", "layer_me_label"]), Some(Click::Layer(Layer::Me)));
        assert_eq!(click(&["has_me", "has_me_mark"]), Some(Click::Detail(Detail::Me)));
        assert_eq!((click(&["save"]), click(&["preview_back"])), (Some(Click::Save), None));
    }
}
