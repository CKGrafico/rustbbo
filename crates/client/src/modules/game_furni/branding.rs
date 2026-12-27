use render::TexRect;
use room::furni::FurniVisualization;

use crate::engine::assets::{AssetStore, PlacedPiece};

pub fn branded_image(assets: &mut AssetStore, visual: &mut FurniVisualization, pieces: &mut Vec<PlacedPiece>) -> Option<TexRect> {
    pieces.clear();
    let (size, image) = {
        let branding = visual.branding()?;
        let url = branding.url()?;
        assets.ask_again_for_lost_pieces(url);
        assets.request_image(url, || Some(url.to_string()));
        let shown = if visual.branding_half() {
            let key = branding.half_key();
            assets.ask_again_for_lost_pieces(key);
            assets.request_half_image(key, || Some(url.to_string()));
            key
        } else {
            url
        };
        pieces.extend(assets.pieces(shown));
        (assets.picture_size(url), assets.peek_image(shown))
    };
    visual.set_branding_image(size);
    image
}
