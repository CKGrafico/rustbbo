use jiff::Timestamp;
use jiff::tz::TimeZone;
use ui::layout::Node;

use super::form::Ink;
use super::shades::{Palette, Shade};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StyleKind {
    Volter,
    #[default]
    Illumina,
    VolterYellow,
    VolterBlue,
    VolterGreen,
    Ubuntu,
    Shaded(Shade),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    pub radio_button_spacing: i32,
    pub checkbox_spacing: i32,
    pub checkbox_y_offset: i32,
    pub radio_button_y_offset: i32,
    pub named_input_offset: i32,
    pub named_dropdown_offset: i32,
    pub named_text_y_offset: i32,
    pub generic_horizontal_spacing: i32,
    pub generic_vertical_spacing: i32,
    pub section_spacing: i32,
    pub section_left_right_margin: i32,
    pub header_margin: i32,
    pub header_bottom_margin_with_link: i32,
    pub header_name_font_size: i32,
    pub minimum_option_height: i32,
    pub minimum_option_spacing: i32,
    pub option_extra_under_spacing: i32,
    pub option_extra_under_left_margin: i32,
    pub lr_container_margin: i32,
    pub lr_container_spacing: i32,
    pub lr_container_top_bottom_padding: i32,
    pub input_source_min_height: i32,
    pub button_row_spacing: i32,
    pub menu_right_offset: i32,
    pub frame_color: u32,
    pub background_color: u32,
    pub advanced_background_color: u32,
    pub invalid_input_background_color: u32,
    pub warning_text_color: u32,
    pub yellow_text_color: u32,
    pub soft_text_color: u32,
    pub red_text_color: u32,
    pub vertical_splitter_color: u32,
    pub container_button_padding_left: i32,
    pub container_button_padding_top: i32,
    pub padded_section_top: i32,
    pub padded_section_left: i32,
    pub surrounding_border_style: Option<i32>,
    pub use_inner_border: bool,
    pub volter: bool,
}

const ILLUMINA: Metrics = Metrics {
    radio_button_spacing: 3,
    checkbox_spacing: 3,
    checkbox_y_offset: 2,
    radio_button_y_offset: 0,
    named_input_offset: 2,
    named_dropdown_offset: 2,
    named_text_y_offset: 0,
    generic_horizontal_spacing: 5,
    generic_vertical_spacing: 5,
    section_spacing: 5,
    section_left_right_margin: 5,
    header_margin: 5,
    header_bottom_margin_with_link: 1,
    header_name_font_size: 12,
    minimum_option_height: 20,
    minimum_option_spacing: 4,
    option_extra_under_spacing: 3,
    option_extra_under_left_margin: 25,
    lr_container_margin: 9,
    lr_container_spacing: 6,
    lr_container_top_bottom_padding: 4,
    input_source_min_height: 26,
    button_row_spacing: 12,
    menu_right_offset: 12,
    frame_color: 14_869_218,
    background_color: 14_869_218,
    advanced_background_color: 13_421_772,
    invalid_input_background_color: 16_762_569,
    warning_text_color: 11_820_806,
    yellow_text_color: 7_501_076,
    soft_text_color: 4_473_924,
    red_text_color: 15_544_371,
    vertical_splitter_color: 0xAAAAAA,
    container_button_padding_left: 0,
    container_button_padding_top: 0,
    padded_section_top: 0,
    padded_section_left: 0,
    surrounding_border_style: Some(102),
    use_inner_border: false,
    volter: false,
};

const VOLTER: Metrics = Metrics {
    radio_button_spacing: 6,
    checkbox_spacing: 2,
    checkbox_y_offset: 0,
    named_input_offset: 0,
    named_dropdown_offset: 0,
    section_spacing: 4,
    header_name_font_size: 9,
    frame_color: 4_013_373,
    background_color: 4_013_373,
    advanced_background_color: 3_158_064,
    warning_text_color: 16_757_606,
    yellow_text_color: 16_777_130,
    soft_text_color: 13_619_151,
    red_text_color: 15_573_410,
    surrounding_border_style: None,
    vertical_splitter_color: 0x232323,
    volter: true,
    ..ILLUMINA
};

