use ui::skin::Rect;

#[derive(Debug, Default)]
pub struct StandRoom {
    pub asked: i32,
    pub given: Option<Rect>,
}

impl StandRoom {
    pub fn ready(&self) -> Option<Rect> {
        self.given.filter(|given| self.asked > 0 && given.h == self.asked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_is_ready_when_it_has_the_height_that_was_asked() {
        let given = Some(Rect::new(5, 6, 170, 40));
        assert_eq!(StandRoom { asked: 40, given }.ready(), given);
        assert_eq!(StandRoom { asked: 52, given }.ready(), None);
        assert_eq!(StandRoom { asked: 0, given: Some(Rect::new(5, 6, 170, 0)) }.ready(), None);
    }
}
