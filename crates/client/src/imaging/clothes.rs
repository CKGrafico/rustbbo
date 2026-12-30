use assets::gamedata::Gamedata;
use avatar::figure::{FigureMap, FigurePart, LibraryId};
use avatar::kind;
use avatar::kind::PartKind;
use render::{Quad, TexRect};

use crate::content::AvatarContent;
use crate::engine::assets::AssetStore;

pub const DOWNLOAD_ICON: &str = "avatar_editor_avatar_editor_download_icon";
const THUMB_DIRECTIONS: [u8; 6] = [2, 6, 0, 4, 3, 1];
const DRAW_ORDER: [PartKind; 33] = [
    kind!("mcu"),
    kind!("li"),
    kind!("lh"),
    kind!("ls"),
    kind!("lc"),
    kind!("mcl"),
    kind!("ptl"),
    kind!("bd"),
    kind!("sh"),
    kind!("lg"),
    kind!("ch"),
    kind!("ca"),
    kind!("cc"),
    kind!("cp"),
    kind!("mc"),
    kind!("pt"),
    kind!("wa"),
    kind!("rh"),
    kind!("rs"),
    kind!("rc"),
    kind!("mcr"),
    kind!("ptr"),
    kind!("hd"),
    kind!("fc"),
    kind!("ey"),
    kind!("hr"),
    kind!("hrb"),
    kind!("fa"),
    kind!("ea"),
    kind!("ha"),
    kind!("he"),
    kind!("ri"),
    kind!("mco"),
];

#[derive(Debug, Clone, Copy)]
pub struct Garment<'a> {
    pub kind: PartKind,
    pub set: u32,
    pub colors: Option<&'a [Option<u32>]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    Loading,
    Missing,
}

#[derive(Debug, Default)]
pub struct Drawn {
    pub quads: Vec<Quad>,
    pub size: (i32, i32),
    pub sheets: Vec<(Box<str>, TexRect)>,
}

struct PartAsset {
    tex: TexRect,
    rect: [i32; 4],
    flip: bool,
    library: Box<str>,
    sheet: TexRect,
}

fn set_libraries(map: &FigureMap, parts: &[FigurePart]) -> Vec<LibraryId> {
    let mut libraries = Vec::new();
    for library in parts.iter().flat_map(|part| map.libraries(part.kind, part.id)) {
        if !libraries.contains(&library) {
            libraries.push(library);
        }
    }
    libraries
}

pub fn bounds(rects: impl Iterator<Item = [i32; 4]>) -> Option<[i32; 4]> {
    rects.filter(|r| r[2] > 0 && r[3] > 0).fold(None, |acc: Option<[i32; 4]>, r| {
        Some(match acc {
            None => r,
            Some(a) => {
                let (x0, y0) = (a[0].min(r[0]), a[1].min(r[1]));
                let (x1, y1) = ((a[0] + a[2]).max(r[0] + r[2]), (a[1] + a[3]).max(r[1] + r[3]));
                [x0, y0, x1 - x0, y1 - y0]
            }
        })
    })
}

fn asset(avatar: &AvatarContent, assets: &AssetStore, part: &FigurePart, libraries: &[LibraryId], direction: u8) -> Option<PartAsset> {
    let name = format!("h_std_{}_{}_{}_0", part.kind, part.id, direction);
    libraries.iter().find_map(|&library| {
        let library = avatar.map.name(library);
        let loaded = assets.peek(library)?;
        let (frame, sheet) = (loaded.library.asset(&name)?, loaded.sheet?);
        let tex = sheet.sub(frame.x, frame.y, frame.w, frame.h)?;
        let (left, top) = frame.draw_offset();
        Some(PartAsset { tex, rect: [left, top, frame.w as i32, frame.h as i32], flip: frame.flip_h, library: library.into(), sheet })
    })
}

fn request_libraries(avatar: &AvatarContent, gamedata: &Gamedata, assets: &mut AssetStore, parts: &[FigurePart]) -> bool {
    let map = &avatar.map;
    let mut ready = true;
    for library in parts.iter().flat_map(|part| map.libraries(part.kind, part.id)) {
        let (name, revision) = (map.name(library), map.revision(library));
        ready &= assets.library(name, || gamedata.figure_url(name, revision)).is_some() || assets.is_failed(name);
    }
    ready
}

pub fn draw_garment(avatar: &AvatarContent, gamedata: &Gamedata, assets: &mut AssetStore, garment: Garment) -> Result<Drawn, Absence> {
    let (_, set) = avatar.figure.set(garment.kind, garment.set).filter(|(_, set)| !set.parts.is_empty()).ok_or(Absence::Missing)?;
    if !request_libraries(avatar, gamedata, assets, &set.parts) {
        return Err(Absence::Loading);
    }
    let libraries = set_libraries(&avatar.map, &set.parts);
    let placed = |parts: &[FigurePart]| {
        let mut direction = None;
        let mut found = Vec::with_capacity(parts.len());
        for part in parts {
            let seen = match direction {
                Some(direction) => asset(avatar, assets, part, &libraries, direction),
                None => THUMB_DIRECTIONS.iter().find_map(|&looked| {
                    let seen = asset(avatar, assets, part, &libraries, looked)?;
                    direction = Some(looked);
                    Some(seen)
                }),
            };
            found.extend(seen.map(|seen| (part.color_index, seen)));
        }
        found
    };
    let area = bounds(placed(&set.parts).iter().map(|(_, asset)| asset.rect)).ok_or(Absence::Missing)?;
    let mut sorted = set.parts.clone();
    sorted.sort_by_key(|part| (DRAW_ORDER.iter().position(|kind| *kind == part.kind).map_or(-1, |at| at as i32), part.index));
    let mut drawn = Drawn { size: (area[2], area[3]), ..Drawn::default() };
    for (color_index, asset) in placed(&sorted) {
        let layer = usize::from(color_index).checked_sub(1);
        let tint = garment.colors.zip(layer).and_then(|(colors, layer)| colors.get(layer).copied().flatten()).unwrap_or(0xFF_FF_FF);
        let (x, y) = ((asset.rect[0] - area[0]) as f32, (asset.rect[1] - area[1]) as f32);
        drawn.quads.push(Quad::sprite(asset.tex, x, y, asset.flip).tint(tint, u8::MAX));
        drawn.sheets.push((asset.library, asset.sheet));
    }
    Ok(drawn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_back_of_a_hair_is_looked_for_where_its_front_is() {
        let map =
            FigureMap::parse(r#"<map><lib id="hair" revision="1"><part id="5" type="hr"/><part id="6" type="hr"/></lib></map>"#).unwrap();
        let part = |kind, id| FigurePart { kind, id, color_index: 0, index: 0 };
        let parts = [part(kind!("hrb"), 5), part(kind!("hr"), 5), part(kind!("hr"), 6)];
        assert_eq!(set_libraries(&map, &parts), [map.find("hair").unwrap()]);
        assert!(set_libraries(&map, &parts[..1]).is_empty());
    }

    #[test]
    fn bounds_skip_empty_rectangles() {
        assert_eq!(bounds([[0, 0, 0, 0], [-3, -4, 10, 10], [2, 2, 10, 2]].into_iter()), Some([-3, -4, 15, 10]));
        assert_eq!(bounds([[1, 1, 0, 5]].into_iter()), None);
    }
}
