use std::cmp::Reverse;

use avatar::compose::{Composer, Portrait, Scale};
use avatar::figure::{FigureData, parse_figure};
use avatar::kind::PartKind;
use markup::html::Element;
use plugins::looks::{Garment, GarmentColor, Look, LookPart};
use plugins::ui::{Kind, Widget};
use render::{Clip, Quad};
use ui::layout::Node;
use ui::param::{INPUT_PROCESSOR, PARENT_CONTEXT};
use ui::skin::{Rect, State as Light};

use super::elements::{element, named, sized};
use super::measures::Measures;
use super::names::Name;
use super::pictures::client_image;
use super::style::LIST_BAR;
use crate::host::State;
use crate::imaging::clothes::{self as drawing, Absence, DOWNLOAD_ICON, draw_garment};
use crate::imaging::portrait::Faces;
use crate::imaging::product_icon::centred_image;
use crate::modules::client_plugins::desk::{colors_of, garments_of, set_gender};
use crate::windows::lists;

const GARMENT: (i32, i32) = (50, 50);
const CHIP: (i32, i32) = (15, 23);
const BETWEEN_PALETTES: i32 = 6;
const CLUB: i32 = 2;
const FACE_DIRECTION: u8 = 2;
const HIGHLIGHT: &str = "avatar_editor_parts_hilite";
const TAKE_OFF: &str = "avatar_editor_generic_remove_selection";
const CLUB_MARK: &str = "icons_hc_icon_small";
const SOLD_MARK: &str = "icons_wearable";
const CHIP_FACE: &str = "avatar_editor_editor_clr_13x21_2";
const CHIP_EDGE: &str = "avatar_editor_editor_clr_13x21_1";
const CHOSEN_CHIP_EDGE: &str = "avatar_editor_editor_clr_13x21_3";
const CLUB_ON_GARMENT: [f32; 2] = [45.0, 44.5];
const CLUB_ON_CHIP: [f32; 2] = [8.0, 14.5];
const SOLD_BOTTOM: f32 = 50.0;
const CHIP_MIDDLE: [f32; 2] = [7.5, 10.5];
const HOVERED: u8 = 128;
const DISABLED: u8 = 128;

#[derive(Debug, Clone, PartialEq)]
enum Subject {
    TakeOff,
    Worn { kind: PartKind, set: u32, tints: Vec<Option<u32>> },
    Face(String),
    Chip(u32),
}

#[derive(Debug)]
struct Cell {
    choice: Option<Garment>,
    subject: Subject,
    palette: i32,
    is_chosen: bool,
    needs_club: bool,
    is_sold: bool,
    thumb: Vec<Quad>,
    drawn_at: Option<u64>,
}

