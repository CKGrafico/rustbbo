use std::path::PathBuf;

use assets::image::{Rgba, averaged};
use crossbeam_channel::Receiver;
use plugin_host::{ListedPicture, PackedPicture};
use ui::window::Window;

use super::shelf::Shelf;
use super::shop::{Problem, Shop, packed_picture};
use super::showcase::{covering, times_to_cover};
use crate::engine::assets::{AssetStore, Decoded};
use crate::host::{Ctx, Event, State};
use crate::windows::panel::clicked;
use crate::windows::path::is_close;

const VIEW: &str = "plugin_picture";
const WHOLE: &str = "whole";
const ALONE: (u32, u32) = (504, 250);
const BESIDE: (u32, u32) = (404, 246);
const THUMB_HEIGHT: i32 = 58;
const THUMB_GAP: i32 = 4;
const AROUND: (i32, i32) = (40, 80);
const FRAME: (i32, i32) = (6, 40);

type Arriving = Receiver<Result<Rgba, Problem>>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Print {
    Listed(ListedPicture),
    Packed { path: PathBuf, picture: PackedPicture },
}

impl Print {
    fn all(shop: &Shop, shelf: &Shelf, plugin: &str) -> Vec<Self> {
        let listed = shop.offer(plugin).map(|offer| offer.pictures.as_slice()).unwrap_or_default();
        if !listed.is_empty() {
            return listed.iter().cloned().map(Self::Listed).collect();
        }
        let Some(installed) = shelf.find(plugin) else { return Vec::new() };
        let packed = installed.summary.iter().flat_map(|summary| &summary.pictures);
        packed.map(|picture| Self::Packed { path: installed.path.clone(), picture: picture.clone() }).collect()
    }

    fn sides(&self) -> (u32, u32) {
        match self {
            Self::Listed(picture) => (picture.width, picture.height),
            Self::Packed { picture, .. } => (picture.width, picture.height),
        }
    }

    fn get(&self, shop: &Shop, times: u32) -> Arriving {
        match self {
            Self::Listed(picture) => shop.picture(picture, times),
            Self::Packed { path, picture } => packed_picture(path.clone(), picture.clone(), times),
        }
    }
}

enum Look {
    Unseen,
    Arriving(Arriving),
    Here((u32, u32)),
    Lost,
}

struct Shown {
    picture: Print,
    look: Look,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thumb {
    pub height: i32,
    pub asset: Option<String>,
    size: (u32, u32),
}

impl Thumb {
    pub const WIDTH: i32 = 92;

    pub fn place(&self, (width, height): (i32, i32)) -> String {
        covering(self.size, (width.max(0) as u32, height.max(0) as u32))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
    pub room: (u32, u32),
    pub size: (u32, u32),
    pub asset: Option<String>,
    pub is_lost: bool,
    pub is_reduced: bool,
    pub at: usize,
    pub thumbs: Vec<Thumb>,
}

#[derive(Default)]
pub struct Gallery {
    plugin: String,
    at: usize,
    shown: Vec<Shown>,
    viewer: Option<Viewer>,
}

struct Viewer {
    window: Window,
    asset: String,
    arriving: Option<Arriving>,
}

fn times(picture: &Print, room: (u32, u32)) -> u32 {
    let (width, height) = picture.sides();
    width.div_ceil(room.0.max(1)).max(height.div_ceil(room.1.max(1))).max(1)
}

fn size(picture: &Print, times: u32) -> (u32, u32) {
    let (width, height) = picture.sides();
    (width / times, height / times)
}

impl Gallery {
    fn asset(&self, at: usize) -> String {
        format!("plugin_picture/{}/{at}", self.plugin)
    }

    pub fn turn_to(&mut self, assets: &mut AssetStore, (shop, shelf): (&Shop, &Shelf), plugin: Option<&str>) {
        let pictures = plugin.map(|id| Print::all(shop, shelf, id)).unwrap_or_default();
        if plugin.unwrap_or_default() == self.plugin && self.shown.iter().map(|shown| &shown.picture).eq(&pictures) {
            return;
        }
        self.clear(assets);
        self.plugin = plugin.unwrap_or_default().to_owned();
        self.shown = pictures.into_iter().map(|picture| Shown { picture, look: Look::Unseen }).collect();
    }

    pub fn follow(&mut self, assets: &mut AssetStore, shop: &Shop) -> bool {
        self.viewer.take_if(|viewer| !viewer.follow(assets));
        let arrived = (0..self.shown.len()).filter(|&at| self.receive(assets, at)).count();
        let room = self.room();
        for shown in self.shown.iter_mut().filter(|shown| matches!(shown.look, Look::Unseen)) {
            shown.look = Look::Arriving(shown.picture.get(shop, times(&shown.picture, room)));
        }
        arrived > 0
    }

    fn room(&self) -> (u32, u32) {
        if self.shown.len() > 1 { BESIDE } else { ALONE }
    }

    fn thumb_height(&self) -> i32 {
        let count = self.shown.len().max(1) as i32;
        ((BESIDE.1 as i32 - THUMB_GAP * (count - 1)) / count).min(THUMB_HEIGHT)
    }

    fn small(&self, at: usize) -> String {
        format!("{}/small", self.asset(at))
    }

    fn receive(&mut self, assets: &mut AssetStore, at: usize) -> bool {
        let Look::Arriving(arriving) = &self.shown[at].look else { return false };
        let Ok(result) = arriving.try_recv() else { return false };
        self.shown[at].look = match result {
            Ok(image) => {
                let times = times_to_cover((image.width, image.height), (Thumb::WIDTH as u32, self.thumb_height() as u32));
                let small = averaged(&image, times);
                let size = (small.width, small.height);
                if self.shown.len() > 1 {
                    assets.keep(&self.small(at), Decoded::Image(small));
                }
                assets.keep(&self.asset(at), Decoded::Image(image));
                Look::Here(size)
            }
            Err(_) => Look::Lost,
        };
        true
    }

