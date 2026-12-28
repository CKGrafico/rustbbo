use jiff::Timestamp;
use jiff::tz::TimeZone;
use render::{Quad, TexRect};
use ui::layout::Node;
use ui::param::PARENT_CONTEXT;
use ui::skin::Rect;

use crate::content::UiContent;
use crate::engine::assets::AssetStore;

pub const SLOT: &str = "wired_holidays_backdrop";
const FRAMES_PER_SECOND: i64 = 16;
const SKY: (i32, i32) = (768, 160);
const SNOW: (i32, i32) = (768, 448);
const SHADE: (i32, i32) = (108, 56);
const SNOW_SWAY: i32 = 8;
const SNOW_SWING: f64 = 7.0;
const SNOW_PERIOD: f64 = 27.0;
const SNOW_TILE: i64 = 64;
const NAMES_MARGIN: i32 = 94;
const TALL: i32 = 72;
const WIDE: i32 = 360;
const BEHIND_NAMES: f32 = 0.2;
const DECEMBER: i8 = 12;
const JANUARY: i8 = 1;
const FIRST_DAY_OF_THE_CITY: i8 = 26;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenery {
    Village,
    City,
}

struct Show {
    picture: &'static str,
    sheet: (i32, i32),
    cell: (i32, i32),
    seconds: i64,
    rows: i64,
}

const FIREWORKS: Show = Show { picture: "wired_holidays_fireworks_png", sheet: (1152, 144), cell: (48, 48), seconds: 6, rows: 1 };
const CELEBRATION: Show = Show { picture: "wired_holidays_celebration_png", sheet: (1536, 1024), cell: (96, 64), seconds: 15, rows: 4 };

impl Scenery {
    pub fn at(now: i64) -> Self {
        let Ok(moment) = Timestamp::from_millisecond(now) else { return Self::Village };
        let today = moment.to_zoned_datetime(TimeZone::UTC).date();
        let is_new_year = today.month() == JANUARY || (today.month() == DECEMBER && today.day() >= FIRST_DAY_OF_THE_CITY);
        if is_new_year { Self::City } else { Self::Village }
    }