const fn coloured_volter(frame_color: u32, background_color: u32, advanced_background_color: u32) -> Metrics {
    Metrics {
        frame_color,
        background_color,
        advanced_background_color,
        warning_text_color: 11_820_806,
        soft_text_color: 0,
        red_text_color: 0,
        use_inner_border: true,
        ..VOLTER
    }
}

const VOLTER_YELLOW: Metrics = coloured_volter(16_433_664, 16_444_028, 16_044_639);
const VOLTER_BLUE: Metrics = coloured_volter(8_235_445, 13_095_124, 11_647_421);
const VOLTER_GREEN: Metrics = coloured_volter(7_909_520, 12_572_361, 11_323_319);

const UBUNTU: Metrics = Metrics {
    checkbox_y_offset: -1,
    radio_button_y_offset: -1,
    named_input_offset: 0,
    named_dropdown_offset: 0,
    named_text_y_offset: 2,
    section_spacing: 7,
    section_left_right_margin: 7,
    frame_color: 4_296_112,
    background_color: 15_329_761,
    advanced_background_color: 14_277_073,
    yellow_text_color: 8_685_354,
    soft_text_color: 6_710_886,
    red_text_color: 16_069_173,
    vertical_splitter_color: 0,
    container_button_padding_left: 10,
    container_button_padding_top: 5,
    padded_section_top: 10,
    padded_section_left: 5,
    surrounding_border_style: None,
    ..ILLUMINA
};

const fn shaded(shade: Shade) -> Metrics {
    let palette = shade.palette();
    let is_dark = palette.is_dark();
    Metrics {
        frame_color: palette.body,
        background_color: palette.body,
        advanced_background_color: palette.base,
        invalid_input_background_color: if is_dark { 8_795_197 } else { ILLUMINA.invalid_input_background_color },
        warning_text_color: if is_dark { 16_760_176 } else { ILLUMINA.warning_text_color },
        yellow_text_color: if is_dark { 15_915_624 } else { ILLUMINA.yellow_text_color },
        soft_text_color: palette.soft,
        red_text_color: if is_dark { 16_746_635 } else { ILLUMINA.red_text_color },
        vertical_splitter_color: palette.split,
        surrounding_border_style: Some(palette.border_style()),
        ..ILLUMINA
    }
}

static DARK: Metrics = shaded(Shade::Dark);
static MIDNIGHT: Metrics = shaded(Shade::Midnight);
static TWILIGHT: Metrics = shaded(Shade::Twilight);
static FOREST: Metrics = shaded(Shade::Forest);
static ROSE: Metrics = shaded(Shade::Rose);
static FROST: Metrics = shaded(Shade::Frost);
static CRIMSON: Metrics = shaded(Shade::Crimson);

impl StyleKind {
    const CHOICES: [StyleKind; 8] = [
        Self::Illumina,
        Self::Shaded(Shade::Dark),
        Self::Shaded(Shade::Midnight),
        Self::Shaded(Shade::Twilight),
        Self::Shaded(Shade::Forest),
        Self::Shaded(Shade::Rose),
        Self::Shaded(Shade::Frost),
        Self::Shaded(Shade::Crimson),
    ];
    #[cfg(test)]
    pub const ALL: [StyleKind; 6] = [Self::Volter, Self::Illumina, Self::VolterYellow, Self::VolterBlue, Self::VolterGreen, Self::Ubuntu];

