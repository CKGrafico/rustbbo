use std::io::Read;

use assets::fetch::Http;
use flate2::read::GzDecoder;
use platform::task;

use super::LOADERS;
use super::bundle::Bundle;
use super::includes::bundle_bytes;
use crate::engine::text::FontFace;

const MONO: &[u8] = include_bytes!("../../fonts/ubuntu_mono.json.gz");

pub fn mono_font() -> Result<text::Font, String> {
    let mut json = Vec::new();
    GzDecoder::new(MONO).read_to_end(&mut json).map_err(|e| e.to_string())?;
    text::Font::parse(&json).map_err(|e| e.to_string())
}

pub async fn load_fonts(http: &Http, root: &str) -> Result<Vec<(FontFace, text::Font)>, String> {
    let bundle = Bundle::load(http, root, "window-manager-com").await?;
    let loaded = task::gather(&FontFace::ALL, LOADERS, async |&face| (face, load_font(http, &bundle, face).await)).await;
    let mut fonts = Vec::with_capacity(loaded.len());
    for (face, font) in loaded {
        match font {
            Ok(font) => fonts.push((face, font)),
            Err(e) => log::warn!("font {}: {e}", face.asset()),
        }
    }
    Ok(fonts)
}

pub async fn load_deferred_font(http: &Http, root: &str, face: FontFace) -> Result<text::Font, String> {
    load_font(http, &Bundle::load(http, root, "window-manager-com").await?, face).await
}

async fn load_font(http: &Http, bundle: &Bundle, face: FontFace) -> Result<text::Font, String> {
    let bytes = bundle_bytes(http, bundle, face.asset()).await?;
    text::Font::parse(&bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_the_code_has_the_same_width() {
        let font = mono_font().expect("the font of the code");
        let advances: Vec<_> =
            ('!'..='~').chain(['ñ', 'é', '¿']).map(|letter| font.metric(letter as u32).and_then(|metric| metric.advance)).collect();
        assert!(advances.iter().all(|advance| *advance == Some(font.em_square / 2)), "{advances:?}");
        assert!(('!'..='~').all(|letter| font.supports(letter as u32)));
    }
}
