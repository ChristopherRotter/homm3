//! The Kingdom Overview (E24 L10, `docs/epics/E24-design-last.md` §9.100 to §9.105): the window
//! `kingdom_overview_open` 0x51E8D0 builds over the whole screen from the adventure panel's button
//! 3 or K, its heroes' and its towns' page. [`of`] is what it shows of the engine's view and
//! answers ([`Kingdom`]), [`laid`] its items in the executable's order, [`Open`] the window on the
//! screen, each input answering what its host does next ([`Answer`]).
//!
//! The original's rules (each function read whole):
//! - **The frame** (0x51FA40): `OvCast.pcx` and the title `OvTitle.pcx` in the viewing player's
//!   colours, four slots of `OVSlot.def`, the flagged objects' column (`FlagBack.pcx`, seven of
//!   `FlagPort.def` with their counts, four buttons), the seven mines (`OvMines.def`) with their
//!   counts, the day's gold income, the status line, a scroll bar left (not blue, a page of four),
//!   the pages' buttons (H, T), the exit (Enter alone: Escape closes nothing), the kingdom's
//!   resource bar (`resource_bar_create` 0x558BA0 with 1).
//! - **A page** (0x51E330): the button of the page shown disabled, the bar's ticks the rows less
//!   three (one for four or fewer) at the page's top row, the labels of the title, then the rows
//!   (`kingdom_overview_draw` 0x51BD50): four from the top, 116 apart, the items of row `k` the
//!   family 200 (`k` + 1).
//! - **A hero's row**: its name, large portrait, primary skills, luck and morale, army (its stacks
//!   side by side, a gap closed), specialty, experience, spell points, secondary skills, and one
//!   page of its artifacts by its three buttons: the worn positions 0 to 8, 9 to 17 (the
//!   nineteenth on neither: MCL-Q572), or eight of the backpack from the hero's place in it, round,
//!   between two arrows.
//! - **A town's row**: its name, picture, hall and fort, the day's gold, the garrison hero and the
//!   visitor with both armies, and of each dwelling ever built the creature with its week's growth
//!   and what is available, side by side, then the Portal of Summoning's.
//! - **The hover** (0x520E30, at a move onto another item than the last), **the presses** (0x51EE50:
//!   at the button's going down, the right button's box held), **the buttons and keys** (0x521960)
//!   are [`Open`]'s.
//!
//! *Provisional* (the agent's): the split of the module.

mod facts;
mod laid;
mod open;

use alloc::string::String;

use h3_ui::scrollbar::Look;
use serde::Deserialize;

pub use facts::{
    Dwelling, Flag, HeroRow, Kingdom, Sources, Stack, TownHero, TownRow, of, upgrade,
};
pub use laid::{frame, page};
pub use open::{Answer, Child, Kit, Memory, Open, Opening, child};

/// The catalogue's keys the window shows beside its families', the hero screen's, the meeting's and
/// the town screen's.
pub const KEYS: [&str; 11] = [
    KEY_LABEL,
    KEY_HELP,
    KEY_HINT,
    KEY_COUNT,
    KEY_ARTIFACTS,
    KEY_TAB,
    KEY_GROWTH,
    KEY_AVAILABLE,
    KEY_ELEMENTALS,
    KEY_GOLEMS,
    KEY_SHIPYARD,
];
/// The title's labels (Overview.txt 0, 1, 3 to 5: the third of the heroes' page is never shown).
const KEY_LABEL: &str = "map.overview.label";
/// The right press's boxes of the pages' and the artifacts' buttons (Overview.txt 6 to 10).
const KEY_HELP: &str = "map.overview.help";
/// Their hints (11 to 15).
const KEY_HINT: &str = "map.overview.hint";
/// The executable's `%i` (0x6755B4): a flag's count.
const KEY_COUNT: &str = "map.overview.count";
/// A hero's row's label over its artifacts (GENRLTXT 259).
const KEY_ARTIFACTS: &str = "map.overview.artifacts";
/// The artifacts' buttons' captions (260, 262, 263).
const KEY_TAB: &str = "map.overview.tab";
/// A town's row's labels before its growths (266) and what is available (267).
const KEY_GROWTH: &str = "map.overview.growth";
const KEY_AVAILABLE: &str = "map.overview.available";
/// The executable's own names of the dwellings of four creatures (0x681850, 0x681848).
const KEY_ELEMENTALS: &str = "map.overview.elementals";
const KEY_GOLEMS: &str = "map.overview.golems";
/// A flagged Shipyard's name (BLDGSPEC's fourth: the Castle's building 20).
const KEY_SHIPYARD: &str = "map.overview.shipyard";
/// "View %s Info" (HEROSCRN 1) of a creature.
const KEY_VIEW: &str = "map.meeting.hint.army";