    fn thumbs(&self) -> Vec<Thumb> {
        if self.shown.len() < 2 {
            return Vec::new();
        }
        let thumb = |(at, shown): (usize, &Shown)| {
            let size = if let Look::Here(size) = shown.look { Some(size) } else { None };
            Thumb { height: self.thumb_height(), asset: size.map(|_| self.small(at)), size: size.unwrap_or_default() }
        };
        self.shown.iter().enumerate().map(thumb).collect()
    }

    pub fn stage(&self) -> Option<Stage> {
        let shown = self.shown.get(self.at)?;
        let room = self.room();
        let times = times(&shown.picture, room);
        let highest = self.shown.iter().map(|shown| size(&shown.picture, self::times(&shown.picture, room)).1).max()?;
        Some(Stage {
            room: (room.0, if self.shown.len() > 1 { room.1 } else { (highest + 16).min(room.1) }),
            size: size(&shown.picture, times),
            asset: matches!(shown.look, Look::Here(_)).then(|| self.asset(self.at)),
            is_lost: matches!(shown.look, Look::Lost),
            is_reduced: times > 1,
            at: self.at,
            thumbs: self.thumbs(),
        })
    }

    pub fn show(&mut self, at: usize) {
        self.at = at.min(self.shown.len().saturating_sub(1));
    }

    pub fn clear(&mut self, assets: &mut AssetStore) {
        self.close_viewer(assets);
        for (at, shown) in self.shown.iter().enumerate() {
            if matches!(shown.look, Look::Here(_)) {
                assets.release(&self.asset(at));
                assets.release(&self.small(at));
            }
        }
        *self = Self::default();
    }

    pub fn enlarge(&mut self, ctx: &mut Ctx, shop: &Shop, title: &str) {
        self.close_viewer(&mut ctx.state.assets);
        let Some(shown) = self.shown.get(self.at) else { return };
        let asset = format!("plugin_picture/{}/{WHOLE}", self.plugin);
        self.viewer = Viewer::open(ctx.state, shop, &shown.picture, title, asset);
    }

    pub fn close_viewer(&mut self, assets: &mut AssetStore) {
        if let Some(viewer) = self.viewer.take()
            && viewer.arriving.is_none()
        {
            assets.release(&viewer.asset);
        }
    }

    pub fn viewer_mut(&mut self) -> Option<&mut Window> {
        self.viewer.as_mut().map(|viewer| &mut viewer.window)
    }

    pub fn takes(&mut self, ctx: &mut Ctx, event: &Event) -> bool {
        let Some(viewer) = &mut self.viewer else { return false };
        let window = &mut viewer.window;
        match *event {
            Event::Press { x, y } => return window.accepts(&ctx.state.ui, x as i32, y as i32),
            Event::Click { x, y } => {
                let Some(path) = clicked(window, &ctx.state.ui, x as i32, y as i32) else { return false };
                if is_close(&path) {
                    self.close_viewer(&mut ctx.state.assets);
                }
                return true;
            }
            _ => {}
        }
        false
    }
}

impl Viewer {
    fn open(state: &mut State, shop: &Shop, picture: &Print, title: &str, asset: String) -> Option<Self> {
        let boot = state.boot.clone()?;
        let desktop = state.screen.size();
        let room = ((desktop.0 - AROUND.0).max(1) as u32, (desktop.1 - AROUND.1).max(1) as u32);
        let times = times(picture, room);
        let (width, height) = size(picture, times);
        let captions = [(VIEW, title.to_owned())];
        let mut window = state.views.window(VIEW, &boot.content.ui, &boot.gamedata.texts, &mut state.text, &captions)?;
        window.node_mut(WHOLE)?.set_image(asset.as_str());
        window.root.resize(width as i32 + FRAME.0, height as i32 + FRAME.1);
        window.arrange();
        window.center(desktop);
        state.ui.activate(window.id());
        Some(Self { window, asset, arriving: Some(picture.get(shop, times)) })
    }

    fn follow(&mut self, assets: &mut AssetStore) -> bool {
        match self.arriving.as_ref().and_then(|arriving| arriving.try_recv().ok()) {
            Some(Ok(image)) => {
                self.arriving = None;
                assets.keep(&self.asset, Decoded::Image(image));
                true
            }
            Some(Err(_)) => false,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, height: u32) -> Print {
        Print::Listed(ListedPicture { file: String::new(), size: 1, sha256: String::new(), width, height })
    }

    #[test]
    fn a_picture_is_reduced_by_whole_times_until_it_fits() {
        assert_eq!(times(&picture(300, 200), BESIDE), 1, "a small one is shown as it is");
        assert_eq!((times(&picture(1100, 720), BESIDE), size(&picture(1100, 720), 3)), (3, (366, 240)));
        assert_eq!(times(&picture(400, 1000), BESIDE), 5);
    }

    #[test]
    fn several_pictures_leave_room_for_the_small_ones_and_one_alone_does_not() {
        let gallery = |count: usize| {
            let shown = (0..count).map(|_| Shown { picture: picture(400, 200), look: Look::Unseen }).collect();
            Gallery { shown, ..Gallery::default() }.stage().expect("a picture")
        };
        assert_eq!((gallery(1).room, gallery(1).thumbs.len()), ((ALONE.0, 216), 0));
        let several = gallery(4);
        assert_eq!((several.room, several.thumbs.len()), (BESIDE, 4));
        assert!(several.thumbs.iter().map(|thumb| thumb.height + THUMB_GAP).sum::<i32>() - THUMB_GAP <= BESIDE.1 as i32);
    }
}
