use proto::messages::SecondsUntil;

use super::stops::OVER;

const ASKED_ABOUT: i64 = 1_798_848_000_000;
const DAY: &str = "2027-01-02 00:";
const MINUTE: i64 = 60_000;
const ASK_AGAIN: f64 = 15_000.0;
const CORRECT_AGAIN: f64 = 600_000.0;
const LONGEST_ANSWER: f64 = 5_000.0;
const LEAST_CORRECTION: f64 = 1_000.0;

#[derive(Debug, Clone, PartialEq)]
struct Question {
    time: String,
    minute: i64,
    sent: f64,
}

#[derive(Debug, Default)]
pub struct HotelClock {
    question: Option<Question>,
    asked: i64,
    offset: Option<f64>,
    latest: i64,
    next: f64,
    is_over: bool,
}

impl HotelClock {
    pub fn resume(&mut self) {
        self.question = None;
        self.next = 0.0;
    }

    pub fn question(&mut self, now: f64) -> Option<String> {
        if self.is_over || now < self.next {
            return None;
        }
        let minute = self.asked % 60;
        self.asked += 1;
        self.next = now + ASK_AGAIN;
        let time = format!("{DAY}{minute:02}");
        self.question = Some(Question { time: time.clone(), minute, sent: now });
        Some(time)
    }

    pub fn answer(&mut self, answer: &SecondsUntil, now: f64) {
        let Some(question) = self.question.take_if(|question| question.time == answer.time) else { return };
        if now - question.sent > LONGEST_ANSWER || answer.seconds < 0 {
            return;
        }
        let hotel = ASKED_ABOUT + question.minute * MINUTE - i64::from(answer.seconds) * 1000;
        if hotel >= OVER {
            self.is_over = true;
            return;
        }
        let offset = hotel as f64 - f64::midpoint(question.sent, now);
        if self.offset.is_none_or(|known| (offset - known).abs() > LEAST_CORRECTION) {
            self.offset = Some(offset);
        }
        self.next = now + CORRECT_AGAIN;
    }

    pub fn time(&mut self, now: f64) -> Option<i64> {
        let time = (now + self.offset?).floor() as i64;
        if time >= OVER {
            self.is_over = true;
        }
        if self.is_over {
            return None;
        }
        self.latest = self.latest.max(time);
        Some(self.latest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn until(time: &str, seconds: i32) -> SecondsUntil {
        SecondsUntil { time: time.into(), seconds }
    }

    #[test]
    fn the_time_of_the_hotel_comes_from_how_long_is_left() {
        let mut clock = HotelClock::default();
        assert_eq!((clock.question(0.0).as_deref(), clock.question(1.0), clock.time(1.0)), (Some("2027-01-02 00:00"), None, None));
        clock.answer(&until("2027-01-01 00:00", 9), 200.0);
        assert_eq!(clock.time(200.0), None, "it is the answer to another question");
        clock.answer(&until("2027-01-02 00:00", 90_000), 200.0);
        assert_eq!(clock.time(100.0), Some(ASKED_ABOUT - 90_000_000));
        assert_eq!(clock.time(50.0), Some(ASKED_ABOUT - 90_000_000), "it never goes back");
        assert_eq!((clock.question(20_000.0), clock.question(700_000.0).as_deref()), (None, Some("2027-01-02 00:01")));
        clock.resume();
        assert_eq!(clock.question(700_001.0).as_deref(), Some("2027-01-02 00:02"), "coming back to the game asks at once");
    }

    #[test]
    fn a_late_answer_does_not_count_and_the_question_is_made_again() {
        let mut clock = HotelClock::default();
        clock.question(0.0);
        clock.answer(&until("2027-01-02 00:00", 90_000), 6_000.0);
        assert_eq!((clock.time(6_000.0), clock.question(15_000.0).as_deref()), (None, Some("2027-01-02 00:01")));
    }

    #[test]
    fn after_the_last_city_nothing_more_is_asked() {
        let mut clock = HotelClock::default();
        clock.question(0.0);
        clock.answer(&until("2027-01-02 00:00", 60), 10.0);
        assert_eq!((clock.time(10.0), clock.question(1e9)), (None, None));
    }
}
