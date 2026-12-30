use markup::html::Element;

use super::click::{Click, Tab};
use super::gallery::{Stage, Thumb};
use super::showcase::Feature;

pub const OWN_SETTINGS: &str = "own_settings";
const PASSIVE: &str = "use_parent_graphic_context";
const ACTIVE: &str = "input_event_processor use_parent_graphic_context";
const BONES: usize = 3;
const TRACK: f32 = 118.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Calm,
    News,
    Worry,
    Danger,
}

impl Mood {
    fn class(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::News => "news",
            Self::Worry => "worry",
            Self::Danger => "danger",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Push {
    Main,
    Other,
    Soft,
}

fn part(tag: &str, attributes: &[(&str, &str)], inside: Vec<Element>) -> Element {
    attributes.iter().fold(Element::new(tag), |part, &(name, value)| part.with(name, value)).holding(inside)
}

fn plain(tag: &str, class: &str, inside: Vec<Element>) -> Element {
    part(tag, &[("class", class), ("params", PASSIVE)], inside)
}

fn line(class: &str, text: &str) -> Element {
    plain("p", &format!("{class} skin-3 wrap"), Vec::new()).saying(text)
}

fn single(class: &str, text: &str) -> Element {
    plain("p", &format!("{class} skin-3"), Vec::new()).with("overflow_replace", "...").saying(text)
}

fn styled(class: &str, style: &str, inside: Vec<Element>) -> Element {
    plain("div", class, inside).with("style", style)
}

fn image(asset: &str, class: &str, style: &str) -> Element {
    let attributes =
        [("src", asset), ("class", class), ("style", style), ("stretched_x", "false"), ("stretched_y", "false"), ("params", PASSIVE)];
    part("img", &attributes, Vec::new())
}

fn rimmed((edge, ground): (&str, &str), inside: Vec<Element>) -> Element {
    plain("ui-border", &format!("rim {edge} skin-15"), vec![plain("ui-border", &format!("ground {ground} skin-15"), inside)])
}

#[derive(Debug, Default)]
pub struct Words {
    lines: Vec<Element>,
}

impl Words {
    pub fn titled(title: &str) -> Self {
        Self { lines: vec![line("name weight-bold", title)] }
    }

    fn with(mut self, class: &str, text: &str) -> Self {
        if !text.trim().is_empty() {
            self.lines.push(line(class, text));
        }
        self
    }

    pub fn detail(self, text: &str) -> Self {
        self.with("detail", text)
    }

    pub fn note(self, text: &str, mood: Mood) -> Self {
        self.with(mood.class(), text)
    }

    fn element(self) -> Element {
        plain("div", "words", self.lines)
    }
}

fn beside(words: Words, controls: Vec<Element>) -> Vec<Element> {
    let mut inside = vec![words.element()];
    if !controls.is_empty() {
        inside.push(plain("div", "controls", controls));
    }
    inside
}

pub fn section(title: &str) -> Element {
    part("plugin-section", &[("id", &format!("section:{title}")), ("title", title)], Vec::new())
}

pub fn row(words: Words, controls: Vec<Element>) -> Element {
    plain("ui-border", "row skin-15", beside(words, controls))
}

fn tile(icon: &str, size: &str) -> Element {
    part("plugin-tile", &[("icon", icon), ("size", size)], Vec::new())
}

fn card(click: &Click, shape: &str, inside: Vec<Element>) -> Element {
    part("plugin-card", &[("id", &click.name()), ("shape", shape)], inside)
}

pub fn entry(click: &Click, icon: &str, words: Words, controls: Vec<Element>) -> Element {
    let mut inside = vec![tile(icon, "usual"), words.element()];
    inside.extend(controls);
    card(click, "entry", inside)
}

pub fn tag(label: &str) -> Element {
    plain("ui-border", "tag skin-15", vec![plain("p", "tag_words skin-3", Vec::new()).saying(label)])
}

#[derive(Debug, Clone, Copy)]
pub struct Told<'a> {
    pub icon: &'a str,
    pub name: &'a str,
    pub author: (&'a str, Mood),
    pub detail: &'a str,
}

pub fn offer(click: &Click, told: &Told, foot: Vec<Element>) -> Element {
    let words = plain("div", "words", vec![single("name weight-bold", told.name), single(told.author.1.class(), told.author.0)]);
    let top = plain("div", "top", vec![tile(told.icon, "usual"), words]);
    card(click, "offer", vec![top, line("short", told.detail), plain("div", "foot", foot)])
}

pub fn pair(offers: Vec<Element>) -> Element {
    plain("div", "pair", offers)
}

pub fn feature(feature: &Feature, told: &Told, see: Element) -> Element {
    let names = vec![single("feature_name weight-bold", told.name), single("feature_author", told.author.0)];
    let dot = |at: usize| {
        let look = if at == feature.at { "lit" } else { "" };
        part("plugin-dot", &[("id", &Click::Feature(at).name()), ("look", look)], Vec::new())
    };
    let dots = (feature.count > 1).then(|| plain("div", "dots", (0..feature.count).map(dot).collect()));
    let words = vec![
        plain("div", "top", vec![tile(told.icon, "usual"), plain("div", "words", names)]),
        line("feature_detail", told.detail),
        plain("div", "top", [see].into_iter().chain(dots).collect()),
    ];
    let seen = feature.asset.as_deref().map(|asset| image(asset, "seen", &feature.place()));
    plain("div", "feature", vec![plain("div", "feature_words", words), plain("div", "feature_view", seen.into_iter().collect())])
}

pub fn heading(title: &str, count: usize, sort: (&str, &[&str])) -> Element {
    let option = |name: &&str| Element::new("option").saying(*name);
    let menu = part(
        "select",
        &[("id", &Click::Sort.name()), ("class", "sorts skin-100"), ("params", ACTIVE)],
        sort.1.iter().map(option).collect(),
    );
    let inside = vec![
        plain("p", "section_title skin-3 weight-bold", Vec::new()).saying(title),
        plain("p", "crumb grown skin-3", Vec::new()).saying(count.to_string()),
        plain("p", "crumb skin-3", Vec::new()).saying(sort.0),
        menu,
    ];
    plain("div", "heading_row", inside)
}

pub fn strip(title: &str, detail: &str, control: Option<Element>) -> Element {
    let inside = plain("div", "strip", [Words::titled(title).detail(detail).element()].into_iter().chain(control).collect());
    rimmed(("strip_edge", "strip_ground"), vec![inside])
}

pub fn warning(text: &str, control: Element) -> Element {
    let inside = plain("div", "strip", vec![plain("div", "words", vec![line("warn_words", text)]), control]);
    rimmed(("warn_edge", "warn_ground"), vec![inside])
}

pub fn link(click: &Click, label: &str) -> Element {
    part("plugin-link", &[("id", &click.name()), ("label", label)], Vec::new())
}

pub fn crumbs(back: &str, here: Option<&str>) -> Element {
    let here = here.map(|here| plain("p", "crumb skin-3", Vec::new()).saying(format!("/  {here}")));
    plain("div", "crumbs", [link(&Click::Back, &format!("‹ {back}"))].into_iter().chain(here).collect())
}

pub fn hero(told: &Told, author: Option<&Click>, (note, mood): (&str, Mood), controls: Vec<Element>) -> Element {
    let author = author.map_or_else(|| line(told.author.1.class(), told.author.0), |click| link(click, told.author.0));
    let mut words = vec![single("big_name weight-bold", told.name), author, line("about", told.detail)];
    if !note.is_empty() {
        words.push(line(mood.class(), note));
    }
    let mut inside = vec![tile(told.icon, "large"), plain("div", "words", words)];
    if !controls.is_empty() {
        inside.push(plain("div", "controls", controls));
    }
    plain("div", "hero", inside)
}

pub fn facts(facts: &[(&str, String)]) -> Element {
    let fact =
        |(name, value): &(&str, String)| plain("div", "fact", vec![single("fact_name", name), single("fact_value weight-bold", value)]);
    let mut inside = Vec::with_capacity(facts.len() * 2);
    for (at, each) in facts.iter().enumerate() {
        if at > 0 {
            inside.push(plain("div", "between", Vec::new()));
        }
        inside.push(fact(each));
    }
    plain("ui-border", "facts skin-15", inside)
}

#[derive(Debug, Clone, Copy)]
pub struct TabHead<'a> {
    pub tab: Tab,
    pub label: &'a str,
    pub count: Option<usize>,
}

pub fn tabs(heads: &[TabHead], open: Tab) -> Element {
    let head = |head: &TabHead| {
        let look = if head.tab == open { "open_tab" } else { "other_tab" };
        let tally = head.count.map(|count| {
            let words = plain("p", "tally_words skin-3 weight-bold", Vec::new()).saying(count.to_string());
            plain("ui-border", "tally skin-15", vec![words])
        });
        let attributes = [("id", &*Click::Tab(head.tab).name()), ("look", look), ("label", head.label)];
        part("plugin-tab", &attributes, tally.into_iter().collect())
    };
    let row = plain("div", "tab_row", heads.iter().map(head).collect());
    plain("div", "tabs", vec![row, plain("div", "tab_line", Vec::new())])
}

pub fn skeleton() -> Element {
    let bone = |width: i32, height: i32| styled("bone", &format!("width: {width}px; height: {height}px"), Vec::new());
    let card = || {
        let words = plain("div", "words", vec![styled("", "gap: 6px", vec![bone(120, 11), bone(80, 8)])]);
        let top = plain("div", "top", vec![bone(44, 44), words]);
        let ground = plain("ui-border", "ground offer_ground skin-15", vec![top, bone(220, 8), bone(180, 8)]);
        plain("div", "offer", vec![plain("ui-border", "rim skin-15", vec![ground])])
    };
    let rows = (0..BONES).map(|_| pair(vec![card(), card()])).collect();
    styled("", "gap: 6px", rows)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub text: String,
    pub mood: Mood,
    pub lines: Vec<(String, Mood)>,
    pub said: Vec<String>,
}

impl Ask {
    pub fn is_danger(&self) -> bool {
        self.mood == Mood::Danger || self.lines.iter().any(|(_, mood)| *mood == Mood::Danger)
    }
}

fn item(mood: Mood) -> String {
    if mood == Mood::Calm { "item".to_owned() } else { format!("item {}", mood.class()) }
}

pub fn asks(asks: &[Ask]) -> Element {
    let said = |ask: &Ask| {
        let ours = ask.lines.iter().map(|(text, mood)| line(&item(*mood), text));
        let under: Vec<Element> = ours.chain(ask.said.iter().map(|said| line("why", said))).collect();
        let mut inside = vec![line(&item(ask.mood), &ask.text)];
        if !under.is_empty() {
            inside.push(plain("div", "apart", under));
        }
        plain("div", "ask", inside)
    };
    plain("ui-border", "box skin-15", asks.iter().map(said).collect())
}

fn paragraphs(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut goes_on = false;
    for line in text.lines().map(str::trim) {
        match (line.strip_prefix("- "), found.last_mut()) {
            _ if line.is_empty() => goes_on = false,
            (Some(item), _) => {
                found.push(format!("· {}", item.trim()));
                goes_on = true;
            }
            (None, Some(last)) if goes_on => {
                last.push(' ');
                last.push_str(line);
            }
            _ => {
                found.push(line.to_owned());
                goes_on = true;
            }
        }
    }
    found
}

pub fn paragraph(text: &str) -> Element {
    line("about", text)
}

pub fn title(text: &str) -> Element {
    line("name weight-bold", text)
}

pub fn text(text: &str) -> Element {
    plain("div", "text", paragraphs(text).iter().map(|paragraph| line("about", paragraph)).collect())
}

pub fn button(click: &Click, label: &str, push: Push) -> Element {
    let look = match push {
        Push::Main => "skin-6",
        Push::Other => "skin-3",
        Push::Soft => "skin-3 soft",
    };
    part("plugin-button", &[("id", &click.name()), ("label", label), ("look", look)], Vec::new())
}

pub fn more(id: &str, tip: &str) -> Element {
    part("plugin-more", &[("id", &Click::More(id.to_owned()).name()), ("tip", tip)], Vec::new())
}

pub fn mark(label: &str) -> Element {
    single("mark", label)
}

pub fn told(text: &str, mood: Mood) -> Element {
    plain("div", "words", vec![line(mood.class(), text)])
}

pub fn fetching(label: &str, part: f32) -> Element {
    let fill = styled("fill", &format!("width: {}px", (TRACK * part.clamp(0.0, 1.0)).round() as i32), Vec::new());
    let track = plain("div", "track", vec![plain("div", "track_ground", vec![fill])]);
    plain("div", "fetching", vec![line("fetched_words", label), track])
}

pub fn switch(click: &Click) -> Element {
    part("plugin-switch", &[("id", &click.name())], Vec::new())
}

pub fn key(click: &Click, label: &str, (look, tip): (&str, &str)) -> Element {
    part("plugin-key", &[("id", &click.name()), ("label", label), ("look", look), ("tip", tip)], Vec::new())
}

pub fn own_settings() -> Element {
    part("plugin-settings", &[("id", OWN_SETTINGS)], Vec::new())
}

pub fn empty(picture: &str, title: &str, detail: &str, buttons: Vec<Element>) -> Element {
    let mut inside = vec![image(picture, "empty_picture", "").with("pivot_point", "center")];
    inside.extend(Words::titled(title).detail(detail).lines);
    if !buttons.is_empty() {
        inside.push(plain("div", "buttons", buttons));
    }
    plain("div", "empty", inside)
}

pub fn tip(picture: &str, words: Words) -> Element {
    plain("ui-border", "tip skin-14", vec![image(picture, "tip_picture", ""), words.element()])
}

fn thumb(at: usize, thumb: &Thumb, is_chosen: bool) -> Element {
    let edge = if is_chosen { 2 } else { 1 };
    let (width, height) = (Thumb::WIDTH - 2 * edge, thumb.height - 2 * edge);
    let seen = thumb.asset.as_deref().map(|asset| image(asset, "seen", &thumb.place((width, height))));
    let view = styled("thumb_view", &format!("width: {width}px; height: {height}px"), seen.into_iter().collect());
    let class = if is_chosen { "thumb thumb_chosen" } else { "thumb" };
    let frame = styled(class, &format!("height: {}px", thumb.height), vec![view]);
    part("ui-region", &[("id", &Click::Picture(at).name()), ("params", ACTIVE)], vec![frame])
}

pub fn gallery(stage: &Stage, tip: &str, lost: &str) -> Element {
    let style = format!("width: {}px; height: {}px", stage.size.0, stage.size.1);
    let larger = |picture| {
        let name = Click::Enlarge.name();
        part("ui-region", &[("id", &*name), ("style", &style), ("title", tip), ("params", ACTIVE)], vec![picture])
    };
    let shown = match &stage.asset {
        Some(asset) if stage.is_reduced => larger(image(asset, "", &style)),
        Some(asset) => image(asset, "", &style),
        None => line("calm", if stage.is_lost { lost } else { "" }),
    };
    let room = format!("width: {}px; height: {}px", stage.room.0, stage.room.1);
    let board = part("ui-border", &[("class", "stage skin-15"), ("style", &room), ("params", PASSIVE)], vec![shown]);
    if stage.thumbs.is_empty() {
        return board;
    }
    let thumbs = stage.thumbs.iter().enumerate().map(|(at, each)| thumb(at, each, at == stage.at)).collect();
    plain("div", "gallery", vec![board, plain("div", "thumbs", thumbs)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_read_in_paragraphs_however_its_lines_are_cut() {
        let text = "It counts\nthe minutes.\n\nIt can:\n- ring\n- write in\n  the chat\n\nThe end.";
        assert_eq!(paragraphs(text), ["It counts the minutes.", "It can:", "· ring", "· write in the chat", "The end."]);
        assert!(paragraphs(" \n ").is_empty());
    }

    #[test]
    fn a_line_with_nothing_to_say_is_left_out() {
        assert_eq!(Words::titled("Bell").detail("").note(" ", Mood::News).lines.len(), 1);
    }
}