    pub fn name(self) -> &'static str {
        match self {
            Self::Volter => "volter",
            Self::Illumina => "illumina",
            Self::VolterYellow => "volter_yellow",
            Self::VolterBlue => "volter_blue",
            Self::VolterGreen => "volter_green",
            Self::Ubuntu => "ubuntu",
            Self::Shaded(shade) => shade.name(),
        }
    }

    pub fn palette(self) -> Option<&'static Palette> {
        match self {
            Self::Shaded(shade) => Some(shade.palette()),
            _ => None,
        }
    }

    pub fn is_dark(self) -> bool {
        self.palette().is_some_and(Palette::is_dark)
    }

    pub fn is_illumina(self) -> bool {
        matches!(self, Self::Illumina | Self::Shaded(_))
    }

    pub fn has_header(self) -> bool {
        self != Self::Ubuntu
    }

    pub fn for_class(class: &str, preferred: Self) -> Self {
        match class {
            "wf_ltdproto_act_toggle_state" => Self::VolterYellow,
            "wf_proto_trg_at_given_time" => Self::VolterBlue,
            "wf_proto_cnd_trggrer_on_frn" => Self::VolterGreen,
            _ => preferred,
        }
    }

    pub fn template(self, styles: &crate::content::WiredStyleLayouts) -> &Node {
        let layout = match self {
            Self::Volter => &styles.volter,
            Self::Illumina => &styles.illumina,
            Self::VolterYellow => &styles.volter_yellow,
            Self::VolterBlue => &styles.volter_blue,
            Self::VolterGreen => &styles.volter_green,
            Self::Ubuntu => &styles.ubuntu,
            Self::Shaded(shade) => styles.shades[shade.layout()].get().unwrap_or(&styles.illumina),
        };
        &layout.root
    }

    pub fn metrics(self) -> &'static Metrics {
        match self {
            Self::Volter => &VOLTER,
            Self::Illumina => &ILLUMINA,
            Self::VolterYellow => &VOLTER_YELLOW,
            Self::VolterBlue => &VOLTER_BLUE,
            Self::VolterGreen => &VOLTER_GREEN,
            Self::Ubuntu => &UBUNTU,
            Self::Shaded(shade) => match shade {
                Shade::Dark => &DARK,
                Shade::Midnight | Shade::Holidays => &MIDNIGHT,
                Shade::Twilight => &TWILIGHT,
                Shade::Forest => &FOREST,
                Shade::Rose => &ROSE,
                Shade::Frost => &FROST,
                Shade::Crimson => &CRIMSON,
            },
        }
    }
}

const FIRST_RELEASE_WITH_SHADES: u32 = 149;
const DECEMBER: i8 = 12;
const JANUARY: i8 = 1;
const LAST_HOLIDAY_OF_JANUARY: i8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Keeper {
    Hotel,
    #[default]
    Client,
}

impl Keeper {
    pub fn of_release(release: &str) -> Self {
        let number = proto::release::major(release).and_then(|major| major.parse::<u32>().ok());
        if number.is_some_and(|number| number >= FIRST_RELEASE_WITH_SHADES) { Self::Hotel } else { Self::Client }
    }

    pub fn choices(self) -> impl Iterator<Item = StyleKind> {
        let holidays = (self == Self::Client).then_some(StyleKind::Shaded(Shade::Holidays));
        StyleKind::CHOICES.into_iter().chain(holidays)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Preference {
    pub chosen: Option<StyleKind>,
    pub keeper: Keeper,
}

impl Preference {
    pub fn new(keeper: Keeper, name: Option<&str>) -> Self {
        Self { chosen: name.and_then(|name| keeper.choices().find(|kind| kind.name() == name)), keeper }
    }

    pub fn usual(self, now: i64) -> StyleKind {
        match self.keeper {
            Keeper::Client => StyleKind::Illumina,
            Keeper::Hotel if is_holiday(now) => StyleKind::Shaded(Shade::Holidays),
            Keeper::Hotel => StyleKind::Shaded(Shade::Midnight),
        }
    }

    pub fn in_use(self, now: i64) -> StyleKind {
        self.chosen.unwrap_or_else(|| self.usual(now))
    }
}

fn is_holiday(now: i64) -> bool {
    let Ok(moment) = Timestamp::from_millisecond(now) else { return false };
    let today = moment.to_zoned_datetime(TimeZone::UTC).date();
    today.month() == DECEMBER || (today.month() == JANUARY && today.day() <= LAST_HOLIDAY_OF_JANUARY)
}

pub const YELLOW_MARK: &str = "#ffffaa";
const LIMIT_TEXT_COLOR: u32 = 13_369_344;

pub const HEADER_TOP_FONT_SIZE: i32 = 11;
pub const HEADER_NAME_COLOR: u32 = 4802889;
pub const HOLIDAYS_TOP_COLOR: u32 = 16_767_889;
pub const HOLIDAYS_NAME_COLOR: u32 = 12_838_907;
pub const HEADER_NAME_SPACING: i32 = -2;
pub const HEADER_NAME_X: i32 = 3;
pub const HEADER_NAME_TOP_SPACING: i32 = 3;

pub struct WiredStyle<'a> {
    template: &'a Node,
    value_icons: Option<&'a Node>,
    scroll_list: Option<&'a Node>,
    hierarchy: Option<&'a Node>,
    pub kind: StyleKind,
    pub m: &'static Metrics,
}

impl<'a> WiredStyle<'a> {
    pub fn new(kind: StyleKind, template: &'a Node) -> Self {
        Self { template, value_icons: None, scroll_list: None, hierarchy: None, kind, m: kind.metrics() }
    }