/// The slots of an army.
pub const SLOTS: usize = 7;
/// The resources (wood, mercury, ore, sulfur, crystal, gems, gold).
pub const RESOURCES: usize = 7;
/// Gold.
pub const GOLD: usize = 6;
/// The rows shown.
pub const ROWS: usize = 4;
/// The flagged objects shown.
pub const FLAGS_SHOWN: usize = 7;
/// The worn positions a page of the artifacts shows.
pub const WORN_SHOWN: usize = 9;
/// The backpack's artifacts shown.
pub const CARRIED_SHOWN: usize = 8;
/// The worn positions the two pages go round (0x51DF6B: 18; the nineteenth never shown).
pub const WORN_ROUND: usize = 18;
/// The heroes a kingdom has on the map at most (the window's pages and places are bytes by row).
pub const HEROES: usize = 8;

/// The window's page (0x69CC54).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    /// The heroes'.
    #[default]
    Heroes,
    /// The towns'.
    Towns,
}

/// The page of a hero's artifacts its row shows (0x69CC10 by the hero's place).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    /// The worn positions 0 to 8.
    #[default]
    Equipped,
    /// The worn positions 9 to 17.
    Misc,
    /// The backpack.
    Backpack,
}

/// The window's assets and fonts (the layout's `[overview]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverviewLayout {
    /// The background (`OvCast.pcx`) and the title (`OvTitle.pcx`), in the viewing player's
    /// colours.
    pub background: String,
    /// See [`Self::background`].
    pub title: String,
    /// The rows' slots (`OVSlot.def`: frames 0 to 3 the empty ones, 4 a hero's, 5 with its
    /// backpack, 6 a town's).
    pub slot: String,
    /// The flagged objects' background (`FlagBack.pcx`).
    pub flags_back: String,
    /// The flagged objects (`FlagPort.def`).
    pub flags: String,
    /// The flags' buttons (`OvButn4.def`: the first, the last, one back, one on).
    pub flag_buttons: String,
    /// The mines (`OvMines.def`).
    pub mines: String,
    /// The status line (`TStatBar.pcx`).
    pub status: String,
    /// The scroll bar.
    pub bar: Look,
    /// The heroes' button and the exit (`OvButn1.def`: frames 0 and 3).
    pub button: String,
    /// The towns' button (`OvButn6.def`).
    pub towns_button: String,
    /// The artifacts' buttons (`OvButn3.def`).
    pub tab: String,
    /// The backpack's arrows (`hsbtns3.def`, `hsbtns5.def`).
    pub arrows: [String; 2],
    /// The labels' font (`medfont.fnt`).
    pub title_font: String,
    /// The texts' font (`smalfont.fnt`).
    pub font: String,
    /// The counts' font (`tiny.fnt`).
    pub count_font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The primary skills, the experience and the spell points (`pskil32.def`).
    pub primary: String,
    /// The secondary skills (`secsk32.def`).
    pub secondary: String,
    /// The specialties (`un32.def`).
    pub specialty: String,
    /// Luck (`ILCK30.def`) and morale (`IMRL30.def`).
    pub luck: String,
    /// See [`Self::luck`].
    pub morale: String,
    /// The creatures (`cprsmall.def`: the creature + 2).
    pub creatures: String,
    /// The artifacts (`artifact.def`).
    pub artifacts: String,
    /// The towns' pictures (`itpt.def`), halls (`itmtl.def`) and forts (`itmcl.def`).
    pub towns: String,
    /// See [`Self::towns`].
    pub halls: String,
    /// See [`Self::towns`].
    pub forts: String,
}

impl OverviewLayout {
    /// Every asset it names with its kind's ending.
    pub(crate) fn assets(&self) -> impl Iterator<Item = (&str, &'static str)> {
        let pictures = [
            &self.background,
            &self.title,
            &self.flags_back,
            &self.status,
            &self.bar.track,
        ];
        let fonts = [&self.title_font, &self.font, &self.count_font];
        let defs = [
            &self.slot,
            &self.flags,
            &self.flag_buttons,
            &self.mines,
            &self.bar.def,
            &self.button,
            &self.towns_button,
            &self.tab,
            &self.primary,
            &self.secondary,
            &self.specialty,
            &self.luck,
            &self.morale,
            &self.creatures,
            &self.artifacts,
            &self.towns,
            &self.halls,
            &self.forts,
        ];
        let of = |kind: &'static str| move |name: &String| (name.as_str(), kind);
        (pictures.into_iter().map(of(".PCX")))
            .chain(fonts.into_iter().map(of(".FNT")))
            .chain(defs.into_iter().chain(&self.arrows).map(of(".DEF")))
            .chain([(self.font_palette.as_str(), ".PAL")])
    }
}

