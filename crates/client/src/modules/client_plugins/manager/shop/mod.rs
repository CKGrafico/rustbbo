mod counter;
pub mod listing;
mod source;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use assets::image::{Rgba, averaged};
use crossbeam_channel::{Receiver, bounded};
use platform::task::Portable;
use platform::{clock, task};
use plugin_host::{ListedPicture, PackedPicture};

pub use self::counter::{Fetched, Problem};
pub use self::listing::{Fit, Listing, Offer};
use self::source::{Origin, Source};
use super::record::Records;
use super::shelf::Installed;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum List {
    Closed,
    #[default]
    Unknown,
    Looking,
    Ready(Listing),
    Failed(Problem),
}

#[derive(Debug, PartialEq)]
pub enum News {
    Listed,
    Arrived(Fetched),
    Lost { id: String, problem: Problem },
}

struct Errand {
    id: String,
    size: usize,
    got: Arc<AtomicUsize>,
    done: Receiver<Result<Fetched, Problem>>,
}

pub struct Shop {
    source: Source,
    list: List,
    look: Option<Receiver<Result<Listing, Problem>>>,
    errands: Vec<Errand>,
}

impl Default for Shop {
    fn default() -> Self {
        Self::open(&[])
    }
}

fn run<T: Portable + 'static>(name: &'static str, work: impl AsyncFnOnce() -> T + Portable + 'static) -> Receiver<T> {
    let (sender, done) = bounded(1);
    task::spawn(name, async move || {
        let _ = sender.send(work().await);
    });
    done
}

pub fn packed_picture(file: PathBuf, picture: PackedPicture, times: u32) -> Receiver<Result<Rgba, Problem>> {
    run("plugin-picture", async move || {
        let image = counter::packed_picture(&file, &picture).await?;
        Ok(if times > 1 { averaged(&image, times) } else { image })
    })
}

fn is_time(looked_ms: Option<i64>, now_ms: i64) -> bool {
    looked_ms.is_none_or(|looked| now_ms - looked >= DAY_MS || looked > now_ms)
}

impl Shop {
    pub fn open(variables: &[String]) -> Self {
        let source = Source::of_arguments(variables);
        let list = if source.is_open() { List::Unknown } else { List::Closed };
        Self { source, list, look: None, errands: Vec::new() }
    }

    #[cfg(test)]
    pub fn listing(offers: Vec<Offer>) -> Self {
        Self { list: List::Ready(Listing { edition: 1, offers }), ..Self::default() }
    }

    pub fn list(&self) -> &List {
        &self.list
    }

    pub fn offers(&self) -> &[Offer] {
        if let List::Ready(listing) = &self.list { &listing.offers } else { &[] }
    }

    pub fn offer(&self, id: &str) -> Option<&Offer> {
        self.offers().iter().find(|offer| offer.about.id == id)
    }

    pub fn news(&self, installed: &Installed) -> Option<&Offer> {
        let offer = self.offer(installed.id()?).filter(|offer| offer.fit == Fit::Fits)?;
        (!installed.is_folder() && offer.version()? > installed.version()?).then_some(offer)
    }

    pub fn is_busy_with(&self, id: &str) -> bool {
        self.errands.iter().any(|errand| errand.id == id)
    }

    pub fn progress(&self, id: &str) -> Option<(usize, usize)> {
        let errand = self.errands.iter().find(|errand| errand.id == id)?;
        Some((errand.got.load(Ordering::Relaxed), errand.size))
    }

    pub fn downloaded(&self) -> usize {
        self.errands.iter().map(|errand| errand.got.load(Ordering::Relaxed)).sum()
    }

    pub fn is_official(&self) -> bool {
        self.source.origin == Origin::Official
    }

    pub fn look(&mut self, records: &mut Records) {
        if matches!(self.list, List::Closed | List::Looking) {
            return;
        }
        records.looked_ms = Some(clock::unix_millis());
        let (source, seen) = (self.source.clone(), records.edition);
        self.look = Some(run("plugin-list", async move || counter::look(&source, seen).await));
        self.list = List::Looking;
    }

    pub fn look_daily(&mut self, records: &mut Records) {
        if records.looks_daily && is_time(records.looked_ms, clock::unix_millis()) {
            self.look(records);
        }
    }

    pub fn fetch(&mut self, id: &str, folder: &Path) {
        if self.is_busy_with(id) {
            return;
        }
        let Some(offer) = self.offer(id).filter(|offer| offer.fit == Fit::Fits).cloned() else { return };
        let (source, folder): (Source, PathBuf) = (self.source.clone(), folder.into());
        let (size, got) = (offer.size, Arc::new(AtomicUsize::new(0)));
        let told = got.clone();
        let tell = move |bytes| told.store(bytes, Ordering::Relaxed);
        let done = run("plugin-download", async move || counter::fetch(&source, &offer, &folder, tell).await);
        self.errands.push(Errand { id: id.into(), size, got, done });
    }