impl Cell {
    fn new(choice: Option<Garment>, subject: Subject) -> Self {
        Self { choice, subject, palette: 0, is_chosen: false, needs_club: false, is_sold: false, thumb: Vec::new(), drawn_at: None }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Shown {
    part: LookPart,
    look: Look,
    is_of_colors: bool,
}

#[derive(Debug)]
struct Grid {
    id: u32,
    shown: Shown,
    is_enabled: bool,
    cells: Vec<Cell>,
    columns: i32,
    seen: (i32, i32),
    hovered: Option<usize>,
    name: String,
    quads: Vec<Quad>,
}

fn sorted_colors(figure: &FigureData, part: LookPart) -> Vec<GarmentColor> {
    let mut colors = colors_of(figure, part);
    colors.sort_by_key(|color| color.needs_club);
    colors
}

fn garment_cells(figure: &FigureData, Shown { part, look, .. }: &Shown) -> Vec<Cell> {
    let Some(kind) = PartKind::new(part.code()) else { return Vec::new() };
    let worn = look.garment(*part);
    let palette = sorted_colors(figure, *part);
    let tint_of = |number: u32| palette.iter().find(|color| color.number == number).map(|color| color.color.number());
    let usual = palette.first().map(|color| color.number);
    let of_worn = worn.as_ref().map_or(&[][..], |worn| &worn.colors);
    let mut choices = garments_of(figure, *part, look.gender);
    choices.sort_by_key(|choice| (choice.is_sold, Reverse(choice.needs_club), Reverse(choice.number)));
    let is_needed = figure.mandatory_kinds(set_gender(look.gender), CLUB).any(|needed| needed == kind);
    let nothing = Cell { is_chosen: worn.is_none(), ..Cell::new(None, Subject::TakeOff) };
    let garments = choices.into_iter().map(|choice| {
        let colors: Vec<u32> = (0..choice.colors as usize).filter_map(|area| of_worn.get(area).copied().or(usual)).collect();
        let tints = colors.iter().map(|&number| tint_of(number)).collect();
        let garment = Garment { part: *part, number: choice.number, colors };
        let subject =
            if *part == LookPart::Body { Subject::Face(garment.to_string()) } else { Subject::Worn { kind, set: choice.number, tints } };
        Cell {
            is_chosen: worn.as_ref().is_some_and(|worn| worn.number == choice.number),
            needs_club: choice.needs_club,
            is_sold: choice.is_sold,
            ..Cell::new(Some(garment), subject)
        }
    });
    (!is_needed).then_some(nothing).into_iter().chain(garments).collect()
}

fn color_cells(figure: &FigureData, Shown { part, look, .. }: &Shown) -> Vec<Cell> {
    let Some(worn) = look.garment(*part) else { return Vec::new() };
    let areas =
        garments_of(figure, *part, look.gender).iter().find(|choice| choice.number == worn.number).map_or(0, |choice| choice.colors);
    let palette = sorted_colors(figure, *part);
    let Some(usual) = palette.first().map(|color| color.number) else { return Vec::new() };
    let now: Vec<u32> = (0..areas as usize).map(|area| worn.colors.get(area).copied().unwrap_or(usual)).collect();
    let mut cells = Vec::with_capacity(palette.len() * now.len());
    for area in 0..now.len() {
        cells.extend(palette.iter().map(|color| {
            let mut colors = now.clone();
            colors[area] = color.number;
            let garment = Garment { colors, ..worn.clone() };
            Cell {
                palette: area as i32,
                is_chosen: now[area] == color.number,
                needs_club: color.needs_club,
                ..Cell::new(Some(garment), Subject::Chip(color.color.number()))
            }
        }));
    }
    cells
}

impl Grid {
    fn new(state: &State, widget: &Widget) -> Option<Self> {
        let (part, look, is_of_colors) = match &widget.kind {
            Kind::Garments { part, look, .. } => (part, look, false),
            Kind::GarmentColors { part, look, .. } => (part, look, true),
            _ => return None,
        };
        let shown = Shown { part: *part, look: look.clone(), is_of_colors };
        let figure = state.boot.as_ref().map(|boot| &boot.content.avatar.figure);
        let cells = figure.map(|figure| if is_of_colors { color_cells(figure, &shown) } else { garment_cells(figure, &shown) });
        Some(Self {
            id: widget.id,
            shown,
            is_enabled: widget.is_enabled,
            cells: cells.unwrap_or_default(),
            columns: 1,
            seen: (0, 0),
            hovered: None,
            name: Name::Picture(widget.id).to_string(),
            quads: Vec::new(),
        })
    }

    fn size(&self) -> (i32, i32) {
        if self.shown.is_of_colors { CHIP } else { GARMENT }
    }

    fn in_a_palette(&self) -> i32 {
        self.cells.iter().take_while(|cell| cell.palette == 0).count() as i32
    }

    fn corner(&self, index: usize, columns: i32) -> (i32, i32) {
        let (width, height) = self.size();
        let (palette, each) = (self.cells.get(index).map_or(0, |cell| cell.palette), self.in_a_palette());
        let at = index as i32 - palette * each;
        let above = palette * ((each + columns - 1) / columns * height + BETWEEN_PALETTES);
        (at % columns * width, above + at / columns * height)
    }

    fn height(&self, columns: i32) -> i32 {
        self.cells.len().checked_sub(1).map_or(0, |last| self.corner(last, columns).1 + self.size().1)
    }

    fn columns_in(&self, width: i32) -> i32 {
        (width / self.size().0).max(1)
    }

    fn fill(&self, root: &mut Node) {
        let Some(rows) = root.find_mut(&Name::Rows(self.id).to_string()).and_then(|list| list.find_mut(super::markup::ROWS)) else {
            return;
        };
        let Some(grid) = rows.children.iter_mut().find(|child| *child.name == *Name::Clothes(self.id).to_string()) else { return };
        let columns = self.columns_in(grid.rect.w);
        grid.rect.h = self.height(columns);
        let picture = Node {
            kind: "bitmap".into(),
            name: self.name.as_str().into(),
            rect: Rect::new(0, 0, grid.rect.w, grid.rect.h),
            params: PARENT_CONTEXT,
            ..Node::default()
        };
        let (width, height) = self.size();
        let cells = (0..self.cells.len()).map(|index| {
            let (x, y) = self.corner(index, columns);
            Node {
                kind: "region".into(),
                name: Name::Option(self.id, index as u32).to_string().into(),
                rect: Rect::new(x, y, width, height),
                params: PARENT_CONTEXT | INPUT_PROCESSOR,
                ..Node::default()
            }
        });
        grid.children = std::iter::once(picture).chain(cells).collect();
        rows.rect.h = rows.children.iter().map(|child| child.rect.y + child.rect.h).max().unwrap_or_default();
    }

    fn watch(&mut self, root: &Node) {
        let Some(items) = lists::items(root, &Name::Rows(self.id).to_string()) else { return };
        let Some(grid) = items.find(&Name::Clothes(self.id).to_string()) else { return };
        self.columns = self.columns_in(grid.rect.w);
        self.seen = (items.scroll, items.scroll + items.rect.h);
        self.hovered = grid.children.iter().skip(1).position(|cell| matches!(cell.state, Light::Hovering | Light::Pressed));
    }
}

fn draw_thumb(state: &mut State, composer: &mut Composer, cell: &mut Cell) {
    let epoch = state.assets.epoch();
    if cell.drawn_at == Some(epoch) {
        return;
    }
    cell.thumb.clear();
    let Some(boot) = state.boot.as_ref() else { return };
    let (avatar, ui) = (&boot.content.avatar, &boot.content.ui);
    let middle = [GARMENT.0 as f32 / 2.0, GARMENT.1 as f32 / 2.0];
    let mut is_ready = true;
    match &cell.subject {
        Subject::TakeOff => match client_image(ui, &mut state.assets, TAKE_OFF) {
            Some(image) => cell.thumb.push(centred_image(image, middle)),
            None => is_ready = false,
        },
        Subject::Worn { kind, set, tints } => {
            let garment = drawing::Garment { kind: *kind, set: *set, colors: Some(tints) };
            match draw_garment(avatar, &boot.gamedata, &mut state.assets, garment) {
                Ok(drawn) => {
                    let (x, y) = ((GARMENT.0 - drawn.size.0) / 2, (GARMENT.1 - drawn.size.1) / 2);
                    cell.thumb.extend(drawn.quads.into_iter().map(|quad| quad.translated(x as f32, y as f32)));
                }
                Err(absence) => {
                    is_ready = absence == Absence::Missing;
                    cell.thumb.extend(client_image(ui, &mut state.assets, DOWNLOAD_ICON).map(|image| centred_image(image, middle)));
                }
            }
        }
        Subject::Face(figure) => {
            let mut faces = Faces { avatar, gamedata: &boot.gamedata, assets: &mut state.assets };
            let portrait = Portrait { scale: Scale::Large, dir: FACE_DIRECTION, head_only: true };
            faces.cropped(composer, &parse_figure(figure), portrait, middle, &mut cell.thumb);
            is_ready = false;
        }
        Subject::Chip(color) => match client_image(ui, &mut state.assets, CHIP_FACE) {
            Some(face) => cell.thumb.push(centred_image(face, CHIP_MIDDLE).tint(*color, u8::MAX)),
            None => is_ready = false,
        },
    }
    cell.drawn_at = is_ready.then_some(epoch);
}

impl Grid {
    fn paint(&mut self, state: &mut State, composer: &mut Composer) {
        self.quads.clear();
        let (width, height) = self.size();
        for index in 0..self.cells.len() {
            let (x, y) = self.corner(index, self.columns);
            if y + height <= self.seen.0 || y >= self.seen.1 {
                continue;
            }
            let start = self.quads.len();
            let cell = &mut self.cells[index];
            draw_thumb(state, composer, cell);
            let Some(boot) = state.boot.as_ref() else { return };
            let mut image = |name: &str| client_image(&boot.content.ui, &mut state.assets, name);
            let is_hovered = self.is_enabled && self.hovered == Some(index);
            if self.shown.is_of_colors {
                self.quads.extend_from_slice(&cell.thumb);
                let edge = if cell.is_chosen { CHOSEN_CHIP_EDGE } else { CHIP_EDGE };
                self.quads.extend(image(edge).map(|edge| centred_image(edge, CHIP_MIDDLE)));
                self.quads.extend(cell.needs_club.then(|| image(CLUB_MARK)).flatten().map(|mark| centred_image(mark, CLUB_ON_CHIP)));
            } else {
                let middle = [width as f32 / 2.0, height as f32 / 2.0];
                if cell.is_chosen || is_hovered {
                    let alpha = if cell.is_chosen { u8::MAX } else { HOVERED };
                    self.quads.extend(image(HIGHLIGHT).map(|light| centred_image(light, middle).tint(0xFF_FF_FF, alpha)));
                }
                self.quads.extend_from_slice(&cell.thumb);
                self.quads.extend(cell.needs_club.then(|| image(CLUB_MARK)).flatten().map(|mark| centred_image(mark, CLUB_ON_GARMENT)));
                let sold = cell.is_sold.then(|| image(SOLD_MARK)).flatten();
                self.quads.extend(sold.map(|mark| Quad::sprite(mark, 0.0, SOLD_BOTTOM - f32::from(mark.h), false)));
            }
            let (x, y) = (x as f32, y as f32);
            let inside = Clip::Rect { x, y, w: width as f32, h: height as f32 };
            for quad in &mut self.quads[start..] {
                *quad = quad.translated(x, y).clip(inside);
                if !self.is_enabled {
                    quad.color[3] = quad.color[3].min(DISABLED);
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Clothes {
    grids: Vec<Grid>,
    composer: Composer,
}

impl Clothes {
    pub fn show(&mut self, state: &State, widgets: &[&Widget]) {
        self.grids = widgets.iter().filter_map(|widget| Grid::new(state, widget)).collect();
    }

    pub fn fill(&self, root: &mut Node) {
        self.grids.iter().for_each(|grid| grid.fill(root));
    }

    pub fn watch(&mut self, root: &Node) {
        self.grids.iter_mut().for_each(|grid| grid.watch(root));
    }

    pub fn paint(&mut self, state: &mut State) {
        let Self { grids, composer } = self;
        grids.iter_mut().for_each(|grid| grid.paint(state, composer));
    }

    pub fn bitmaps(&self) -> impl Iterator<Item = (&str, &[Quad])> {
        self.grids.iter().map(|grid| (grid.name.as_str(), grid.quads.as_slice()))
    }

    pub fn picked(&self, id: u32, index: u32) -> Option<Option<Garment>> {
        let grid = self.grids.iter().find(|grid| grid.id == id)?;
        grid.cells.get(index as usize).map(|cell| cell.choice.clone())
    }
}

impl Measures<'_> {
    pub(super) fn clothes(&mut self, id: u32, (width, height): (i32, i32)) -> Element {
        let grid = sized(named(element("div", ""), Name::Clothes(id)), (width - LIST_BAR, height));
        self.list(Name::Rows(id).to_string(), (width, height), vec![grid])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"<figuredata><colors>
        <palette id="3"><color id="61" index="5" club="0" selectable="1">111111</color><color id="62" index="3" club="2" selectable="1">222222</color><color id="63" index="6" club="0" selectable="1">333333</color></palette></colors><sets>
        <settype type="ch" paletteid="3" mand_m_0="1" mand_m_1="1" mand_f_0="1" mand_f_1="1">
            <set id="215" gender="M" club="0" selectable="1" colorable="1"><part type="ch" id="215" colorindex="1"/></set>
            <set id="220" gender="U" club="2" selectable="1" colorable="1"><part type="ch" id="220" colorindex="1"/><part type="ls" id="220" colorindex="2"/></set>
            <set id="230" gender="U" club="0" selectable="1" sellable="1" colorable="1"><part type="ch" id="230" colorindex="1"/></set>
            <set id="240" gender="F" club="0" selectable="1" colorable="1"><part type="ch" id="240" colorindex="1"/></set></settype>
        <settype type="hr" paletteid="3">
            <set id="100" gender="U" club="0" selectable="1" colorable="1"><part type="hr" id="100" colorindex="1"/></set></settype></sets></figuredata>"#;

    fn shown(part: LookPart, figure: &str) -> Shown {
        Shown { part, look: Look::new(figure, plugins::looks::Gender::Male), is_of_colors: false }
    }

    fn told(cells: &[Cell]) -> Vec<(String, bool)> {
        cells.iter().map(|cell| (cell.choice.as_ref().map_or_else(|| "nothing".into(), Garment::to_string), cell.is_chosen)).collect()
    }

    #[test]
    fn every_garment_of_the_gender_can_be_chosen_and_keeps_the_colours_worn() {
        let figure = FigureData::parse(DATA).expect("figure data");
        let cells = garment_cells(&figure, &shown(LookPart::Shirt, "ch-215-63"));
        let expected = [("ch-220-63-61", false), ("ch-215-63", true), ("ch-230-63", false)].map(|(code, on)| (code.to_owned(), on));
        assert_eq!(told(&cells), expected);
        assert_eq!(
            cells.iter().map(|cell| (cell.needs_club, cell.is_sold)).collect::<Vec<_>>(),
            [(true, false), (false, false), (false, true)]
        );
    }

    #[test]
    fn what_is_not_needed_can_be_taken_off() {
        let figure = FigureData::parse(DATA).expect("figure data");
        assert_eq!(told(&garment_cells(&figure, &shown(LookPart::Hair, "ch-215-63")))[0], ("nothing".to_owned(), true));
        assert_eq!(told(&garment_cells(&figure, &shown(LookPart::Hair, "hr-100-61")))[0], ("nothing".to_owned(), false));
    }

    #[test]
    fn each_area_has_its_palette_and_changes_only_its_colour() {
        let figure = FigureData::parse(DATA).expect("figure data");
        let cells = color_cells(&figure, &shown(LookPart::Shirt, "ch-220-63-61"));
        let codes: Vec<String> = told(&cells).into_iter().map(|(code, _)| code).collect();
        assert_eq!(codes, ["ch-220-61-61", "ch-220-63-61", "ch-220-62-61", "ch-220-63-61", "ch-220-63-63", "ch-220-63-62"]);
        assert_eq!(cells.iter().map(|cell| cell.is_chosen).collect::<Vec<_>>(), [false, true, false, true, false, false]);
        assert!(color_cells(&figure, &shown(LookPart::Hair, "ch-215-63")).is_empty(), "it wears nothing there");
    }

    #[test]
    fn the_second_palette_begins_under_the_first() {
        let figure = FigureData::parse(DATA).expect("figure data");
        let shown = Shown { is_of_colors: true, ..shown(LookPart::Shirt, "ch-220-63-61") };
        let grid = Grid {
            id: 1,
            cells: color_cells(&figure, &shown),
            shown,
            is_enabled: true,
            columns: 2,
            seen: (0, 0),
            hovered: None,
            name: String::new(),
            quads: Vec::new(),
        };
        let corners: Vec<_> = (0..6).map(|index| grid.corner(index, 2)).collect();
        assert_eq!(corners, [(0, 0), (15, 0), (0, 23), (0, 52), (15, 52), (0, 75)]);
        assert_eq!(grid.height(2), 98);
    }
}
