use assets::fetch::Http;
use proto::protocol::Protocol;
use proto::release::{self, ClientUrls};
use serde_json::Value;

async fn read(http: &Http, url: &str) -> Result<Value, String> {
    let text = http.get_text(url).await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| format!("{url}: {e}"))
}

pub async fn running(http: &Http, site: &str) -> Option<String> {
    let urls = match read(http, &format!("{site}/gamedata/clienturls")).await {
        Ok(urls) => ClientUrls::read(&urls),
        Err(e) => {
            log::warn!("the release of the hotel is not known: {e}");
            return None;
        }
    };
    let current = match urls.manifest {
        Some(manifest) => read(http, &manifest).await.inspect_err(|e| log::warn!("{e}")).ok().as_ref().and_then(release::of_manifest),
        None => None,
    };
    current.or(urls.stated)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Same,
    Older,
}

pub fn protocol(hotel: &str, running: Option<&str>) -> (Protocol, Fit) {
    let protocol = running.and_then(Protocol::of_release).unwrap_or_else(|| Protocol::of_hotel(hotel));
    let fit = match running {
        Some(release) if release != protocol.hello.release => Fit::Older,
        _ => Fit::Same,
    };
    (protocol, fit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hotel_says_which_protocol_is_spoken() {
        let sandbox = Protocol::of_hotel("sandbox").hello.release;
        let (chosen, fit) = protocol("com", Some(&sandbox));
        assert_eq!((chosen.hello.release, fit), (sandbox, Fit::Same));
    }

    #[test]
    fn a_release_we_do_not_have_keeps_the_last_one_known() {
        let known = Protocol::of_hotel("sandbox").hello.release;
        let (chosen, fit) = protocol("sandbox", Some("9999_fixture-js-a"));
        assert_eq!((chosen.hello.release, fit), (known.clone(), Fit::Older));
        let (chosen, fit) = protocol("sandbox", None);
        assert_eq!((chosen.hello.release, fit), (known, Fit::Same));
    }
}
