use serde::{Deserialize, Serialize};

use super::{Change, Kind, Response, Ui, about};
use crate::color::Color;

/// Some words of a line of `ui.rich`, written in the same way.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub text: String,
    pub is_bold: bool,
    pub is_italic: bool,
    pub color: Option<Color>,
    pub is_link: bool,
}

/// A paragraph whose words are not all written in the same way: `line.text("Pip").bold(); line.text(" is here");`.
#[derive(Debug, Default)]
pub struct Rich {
    pieces: Vec<Piece>,
    picked: Option<usize>,
}

/// Some words that have just been written in a `ui.rich`.
#[derive(Debug)]
pub struct Said<'r> {
    piece: &'r mut Piece,
    is_clicked: bool,
}

impl Rich {
    fn add(&mut self, piece: Piece) -> Said<'_> {
        let at = self.pieces.len();
        self.pieces.push(piece);
        Said { is_clicked: self.picked == Some(at) && self.pieces[at].is_link, piece: &mut self.pieces[at] }
    }

    /// Goes on with these words. Spaces are yours: `line.text(" sells a ")`.
    pub fn text(&mut self, text: impl ToString) -> Said<'_> {
        self.add(Piece { text: text.to_string(), ..Piece::default() })
    }

    /// Goes on with words that can be clicked: `if line.link("Throne").clicked() { … }`.
    #[must_use = "ask it whether it was clicked"]
    pub fn link(&mut self, text: impl ToString) -> Said<'_> {
        self.add(Piece { text: text.to_string(), is_link: true, ..Piece::default() })
    }
}

impl Said<'_> {
    /// In bold.
    pub fn bold(self) -> Self {
        self.piece.is_bold = true;
        self
    }

    /// Leaning.
    pub fn italic(self) -> Self {
        self.piece.is_italic = true;
        self
    }

    /// With this colour.
    pub fn color(self, color: Color) -> Self {
        self.piece.color = Some(color);
        self
    }

    /// The user has just clicked them. Only for a `link`.
    pub fn clicked(self) -> bool {
        self.is_clicked
    }
}

impl Ui<'_> {
    /// A paragraph with words in bold, of another colour or that can be clicked:
    /// `ui.rich(|line| { line.text("Pip").bold(); line.text(" sells a "); if line.link("Throne").clicked() { … } })`.
    pub fn rich(&mut self, write: impl FnOnce(&mut Rich)) -> Response<'_, about::Rich> {
        let (id, change) = self.touched();
        let picked = if let Some(Change::Picked(index)) = change { usize::try_from(index).ok() } else { None };
        let mut rich = Rich { pieces: Vec::new(), picked };
        write(&mut rich);
        self.put(id, Kind::Rich(rich.pieces), picked.is_some())
    }
}