/// The items' control ids, the executable's.
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 0;
    /// The scroll bar.
    pub const BAR: u16 = 10;
    /// The flags' buttons: to the first, to the last, one back, one on.
    pub const FLAG_FIRST: u16 = 12;
    /// See [`FLAG_FIRST`].
    pub const FLAG_LAST: u16 = 13;
    /// See [`FLAG_FIRST`].
    pub const FLAG_BACK: u16 = 15;
    /// See [`FLAG_FIRST`].
    pub const FLAG_ON: u16 = 16;
    /// The mines' counts by resource.
    pub const MINE_COUNTS: u16 = 20;
    /// The day's gold income and the area over it.
    pub const INCOME: u16 = 27;
    /// See [`INCOME`].
    pub const INCOME_AREA: u16 = 28;
    /// The mines by resource.
    pub const MINES: u16 = 29;
    /// The status line's picture and text.
    pub const STATUS_BACK: u16 = 36;
    /// See [`STATUS_BACK`].
    pub const STATUS: u16 = 37;
    /// The flagged objects' background.
    pub const FLAGS_BACK: u16 = 39;
    /// The flagged objects shown.
    pub const FLAGS: u16 = 40;
    /// The title's labels.
    pub const LABELS: u16 = 110;
    /// The heroes' page's button.
    pub const HEROES: u16 = 195;
    /// The towns' page's button.
    pub const TOWNS: u16 = 196;
    /// The title.
    pub const TITLE: u16 = 197;
    /// The first row's family; row `k`'s is `ROW * (k + 1)`.
    pub const ROW: u16 = 200;
    /// The exit.
    pub const EXIT: u16 = 0x7800;
    /// The flags' counts (the executable's −1 each; ours distinct).
    pub const FLAG_COUNTS: u16 = 0xF000;

    /// A row's empty slot, then the row's own.
    pub const SLOT_BACK: u16 = 1;
    /// See [`SLOT_BACK`].
    pub const SLOT: u16 = 2;

    /// A hero's portrait.
    pub const PORTRAIT: u16 = 103;
    /// Its army and its counts by slot.
    pub const ARMY: u16 = 105;
    /// See [`ARMY`].
    pub const COUNTS: u16 = 112;
    /// Its worn artifacts shown.
    pub const WORN: u16 = 119;
    /// The artifacts' buttons.
    pub const EQUIPPED: u16 = 128;
    /// See [`EQUIPPED`].
    pub const MISC: u16 = 129;
    /// Its backpack's artifacts shown.
    pub const CARRIED: u16 = 130;
    /// See [`EQUIPPED`].
    pub const BACKPACK: u16 = 138;
    /// The label over its artifacts.
    pub const ARTIFACTS: u16 = 139;
    /// Its primary skills' values and pictures.
    pub const PRIMARY: u16 = 154;
    /// Its secondary skills.
    pub const SKILLS: u16 = 158;
    /// See [`PRIMARY`].
    pub const PRIMARY_ICONS: u16 = 182;
    /// Its name.
    pub const NAME: u16 = 186;
    /// Its luck.
    pub const LUCK: u16 = 187;
    /// Its morale.
    pub const MORALE: u16 = 188;
    /// Its experience: the picture and the text.
    pub const EXPERIENCE: u16 = 189;
    /// See [`EXPERIENCE`].
    pub const EXPERIENCE_TEXT: u16 = 190;
    /// Its spell points: the picture and the text.
    pub const MANA: u16 = 191;
    /// See [`MANA`].
    pub const MANA_TEXT: u16 = 192;
    /// Its specialty.
    pub const SPECIALTY: u16 = 193;
    /// The backpack's arrows: one back, one on.
    pub const CARRIED_BACK: u16 = 194;
    /// See [`CARRIED_BACK`].
    pub const CARRIED_ON: u16 = 195;

    /// A town's name.
    pub const TOWN_NAME: u16 = 3;
    /// Its picture.
    pub const TOWN: u16 = 4;
    /// Its garrison and its counts by slot.
    pub const GARRISON: u16 = 5;
    /// See [`GARRISON`].
    pub const GARRISON_COUNTS: u16 = 12;
    /// What is available: the creatures by index (0 to 6 the levels', 7 to 13 their upgrades'),
    /// their counts.
    pub const SOLD: u16 = 19;
    /// See [`SOLD`].
    pub const SOLD_COUNTS: u16 = 33;
    /// The label before them.
    pub const SOLD_LABEL: u16 = 47;
    /// The visitor's portrait.
    pub const VISITOR: u16 = 48;
    /// Its hall.
    pub const HALL: u16 = 51;
    /// Its fort.
    pub const FORT: u16 = 52;
    /// The garrison hero's portrait.
    pub const GARRISON_HERO: u16 = 53;
    /// The visitor's army and its counts by slot.
    pub const VISITING: u16 = 54;
    /// See [`VISITING`].
    pub const VISITING_COUNTS: u16 = 61;
    /// Its day's gold.
    pub const TOWN_INCOME: u16 = 68;
    /// The growths: the creatures by index, their texts.
    pub const GROWN: u16 = 69;
    /// See [`GROWN`].
    pub const GROWN_COUNTS: u16 = 83;
    /// The label before them.
    pub const GROWN_LABEL: u16 = 97;
    /// The Portal's growth: the creature and the text.
    pub const PORTAL_GROWN: u16 = 99;
    /// See [`PORTAL_GROWN`].
    pub const PORTAL_GROWTH: u16 = 100;
    /// The Portal's creature available and its count.
    pub const PORTAL: u16 = 101;
    /// See [`PORTAL`].
    pub const PORTAL_COUNT: u16 = 102;
}

#[cfg(test)]
mod tests;
