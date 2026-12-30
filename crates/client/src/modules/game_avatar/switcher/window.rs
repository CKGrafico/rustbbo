use assets::gamedata::Gamedata;
use avatar::compose::{Composer, Portrait, Scale};
use avatar::figure::{FigureEntry, parse_figure};
use render::Quad;
use ui::layout::Node;
use ui::property;
use ui::window::{CLOSE_BUTTON, Caret, Window};

use super::desk::{Desk, NameProblem, NameRules, Page, Status, Tile};
use crate::content::localization::fill;
use crate::host::{Ctx, Frame, State};
use crate::imaging::portrait::Faces;
use crate::windows::dialog::Dialog;
use crate::windows::{WindowPainter, autosize, text_height};

const VIEW: &str = "avatar_switcher";
const TILE_VIEW: &str = "avatar_switcher_tile";
const SELECTION: &str = "avatar_selection";
const CREATION: &str = "avatar_creation";
const AVATARS: &str = "avatar_grid";
const AVATARS_BAR: &str = "avatar_scrollbar";
const LOOKS: &str = "look_grid";
const DETAILS: &str = "creation_details";
const FOOTER: &str = "creation_footer";
const NAME_BOX: &str = "name_box";
const NAME_FIELD: &str = "avatar_name";
const NAME_ERROR: &str = "name_error";
const PUBLIC: &str = "profile_visible";
const CONFIRM: &str = "confirm_creation";
const CANCEL: &str = "cancel_creation";
const STATUS: &str = "status";
const OUTLINE: &str = "tile_outline";
const BACKGROUND: &str = "tile_background";
const LABEL: &str = "avatar_label";
const PLUS: &str = "plus";
const FIGURE: &str = "figure";
const AVATAR_TILE: &str = "avatar_tile_";
const LOOK_TILE: &str = "look_tile_";
const STROKE: &str = "stroke_color";
const BOX_STROKE: &str = "0xff9dafa7";
const BOX_STROKE_WRONG: &str = "0xffab4a4e";
const STATUS_COLOR: &str = "0x000000";
const WARNING_COLOR: &str = "0xab4a4e";
const DIRECTION: u8 = 4;
const COLUMNS: usize = 4;
const ROWS: usize = 2;
const GAP: i32 = 8;
const OVER_THE_STATUS: i32 = 6;
const UNDER_THE_CONTENT: i32 = 10;
const ERROR_SLACK: i32 = 4;
const OPAQUE: u32 = 0xFF00_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paint {
    Avatar,
    Selected,
    Create,
    Closed,
}

impl Paint {
    fn colors(self) -> (u32, u32, u32) {
        match self {
            Self::Avatar => (0xC7_D0CA, 0xA4_B3AD, 0xD5_DDD9),
            Self::Selected => (0xBC_D4D2, 0x4C_7977, 0xCB_DFDE),
            Self::Create => (0xD5_E1DE, 0x91_AAA9, 0xE0_EBE8),
            Self::Closed => (0xDB_DDD4, 0xCD_CFC8, 0xDB_DDD4),
        }
    }

