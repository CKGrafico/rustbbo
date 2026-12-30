use super::response::about;
use super::widget::{Change, Kind};
use super::{Response, Ui};
use crate::looks::{Look, LookPart};

const GARMENTS: u32 = 200;
const COLORS: u32 = 93;

fn wear(look: &mut Look, part: LookPart, change: Option<Change>) -> bool {
    match change {
        Some(Change::Worn(Some(garment))) if garment.part == part => look.put_on(garment),
        Some(Change::Worn(None)) => look.take_off(part),
        _ => return false,
    }
    true
}

impl Ui<'_> {
    /// Every garment of a part, as in the editor of the client, to put one on a look: `ui.garments(LookPart::Hat, &mut self.look)`.
    /// All of them can be chosen, also those of the club and those that are sold, which have their mark. Only the look you give
    /// changes: what your avatar wears stays as it is.
    pub fn garments(&mut self, part: LookPart, look: &mut Look) -> Response<'_, about::Clothes> {
        let (id, change) = self.touched();
        let is_changed = wear(look, part, change);
        self.put(id, Kind::Garments { part, look: look.clone(), height: GARMENTS }, is_changed)
    }

    /// The colours for what a look wears in a part, to change them: `ui.garment_colors(LookPart::Hat, &mut self.look)`. There is one
    /// palette for each area that can be coloured, and nothing when it has none.
    pub fn garment_colors(&mut self, part: LookPart, look: &mut Look) -> Response<'_, about::Clothes> {
        let (id, change) = self.touched();
        let is_changed = wear(look, part, change);
        self.put(id, Kind::GarmentColors { part, look: look.clone(), height: COLORS }, is_changed)
    }
}

impl Response<'_, about::Clothes> {
    /// How tall it is, in pixels. What does not fit is reached with the wheel or its bar.
    pub fn height(self, pixels: u32) -> Self {
        if let Kind::Garments { height, .. } | Kind::GarmentColors { height, .. } = &mut self.widget.kind {
            *height = pixels;
        }
        self
    }
}
