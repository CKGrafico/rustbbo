use plugins::objects::Dance;
use plugins::room::{Atmosphere, Cursor, Direction, Ghost, Guise, Light as Lamp, NameTag, Paint, Things};

use crate::scene::dressing::{Light, Visibility};

const MOST_PAINTS: usize = 2000;
const MOST_GHOSTS: usize = 5_000;
const MOST_LAMPS: usize = 60;
const LONGEST_WORDS: usize = 500;

fn words_of(things: &Things) -> usize {
    match things {
        Things::Named(words) | Things::OwnedBy(words) | Things::Class(words) => words.len(),
        Things::Wearing(look) => look.figure.len(),
        _ => 0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GhostFurni {
    pub id: u32,
    pub ghost: Ghost,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Costume {
    pub paint: Paint,
    pub direction: Option<Direction>,
    pub dance: Option<Dance>,
    pub state: Option<i32>,
    pub has_hover_name: Option<bool>,
    pub has_friend_name: Option<bool>,
    pub cursor: Option<Cursor>,
}

impl Costume {
    pub fn wearing(self, guise: Guise) -> Self {
        match guise {
            Guise::Direction(direction) => Self { direction: Some(direction), ..self },
            Guise::Dance(dance) => Self { dance: Some(dance), ..self },
            Guise::State(state) => Self { state: Some(state), ..self },
            _ => self,
        }
    }

    fn agrees_with(self, other: Self) -> bool {
        self.over(other) == other.over(self)
    }

    pub fn over(self, last: Self) -> Self {
        Self {
            paint: self.paint.over(last.paint),
            direction: last.direction.or(self.direction),
            dance: last.dance.or(self.dance),
            state: last.state.or(self.state),
            has_hover_name: last.has_hover_name.or(self.has_hover_name),
            has_friend_name: last.has_friend_name.or(self.has_friend_name),
            cursor: last.cursor.or(self.cursor),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub things: Things,
    pub costume: Costume,
    pub is_bare: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Decor {
    pub(super) paints: Vec<Layer>,
    pub(super) light: Option<Light>,
    pub(super) background: Option<u32>,
    pub(super) walls: Visibility,
    pub(super) ground: Visibility,
    pub(super) ghosts: Vec<GhostFurni>,
    last_ghost: u32,
    pub(super) lamps: Vec<(u32, Lamp)>,
    last_lamp: u32,
    pub(super) atmosphere: Atmosphere,
    pub(super) followed: Option<i32>,
    pub(super) has_own_size: bool,
    pub(super) turned_from: Option<bool>,
    pub(super) revision: u64,
}

impl Decor {
    fn change<T: PartialEq>(slot: &mut T, value: T, revision: &mut u64) {
        if *slot != value {
            *slot = value;
            *revision += 1;
        }
    }

    pub fn paint(&mut self, things: &Things, paint: Paint) {
        self.dress(things, Costume { paint, ..Costume::default() });
    }

    pub fn pretend(&mut self, things: &Things, guise: Guise) {
        self.dress(things, Costume::default().wearing(guise));
    }

    pub fn show_name(&mut self, things: &Things, tag: NameTag, is_shown: bool) {
        let costume = match tag {
            NameTag::Hover => Costume { has_hover_name: Some(is_shown), ..Costume::default() },
            NameTag::Friend => Costume { has_friend_name: Some(is_shown), ..Costume::default() },
            _ => return,
        };
        self.dress(things, costume);
    }

    pub fn cursor(&mut self, things: &Things, cursor: Cursor) {
        self.dress(things, Costume { cursor: Some(cursor), ..Costume::default() });
    }

    fn dress(&mut self, things: &Things, costume: Costume) {
        if words_of(things) > LONGEST_WORDS {
            return;
        }
        let before = self.paints.iter().position(|layer| layer.things == *things);
        if before.is_some_and(|at| self.is_worn_already(at, costume)) {
            return;
        }
        let (under, is_bare) = before.map_or((Costume::default(), false), |at| (self.paints[at].costume, self.paints[at].is_bare));
        self.cover(Layer { things: things.clone(), costume: under.over(costume), is_bare });
    }

    fn is_worn_already(&self, at: usize, costume: Costume) -> bool {
        let Layer { costume: worn, is_bare, .. } = self.paints[at];
        let later = &self.paints[at + 1..];
        let says_nothing_new = worn.over(costume) == worn;
        let is_moved_in_vain = || !is_bare && later.iter().all(|layer| !layer.is_bare && layer.costume.agrees_with(worn));
        says_nothing_new && (later.is_empty() || is_moved_in_vain())
    }

    fn cover(&mut self, layer: Layer) {
        if self.paints.last() == Some(&layer) {
            return;
        }
        self.paints.retain(|before| before.things != layer.things);
        if self.paints.len() < MOST_PAINTS {
            self.paints.push(layer);
        }
        self.revision += 1;
    }

    pub fn clean(&mut self, things: &Things) {
        let is_alone = matches!(things, Things::One(_) | Things::OneFurni(_));
        if is_alone && self.paints.iter().any(|layer| layer.things != *things) {
            return self.cover(Layer { things: things.clone(), costume: Costume::default(), is_bare: true });
        }
        let count = self.paints.len();
        self.paints.retain(|layer| layer.things != *things);
        self.revision += u64::from(self.paints.len() != count);
    }

    pub fn weight(&self) -> usize {
        self.paints.len() + self.ghosts.len() + self.lamps.len()
    }

    pub fn clean_all(&mut self) {
        *self = Self {
            followed: self.followed,
            has_own_size: self.has_own_size,
            turned_from: self.turned_from,
            last_ghost: self.last_ghost,
            last_lamp: self.last_lamp,
            revision: self.revision + 1,
            ..Self::default()
        };
    }

    pub fn light(&mut self, light: Option<Light>) {
        Self::change(&mut self.light, light, &mut self.revision);
    }

    pub fn background(&mut self, color: Option<u32>) {
        Self::change(&mut self.background, color, &mut self.revision);
    }

    pub fn walls(&mut self, walls: Visibility) {
        Self::change(&mut self.walls, walls, &mut self.revision);
    }

    pub fn ground(&mut self, ground: Visibility) {
        Self::change(&mut self.ground, ground, &mut self.revision);
    }

    pub fn follow(&mut self, index: Option<i32>) {
        Self::change(&mut self.followed, index, &mut self.revision);
    }

    pub fn resize(&mut self) {
        Self::change(&mut self.has_own_size, true, &mut self.revision);
    }

    pub fn turn(&mut self, was_mirrored: bool) {
        let before = self.turned_from.unwrap_or(was_mirrored);
        Self::change(&mut self.turned_from, Some(before), &mut self.revision);
    }

    pub fn place_ghost(&mut self, ghost: Ghost) -> u32 {
        self.last_ghost = self.last_ghost.wrapping_add(1);
        if self.ghosts.len() < MOST_GHOSTS && ghost.code.len() <= LONGEST_WORDS {
            self.ghosts.push(GhostFurni { id: self.last_ghost, ghost });
            self.revision += 1;
        }
        self.last_ghost
    }

    pub fn change_ghost(&mut self, id: u32, ghost: Ghost) {
        if ghost.code.len() <= LONGEST_WORDS
            && let Ok(at) = self.ghosts.binary_search_by_key(&id, |before| before.id)
        {
            Self::change(&mut self.ghosts[at].ghost, ghost, &mut self.revision);
        }
    }

    pub fn remove_ghost(&mut self, id: u32) {
        if let Ok(at) = self.ghosts.binary_search_by_key(&id, |ghost| ghost.id) {
            self.ghosts.remove(at);
            self.revision += 1;
        }
    }

    pub fn remove_ghosts(&mut self) {
        self.revision += u64::from(!self.ghosts.is_empty());
        self.ghosts.clear();
    }

    pub fn place_lamp(&mut self, lamp: Lamp) -> u32 {
        self.last_lamp = self.last_lamp.wrapping_add(1);
        if self.lamps.len() < MOST_LAMPS {
            self.lamps.push((self.last_lamp, lamp));
            self.revision += 1;
        }
        self.last_lamp
    }

    pub fn change_lamp(&mut self, id: u32, lamp: Lamp) {
        if let Some((_, before)) = self.lamps.iter_mut().find(|(known, _)| *known == id) {
            Self::change(before, lamp, &mut self.revision);
        }
    }

    pub fn remove_lamp(&mut self, id: u32) {
        let count = self.lamps.len();
        self.lamps.retain(|(known, _)| *known != id);
        self.revision += u64::from(self.lamps.len() != count);
    }

    pub fn remove_lamps(&mut self) {
        self.revision += u64::from(!self.lamps.is_empty());
        self.lamps.clear();
    }

    pub fn atmosphere(&mut self, atmosphere: Atmosphere) {
        Self::change(&mut self.atmosphere, atmosphere, &mut self.revision);
    }

    pub fn leave_room(&mut self) {
        self.paints.retain(|layer| !matches!(layer.things, Things::One(_) | Things::OneFurni(_)));
        self.ghosts.clear();
        self.lamps.clear();
        self.followed = None;
        self.turned_from = None;
        self.revision += 1;
    }
}