    fn border(self) -> i32 {
        if self == Self::Selected { 2 } else { 1 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    Close,
    Cancel,
    Confirm,
    Name,
    Public,
    Tile(usize),
    Look(usize),
}

pub fn classify(path: &[String]) -> Option<Click> {
    path.iter().rev().find_map(|part| {
        let numbered = |prefix: &str| part.strip_prefix(prefix)?.parse().ok();
        Some(match part.as_str() {
            CLOSE_BUTTON => Click::Close,
            CANCEL => Click::Cancel,
            CONFIRM => Click::Confirm,
            NAME_FIELD | NAME_BOX => Click::Name,
            PUBLIC => Click::Public,
            _ => return numbered(AVATAR_TILE).map(Click::Tile).or_else(|| numbered(LOOK_TILE).map(Click::Look)),
        })
    })
}

struct Portrayed {
    slot: String,
    figure: Vec<FigureEntry>,
    center: [f32; 2],
    quads: Vec<Quad>,
}

pub struct SwitcherWindow {
    pub dialog: Dialog,
    tile: Node,
    avatars: Vec<Portrayed>,
    looks: Vec<Portrayed>,
    paints: Vec<Paint>,
    composer: Composer,
    hovered: Option<Click>,
    is_dirty: bool,
}

pub fn rules(gamedata: &Gamedata) -> NameRules {
    let variables = &gamedata.variables;
    let number = |key: &str, default: usize| variables.get(key).and_then(|value| value.trim().parse().ok()).unwrap_or(default);
    let strict = "register.check_illegal_character";
    NameRules {
        least: number("register.name.min_length", 3),
        most: number("register.name.max_length", 15),
        allowed: variables.get("register.allowed.characters").unwrap_or_else(|| "_-=?!@:.,".into()),
        beyond_ascii: variables.get(strict).is_some() && !variables.boolean(strict),
    }
}

fn text(gamedata: &Gamedata, key: &str, fallback: &str) -> String {
    gamedata.texts.get(key).filter(|text| !text.is_empty()).unwrap_or_else(|| fallback.into())
}

fn problem_text(gamedata: &Gamedata, problem: NameProblem, rules: &NameRules) -> String {
    let count = || {
        let text = text(gamedata, "login.create_avatar.choose_name.character_count", "%minLength%-%maxLength% characters.");
        fill(&fill(&text, "minLength", &rules.least.to_string()), "maxLength", &rules.most.to_string())
    };
    let short = || text(gamedata, "login.create_avatar.choose_name.name_too_short", "That name is too short.");
    let long = || text(gamedata, "login.create_avatar.choose_name.name_too_long", "That name is too long.");
    match problem {
        NameProblem::TooShort => format!("{} {}", short(), count()),
        NameProblem::TooLong => format!("{} {}", long(), count()),
        NameProblem::Refused => text(gamedata, "login.create_avatar.choose_name.invalid_name", "That name cannot be used."),
        NameProblem::Characters => {
            let text = text(
                gamedata,
                "login.create_avatar.choose_name.description",
                "Use letters, numbers or these characters: %allowedCharacters%",
            );
            fill(&text, "allowedCharacters", &rules.allowed)
        }
    }
}

fn status_text(gamedata: &Gamedata, status: Status) -> String {
    let (key, fallback) = match status {
        Status::Loading => ("generic.loading", "Loading\u{2026}"),
        Status::CheckingName => ("help.tutorial.name.wait_while_checking", "Checking name\u{2026}"),
        Status::ChooseALook => ("login.create_avatar.choose_looks.title", "Choose a starter look."),
        Status::OutOfSlots => ("login.create_avatar.out_of_protos", "You have no free avatar slots."),
        Status::EmailNotVerified => ("AVATAR_CREATE_EMAIL_UNVERIFIED", "Verify your email address before creating another avatar."),
        Status::Error => ("generic.error", "Something went wrong."),
    };
    text(gamedata, key, fallback)
}

fn paint(tile: &mut Node, paint: Paint, is_lit: bool) {
    let (fill, border, lit) = paint.colors();
    let Some(outline) = tile.find_mut(OUTLINE) else { return };
    outline.color = Some(OPAQUE | border);
    let (width, height, edge) = (outline.rect.w, outline.rect.h, paint.border());
    if let Some(background) = outline.find_mut(BACKGROUND) {
        background.color = Some(OPAQUE | if is_lit { lit } else { fill });
        background.rect = ui::skin::Rect::new(edge, edge, width - 2 * edge, height - 2 * edge);
    }
}

impl SwitcherWindow {
    pub fn open(ctx: &mut Ctx) -> Option<Self> {
        let mut window = Window::new(ctx.state.instantiate(VIEW)?);
        let tile = ctx.state.instantiate(TILE_VIEW)?;
        let gamedata = &ctx.state.boot.as_ref()?.gamedata;
        for (name, key, fallback) in [
            ("look_label", "login.create_avatar.choose_looks.title", "Choose a starter look."),
            ("name_label", "login.create_avatar.choose_name.title", "Choose a name."),
            ("privacy_label", "login.create_avatar.public_profile", "Make my profile public"),
            (CANCEL, "generic.cancel", "Cancel"),
            (CONFIRM, "login.select_avatar.create_avatar", "Create avatar"),
        ] {
            let caption = text(gamedata, key, fallback);
            if let Some(node) = window.node_mut(name) {
                node.set_caption(&caption);
            }
        }
        Some(Self {
            dialog: Dialog::new(window),
            tile,
            avatars: Vec::new(),
            looks: Vec::new(),
            paints: Vec::new(),
            composer: Composer::default(),
            hovered: None,
            is_dirty: true,
        })
    }

    pub fn touch(&mut self) {
        self.is_dirty = true;
    }

    pub fn hover(&mut self, state: &State, x: i32, y: i32) {
        let path = self.dialog.clicked(&state.ui, x, y).unwrap_or_default();
        let hovered = classify(&path).filter(|click| matches!(click, Click::Tile(_) | Click::Look(_)));
        if hovered != self.hovered {
            self.hovered = hovered;
            self.is_dirty = true;
        }
    }

    pub fn is_public(&self) -> bool {
        self.dialog.window.root.find(PUBLIC).is_some_and(|node| node.state == ui::skin::State::Selected)
    }

    pub fn set_public(&mut self, is_public: bool) {
        self.dialog.window.select(PUBLIC, is_public);
    }

    fn tile(&self, name: String, label: &str, look: Paint, is_lit: bool, is_compact: bool) -> Node {
        let mut tile = self.tile.clone();
        tile.name = name.into();
        paint(&mut tile, look, is_lit);
        tile.find_mut(PLUS).into_iter().for_each(|plus| plus.visible = look == Paint::Create);
        if let Some(node) = tile.find_mut(LABEL).filter(|_| !label.is_empty()) {
            node.visible = true;
            node.set_caption(label);
            node.vars.insert("auto_size".into(), "center".into());
            node.vars.insert("bold".into(), (look == Paint::Selected).to_string().into());
        }
        if is_compact {
            tile.rect.h = tile.find(OUTLINE).map_or(tile.rect.h, |outline| outline.rect.h);
        }
        tile
    }

    fn portray(tile: &mut Node, slot: String, figure: &str) -> Portrayed {
        let area = tile.find(OUTLINE).map(|outline| outline.rect).unwrap_or_default();
        if let Some(node) = tile.find_mut(FIGURE) {
            node.name = slot.as_str().into();
            node.kind = "bitmap".into();
            node.visible = true;
        }
        let middle = |size: i32| size as f32 / 2.0 - 1.0;
        Portrayed { slot, figure: parse_figure(figure), center: [middle(area.w), middle(area.h)], quads: Vec::new() }
    }

    fn fill_avatars(&mut self, desk: &Desk, own_name: &str, create: &str) {
        let tiles = desk.tiles();
        let roster = desk.roster.as_ref().map(|roster| roster.avatars.as_slice()).unwrap_or_default();
        let fits = tiles.len() <= COLUMNS * ROWS;
        let mut portrayed = Vec::new();
        self.paints.clear();
        let mut nodes: Vec<Node> = Vec::with_capacity(tiles.len());
        for (index, tile) in tiles.iter().enumerate() {
            let (label, look) = match *tile {
                Tile::Avatar(at) if roster[at].name == own_name => (own_name, Paint::Selected),
                Tile::Avatar(at) => (roster[at].name.as_str(), Paint::Avatar),
                Tile::Create => (create, Paint::Create),
                Tile::Closed => ("", Paint::Closed),
            };
            let first = nodes.get(index - index % COLUMNS).and_then(|tile| tile.find(LABEL));
            let is_compact = *tile == Tile::Closed && fits && first.is_none_or(|label| !label.visible);
            let is_lit = self.hovered == Some(Click::Tile(index));
            let mut node = self.tile(format!("{AVATAR_TILE}{index}"), label, look, is_lit, is_compact);
            if let Tile::Avatar(at) = *tile {
                portrayed.push(Self::portray(&mut node, format!("avatar_figure_{at}"), &roster[at].figure));
            }
            self.paints.push(look);
            nodes.push(node);
        }
        keep(&mut self.avatars, portrayed);
        let rows: Vec<i32> = nodes.chunks(COLUMNS).take(ROWS).map(|row| row.iter().map(|tile| tile.rect.h).max().unwrap_or(0)).collect();
        let height = rows.iter().sum::<i32>() + GAP * (rows.len() as i32 - 1).max(0);
        let window = &mut self.dialog.window;
        let Some(grid) = window.node_mut(AVATARS) else { return };
        grid.children = nodes;
        if height > 0 {
            grid.rect.h = height;
            let bottom = grid.rect.y + height;
            for (name, height) in [(AVATARS_BAR, height), (SELECTION, bottom)] {
                window.node_mut(name).into_iter().for_each(|node| node.rect.h = height);
            }
        }
    }

    fn fill_looks(&mut self, desk: &Desk) {
        let mut portrayed = Vec::new();
        let mut nodes = Vec::new();
        for (index, look) in desk.looks.iter().flatten().enumerate() {
            let paint = if desk.chosen == Some(index) { Paint::Selected } else { Paint::Avatar };
            let mut node = self.tile(format!("{LOOK_TILE}{index}"), "", paint, self.hovered == Some(Click::Look(index)), true);
            portrayed.push(Self::portray(&mut node, format!("look_figure_{index}"), &look.figure));
            nodes.push(node);
        }
        keep(&mut self.looks, portrayed);
        if let Some(grid) = self.dialog.window.node_mut(LOOKS) {
            grid.children = nodes;
        }
    }

    fn arrange(&mut self, state: &mut State, desk: &Desk) {
        let Some(boot) = state.boot.clone() else { return };
        let (gamedata, ui) = (&*boot.gamedata, &boot.content.ui);
        let own_name = state.me.as_ref().map(|me| me.name.clone()).unwrap_or_default();
        let create = text(gamedata, "login.select_avatar.create_avatar", "Create avatar");
        match desk.page {
            Page::Selection => self.fill_avatars(desk, &own_name, &create),
            Page::Creation => self.fill_looks(desk),
        }
        let window = &mut self.dialog.window;
        let (key, fallback) = match desk.page {
            Page::Selection => ("login.select_avatar.title", "Select avatar"),
            Page::Creation => ("login.create_avatar.title", "Create your avatar"),
        };
        window.root.set_caption(&text(gamedata, key, fallback));
        window.show(SELECTION, desk.page == Page::Selection);
        window.show(CREATION, desk.page == Page::Creation);
        let rules = rules(gamedata);
        let problem = desk.problem(&rules);
        window.show(NAME_ERROR, problem.is_some());
        window.set_var(&[NAME_BOX], STROKE, if problem.is_some() { BOX_STROKE_WRONG } else { BOX_STROKE });
        if let Some(problem) = problem {
            window.caption(NAME_ERROR, problem_text(gamedata, problem, &rules));
            if let Some(node) = window.node_mut(NAME_ERROR) {
                node.rect.h = text_height(ui, &mut state.text, node) + ERROR_SLACK;
            }
        }
        window.enable(CONFIRM, !desk.name.is_empty() && problem.is_none());
        let bottom = |window: &Window, name: &str| window.root.find(name).map_or(0, |node| node.rect.y + node.rect.h);
        let top = bottom(window, if problem.is_some() { NAME_ERROR } else { NAME_BOX });
        window.node_mut(FOOTER).into_iter().for_each(|footer| footer.rect.y = top);
        let details = bottom(window, FOOTER);
        window.node_mut(DETAILS).into_iter().for_each(|node| node.rect.h = details);
        let creation = bottom(window, DETAILS);
        window.node_mut(CREATION).into_iter().for_each(|node| node.rect.h = creation);
        let section = bottom(window, if desk.page == Page::Selection { SELECTION } else { CREATION });
        window.show(STATUS, desk.status.is_some());
        if let Some(status) = desk.status {
            window.caption(STATUS, status_text(gamedata, status));
            window.set_var(&[STATUS], property::TEXT_COLOR, if status.is_warning() { WARNING_COLOR } else { STATUS_COLOR });
        }
        window.node_mut(STATUS).into_iter().for_each(|node| node.rect.y = section + OVER_THE_STATUS);
        let end = if desk.status.is_some() { bottom(window, STATUS) } else { section } + UNDER_THE_CONTENT;
        let content = window.root.children.iter().find(|child| child.has_tag(ui::tag::CONTENT)).map_or(0, |content| content.rect.h);
        let (width, height) = (window.root.rect.w, window.root.rect.h);
        window.resize(width, height + end - content);
        autosize(window, ui, &mut state.text);
        window.arrange();
    }

    pub fn draw(&mut self, ctx: &mut Ctx, frame: &mut Frame, desk: &Desk, focused: bool) {
        if std::mem::take(&mut self.is_dirty) {
            self.arrange(ctx.state, desk);
        }
        self.dialog.place(ctx);
        let state = &mut *ctx.state;
        let Some(boot) = state.boot.as_ref() else { return };
        let window = &mut self.dialog.window;
        window.write(&[NAME_FIELD], &desk.name, Caret::when(focused));
        let mut faces = Faces { avatar: &boot.content.avatar, gamedata: &boot.gamedata, assets: &mut state.assets };
        let shown = if desk.page == Page::Selection { &mut self.avatars } else { &mut self.looks };
        let portrait = Portrait { scale: Scale::Large, dir: DIRECTION, head_only: false };
        for Portrayed { figure, center, quads, .. } in shown.iter_mut() {
            faces.cropped(&mut self.composer, figure, portrait, *center, quads);
        }
        let figures: Vec<(&str, &[Quad])> = shown.iter().map(|portrayed| (portrayed.slot.as_str(), portrayed.quads.as_slice())).collect();
        WindowPainter::new(&boot.content.ui, &mut state.assets, &mut state.text, &mut frame.overlay)
            .with_bitmaps(&figures)
            .window(window, &mut state.ui);
    }
}

fn keep(shown: &mut Vec<Portrayed>, next: Vec<Portrayed>) {
    let is_the_same = shown.len() == next.len() && shown.iter().zip(&next).all(|(a, b)| a.figure == b.figure);
    if !is_the_same {
        *shown = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_knows_its_tile_and_its_button() {
        let click = |parts: &[&str]| classify(&parts.iter().map(|part| (*part).to_owned()).collect::<Vec<_>>());
        assert_eq!(click(&["avatar_switcher", "avatar_grid", "avatar_tile_3", "tile_outline"]), Some(Click::Tile(3)));
        assert_eq!(click(&["avatar_switcher", "look_grid", "look_tile_0"]), Some(Click::Look(0)));
        assert_eq!((click(&["avatar_switcher", CONFIRM]), click(&["avatar_switcher"])), (Some(Click::Confirm), None));
    }
}
