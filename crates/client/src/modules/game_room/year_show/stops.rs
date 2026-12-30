#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motif {
    Island,
    Roo,
    Peak,
    Flower,
    Aurora,
    Sugarloaf,
    BigBen,
    Cathedral,
    Bosphorus,
    Gate,
    Sol,
    Colosseum,
    Canal,
    Clock,
    Ball,
    Tower,
    Sail,
    Bridge,
    Spire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    pub city: &'static str,
    pub motif: Motif,
    pub is_australia: bool,
    pub start: i64,
}

const NEW_YEAR: i64 = 1_798_761_600_000;
const HALF: i64 = 30_000;
pub const LASTS: i64 = 60_000;
pub const ANNOUNCED: i64 = 300_000;
const MINUTE: i64 = 60_000;

const fn stop(minutes_ahead: i64, city: &'static str, motif: Motif) -> Stop {
    Stop { city, motif, is_australia: false, start: NEW_YEAR - minutes_ahead * MINUTE - HALF }
}

const fn australian(minutes_ahead: i64, city: &'static str, motif: Motif) -> Stop {
    Stop { is_australia: true, ..stop(minutes_ahead, city, motif) }
}

const PARIS: Stop = stop(60, "Paris", Motif::Tower);

const STOPS: [Stop; 38] = [
    stop(840, "Kiritimati", Motif::Island),
    stop(825, "Chatham", Motif::Flower),
    stop(780, "Auckland", Motif::Sail),
    stop(720, "Suva", Motif::Island),
    australian(660, "Sydney", Motif::Roo),
    australian(630, "Adelaide", Motif::Flower),
    australian(600, "Brisbane", Motif::Bridge),
    australian(570, "Darwin", Motif::Island),
    stop(540, "Tokyo", Motif::Peak),
    australian(525, "Eucla", Motif::Roo),
    australian(480, "Perth", Motif::Sail),
    stop(420, "Bangkok", Motif::Bridge),
    stop(390, "Yangon", Motif::Flower),
    stop(360, "Dhaka", Motif::Sail),
    stop(345, "Kathmandu", Motif::Peak),
    stop(330, "Mumbai", Motif::Flower),
    stop(300, "Islamabad", Motif::Peak),
    stop(270, "Kabul", Motif::Flower),
    stop(240, "Dubai", Motif::Spire),
    stop(210, "Tehran", Motif::Peak),
    stop(180, "Istanbul", Motif::Bosphorus),
    stop(120, "Helsinki", Motif::Cathedral),
    PARIS,
    stop(0, "London", Motif::BigBen),
    stop(-60, "Praia", Motif::Island),
    stop(-120, "Nuuk", Motif::Aurora),
    stop(-180, "Rio", Motif::Sugarloaf),
    stop(-210, "St John's", Motif::Clock),
    stop(-240, "San Juan", Motif::Island),
    stop(-300, "New York", Motif::Ball),
    stop(-360, "Mexico City", Motif::Flower),
    stop(-420, "Denver", Motif::Peak),
    stop(-480, "Los Angeles", Motif::Island),
    stop(-540, "Anchorage", Motif::Aurora),
    stop(-570, "Taiohae", Motif::Flower),
    stop(-600, "Honolulu", Motif::Island),
    stop(-660, "Pago Pago", Motif::Island),
    stop(-720, "Baker Island", Motif::Ball),
];

pub const OVER: i64 = STOPS[STOPS.len() - 1].start + LASTS;

const ROOMS: [(&str, i32); 9] = [
    ("us", 70_616_906),
    ("br", 153_902_892),
    ("de", 27_172_224),
    ("es", 108_856_171),
    ("fi", 18_332_366),
    ("fr", 46_990_532),
    ("it", 15_241_118),
    ("nl", 39_621_561),
    ("tr", 12_581_418),
];

fn code(environment: &str) -> &str {
    match environment.strip_prefix("hh").unwrap_or(environment) {
        "en" => "us",
        "pt" => "br",
        other => other,
    }
}

pub fn room_of(environment: &str) -> Option<i32> {
    ROOMS.iter().find(|(known, _)| *known == code(environment)).map(|(_, room)| *room)
}

fn at_home(environment: &str) -> Stop {
    let (city, motif) = match code(environment) {
        "de" => ("Berlin", Motif::Gate),
        "es" => ("Madrid", Motif::Sol),
        "it" => ("Rome", Motif::Colosseum),
        "nl" => ("Amsterdam", Motif::Canal),
        _ => return PARIS,
    };
    Stop { city, motif, ..PARIS }
}

pub fn next(now: i64, environment: &str) -> Option<Stop> {
    if now < STOPS[0].start - ANNOUNCED || now >= OVER {
        return None;
    }
    let found = STOPS.iter().find(|stop| now < stop.start + LASTS).copied()?;
    Some(if found == PARIS { at_home(environment) } else { found })
}

pub fn running(now: i64, environment: &str) -> Option<Stop> {
    next(now, environment).filter(|stop| now >= stop.start)
}

pub fn named(city: &str) -> Option<Stop> {
    let homes = ROOMS.iter().map(|(code, _)| at_home(code));
    STOPS.into_iter().chain(homes).find(|stop| stop.city.eq_ignore_ascii_case(city))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hotel_has_its_room_and_its_city() {
        assert_eq!(
            (room_of("hhes"), room_of("en"), room_of("pt"), room_of("d63")),
            (Some(108_856_171), Some(70_616_906), Some(153_902_892), None)
        );
        let midnight = NEW_YEAR - 60 * MINUTE;
        assert_eq!(["hhes", "hhde", "hhfi"].map(|hotel| running(midnight, hotel).expect("a city").city), ["Madrid", "Berlin", "Paris"]);
    }

    #[test]
    fn a_show_lasts_a_minute_around_midnight_and_is_known_before() {
        let start = STOPS[0].start;
        assert_eq!((next(start - ANNOUNCED - 1, "es"), running(start - 1, "es")), (None, None));
        assert_eq!(next(start - ANNOUNCED, "es").map(|stop| stop.city), Some("Kiritimati"));
        assert_eq!(running(start + LASTS - 1, "es").map(|stop| stop.city), Some("Kiritimati"));
        assert_eq!(next(start + LASTS, "es").map(|stop| stop.city), Some("Chatham"));
        assert_eq!(next(STOPS[37].start + LASTS, "es"), None);
    }
}
