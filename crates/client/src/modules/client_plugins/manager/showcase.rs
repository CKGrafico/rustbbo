use std::cmp::Reverse;

use assets::image::Rgba;
use crossbeam_channel::Receiver;
use plugin_host::ListedPicture;

use super::shop::{Fit, Offer, Problem, Shop};
use crate::engine::assets::{AssetStore, Decoded};

const MOST: usize = 3;
const VIEW: (u32, u32) = (288, 147);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    pub id: String,
    pub at: usize,
    pub count: usize,
    pub asset: Option<String>,
    size: (u32, u32),
}

impl Feature {
    pub fn place(&self) -> String {
        covering(self.size, VIEW)
    }
}

pub fn covering((width, height): (u32, u32), (across, down): (u32, u32)) -> String {
    let middle = |room: u32, size: u32| (room as i32 - size as i32) / 2;
    format!("left: {}px; top: {}px; width: {width}px; height: {height}px", middle(across, width), middle(down, height))
}

pub fn times_to_cover((width, height): (u32, u32), room: (u32, u32)) -> u32 {
    (width / room.0.max(1)).min(height / room.1.max(1)).max(1)
}

enum Look {
    Unseen,
    Arriving(Receiver<Result<Rgba, Problem>>),
    Here((u32, u32)),
    Lost,
}

struct Shown {
    id: String,
    picture: ListedPicture,
    look: Look,
}

impl Shown {
    fn asset(&self) -> String {
        format!("plugin_feature/{}", self.id)
    }
}

#[derive(Default)]
pub struct Showcase {
    at: usize,
    shown: Vec<Shown>,
}

fn chosen(offers: &[Offer]) -> Vec<&Offer> {
    let mut chosen: Vec<&Offer> = offers.iter().filter(|offer| offer.fit == Fit::Fits && !offer.pictures.is_empty()).collect();
    chosen.sort_by_key(|offer| Reverse(offer.published));
    chosen.truncate(MOST);
    chosen
}

fn seen_of(picture: &ListedPicture) -> u32 {
    let size = (picture.width, picture.height);
    let times = times_to_cover(size, VIEW);
    let (width, height) = (size.0 / times, size.1 / times);
    if width < VIEW.0 || height < VIEW.1 { 0 } else { 100 * VIEW.0 * VIEW.1 / (width * height) }
}

fn best(offer: &Offer) -> &ListedPicture {
    let first = &offer.pictures[0];
    offer.pictures.iter().rev().max_by_key(|picture| seen_of(picture)).filter(|picture| seen_of(picture) > 0).unwrap_or(first)
}

impl Showcase {
    pub fn turn_to(&mut self, assets: &mut AssetStore, offers: &[Offer]) {
        let chosen = chosen(offers);
        let is_the_same =
            self.shown.iter().map(|shown| (&shown.id, &shown.picture)).eq(chosen.iter().map(|offer| (&offer.about.id, best(offer))));
        if is_the_same {
            return;
        }
        self.clear(assets);
        let shown = |offer: &Offer| Shown { id: offer.about.id.clone(), picture: best(offer).clone(), look: Look::Unseen };
        self.shown = chosen.into_iter().map(shown).collect();
    }

    pub fn follow(&mut self, assets: &mut AssetStore, shop: &Shop) -> bool {
        let Some(shown) = self.shown.get_mut(self.at) else { return false };
        match &shown.look {
            Look::Unseen => {
                let times = times_to_cover((shown.picture.width, shown.picture.height), VIEW);
                shown.look = Look::Arriving(shop.picture(&shown.picture, times));
                false
            }
            Look::Arriving(arriving) => match arriving.try_recv() {
                Ok(Ok(image)) => {
                    let size = (image.width, image.height);
                    assets.keep(&shown.asset(), Decoded::Image(image));
                    shown.look = Look::Here(size);
                    true
                }
                Ok(Err(_)) => {
                    shown.look = Look::Lost;
                    true
                }
                Err(_) => false,
            },
            Look::Here(_) | Look::Lost => false,
        }
    }

    pub fn feature(&self) -> Option<Feature> {
        let shown = self.shown.get(self.at)?;
        let size = if let Look::Here(size) = shown.look { Some(size) } else { None };
        Some(Feature {
            id: shown.id.clone(),
            at: self.at,
            count: self.shown.len(),
            asset: size.map(|_| shown.asset()),
            size: size.unwrap_or_default(),
        })
    }

    pub fn show(&mut self, at: usize) {
        self.at = at.min(self.shown.len().saturating_sub(1));
    }

    pub fn clear(&mut self, assets: &mut AssetStore) {
        for shown in self.shown.iter().filter(|shown| matches!(shown.look, Look::Here(_))) {
            assets.release(&shown.asset());
        }
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::super::shop::listing::{
        self,
        tests::{index, listed},
    };
    use super::*;

    #[test]
    fn a_picture_covers_its_room_reduced_by_whole_times_and_centred() {
        assert_eq!([(1140, 875), (500, 420), (200, 90)].map(|size| times_to_cover(size, VIEW)), [3, 1, 1]);
        assert_eq!(covering((380, 291), VIEW), "left: -46px; top: -72px; width: 380px; height: 291px");
        assert_eq!(covering((200, 90), VIEW), "left: 44px; top: 28px; width: 200px; height: 90px");
    }

    #[test]
    fn the_picture_that_is_seen_most_whole_is_the_one_shown() {
        let picture = |width, height| ListedPicture { file: String::new(), size: 1, sha256: String::new(), width, height };
        let seen = [(810, 90), (520, 692), (410, 210), (1140, 875)].map(|(width, height)| seen_of(&picture(width, height)));
        assert_eq!(seen, [0, 11, 49, 38]);
    }

    #[test]
    fn the_last_published_with_pictures_are_the_ones_in_sight() {
        let plugin = |id: &str, day: &str, has_picture: bool| {
            let path = plugin_host::picture_path("0123456789abcdef0123456789abcdef01234567", id, "1.png");
            let picture = format!(r#""pictures":[{{"file":"{path}","size":9,"sha256":"","width":20,"height":10}}],"#);
            let more = format!(r#""published":"{day}",{}"permissions""#, if has_picture { picture.as_str() } else { "" });
            listed(id, "", b"x").replace("\"permissions\"", &more)
        };
        let plugins = [
            plugin("bell", "2001-01-01", true),
            plugin("clock", "2005-01-01", false),
            plugin("lamp", "2003-01-01", true),
            plugin("map", "2002-01-01", true),
            plugin("rug", "2004-01-01", true),
        ];
        let offers = listing::read(1, &index(&plugins)).expect("a list").offers;
        assert_eq!(chosen(&offers).iter().map(|offer| offer.about.id.as_str()).collect::<Vec<_>>(), ["rug", "lamp", "map"]);
    }
}
