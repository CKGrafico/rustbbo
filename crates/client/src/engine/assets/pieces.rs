use ::assets::image::Rgba;
use render::TexRect;
use render::atlas::MAX_PICTURE_SIZE;

use super::origin::Origin;
use super::{AssetStore, Content, Decoded, Slot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    key: Box<str>,
    x: u32,
    y: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedPiece {
    pub tex: TexRect,
    pub x: i32,
    pub y: i32,
}

pub(super) fn fits_a_page(image: &Rgba) -> bool {
    image.width <= MAX_PICTURE_SIZE && image.height <= MAX_PICTURE_SIZE
}

fn cut(image: &Rgba, most: u32) -> impl Iterator<Item = (u32, u32, Rgba)> + '_ {
    let starts = move |length: u32| (0..length).step_by(most as usize);
    starts(image.height).flat_map(move |y| starts(image.width).map(move |x| (x, y))).map(move |(x, y)| {
        let (width, height) = ((image.width - x).min(most), (image.height - y).min(most));
        let row = |line: u32| {
            let start = ((y + line) as usize * image.width as usize + x as usize) * 4;
            &image.pixels[start..start + width as usize * 4]
        };
        (x, y, Rgba { width, height, pixels: (0..height).flat_map(row).copied().collect() })
    })
}

impl AssetStore {
    pub(super) fn adopt_pieces(&mut self, whole: &str, image: &Rgba) -> Vec<Piece> {
        cut(image, MAX_PICTURE_SIZE)
            .map(|(x, y, pixels)| {
                let key = format!("{whole}#{x},{y}").into_boxed_str();
                self.release(&key);
                self.adopt(&key, Decoded::Image(pixels));
                self.slots.insert(key.clone(), Slot::Loading(Some(Origin::Piece)));
                Piece { key, x, y }
            })
            .collect()
    }

    pub fn ask_again_for_lost_pieces(&mut self, key: &str) {
        let Some(Slot::Ready { content: Content::Pieces { pieces, .. }, .. }) = self.slots.get(key) else { return };
        if pieces.iter().any(|piece| !self.slots.contains_key(&piece.key)) {
            self.slots.remove(key);
        }
    }

    pub fn pieces(&self, key: &str) -> impl Iterator<Item = PlacedPiece> + '_ {
        let pieces = match self.slots.get(key) {
            Some(Slot::Ready { content: Content::Pieces { pieces, .. }, .. }) => pieces.as_slice(),
            _ => &[],
        };
        pieces.iter().filter_map(|piece| Some(PlacedPiece { tex: self.peek_image(&piece.key)?, x: piece.x as i32, y: piece.y as i32 }))
    }

    pub fn picture_size(&self, key: &str) -> Option<(u32, u32)> {
        match self.slots.get(key)? {
            Slot::Ready { content: Content::Pieces { size, .. }, last_used, .. } => {
                last_used.set(self.frame);
                Some(*size)
            }
            _ => self.peek_image(key).map(|tex| (u32::from(tex.w), u32::from(tex.h))),
        }
    }
}

#[cfg(test)]
mod tests {
    use ::assets::fetch::Http;

    use super::*;

    fn numbered(width: u32, height: u32) -> Rgba {
        Rgba { width, height, pixels: (0..width * height).flat_map(u32::to_le_bytes).collect() }
    }

    #[test]
    fn a_picture_is_cut_without_losing_or_repeating_a_pixel() {
        let whole = numbered(7, 5);
        let mut joined = vec![0; whole.pixels.len()];
        let mut sizes = Vec::new();
        for (x, y, piece) in cut(&whole, 3) {
            sizes.push((x, y, piece.width, piece.height));
            for (line, row) in (y..).zip(piece.pixels.chunks_exact(piece.width as usize * 4)) {
                let start = ((line * whole.width + x) * 4) as usize;
                joined[start..start + row.len()].copy_from_slice(row);
            }
        }
        assert_eq!(sizes, [(0, 0, 3, 3), (3, 0, 3, 3), (6, 0, 1, 3), (0, 3, 3, 2), (3, 3, 3, 2), (6, 3, 1, 2)]);
        assert_eq!(joined, whole.pixels);
    }

    #[test]
    fn a_picture_that_lost_a_piece_is_asked_for_again() {
        let mut assets = AssetStore::new(Http::new(None), 0, 0);
        let image = Rgba { width: MAX_PICTURE_SIZE + 1, height: 1, pixels: vec![255; (MAX_PICTURE_SIZE as usize + 1) * 4] };
        assert!(!fits_a_page(&image));
        let pieces = assets.adopt_pieces("sky", &image);
        assert_eq!(pieces.iter().map(|piece| piece.x).collect::<Vec<_>>(), [0, MAX_PICTURE_SIZE]);
        let last = pieces[1].key.clone();
        let content = Content::Pieces { size: (image.width, image.height), pieces };
        assets.slots.insert("sky".into(), Slot::Ready { content, region: None, last_used: 0.into(), origin: Origin::Piece });
        assets.ask_again_for_lost_pieces("sky");
        assert_eq!(assets.picture_size("sky"), Some((MAX_PICTURE_SIZE + 1, 1)));
        assets.release(&last);
        assets.ask_again_for_lost_pieces("sky");
        assert!(!assets.contains("sky"));
    }
}