    fn sky(self) -> &'static str {
        match self {
            Self::Village => "wired_holidays_sky_png",
            Self::City => "wired_holidays_city_png",
        }
    }

    fn show(self) -> &'static Show {
        match self {
            Self::Village => &FIREWORKS,
            Self::City => &CELEBRATION,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    picture: &'static str,
    from: (i32, i32),
    to: Rect,
    opacity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Names {
    pub area: Rect,
    pub has_sources: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backdrop {
    size: (i32, i32),
    names: Names,
    covers_the_banner: bool,
}

fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = ((a.x + a.w).min(b.x + b.w), (a.y + a.h).min(b.y + b.h));
    (right > x && bottom > y).then(|| Rect::new(x, y, right - x, bottom - y))
}

fn around(whole: Rect, hole: Rect) -> [Rect; 4] {
    let (right, bottom) = (whole.x + whole.w, whole.y + whole.h);
    let (hole_right, hole_bottom) = (hole.x + hole.w, hole.y + hole.h);
    [
        Rect::new(whole.x, whole.y, whole.w, hole.y - whole.y),
        Rect::new(whole.x, hole_bottom, whole.w, bottom - hole_bottom),
        Rect::new(whole.x, hole.y, hole.x - whole.x, hole.h),
        Rect::new(hole_right, hole.y, right - hole_right, hole.h),
    ]
}

impl Backdrop {
    pub fn behind(banner: Rect, names: Names) -> Option<Self> {
        let size = (banner.w.min(SNOW.0 - 2 * SNOW_SWAY), banner.h.min(SKY.1));
        let (left, top) = (banner.w - size.0, banner.h - size.1);
        let area = Rect::new(names.area.x - left, names.area.y - top, names.area.w, names.area.h);
        let names = Names { area, ..names };
        (size.0 > 0 && size.1 > 0).then_some(Self { size, names, covers_the_banner: top == 0 })
    }

    pub fn node(&self, banner: Rect) -> Node {
        let (w, h) = self.size;
        Node {
            kind: "bitmap".into(),
            name: SLOT.into(),
            rect: Rect::new(banner.w - w, banner.h - h, w, h),
            params: PARENT_CONTEXT,
            ..Node::default()
        }
    }

    fn whole(&self) -> Rect {
        Rect::new(0, 0, self.size.0, self.size.1)
    }

    fn fireworks(&self, scenery: Scenery, frame: i64, out: &mut Vec<Piece>) {
        let show = scenery.show();
        let cycle = FRAMES_PER_SECOND * show.seconds;
        let columns = i64::from(show.sheet.0 / show.cell.0);
        let (step, length, turn) = (frame % cycle, columns * show.rows, frame / cycle);
        if step >= length {
            return;
        }
        let cell = turn * length + step;
        let rows = i64::from(show.sheet.1 / show.cell.1);
        let from = ((cell % columns) as i32 * show.cell.0, (cell / columns % rows) as i32 * show.cell.1);
        let (w, h) = show.cell;
        let piece = |to: Rect, opacity: f32, at: Rect| Piece {
            picture: show.picture,
            from: (from.0 + to.x - at.x, from.1 + to.y - at.y),
            to,
            opacity,
        };
        match scenery {
            Scenery::Village => {
                let at = Rect::new(self.size.0 - if turn % 2 == 0 { 77 } else { 67 }, 2, w, h);
                out.push(piece(at, 1.0, at));
            }
            Scenery::City => {
                let at = Rect::new(self.size.0 - w, 0, w, h);
                match overlap(at, self.names.area) {
                    Some(hidden) => {
                        out.extend(around(at, hidden).map(|part| piece(part, 1.0, at)));
                        out.push(piece(hidden, BEHIND_NAMES, at));
                    }
                    None => out.push(piece(at, 1.0, at)),
                }
            }
        }
    }

    fn snow(&self, scenery: Scenery, frame: i64, out: &mut Vec<Piece>) {
        let layers = if scenery == Scenery::City { 1 } else { 2 };
        for layer in 0..layers {
            let sway = (SNOW_SWING * (frame as f64 / SNOW_PERIOD + f64::from(layer)).sin()).round() as i32;
            let fallen = (frame * i64::from(layer + 1) % SNOW_TILE) as i32;
            let from = (SNOW_SWAY + sway, (layer + 1) * SNOW.1 / 2 - self.size.1 - fallen);
            out.push(Piece { picture: "wired_holidays_snow_png", from, to: self.whole(), opacity: 1.0 });
        }
    }

    fn is_crowded(&self) -> bool {
        let (w, h) = self.size;
        self.names.area.w + NAMES_MARGIN > w || (h > TALL && w < WIDE) || self.names.has_sources
    }

    fn pieces(&self, scenery: Scenery, frame: i64) -> Vec<Piece> {
        let (w, h) = self.size;
        let mut layers = vec![Piece { picture: scenery.sky(), from: (SKY.0 - w, SKY.1 - h), to: self.whole(), opacity: 1.0 }];
        self.fireworks(scenery, frame, &mut layers);
        self.snow(scenery, frame, &mut layers);
        if scenery == Scenery::Village && self.is_crowded() {
            let to = Rect::new(w - SHADE.0, h - SHADE.1, SHADE.0, SHADE.1);
            layers.push(Piece { picture: "wired_holidays_shade_png", from: (0, 0), to, opacity: 1.0 });
        }
        let bands = self.bands();
        layers.iter().flat_map(|layer| bands.iter().filter_map(|band| cut(layer, *band))).collect()
    }

    fn bands(&self) -> Vec<Rect> {
        let (w, h) = self.size;
        if !self.covers_the_banner {
            return vec![self.whole()];
        }
        vec![Rect::new(3, 0, w - 6, 1), Rect::new(1, 1, w - 2, 2), Rect::new(0, 3, w, h - 3)]
    }

    pub fn quads(&self, now: i64, since_start: f64, ui: &UiContent, assets: &mut AssetStore) -> Vec<Quad> {
        let frame = (since_start * FRAMES_PER_SECOND as f64) as i64;
        let pieces = self.pieces(Scenery::at(now), frame);
        pieces.iter().filter_map(|piece| Some(piece.quad(assets.image(piece.picture, || ui.url(piece.picture))?))).collect()
    }
}

fn cut(piece: &Piece, band: Rect) -> Option<Piece> {
    let to = overlap(piece.to, band)?;
    Some(Piece { from: (piece.from.0 + to.x - piece.to.x, piece.from.1 + to.y - piece.to.y), to, ..*piece })
}

impl Piece {
    fn quad(&self, sheet: TexRect) -> Quad {
        let tex = TexRect {
            page: sheet.page,
            x: sheet.x + self.from.0 as u16,
            y: sheet.y + self.from.1 as u16,
            w: self.to.w as u16,
            h: self.to.h as u16,
        };
        Quad::sprite(tex, self.to.x as f32, self.to.y as f32, false).opacity(self.opacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(area: Rect) -> Names {
        Names { area, has_sources: false }
    }

    fn size_of(picture: &str) -> (i32, i32) {
        match picture {
            "wired_holidays_snow_png" => SNOW,
            "wired_holidays_shade_png" => SHADE,
            "wired_holidays_fireworks_png" => FIREWORKS.sheet,
            "wired_holidays_celebration_png" => CELEBRATION.sheet,
            _ => SKY,
        }
    }

    #[test]
    fn nothing_is_read_or_drawn_outside_at_any_moment() {
        for banner in [Rect::new(0, 0, 238, 63), Rect::new(0, 0, 238, 120), Rect::new(0, 0, 900, 300)] {
            let backdrop = Backdrop::behind(banner, written(Rect::new(9, 30, 180, 30))).unwrap();
            for scenery in [Scenery::Village, Scenery::City] {
                for frame in 0..4_000 {
                    for piece in backdrop.pieces(scenery, frame) {
                        let (w, h) = size_of(piece.picture);
                        assert!(piece.from.0 >= 0 && piece.from.1 >= 0, "{piece:?}");
                        assert!(piece.from.0 + piece.to.w <= w && piece.from.1 + piece.to.h <= h, "{piece:?}");
                        assert_eq!(overlap(piece.to, backdrop.whole()), Some(piece.to));
                    }
                }
            }
        }
    }

    #[test]
    fn the_corners_of_the_window_stay_round() {
        let backdrop = Backdrop::behind(Rect::new(0, 0, 238, 63), written(Rect::default())).unwrap();
        for piece in backdrop.pieces(Scenery::City, 40) {
            let first = if piece.to.y == 0 { 3 } else { i32::from(piece.to.y < 3) };
            assert!(piece.to.x >= first && piece.to.x + piece.to.w <= 238 - first, "{piece:?}");
        }
    }

    #[test]
    fn the_fireworks_fade_behind_the_names() {
        let backdrop = Backdrop::behind(Rect::new(0, 0, 238, 63), written(Rect::new(9, 30, 200, 30))).unwrap();
        let faint = backdrop.pieces(Scenery::City, 0).into_iter().find(|piece| piece.opacity < 1.0).unwrap();
        assert_eq!(faint.to, Rect::new(142, 30, 67, 30));
    }

    #[test]
    fn the_city_comes_after_christmas() {
        let scenery = |date: &str| Scenery::at(format!("{date}T12:00:00Z").parse::<Timestamp>().unwrap().as_millisecond());
        assert_eq!((scenery("2026-12-25"), scenery("2026-12-26"), scenery("2027-01-03")), (Scenery::Village, Scenery::City, Scenery::City));
    }
}