    pub fn with_value_icons(mut self, icons: &'a Node) -> Self {
        self.value_icons = Some(icons);
        self
    }

    pub fn with_scroll_list(mut self, list: &'a Node) -> Self {
        self.scroll_list = Some(list);
        self
    }

    pub fn with_hierarchy(mut self, dropdown: &'a Node) -> Self {
        self.hierarchy = Some(dropdown);
        self
    }

    pub fn hierarchy(&self) -> Node {
        self.hierarchy.cloned().unwrap_or_default()
    }

    pub fn scroll_list(&self) -> Node {
        self.scroll_list.cloned().unwrap_or_default()
    }

    pub fn value_icons(&self) -> Node {
        self.value_icons.cloned().unwrap_or_default()
    }

    pub fn ink(&self, ink: Ink) -> u32 {
        match ink {
            Ink::Plain(color) => color,
            Ink::Soft => self.m.soft_text_color,
            Ink::Red => self.m.red_text_color,
            Ink::Warning => self.m.warning_text_color,
            Ink::Limit if self.kind.is_dark() => self.m.red_text_color,
            Ink::Limit => LIMIT_TEXT_COLOR,
        }
    }

    pub fn element(&self, name: &str) -> Node {
        let mut node = self.template.children.iter().find(|c| &*c.name == name).cloned().unwrap_or_default();
        node.visible = true;
        node
    }

    pub fn splitter(&self) -> Node {
        self.element("ruler_view")
    }

    pub fn surrounding_border(&self) -> Node {
        let mut border = self.element("border");
        if let Some(style) = self.m.surrounding_border_style {
            border.style = style;
        }
        border
    }

    pub fn text(&self, bold: bool) -> Node {
        self.element(if bold { "text_bold_view" } else { "text_view" })
    }

    pub fn text_input(&self) -> Node {
        self.element("input_template")
    }

    pub fn checkbox(&self) -> Node {
        self.element("checkbox_view")
    }

    pub fn radio_button(&self) -> Node {
        self.element("radiobutton_view")
    }

    pub fn dropdown(&self) -> Node {
        self.element("dropdown_view")
    }

    pub fn slider(&self) -> Node {
        self.element("slider")
    }

    pub fn button(&self) -> Node {
        self.element("button")
    }

    pub fn icon_button(&self, direction: &str) -> Node {
        self.element(&format!("iconbutton_{direction}"))
    }

    pub fn mini_button(&self) -> Node {
        self.element("mini_button_view")
    }

    pub fn frame(&self) -> Node {
        self.element("frame")
    }