    pub fn picture(&self, picture: &ListedPicture, times: u32) -> Receiver<Result<Rgba, Problem>> {
        let (source, picture) = (self.source.clone(), picture.clone());
        run("plugin-picture", async move || {
            let image = counter::picture(&source, &picture).await?;
            Ok(if times > 1 { averaged(&image, times) } else { image })
        })
    }

    pub fn poll(&mut self, records: &mut Records) -> Option<News> {
        if let Some(found) = self.look.as_ref().and_then(|look| look.try_recv().ok()) {
            self.look = None;
            self.list = match found {
                Ok(listing) => {
                    records.edition = records.edition.max(listing.edition);
                    List::Ready(listing)
                }
                Err(problem) => List::Failed(problem),
            };
            return Some(News::Listed);
        }
        let (at, done) = self.errands.iter().enumerate().find_map(|(at, errand)| Some((at, errand.done.try_recv().ok()?)))?;
        let errand = self.errands.swap_remove(at);
        Some(match done {
            Ok(fetched) => News::Arrived(fetched),
            Err(problem) => News::Lost { id: errand.id, problem },
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::listing::tests::index;
    use super::*;
    use crate::releases::testing::{Server, keys, sign};

    #[test]
    fn without_a_key_nothing_is_asked() {
        let mut records = Records { looks_daily: true, ..Records::default() };
        let mut shop = Shop::open(&["client.plugins.url=http://127.0.0.1:9".into()]);
        shop.look(&mut records);
        shop.look_daily(&mut records);
        assert!(*shop.list() == List::Closed && shop.look.is_none() && records.looked_ms.is_none());
    }

    #[test]
    fn it_looks_once_a_day_only_when_the_player_allowed_it() {
        assert!(is_time(None, 5) && is_time(Some(0), DAY_MS) && is_time(Some(9), 5));
        assert!(!is_time(Some(1), DAY_MS));
        let server = Server::start();
        let arguments = [format!("client.plugins.url=http://{}", server.address), "client.plugins.key=k".into()];
        let mut shop = Shop::open(&arguments);
        shop.look_daily(&mut Records::default());
        assert_eq!(*shop.list(), List::Unknown);
        shop.look_daily(&mut Records { looks_daily: true, ..Records::default() });
        assert_eq!(*shop.list(), List::Looking);
    }

    #[test]
    fn a_download_says_how_far_it_is_until_it_ends() {
        let server = Server::start();
        let bytes = vec![b'x'; 200_000];
        server.put("/night-light.plugin", bytes.clone());
        let mut shop = Shop::open(&[format!("client.plugins.url=http://{}", server.address), "client.plugins.key=k".into()]);
        let list = index(&[super::listing::tests::listed("night-light", "", &bytes)]);
        shop.list = List::Ready(listing::read(1, &list).expect("a list"));
        assert_eq!(shop.progress("night-light"), None);
        shop.fetch("night-light", &std::env::temp_dir().join(format!("plugin-progress-{}", std::process::id())));
        let got = shop.errands[0].got.clone();
        assert_eq!(shop.progress("night-light").map(|(_, whole)| whole), Some(bytes.len()));
        let ended = (0..200).find_map(|_| {
            std::thread::sleep(Duration::from_millis(10));
            shop.poll(&mut Records::default())
        });
        assert!(matches!(ended, Some(News::Lost { problem: Problem::Damaged, .. })), "these bytes are not a plugin: {ended:?}");
        assert_eq!((got.load(Ordering::Relaxed), shop.progress("night-light")), (bytes.len(), None));
    }

    #[test]
    fn the_newest_list_is_remembered() {
        let (server, keys) = (Server::start(), keys());
        let list = index(&[]);
        server.put("/index.json.minisig", sign(&keys, "plugins 12", &list));
        server.put("/index.json", list);
        let mut shop =
            Shop::open(&[format!("client.plugins.url=http://{}", server.address), format!("client.plugins.key={}", keys.pk.to_base64())]);
        let mut records = Records::default();
        shop.look(&mut records);
        let news = (0..200).find_map(|_| {
            std::thread::sleep(Duration::from_millis(10));
            shop.poll(&mut records)
        });
        assert_eq!((news, records.edition), (Some(News::Listed), 12));
        assert!(records.looked_ms.is_some());
    }
}
