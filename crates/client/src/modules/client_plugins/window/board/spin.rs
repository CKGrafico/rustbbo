use plugins::ui::{Change, Kind, Touch, number_text};

use super::Board;
use super::fields::stepped;

const DELAY: f64 = 0.4;
const SLOW: f64 = 0.08;
const QUICK: f64 = 0.03;
const SLOW_STEPS: u32 = 12;
const SETTLE: f64 = 0.3;
const LONGEST_ANSWER: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Held { arrow: u32, next: Option<f64>, steps: u32 },
    Settling { until: Option<f64> },
    Told { until: Option<f64>, before: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spin {
    pub id: u32,
    known: f64,
    value: f64,
    phase: Phase,
}

impl Spin {
    fn touch(&self) -> Option<Touch> {
        let is_new = !matches!(self.phase, Phase::Told { .. }) && self.value != self.known;
        is_new.then_some(Touch { id: self.id, change: Change::Number(self.value) })
    }
}

impl Board {
    fn number(&self, id: u32) -> Option<(&Kind, f64)> {
        let kind = &self.find(id).filter(|widget| widget.is_enabled)?.kind;
        if let Kind::Number { value, .. } = kind { Some((kind, *value)) } else { None }
    }

    pub(super) fn spun_text(&self, id: u32) -> Option<String> {
        let spin = self.spin.filter(|spin| spin.id == id)?;
        let (Kind::Number { decimals, .. }, _) = self.number(id)? else { return None };
        Some(number_text(spin.value, *decimals))
    }

    pub(super) fn hold(&mut self, id: u32, arrow: u32) {
        let Some((_, shown)) = self.number(id) else { return };
        let before = self.spin.take();
        if let Some(other) = before.filter(|spin| spin.id != id) {
            self.finished = other.touch();
        }
        let (known, value) = before.filter(|spin| spin.id == id).map_or((shown, shown), |spin| {
            let known = if matches!(spin.phase, Phase::Told { .. }) { spin.value } else { spin.known };
            (known, spin.value)
        });
        let value = self.drafted(id).unwrap_or(value);
        let Some((kind, _)) = self.number(id) else { return };
        let value = stepped(kind, value, arrow);
        self.spin = Some(Spin { id, known, value, phase: Phase::Held { arrow, next: None, steps: 0 } });
    }

    pub(super) fn let_go(&mut self) {
        if let Some(Spin { phase: phase @ Phase::Held { .. }, .. }) = &mut self.spin {
            *phase = Phase::Settling { until: None };
        }
    }

    pub(super) fn settle_now(&mut self) {
        if let Some(Spin { phase: Phase::Settling { until }, .. }) = &mut self.spin {
            *until = Some(0.0);
        }
    }

    pub(super) fn expect(&mut self, id: u32, value: f64) {
        if let Some((_, before)) = self.number(id) {
            self.spin = Some(Spin { id, known: value, value, phase: Phase::Told { until: None, before } });
        }
    }

    pub(super) fn spun(&mut self, now: f64) -> Option<Touch> {
        let mut spin = self.spin.take()?;
        let (kind, shown) = self.number(spin.id)?;
        let mut told = None;
        match &mut spin.phase {
            Phase::Held { arrow, next, steps } => {
                if now >= *next.get_or_insert(now + DELAY) {
                    spin.value = stepped(kind, spin.value, *arrow);
                    *steps += 1;
                    *next = Some(now + if *steps < SLOW_STEPS { SLOW } else { QUICK });
                }
            }
            Phase::Settling { until } => {
                if now >= *until.get_or_insert(now + SETTLE) {
                    told = spin.touch();
                    spin.phase = Phase::Told { until: None, before: shown };
                }
            }
            Phase::Told { until, before } => {
                if shown != *before || now >= *until.get_or_insert(now + LONGEST_ANSWER) {
                    return None;
                }
            }
        }
        self.spin = Some(spin);
        told
    }
}

#[cfg(test)]
mod tests {
    use plugins::ui::Widget;

    use super::*;

    const X: u32 = 3;
    const FRAME: f64 = 1.0 / 60.0;

    fn board(value: f64) -> Board {
        let kind = Kind::Number { label: String::new(), value, least: 0.0, most: 40.0, decimals: 0, step: 1.0 };
        Board { widgets: vec![Widget::new(X, kind)], ..Board::new() }
    }

    fn run(board: &mut Board, clock: &mut f64, time: f64) -> Vec<Change> {
        let end = *clock + time;
        let mut told = Vec::new();
        while *clock < end {
            *clock += FRAME;
            told.extend(board.spun(*clock).map(|touch| touch.change));
        }
        told
    }

    #[test]
    fn an_arrow_that_is_held_goes_on_and_tells_only_where_it_stops() {
        let (mut board, mut clock) = (board(5.0), 0.0);
        board.hold(X, 0);
        assert_eq!(board.spun_text(X).as_deref(), Some("6"));
        assert_eq!(run(&mut board, &mut clock, 1.0), []);
        let shown: f64 = board.spun_text(X).expect("its number").parse().expect("a number");
        assert!((8.0..20.0).contains(&shown), "{shown}");
        board.let_go();
        assert_eq!(run(&mut board, &mut clock, 1.0), [Change::Number(shown)]);
        board.hold(X, 0);
        assert_eq!(run(&mut board, &mut clock, 9.0), []);
        assert_eq!(board.spun_text(X).as_deref(), Some("40"));
    }

    #[test]
    fn quick_clicks_are_told_together() {
        let (mut board, mut clock) = (board(5.0), 0.0);
        for _ in 0..4 {
            board.hold(X, 0);
            assert_eq!(run(&mut board, &mut clock, 0.05), []);
            board.let_go();
            assert_eq!(run(&mut board, &mut clock, 0.1), []);
        }
        assert_eq!(run(&mut board, &mut clock, 0.5), [Change::Number(9.0)]);
        board.hold(X, 1);
        board.let_go();
        assert_eq!(run(&mut board, &mut clock, 0.5), [Change::Number(8.0)], "it goes on from what was told");
        assert_eq!(run(&mut board, &mut clock, 2.0), []);
        assert_eq!(board.spun_text(X), None, "the hotel did not change it");
    }

    #[test]
    fn going_back_tells_nothing() {
        let (mut board, mut clock) = (board(5.0), 0.0);
        for arrow in [0, 1] {
            board.hold(X, arrow);
            board.let_go();
        }
        assert_eq!(run(&mut board, &mut clock, 0.5), []);
    }
}