    pub fn quick_menu(&self) -> Node {
        self.element("quick_menu")
    }
}

pub fn asset_full_name(kind: StyleKind, name: &str, exists: impl Fn(&str) -> bool) -> String {
    let own = match kind.palette() {
        Some(palette) => format!("{}{name}", palette.prefix),
        None => format!("wired_styles_{}_{name}", kind.name()),
    };
    if exists(&own) {
        return own;
    }
    let generic = format!("wired_{name}");
    let base = match kind {
        StyleKind::Shaded(_) if kind.is_dark() => format!("wired_styles_dark_illumina_{name}"),
        _ if kind.metrics().volter => format!("wired_styles_volter_{name}"),
        _ => format!("wired_styles_illumina_{name}"),
    };
    let base_wins = matches!(kind, StyleKind::Shaded(_)) || !exists(&generic);
    if base_wins && exists(&base) { base } else { generic }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_assets_fall_back_to_the_generic_wired_asset() {
        assert_eq!(
            asset_full_name(StyleKind::Illumina, "slider_obj", |n| n == "wired_styles_illumina_slider_obj"),
            "wired_styles_illumina_slider_obj"
        );
        assert_eq!(asset_full_name(StyleKind::Volter, "slider_obj", |n| n == "wired_styles_illumina_slider_obj"), "wired_slider_obj");
        assert_eq!(asset_full_name(StyleKind::Illumina, "delay_standard", |_| false), "wired_delay_standard");
        assert_eq!(
            asset_full_name(StyleKind::VolterBlue, "furni_picks_1", |n| n == "wired_styles_volter_furni_picks_1"),
            "wired_styles_volter_furni_picks_1"
        );
    }

    #[test]
    fn styles_resolve_by_their_reference_names() {
        for kind in StyleKind::ALL {
            assert!(!kind.name().is_empty());
        }
        for kind in StyleKind::CHOICES {
            assert_eq!(Preference::new(Keeper::Hotel, Some(kind.name())).chosen, Some(kind));
        }
        for name in ["volter", "holidays illumina", ""] {
            assert_eq!(Preference::new(Keeper::Hotel, Some(name)).chosen, None, "{name}");
        }
        assert_eq!(Preference::new(Keeper::Client, Some("holidays illumina")).chosen, Some(StyleKind::Shaded(Shade::Holidays)));
        assert!(StyleKind::VolterBlue.metrics().use_inner_border && StyleKind::VolterBlue.metrics().volter);
        assert_eq!(StyleKind::Ubuntu.metrics().section_left_right_margin, 7);
    }

    fn at(date: &str) -> i64 {
        format!("{date}T12:00:00Z").parse::<Timestamp>().unwrap().as_millisecond()
    }

    #[test]
    fn who_has_not_chosen_sees_midnight_and_the_holidays_from_december_to_the_sixth_of_january() {
        let preference = Preference { chosen: None, keeper: Keeper::of_release("149_fixture-js-a") };
        let shade = |date| preference.in_use(at(date));
        assert_eq!((shade("2026-11-30"), shade("2027-01-07")), (StyleKind::Shaded(Shade::Midnight), StyleKind::Shaded(Shade::Midnight)));
        assert_eq!((shade("2026-12-01"), shade("2027-01-06")), (StyleKind::Shaded(Shade::Holidays), StyleKind::Shaded(Shade::Holidays)));
        let chosen = Preference { chosen: Some(StyleKind::Illumina), ..preference };
        assert_eq!(chosen.in_use(at("2026-12-25")), StyleKind::Illumina);
    }

    #[test]
    fn a_hotel_before_the_shades_stays_light_until_one_is_chosen() {
        let preference = Preference { chosen: None, keeper: Keeper::of_release("147_fixture-js-a") };
        assert_eq!(preference.in_use(at("2026-12-25")), StyleKind::Illumina);
        assert_eq!(StyleKind::for_class("wf_proto_trg_at_given_time", StyleKind::Illumina), StyleKind::VolterBlue);
        assert_eq!(StyleKind::for_class("wf_act_toggle_state", StyleKind::Volter), StyleKind::Volter);
    }

    #[test]
    fn a_shade_borrows_the_pictures_of_the_dark_or_the_light_one() {
        let only = |known: &'static str| move |name: &str| name == known;
        let (crimson, rose) = (StyleKind::Shaded(Shade::Crimson), StyleKind::Shaded(Shade::Rose));
        assert_eq!(
            asset_full_name(crimson, "slider_obj", only("wired_styles_crimson_illumina_slider_obj")),
            "wired_styles_crimson_illumina_slider_obj"
        );
        assert_eq!(asset_full_name(crimson, "move_0", only("wired_styles_dark_illumina_move_0")), "wired_styles_dark_illumina_move_0");
        assert_eq!(asset_full_name(rose, "move_0", only("wired_styles_illumina_move_0")), "wired_styles_illumina_move_0");
        assert_eq!(asset_full_name(rose, "move_0", |_| false), "wired_move_0");
    }

    #[test]
    fn elements_are_cloned_visible() {
        let template = Node { children: vec![Node { name: "button".into(), visible: false, ..Node::default() }], ..Node::default() };
        let style = WiredStyle::new(StyleKind::Illumina, &template);
        let button = style.button();
        assert!(button.visible);
        assert_eq!(&*button.name, "button");
    }
}
