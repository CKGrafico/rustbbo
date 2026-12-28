use std::iter;
use std::sync::Arc;

use assets::fetch::Http;
use assets::gamedata::Gamedata;
use crossbeam_channel::{Receiver, bounded};
use platform::task;
use proto::protocol::Protocol;

use super::addresses::Addresses;
use super::hotel::environment;
use super::release::{self, Fit};
use crate::content::laps::Laps;
use crate::content::{Bundle, ClientContent, load_fonts};
use crate::engine::text::FontFace;
use crate::views::Library;

pub struct Booted {
    pub protocol: Protocol,
    pub fit: Fit,
    pub addresses: Arc<Addresses>,
    pub gamedata: Arc<Gamedata>,
    pub content: Arc<ClientContent>,
}

pub const STEPS: [&str; 3] = ["fonts", "gamedata", "client assets"];

pub enum Progress {
    Step(&'static str),
    Fonts(Vec<(FontFace, text::Font)>),
}

pub struct Booting {
    pub result: Receiver<Result<Booted, String>>,
    pub progress: Receiver<Progress>,
}

pub struct Wanted {
    pub hotel: String,
    pub gamedata_copy: String,
    pub client_assets: String,
    pub overrides: Vec<String>,
    pub views: Arc<Library>,
    pub connection: Connection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Hotel,
    Demo,
}

pub fn start(http: Http, wanted: Wanted) -> Booting {
    let (tx, result) = bounded(1);
    let (step, progress) = crossbeam_channel::unbounded();
    task::spawn("boot", async move || {
        let report = |p: Progress| {
            let _ = step.send(p);
        };
        let _ = tx.send(boot(&http, &wanted, report).await);
    });
    Booting { result, progress }
}

const URL_PREFIX: &str = "url.prefix";
const LOCALIZATION_BUNDLE: &str = "localization-com";
const EMBEDDED_LOCALIZATIONS: [&str; 3] = ["default_localizations_en", "default_localizations", "development_localizations"];

async fn boot(http: &Http, wanted: &Wanted, report: impl Fn(Progress) + Sync) -> Result<Booted, String> {
    report(Progress::Step(STEPS[0]));
    let addresses = Addresses::load(http, &wanted.client_assets).await?;
    let unknown = || format!("the configuration has no address for the hotel {}", wanted.hotel);
    let site = addresses.site(&wanted.hotel).ok_or_else(unknown)?;
    let running = async || match wanted.connection {
        Connection::Hotel => release::running(http, &site).await,
        Connection::Demo => None,
    };
    let (running, loaded) = task::both(running, async || load(http, wanted, &addresses, &site, &report).await).await;
    let (gamedata, content) = loaded?;
    let (protocol, fit) = release::protocol(&wanted.hotel, running.as_deref());
    log::info!("the hotel runs {}, protocol {} ready", running.as_deref().unwrap_or("an unknown release"), protocol.hello.release);
    Ok(Booted { protocol, fit, addresses: Arc::new(addresses), gamedata: Arc::new(gamedata), content: Arc::new(content) })
}

async fn load(
    http: &Http,
    wanted: &Wanted,
    addresses: &Addresses,
    site: &str,
    report: &(impl Fn(Progress) + Sync),
) -> Result<(Gamedata, ClientContent), String> {
    let mut laps = Laps::start();
    let fonts = async || {
        let fonts = load_fonts(http, &wanted.client_assets).await?;
        report(Progress::Fonts(fonts));
        report(Progress::Step(STEPS[1]));
        Ok::<(), String>(())
    };
    let (fonts, gamedata) = task::both(fonts, async || load_gamedata(http, wanted, addresses, site).await).await;
    fonts?;
    let gamedata = gamedata?;
    laps.lap("fonts and gamedata");
    report(Progress::Step(STEPS[2]));
    let content = ClientContent::load(http, &wanted.client_assets, &gamedata, &wanted.views).await?;
    Ok((gamedata, content))
}

async fn load_gamedata(http: &Http, wanted: &Wanted, addresses: &Addresses, site: &str) -> Result<Gamedata, String> {
    let source = addresses.gamedata(&wanted.gamedata_copy, &wanted.hotel).unwrap_or_else(|| site.to_owned());
    let mut gamedata = Gamedata::load(http, &source).await.map_err(|e| e.to_string())?;
    gamedata.variables.set(URL_PREFIX, site);
    gamedata.variables.extend(&wanted.overrides.join("\n"));
    if !gamedata.variables.boolean("furni.descriptions.enabled") {
        gamedata.furnidata.clear_descriptions();
    }
    embedded_localizations(http, &wanted.client_assets, environment(&wanted.hotel), &mut gamedata).await;
    Ok(gamedata)
}

async fn embedded_localizations(http: &Http, client_assets: &str, environment: &str, gamedata: &mut Gamedata) {
    let bundle = match Bundle::load(http, client_assets, LOCALIZATION_BUNDLE).await {
        Ok(b) => b,
        Err(e) => return log::warn!("embedded localizations unavailable: {e}"),
    };
    let own = format!("default_localizations_{environment}");
    let others = EMBEDDED_LOCALIZATIONS.into_iter().filter(|name| *name != own);
    for name in iter::once(own.as_str()).chain(others) {
        match bundle.text(http, name).await {
            Ok(text) => gamedata.texts.fill_missing(&text),
            Err(e) => log::warn!("{name} unavailable: {e}"),
        }
    }
}
