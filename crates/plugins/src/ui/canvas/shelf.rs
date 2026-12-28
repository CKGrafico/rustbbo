use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::Kept;

#[derive(Debug, Default)]
struct Drawings {
    before: BTreeMap<u32, Vec<Kept>>,
    now: BTreeMap<u32, Vec<Kept>>,
}

/// The layers of every canvas of a view, from one drawing to the next. Those of a canvas that is not drawn any more are forgotten.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shelf(Rc<RefCell<Drawings>>);

impl Shelf {
    pub fn next(&self) {
        let mut drawings = self.0.borrow_mut();
        drawings.before = std::mem::take(&mut drawings.now);
    }

    pub fn take(&self, id: u32) -> Vec<Kept> {
        self.0.borrow_mut().before.remove(&id).unwrap_or_default()
    }

    pub fn put(&self, id: u32, layers: Vec<Kept>) {
        self.0.borrow_mut().now.insert(id, layers);
    }
}
