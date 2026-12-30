use plugins::ui::{Change, Kind, Touch, Widget};
use render::{DrawList, Quad};
use ui::layout::Node;
use ui::skin::Rect;

use super::super::code::{self, Run};
use super::super::letters::Ground;
use super::super::names::Name;
use super::super::rich::{Inks, laid, placed};
use super::{Board, Outcome};
use crate::engine::text::TextCache;
use crate::host::Ctx;
use crate::windows::rich_html::RichText;
use crate::windows::settled;

const CURSOR_DISABLED: &str = "interactive_cursor_disabled";

enum Body {
    Rich(RichText),
    Code(Vec<Run>),
}

struct Line {
    id: u32,
    name: String,
    body: Body,
    drawn: DrawList,
    epoch: Option<u64>,
}

#[derive(Default)]
pub struct Lines {
    lines: Vec<Line>,
    over: Option<u32>,
    marked: Option<u32>,
}

impl Lines {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    fn link_at(&self, id: u32, at: Rect, (x, y): (i32, i32)) -> Option<u32> {
        let line = self.lines.iter().find(|line| line.id == id)?;
        let Body::Rich(text) = &line.body else { return None };
        text.link_at(x - at.x, y - at.y)?.parse().ok()
    }

    pub fn paint(&mut self, cache: &mut TextCache) {
        let epoch = Some(cache.epoch());
        for line in self.lines.iter_mut().filter(|line| line.epoch != epoch) {
            line.drawn.clear();
            match &line.body {
                Body::Rich(text) => text.draw(cache, &mut line.drawn, 0, 0),
                Body::Code(runs) => code::draw(cache, &mut line.drawn, runs),
            }
            let is_whole = line.drawn.quads.iter().all(settled);
            line.epoch = epoch.filter(|_| is_whole);
        }
    }

    pub fn bitmaps(&self) -> impl Iterator<Item = (&str, &[Quad])> {
        self.lines.iter().map(|line| (line.name.as_str(), line.drawn.quads.as_slice()))
    }
}

impl Board {
    pub(super) fn lay_lines(&mut self, ctx: &mut Ctx, root: &Node, ground: Ground) {
        let Some(boot) = ctx.state.boot.clone() else { return };
        let inks = Inks { ground, links: self.accent().words() };
        let lines = &mut self.lines.lines;
        super::visit(&self.widgets, &mut |widget: &Widget| {
            let name = Name::Picture(widget.id).to_string();
            let Some(width) = root.find(&name).map(|node| node.rect.w) else { return };
            let body = match &widget.kind {
                Kind::Rich(pieces) => {
                    let text = laid(&boot.content.ui, &mut ctx.state.text, pieces, inks, Some(width));
                    Body::Rich(placed(text, widget, width))
                }
                Kind::Code(text) => {
                    ctx.state.text.carry_mono();
                    Body::Code(code::runs(text, width))
                }
                _ => return,
            };
            lines.retain(|line| line.id != widget.id);
            lines.push(Line { id: widget.id, name, body, drawn: DrawList::default(), epoch: None });
        });
        self.lines.marked = None;
    }

    pub(super) fn click_line(&self, id: u32, at: Option<Rect>, mouse: (i32, i32)) -> Option<Outcome> {
        let link = self.lines.link_at(id, at?, mouse)?;
        Some(Outcome::Touched(Touch { id, change: Change::Picked(link) }))
    }

    pub fn hover_line(&mut self, path: Option<&[String]>, mouse: (i32, i32), rect_of: impl Fn(&str) -> Option<Rect>) {
        let Some(Name::Widget(id)) = path.and_then(Name::touched) else {
            self.lines.over = None;
            return;
        };
        let is_a_line = self.lines.lines.iter().any(|line| line.id == id);
        let at = is_a_line.then(|| rect_of(&Name::Widget(id).to_string())).flatten();
        self.lines.over = at.and_then(|at| self.lines.link_at(id, at, mouse)).map(|_| id);
    }

    pub fn point_at_links(&mut self, root: &mut Node) {
        let (over, before) = (self.lines.over, self.lines.marked);
        if over == before {
            return;
        }
        for (id, is_plain) in before.map(|id| (id, true)).into_iter().chain(over.map(|id| (id, false))) {
            if let Some(node) = root.find_mut(&Name::Widget(id).to_string()) {
                node.vars.insert(CURSOR_DISABLED.into(), is_plain.to_string().into());
            }
        }
        self.lines.marked = over;
    }
}
