use assets::fetch::Http;
use assets::gamedata::{Gamedata, Variables};

use super::hotel::environment;
use crate::content::load_configuration;

const SITE: &str = "url.prefix";
const GAME_HOST: &str = "connection.info.host";
const GAME_PORT: &str = "connection.info.port";
const EXTERNAL_VARIABLES: &str = "external_variables";
const HOTEL: &str = "{hotel}";

pub struct Addresses(Variables);

impl Addresses {
    pub async fn load(http: &Http, root: &str) -> Result<Self, String> {
        load_configuration(http, root).await.map(Self)
    }

    fn of(&self, name: &str, hotel: &str) -> Option<String> {
        self.0.get(&format!("{name}.{}", environment(hotel))).filter(|value| !value.is_empty())
    }

    pub fn site(&self, hotel: &str) -> Option<String> {
        self.of(SITE, hotel)
    }

    pub fn game(&self, hotel: &str) -> Option<String> {
        Some(format!("wss://{}:{}/websocket", self.of(GAME_HOST, hotel)?, self.of(GAME_PORT, hotel)?))
    }

    pub fn gamedata(&self, copy: &str, hotel: &str) -> Option<String> {
        if copy.is_empty() { self.site(hotel) } else { Some(copy.trim_end_matches('/').replace(HOTEL, hotel)) }
    }

    pub fn external_variables(&self, hotel: &str, gamedata: &Gamedata) -> Option<String> {
        let hash = gamedata.resources.get(EXTERNAL_VARIABLES).and_then(|url| url.rsplit('/').next()).unwrap_or_default();
        Some(format!("{}/gamedata/{EXTERNAL_VARIABLES}/{hash}", self.site(hotel)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addresses() -> Addresses {
        Addresses(Variables::parse(
            "url.prefix.pt=https://www.hotel.test.br\nconnection.info.host.pt=game-br.hotel.test\nconnection.info.port.pt=30001\n\
             url.prefix.s2=https://sandbox.hotel.test\nconnection.info.host.s2=game-s2.hotel.test\nconnection.info.port.s2=30301",
        ))
    }

    #[test]
    fn every_hotel_is_where_the_configuration_says() {
        let addresses = addresses();
        assert_eq!(addresses.site("com.br").as_deref(), Some("https://www.hotel.test.br"));
        assert_eq!(addresses.game("com.br").as_deref(), Some("wss://game-br.hotel.test:30001/websocket"));
        assert_eq!(addresses.site("sandbox").as_deref(), Some("https://sandbox.hotel.test"));
        assert_eq!(addresses.game("sandbox").as_deref(), Some("wss://game-s2.hotel.test:30301/websocket"));
        assert_eq!((addresses.site("nowhere"), addresses.game("nowhere")), (None, None));
    }

    #[test]
    fn a_copy_of_the_gamedata_takes_the_place_of_the_site() {
        let addresses = addresses();
        assert_eq!(addresses.gamedata("", "sandbox"), addresses.site("sandbox"));
        assert_eq!(addresses.gamedata("https://copy.test/{hotel}/", "sandbox").as_deref(), Some("https://copy.test/sandbox"));
    }
}
