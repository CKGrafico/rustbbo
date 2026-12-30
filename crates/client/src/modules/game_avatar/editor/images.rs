use std::hash::{Hash, Hasher};

use ahash::{AHashMap, AHasher};
use assets::gamedata::Gamedata;
use avatar::compose::{Composer, EffectPose, Gesture, Placed, Portrait, Pose, Posture, Scale};
use avatar::figure::{FigureEntry, SetGender, parse_figure};
use avatar::kind::PartKind;
use render::{Blend, ComposeKind, DrawList, Filter, Quad, TexRect};

use crate::content::{AvatarContent, UiContent};
use crate::engine::assets::AssetStore;
use crate::engine::compose::{Compositions, ImageKey};
use crate::imaging::clothes::{Absence, DOWNLOAD_ICON, Drawn, Garment, bounds, draw_garment};
use crate::imaging::portrait::{SHADOW, SHADOW_ALPHA, SHADOW_LIBRARY, StoreSource};
use crate::imaging::effect_library::EffectLibrary;
use crate::modules::game_avatar::actions::UnitActions;
use crate::modules::game_avatar::render::{over_tint, tint_matrix};

pub const REMOVE_ICON: &str = "avatar_editor_generic_remove_selection";
pub const GET_MORE_ICON: &str = "camera_zoom_in";
const PLACEHOLDER_FIGURE: &str = "hd-99999-99999";
const FACE_DIRECTION: u8 = 2;
const SMILE: i32 = 1;
const DISABLED_ALPHA: f32 = 0.2;
const SHADOW_OFFSET: (i32, i32) = (-17, -7);
pub const PREVIEW_ZOOM: i32 = 2;
const PREVIEW_OFFSET: (i32, i32) = (-65, -30);
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    Part { kind: PartKind, set: u32, colors: Vec<Option<u32>>, use_colors: bool, disabled: bool },
    Face { figure: String, disabled: bool },
    Icon { asset: &'static str, disabled: bool },
    Look { figure: String, gender: SetGender },
    Slot { figure: String, gender: SetGender },
    Preview { figure: String, direction: u8, effect: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectLayer {
    Behind,
    InFront,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Dep {
    Library(TexRect),
    Image(TexRect),
}

struct Composite {
    key: ImageKey,
    size: (u32, u32),
    kind: ComposeKind,
    at: (f32, f32),
    alpha: u8,
    quads: Vec<Quad>,
}

struct Tinted {
    key: ImageKey,
    at: usize,
    filter: Filter,
    quads: Vec<Quad>,
}

struct Entry {
    key: u64,
    ready: bool,
    deps: Vec<(Box<str>, Dep)>,
    out: Vec<Quad>,
    composite: Option<Composite>,
    used: bool,
    moving: Option<u32>,
    mood: Mood,
    tinted: Option<Tinted>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Mood {
    gesture: Option<Gesture>,
    eyes_closed: bool,
}

pub struct Paint<'a> {
    pub avatar: &'a AvatarContent,
    pub gamedata: &'a Gamedata,
    pub ui: &'a UiContent,
    pub assets: &'a mut AssetStore,
    pub compositions: &'a mut Compositions,
    pub overlay: &'a mut DrawList,
    pub counter: u32,
    pub now: f64,
}

#[derive(Default)]
pub struct Images {
    composer: Composer,
    entries: AHashMap<Box<str>, Entry>,
    parts: Vec<Placed>,
    effects: EffectLibrary,
    worn: Option<(u32, u32)>,
    mood: Option<(u64, UnitActions)>,
}

fn hash_of(source: &Source, size: Size) -> u64 {
    let mut h = AHasher::default();
    source.hash(&mut h);
    (size.w, size.h).hash(&mut h);
    h.finish()
}

fn alpha(disabled: bool) -> u8 {
    if disabled { (DISABLED_ALPHA * 255.0).round() as u8 } else { u8::MAX }
}

fn centered(size: Size, w: i32, h: i32) -> (i32, i32) {
    ((size.w - w) / 2, (size.h - h) / 2)
}

impl Images {
    pub fn begin(&mut self) {
        for entry in self.entries.values_mut() {
            entry.used = false;
        }
    }

    pub fn end(&mut self) {
        self.entries.retain(|_, e| e.used);
    }

    pub fn quads(&self, name: &str) -> &[Quad] {
        self.entries.get(name).map_or(&[], |e| e.out.as_slice())
    }

    pub fn prepare(&mut self, paint: &mut Paint, name: &str, source: &Source, size: Size) {
        let key = hash_of(source, size);
        let mood = match source {
            Source::Preview { .. } => self.mood(key, self.entries.contains_key(name), paint.now),
            _ => Mood::default(),
        };
        let valid = self.entries.get(name).is_some_and(|e| e.key == key && e.ready && e.mood == mood && e.moving.is_none_or(|counter| counter == paint.counter) && Self::deps_valid(paint, &e.deps));
        if !valid {
            let entry = Entry { mood, ..self.build(paint, source, size, (key, mood)) };
            self.entries.insert(name.into(), entry);
        }
        let Some(entry) = self.entries.get_mut(name) else { return };
        entry.used = true;
        if let Some(tinted) = &entry.tinted
            && let Some(quad) = entry.out.get_mut(tinted.at)
        {
            let size = (quad.axis_x[0] as u32, quad.axis_y[1] as u32);
            quad.tex = paint.compositions.request_image(tinted.key, size, ComposeKind::Image, &tinted.quads);
            quad.filter = Some(paint.overlay.filter(&tinted.filter));
        }
        if let Some(c) = &entry.composite {
            let tex = paint.compositions.request_image(c.key, c.size, c.kind, &c.quads);
            entry.out.clear();
            entry.out.push(Quad::sprite(tex, c.at.0, c.at.1, false).tint(0xFFFFFF, c.alpha));
        }
    }

    fn mood(&mut self, key: u64, is_shown: bool, now: f64) -> Mood {
        if !is_shown || self.mood.is_none_or(|(dressed, _)| dressed != key) {
            let mut actions = UnitActions::new(0, now);
            actions.set_gesture(SMILE, now);
            self.mood = Some((key, actions));
        }
        let Some((_, actions)) = self.mood.as_mut() else { return Mood::default() };
        actions.tick(now);
        Mood { gesture: actions.gesture(), eyes_closed: actions.eyes_closed() }
    }

    fn deps_valid(paint: &Paint, deps: &[(Box<str>, Dep)]) -> bool {
        deps.iter().all(|(name, dep)| match dep {
            Dep::Library(rect) => paint.assets.peek(name).and_then(|l| l.sheet) == Some(*rect),
            Dep::Image(rect) => paint.assets.peek_image(name) == Some(*rect),
        })
    }

    fn empty(key: u64) -> Entry {
        Entry { key, ready: false, deps: Vec::new(), out: Vec::new(), composite: None, used: true, moving: None, mood: Mood::default(), tinted: None }
    }

    fn build(&mut self, paint: &mut Paint, source: &Source, size: Size, (key, mood): (u64, Mood)) -> Entry {
        let mut entry = Self::empty(key);
        match source {
            Source::Icon { asset, disabled } => Self::icon(paint, asset, size, alpha(*disabled), &mut entry),
            Source::Part { kind, set, colors, use_colors, disabled } => {
                let garment = Garment { kind: *kind, set: *set, colors: use_colors.then_some(colors) };
                match draw_garment(paint.avatar, paint.gamedata, paint.assets, garment) {
                    Ok(Drawn { quads, size: area, sheets }) => {
                        entry.deps.extend(sheets.into_iter().map(|(library, sheet)| (library, Dep::Library(sheet))));
                        self.finish(&mut entry, quads, centered(size, area.0, area.1), area, alpha(*disabled), size);
                        entry.ready = true;
                    }
                    Err(absence) => {
                        Self::icon(paint, DOWNLOAD_ICON, size, alpha(*disabled), &mut entry);
                        entry.ready &= absence == Absence::Missing;
                    }
                }
            }
            Source::Face { figure, disabled } => {
                if !self.face(paint, figure, size, alpha(*disabled), key, &mut entry) && !entry.ready {
                    let mut placeholder = Self::empty(key);
                    self.face(paint, PLACEHOLDER_FIGURE, size, alpha(*disabled), key, &mut placeholder);
                    entry = placeholder;
                    entry.ready = false;
                }
            }
            Source::Look { figure, gender } => self.half(paint, (figure, *gender), size, false, key, &mut entry),
            Source::Slot { figure, gender } => self.half(paint, (figure, *gender), size, true, key, &mut entry),
            Source::Preview { figure, direction, effect } => self.preview(paint, (figure, mood), *direction, *effect, size, &mut entry),
        }
        entry
    }

    fn icon(paint: &mut Paint, asset: &'static str, size: Size, alpha: u8, entry: &mut Entry) {
        let ui = paint.ui;
        let Some(tex) = paint.assets.image(asset, || ui.url(asset)) else { return };
        let (x, y) = centered(size, tex.w as i32, tex.h as i32);
        entry.out.push(Quad::sprite(tex, x as f32, y as f32, false).tint(0xFFFFFF, alpha));
        entry.deps.push((asset.into(), Dep::Image(tex)));
        entry.ready = true;
    }

    fn finish(&mut self, entry: &mut Entry, quads: Vec<Quad>, at: (i32, i32), area: (i32, i32), alpha: u8, size: Size) {
        let clip = render::Clip::Rect { x: 0.0, y: 0.0, w: size.w as f32, h: size.h as f32 };
        if alpha == u8::MAX {
            entry.out = quads.into_iter().map(|q| q.translated(at.0 as f32, at.1 as f32).clip(clip)).collect();
            return;
        }
        entry.composite = Some(Composite {
            key: ImageKey(entry.key),
            size: (area.0.max(1) as u32, area.1.max(1) as u32),
            kind: ComposeKind::Image,
            at: (at.0 as f32, at.1 as f32),
            alpha,
            quads,
        });
    }

    fn compose_placed(&mut self, paint: &mut Paint, figure: &[FigureEntry], pose: Pose, portrait: Option<Portrait>) -> bool {
        let inputs = paint.avatar.inputs_with(self.effects.effects(paint.avatar));
        let (map, gamedata) = (&paint.avatar.map, paint.gamedata);
        let assets = &mut *paint.assets;
        let mut ready = true;
        self.composer.libraries(&inputs, figure, pose, |lib| {
            let (name, rev) = (map.name(lib), map.revision(lib));
            if assets.library(name, || gamedata.figure_url(name, rev)).is_none() && !assets.is_failed(name) {
                ready = false;
            }
        });
        self.parts.clear();
        let source = StoreSource(paint.assets);
        match portrait {
            Some(portrait) => self.composer.compose_portrait(&inputs, &source, figure, portrait, &mut self.parts),
            None => self.composer.compose_scaled(&inputs, &source, figure, pose, Scale::Large, &mut self.parts),
        }
        ready
    }

    fn placed_quads(&self, paint: &Paint, dx: i32, dy: i32, zoom: i32, deps: &mut Vec<(Box<str>, Dep)>) -> Vec<Quad> {
        let map = &paint.avatar.map;
        let mut quads = Vec::with_capacity(self.parts.len());
        for p in &self.parts {
            let name = map.name(p.library);
            let Some(sheet) = paint.assets.peek(name).and_then(|l| l.sheet) else { continue };
            let Some(tex) = sheet.sub(p.frame.x, p.frame.y, p.frame.w, p.frame.h) else { continue };
            let quad = Quad::sprite(tex, ((p.x + dx) * zoom) as f32, ((p.y + dy) * zoom) as f32, p.mirrored)
                .scaled((tex.w as i32 * zoom) as f32, (tex.h as i32 * zoom) as f32)
                .tint(p.tint.unwrap_or(0xFFFFFF), p.alpha);
            quads.push(quad);
            if !deps.iter().any(|(n, _)| &**n == name) {
                deps.push((name.into(), Dep::Library(sheet)));
            }
        }
        quads
    }

    fn face(&mut self, paint: &mut Paint, figure: &str, size: Size, alpha: u8, key: u64, entry: &mut Entry) -> bool {
        let figure = parse_figure(figure);
        let portrait = Portrait { scale: Scale::Large, dir: FACE_DIRECTION, head_only: true };
        let ready = self.compose_placed(paint, &figure, Pose::default(), Some(portrait));
        let Some(area) = bounds(self.parts.iter().map(|p| [p.x, p.y, p.frame.w as i32, p.frame.h as i32])).filter(|_| ready) else {
            entry.ready = ready;
            return false;
        };
        let quads = self.placed_quads(paint, -area[0], -area[1], 1, &mut entry.deps);
        let (x, y) = centered(size, area[2], area[3]);
        entry.key = key;
        self.finish(entry, quads, (x, y), (area[2], area[3]), alpha, size);
        entry.ready = true;
        true
    }

    fn half(&mut self, paint: &mut Paint, (figure, gender): (&str, SetGender), size: Size, cropped: bool, key: u64, entry: &mut Entry) {
        let mut figure = parse_figure(figure);
        paint.avatar.figure.complete(&mut figure, gender);
        let portrait = Portrait { scale: Scale::Large, dir: super::figure::PREVIEW_DIRECTION, head_only: false };
        let ready = self.compose_placed(paint, &figure, Pose::default(), Some(portrait));
        if self.parts.is_empty() {
            entry.ready = ready;
            return;
        }
        let canvas = self.composer.canvas();
        let area = if cropped {
            bounds(self.parts.iter().map(|p| [p.x - canvas.x, p.y - canvas.y, p.frame.w as i32, p.frame.h as i32])).unwrap_or([0, 0, 1, 1])
        } else {
            [0, 0, canvas.width, canvas.height]
        };
        let quads = self.placed_quads(paint, -canvas.x - area[0], -canvas.y - area[1], 1, &mut entry.deps);
        let (w, h) = ((area[2] + 1) / 2, (area[3] + 1) / 2);
        let at = if cropped { ((size.w - w).div_euclid(2), (size.h - h).div_euclid(2)) } else { ((size.w - w).div_euclid(2), size.h - h) };
        entry.composite = Some(Composite {
            key: ImageKey(key),
            size: (w.max(1) as u32, h.max(1) as u32),
            kind: ComposeKind::Half,
            at: (at.0 as f32, at.1 as f32),
            alpha: u8::MAX,
            quads,
        });
        entry.ready = ready;
    }

    fn preview(&mut self, paint: &mut Paint, (figure, mood): (&str, Mood), direction: u8, effect: u32, size: Size, entry: &mut Entry) {
        let figure = parse_figure(figure);
        let start = match self.worn {
            Some((worn, start)) if worn == effect => start,
            _ => paint.counter.saturating_sub(1),
        };
        self.worn = Some((effect, start));
        let loaded = effect == 0 || self.effects.load(paint.avatar, paint.gamedata, paint.assets, effect);
        let pose = Pose {
            posture: Posture::Stand,
            gesture: mood.gesture,
            sleep: mood.eyes_closed,
            effect: (effect > 0).then_some(EffectPose { id: effect, start }),
            body: direction,
            head: direction,
            counter: paint.counter,
            since: start,
            ..Pose::default()
        };
        let ready = self.compose_placed(paint, &figure, pose, None) && loaded;
        entry.moving = (self.composer.period() > 1).then_some(paint.counter);
        if self.parts.is_empty() {
            entry.ready = ready;
            return;
        }
        let (shift_x, shift_y) = self.composer.avatar_shift();
        let origin = (size.w + PREVIEW_OFFSET.0, size.h + PREVIEW_OFFSET.1);
        let mut quads = Vec::new();
        if let Some(((tex, _), Some(sheet))) = paint.assets.peek(SHADOW_LIBRARY).and_then(|l| l.sprite(SHADOW).map(|s| (s, l.sheet))) {
            let (x, y) = (SHADOW_OFFSET.0 * PREVIEW_ZOOM, SHADOW_OFFSET.1 * PREVIEW_ZOOM);
            let quad = Quad::sprite(tex, x as f32, y as f32, false)
                .scaled((tex.w as i32 * PREVIEW_ZOOM) as f32, (tex.h as i32 * PREVIEW_ZOOM) as f32)
                .tint(0xFFFFFF, SHADOW_ALPHA);
            quads.push(quad);
            entry.deps.push((SHADOW_LIBRARY.into(), Dep::Library(sheet)));
        }
        self.effect_quads(paint, EffectLayer::Behind, &mut quads, &mut entry.deps);
        let parts = self.placed_quads(paint, shift_x, shift_y, PREVIEW_ZOOM, &mut entry.deps);
        match self.composer.tint() {
            Some(tint) => {
                let area = self.composer.canvas();
                let (left, top) = ((area.x + shift_x) * PREVIEW_ZOOM, (area.y + shift_y) * PREVIEW_ZOOM);
                let (width, height) = ((area.width * PREVIEW_ZOOM) as u16, (area.height * PREVIEW_ZOOM) as u16);
                entry.tinted = Some(Tinted {
                    key: ImageKey(entry.key),
                    at: quads.len(),
                    filter: over_tint(None, tint_matrix(tint)),
                    quads: parts.into_iter().map(|quad| quad.translated(-left as f32, -top as f32)).collect(),
                });
                quads.push(Quad::sprite(TexRect { w: width, h: height, ..TexRect::default() }, left as f32, top as f32, false));
            }
            None => quads.extend(parts),
        }
        self.effect_quads(paint, EffectLayer::InFront, &mut quads, &mut entry.deps);
        let clip = render::Clip::Rect { x: 0.0, y: 0.0, w: size.w as f32, h: size.h as f32 };
        entry.out = quads.into_iter().map(|q| q.translated(origin.0 as f32, origin.1 as f32).clip(clip)).collect();
        entry.ready = ready;
    }

    fn effect_quads(&self, paint: &Paint, layer: EffectLayer, quads: &mut Vec<Quad>, deps: &mut Vec<(Box<str>, Dep)>) {
        let body = self.composer.depth();
        let mut sprites: Vec<_> = self.composer.sprites().iter().filter(|s| (s.depth > body) == (layer == EffectLayer::Behind)).collect();
        sprites.sort_by(|a, b| b.depth.total_cmp(&a.depth));
        for sprite in sprites {
            let name = paint.avatar.map.name(sprite.library);
            let Some(sheet) = paint.assets.peek(name).and_then(|l| l.sheet) else { continue };
            let Some(tex) = sheet.sub(sprite.frame.x, sprite.frame.y, sprite.frame.w, sprite.frame.h) else { continue };
            let blend = if sprite.additive { Blend::Add } else { Blend::Normal };
            let quad = Quad::sprite(tex, (sprite.x * PREVIEW_ZOOM) as f32, (sprite.y * PREVIEW_ZOOM) as f32, false)
                .scaled((tex.w as i32 * PREVIEW_ZOOM) as f32, (tex.h as i32 * PREVIEW_ZOOM) as f32)
                .blend(blend);
            quads.push(quad);
            if !deps.iter().any(|(n, _)| &**n == name) {
                deps.push((name.into(), Dep::Library(sheet)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_avatar_smiles_for_a_moment_each_time_it_changes() {
        let mut images = Images::default();
        let mut smiles = |key, now| images.mood(key, now > 0.0, now).gesture == Some(Gesture::Smile);
        assert!(smiles(1, 0.0) && smiles(1, 3000.0));
        assert!(!smiles(1, 3001.0));
        assert!(smiles(2, 3100.0) && !smiles(2, 6101.0));
    }

    #[test]
    fn thumbnails_are_centred_with_truncation() {
        assert_eq!(centered(Size { w: 50, h: 50 }, 33, 64), (8, -7));
    }
}
