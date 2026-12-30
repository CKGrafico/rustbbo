use std::cmp::Reverse;

use markup::html::Element;
use plugin_host::{Category, told};

use super::super::click::Click;
use super::super::parts::{self, Mood, Push, Told};
use super::super::shop::{Fit, List, Offer, Problem};
use super::super::window::{DISCOVER_ICON, GUIDE_ICON};
use super::{Content, Sight, problem};
use crate::content::localization::Params;
use crate::search::fuzzy::{self, Query};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Newest,
    Name,
}

impl Sort {
    pub const ALL: [Self; 2] = [Self::Newest, Self::Name];
}

pub fn categories(offers: &[Offer]) -> Vec<(Category, usize)> {
    let count = |category: Category| offers.iter().filter(|offer| offer.about.category == Some(category)).count();
    let used: Vec<(Category, usize)> =
        Category::ALL.into_iter().map(|category| (category, count(category))).filter(|(_, count)| *count > 0).collect();
    if used.len() > 1 { used } else { Vec::new() }
}

impl Sight<'_> {
    pub(super) fn discover(&self) -> Content {
        let texts = self.texts;
        let again = || vec![parts::button(&Click::LookAgain, texts.try_again, Push::Main)];
        let empty = |picture: &str, title: &str, detail: &str, buttons| Content {
            elements: vec![parts::empty(picture, title, detail, buttons)],
            ..Content::default()
        };
        let listing = match self.shop.list() {
            List::Closed => return empty(DISCOVER_ICON, texts.closed, self.closed_detail(), self.folder_button()),
            List::Unknown | List::Looking => {
                return Content { elements: vec![parts::section(texts.looking), parts::skeleton()], ..Content::default() };
            }
            List::Failed(Problem::NotOpen) => {
                return empty(DISCOVER_ICON, texts.closed, self.closed_detail(), [again(), self.folder_button()].concat());
            }
            List::Failed(why) => {
                let has_some = !self.shelf.installed().is_empty();
                let detail = if has_some { format!("{} {}", problem(texts, *why), texts.still_work) } else { problem(texts, *why).into() };
                let own = has_some.then(|| parts::button(&Click::Installed, texts.see_installed, Push::Other));
                return empty(GUIDE_ICON, texts.not_loaded, &detail, again().into_iter().chain(own).collect());
            }
            List::Ready(listing) => listing,
        };
        if listing.offers.is_empty() {
            return empty(DISCOVER_ICON, texts.empty_list, texts.closed_detail, again());
        }
        let found = self.found(&listing.offers);
        if found.is_empty() {
            return Content { elements: vec![self.nothing_found()], ..Content::default() };
        }
        let is_whole = self.category.is_none() && self.search.trim().is_empty();
        let mut elements: Vec<Element> = self.featured().filter(|_| is_whole).into_iter().collect();
        let title = self.category.map_or(texts.every_plugin, |category| texts.category(category));
        elements.push(parts::heading(title, found.len(), (texts.sort_by, &[texts.newest, texts.by_name])));
        elements.extend(found.chunks(2).map(|two| parts::pair(two.iter().map(|offer| self.offer(offer)).collect())));
        let sort = Sort::ALL.iter().position(|sort| *sort == self.sort).unwrap_or_default();
        Content { elements, sort, ..Content::default() }
    }

    fn nothing_found(&self) -> Element {
        let texts = self.texts;
        let detail = if self.category.is_some() { texts.nothing_here } else { texts.nothing_found_detail };
        let clear = parts::button(&Click::ClearFilters, texts.clear_filters, Push::Other);
        parts::empty(DISCOVER_ICON, &texts.nothing_found.fill_param("words", self.search.trim()), detail, vec![clear])
    }

    fn closed_detail(&self) -> &'static str {
        if self.shelf.is_for_developers() { self.texts.closed_folder } else { self.texts.closed_detail }
    }

    fn found<'o>(&self, offers: &'o [Offer]) -> Vec<&'o Offer> {
        let mut query = Query::new(self.search);
        let own = offers.iter().filter(|offer| self.category.is_none() || offer.about.category == self.category);
        let mut found: Vec<_> = own.filter_map(|offer| self.matching(&mut query, offer)).collect();
        fuzzy::keep_best(&mut found);
        found.sort_by_cached_key(|(rank, offer)| {
            let name = offer.about.name_in(self.language).to_lowercase();
            let day = if self.sort == Sort::Newest { offer.published } else { None };
            (*rank, offer.fit == Fit::NeedsAnotherClient, Reverse(day), name)
        });
        found.into_iter().map(|(_, offer)| offer).collect()
    }

    fn matching<'o>(&self, query: &mut Query, offer: &'o Offer) -> Option<(fuzzy::Match, &'o Offer)> {
        let about = &offer.about;
        let (name, description) = (about.name_in(self.language), told(&about.description, self.language));
        let together = [name, &about.id, &about.authors.join(" "), description].join(" ");
        query.find_in([name, &about.id], [description, &together]).map(|rank| (rank, offer))
    }

    fn featured(&self) -> Option<Element> {
        let feature = self.feature.as_ref()?;
        let about = &self.shop.offer(&feature.id)?.about;
        let see = parts::button(&Click::Card(feature.id.clone()), self.texts.see_plugin, Push::Main);
        let author = self.author(about);
        Some(parts::feature(feature, &self.told(about, (&author.0, author.1)), see))
    }

    fn offer(&self, offer: &Offer) -> Element {
        let texts = self.texts;
        let id = &offer.about.id;
        let author = self.author(&offer.about);
        let (note, _) = self.offer_note(offer);
        let left = if note.is_empty() {
            offer.about.category.map_or_else(|| parts::mark(""), |category| parts::tag(texts.category(category)))
        } else {
            parts::told(note, Mood::Worry)
        };
        let foot = [left].into_iter().chain(self.offer_control(offer)).collect();
        parts::offer(&Click::Card(id.clone()), &self.told(&offer.about, (&author.0, author.1)), foot)
    }

    pub(super) fn told<'t>(&'t self, about: &'t plugin_host::About, author: (&'t str, Mood)) -> Told<'t> {
        let detail = told(&about.description, self.language);
        Told { icon: self.icons.of(&about.id), name: about.name_in(self.language), author, detail }
    }
}
