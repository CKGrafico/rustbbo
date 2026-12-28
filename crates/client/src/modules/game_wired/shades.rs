use ui::layout::Node;
use ui::tag;

const OPAQUE: u32 = 0xFF00_0000;
const COLOR: u32 = 0xFF_FFFF;

pub fn ink(text: &mut Node, color: u32) {
    text.set_text_color(format!("0x{:06x}", color & COLOR));
}

pub fn opaque(color: u32) -> u32 {
    OPAQUE | color
}

fn restyle(node: &mut Node, style: i32) {
    node.style = style;
    for child in &mut node.children {
        restyle(child, style);
    }
}

pub fn restyle_scrollbar(list: &mut Node, palette: &Palette) {
    if let Some(bar) = list.find_tag_mut(tag::SCROLLBAR) {
        restyle(bar, palette.base_style);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Light,
    Dark,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Palette {
    pub base_style: i32,
    pub tone: Tone,
    pub prefix: &'static str,
    pub body: u32,
    pub base: u32,
    pub split: u32,
    pub soft: u32,
    pub title: u32,
    pub ink: u32,
    pub field: u32,
    pub arrow: u32,
    pub muted: u32,
    pub line: u32,
    pub inactive: u32,
    pub over: u32,
    pub shadow: u32,
    pub choice: u32,
    pub glow: u32,
    pub stripe: u32,
    pub alternate: u32,
    pub entry: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shade {
    Dark,
    Midnight,
    Twilight,
    Forest,
    Rose,
    Frost,
    Crimson,
    Holidays,
}

const DARK: Palette = Palette {
    base_style: 200,
    tone: Tone::Dark,
    prefix: "wired_styles_dark_illumina_",
    body: 0x32_3232,
    base: 0x1C_1C1C,
    split: 0xFF08_0808,
    soft: 0xC8_C8C8,
    title: 0xB6_B6B6,
    ink: 0xF2_F2F2,
    field: 0x24_2424,
    arrow: 0xCE_CECE,
    muted: 0xBE_BEBE,
    line: 0xFF50_5050,
    inactive: 0x30_3030,
    over: 0xFF41_4141,
    shadow: 0xFF15_1515,
    choice: 0xFF16_555B,
    glow: 0xFF58_C6CA,
    stripe: 0xFF2D_2D2D,
    alternate: 0xFF24_2424,
    entry: 0xF2_F2F2,
};

const MIDNIGHT: Palette = Palette {
    base_style: 210,
    tone: Tone::Dark,
    prefix: "wired_styles_midnight_illumina_",
    body: 0x22_3449,
    base: 0x12_2132,
    split: 0xFF09_121D,
    soft: 0xC6_CEDA,
    title: 0xA4_ACB7,
    ink: 0xF0_F6FF,
    field: 0x16_2537,
    arrow: 0xCA_D2DC,
    muted: 0xBA_C2CD,
    line: 0xFF48_5565,
    inactive: 0x30_4860,
    over: 0xFF35_4557,
    shadow: 0xFF0E_1927,
    choice: 0xFF17_6273,
    glow: 0xFF62_D9DE,
    stripe: 0xFF1E_2F43,
    alternate: 0xFF16_2537,
    entry: 0xF0_F6FF,
};

const TWILIGHT: Palette = Palette {
    base_style: 220,
    tone: Tone::Dark,
    prefix: "wired_styles_twilight_illumina_",
    body: 0x48_385F,
    base: 0x31_253F,
    split: 0xFF1C_142A,
    soft: 0xDA_CFDE,
    title: 0xB7_ACBD,
    ink: 0xFF_F5FF,
    field: 0x30_2441,
    arrow: 0xDB_D1DE,
    muted: 0xCB_C1D0,
    line: 0xFF60_546D,
    inactive: 0x60_4B7B,
    over: 0xFF54_4666,
    shadow: 0xFF23_1A32,
    choice: 0xFF76_5295,
    glow: 0xFFD7_AFFF,
    stripe: 0xFF40_3255,
    alternate: 0xFF30_2441,
    entry: 0xFF_F5FF,
};

const FOREST: Palette = Palette {
    base_style: 230,
    tone: Tone::Dark,
    prefix: "wired_styles_forest_illumina_",
    body: 0x23_4439,
    base: 0x13_2D25,
    split: 0xFF09_1C15,
    soft: 0xC6_D9CC,
    title: 0xA3_B6AC,
    ink: 0xF0_FFF2,
    field: 0x13_2E27,
    arrow: 0xCA_DBCF,
    muted: 0xB9_CBBF,
    line: 0xFF46_5E56,
    inactive: 0x33_5B49,
    over: 0xFF34_5147,
    shadow: 0xFF0C_221C,
    choice: 0xFF22_6B53,
    glow: 0xFF8A_E5B1,
    stripe: 0xFF1E_3D33,
    alternate: 0xFF13_2E27,
    entry: 0xF0_FFF2,
};

const ROSE: Palette = Palette {
    base_style: 240,
    tone: Tone::Light,
    prefix: "wired_styles_rose_illumina_",
    body: 0xFF_EDF4,
    base: 0xFC_DEEB,
    split: 0xFFC8_98AB,
    soft: 0x50_464B,
    title: 0x59_4C52,
    ink: 0x23_1D20,
    field: 0xFF_FDFE,
    arrow: 0xA5_7689,
    muted: 0x75_656D,
    line: 0xFFFE_EAF2,
    inactive: 0xFF_FAFC,
    over: 0xFFFE_F2F7,
    shadow: 0xFFFE_EAF2,
    choice: 0xFFF8_B8D2,
    glow: 0xFFC6_7196,
    stripe: 0xFFFE_F2F7,
    alternate: 0xFFFF_FAFC,
    entry: 0x30_282C,
};

const FROST: Palette = Palette {
    base_style: 180,
    tone: Tone::Light,
    prefix: "wired_styles_frost_illumina_",
    body: 0xEF_F9FF,
    base: 0xDF_EDF7,
    split: 0xFF97_B3C3,
    soft: 0x41_4B52,
    title: 0x45_525C,
    ink: 0x19_2127,
    field: 0xFF_FFFF,
    arrow: 0x74_8FA1,
    muted: 0x60_6D77,
    line: 0xFFEC_F7FD,
    inactive: 0xFB_FDFE,
    over: 0xFFF4_F9FC,
    shadow: 0xFFEC_F7FD,
    choice: 0xFFB5_E3F7,
    glow: 0xFF56_9FC3,
    stripe: 0xFFF4_F9FC,
    alternate: 0xFFFB_FDFE,
    entry: 0x25_3039,
};

const CRIMSON: Palette = Palette {
    base_style: 190,
    tone: Tone::Dark,
    prefix: "wired_styles_crimson_illumina_",
    body: 0x70_232C,
    base: 0x47_141B,
    split: 0xFF29_0A0F,
    soft: 0xE2_C8C5,
    title: 0xBE_A4A3,
    ink: 0xFF_F2EC,
    field: 0x39_141B,
    arrow: 0xDD_CCC8,
    muted: 0xCE_BAB8,
    line: 0xFF67_474B,
    inactive: 0x98_3541,
    over: 0xFF6B_353C,
    shadow: 0xFF2C_0E13,
    choice: 0xFFB5_2236,
    glow: 0xFFFF_978A,
    stripe: 0xFF5E_1E27,
    alternate: 0xFF39_141B,
    entry: 0xFF_F2EC,
};

impl Palette {
    pub const fn is_dark(&self) -> bool {
        matches!(self.tone, Tone::Dark)
    }

    pub const fn border_style(&self) -> i32 {
        self.base_style + 2
    }

    pub const fn input_style(&self) -> i32 {
        self.base_style + 5
    }
}

impl Shade {
    pub const ALL: [Self; 8] =
        [Self::Dark, Self::Midnight, Self::Twilight, Self::Forest, Self::Rose, Self::Frost, Self::Crimson, Self::Holidays];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark illumina",
            Self::Midnight => "midnight illumina",
            Self::Twilight => "twilight illumina",
            Self::Forest => "forest illumina",
            Self::Rose => "rose illumina",
            Self::Frost => "frost illumina",
            Self::Crimson => "crimson illumina",
            Self::Holidays => "holidays illumina",
        }
    }

    pub const fn palette(self) -> &'static Palette {
        match self {
            Self::Dark => &DARK,
            Self::Midnight | Self::Holidays => &MIDNIGHT,
            Self::Twilight => &TWILIGHT,
            Self::Forest => &FOREST,
            Self::Rose => &ROSE,
            Self::Frost => &FROST,
            Self::Crimson => &CRIMSON,
        }
    }

    pub const fn layout(self) -> usize {
        match self {
            Self::Dark => 0,
            Self::Midnight | Self::Holidays => 1,
            Self::Twilight => 2,
            Self::Forest => 3,
            Self::Rose => 4,
            Self::Frost => 5,
            Self::Crimson => 6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::WIRED_SHADES;

    #[test]
    fn every_shade_reads_the_layout_of_its_palette() {
        for shade in Shade::ALL {
            let layout = WIRED_SHADES[shade.layout()];
            let pictures = shade.palette().prefix.trim_end_matches('_').replace("wired_styles", "wired_style");
            assert_eq!(layout.trim_end_matches("_xml"), pictures, "{}", shade.name());
        }
    }

    #[test]
    fn the_holidays_wear_the_colours_of_midnight() {
        assert_eq!(Shade::Holidays.palette(), Shade::Midnight.palette());
        assert!(Shade::Dark.palette().is_dark() && !Shade::Rose.palette().is_dark() && !Shade::Frost.palette().is_dark());
    }
}
