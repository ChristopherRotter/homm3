//! The hero screen on the adventure map (E24 M6 T3b1, `docs/epics/E24-design-m6.md` §6.6): the
//! window `hero_screen_show` 0x4E1800 builds (`sub_4DE710`, at (64, 7), 672 × 586 with a shadow)
//! and fills (`hero_screen_refresh` 0x4E1A50 with `hero_screen_redraw_stats` 0x4E16D0) as it
//! opens from the hero list's portrait or an own hero clicked on the map. [`of`] is what it shows
//! of an own hero in the engine's view ([`Screen`]: the hero's details, facts and army, the
//! view's looks, the rules' classes and slots, the catalogue's names), [`layout`] its 138 items in
//! the executable's order (136 before SoD) with what the refresh gives them.
//!
//! The original's rules:
//! - **The window**: its background (`heroscr4.pcx`, before SoD `heroscr3.pcx`) in the viewing
//!   player's colours; the crest (`crest58.def`) the hero's owner's colour; the large portrait;
//!   the name (`bigfont.fnt`) and "Level %d %s" with its class (GENRLTXT 343, `medfont.fnt`); the
//!   labels JKTEXT's records 1 to 9 (`sub_5FFA30` with kind 6).
//! - **The primary skills** (0x4E16D0): each the hero's total (`HeroFacts::primary`, GAM-HER-004),
//!   shown 99 above 99, else itself above 0, else 0 for Attack and Defense and 1 for Power and
//!   Knowledge; **morale and luck** (`imrlb.def`, `ilckb.def`) frame 3 plus the hero's own held to
//!   −3..3.
//! - **The specialty** (`un44.def`) the hero type's frame and HeroSpec's short name; **the
//!   experience** by `%d`; **the spell points** by `%d/%d`, the most the engine's
//!   (`HeroFacts::mana_max`, HER-MAN-001: the refresh's own Knowledge × 10 × the Intelligence
//!   factor).
//! - **The secondary skills** in the hero's order, each `secskill.def`'s frame 3 × the skill +
//!   the level + 2, its level's name above its skill's; the slots past them hidden.
//! - **The army** (`sub_4D97F0`): a stack's `twcrport.def` frame its creature + 2 and its count by
//!   `%d`; an empty slot's picture and count hidden; every selection frame hidden (nothing
//!   selected, no split mode at the opening).
//! - **The worn artifacts** (`sub_4DAF90`): each position's `artifact.def` frame the artifact's
//!   number; an empty position hidden unless a worn combination locks its slot: the slot's locks
//!   fill its highest-numbered empty positions, each lock frame 145; the layer under each position
//!   (items 21 to 39, an artifact held on the cursor) hidden. **The backpack** (`sub_4DB1F0`): its
//!   first five in its order, a place past them hidden; both arrows enabled only for more than
//!   five.
//! - **The buttons**: Loose or Tight selected by the formation; Tactics enabled for a hero who
//!   knows Tactics, then selected when its flag is on; Split disabled; Dismiss disabled for the
//!   scenario's lost-hero (`hero_mission_critical` 0x5F2A40), a town's visitor on its entrance, or
//!   the player's one hero with no town (the screen from the town, the army dialog or the meeting:
//!   the host's `visiting`; the view-only one of a tavern's hero: [`tavern`]); Quest Log and Exit
//!   enabled.
//! - **The kingdom's heroes** at the right (`sub_4E1600`): up to eight small portraits in the hero
//!   list's order, the frame `hpsyyy.pcx` over the shown hero's.
//! - **The status line** (`HeroBar.pcx`) empty at the opening; at a mouse move over another item
//!   than the last ([`Open::moved`], T3b2a: `hero_screen_proc` 0x4DD2D0 with `hero_screen_hover`
//!   0x4DB660) that item's text ([`hint`]), the item the one that takes the mouse: the last
//!   whose area holds it and which is not disabled, a hidden one too (`dialog_item_at`
//!   0x5FF3E0).
//! - **A press** ([`Open::press`], T3b2b1 and T3b2b2: design §6.8, §6.9): the box or dialog it
//!   shows over the screen ([`pressed`]): the hero's own items' boxes and the portrait's
//!   biography by either button ([`told`]); an artifact's description ([`artifact_box`]) or, in
//!   SoD, a combination's question, the buttons' texts, the army's creature dialog and a listed
//!   hero's quick view ([`quick_view`]) by the right button; the Catapult's box by the left.
//!
//! *Provisional* (the agent's): the list the viewer's heroes on the map in the kingdom list's order
//! (`engine::panels`'), a town's garrison hero (E24 M7 T8) in no place of it; an artifact's frame
//! its handle (the packs list the artifacts in the original's order, as the finds' and the asks'
//! names take them).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{ArtifactSlotId, Ruleset};
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    ArmyStack, Artifact, ArtifactAt, ArtifactPlace, Formation, GameObservation, HeroDetails,
    HeroFacts, HeroInfo, HeroQuickView, Loss, MapHero, OfferLevels, OwnMapHero, Pos,
};
use h3_ui::message::MessageBox;
use h3_ui::stats::{HeroList, describe};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Frames, Item, Label, Picture, Shown, State};
use h3_view::account::Kind;
use serde::Deserialize;

use crate::creature::{self, Sources, hero_list};
use crate::finds::HeroShown;
use crate::live::{HeroStatus, Stack};
use crate::spells;
use crate::status::{self, StatusArt};

/// The catalogue's keys the screen shows beside its families' (`hero-screen`, `hero`,
/// `hero-class`, `hero-specialty`, `secondary-skill`, `skill-level`, `primary-skill`,
/// `artifact`, `creature`).
pub const KEYS: [&str; 35] = [
    LEVEL,
    NUMBER,
    MANA,
    HINT_QUESTS,
    HINT_PRIMARY,
    HINT_MORALE,
    HINT_LUCK,
    HINT_EXPERIENCE,
    HINT_SELECT,
    HINT_EMPTY,
    HINT_SPELLS,
    HINT_ARTIFACT,
    HINT_DISMISS,
    HINT_EXIT,
    HINT_SKILL,
    HINT_MANA,
    HINT_SPLIT,
    CREATURES,
    HINT_FORMATION,
    HINT_TACTICS,
    HINT_SPECIALTY,
    HINT_PORTRAIT,
    BOX_PRIMARY,
    BOX_EXPERIENCE,
    BOX_MANA,
    BOX_BUTTON,
    BOX_CATAPULT,
    BOX_DISASSEMBLE,
    BOX_ASSEMBLE,
    HINT_MOVE,
    HINT_EXCHANGE,
    HINT_COMBINE,
    BOX_DISMISS,
    BOX_FULL,
    BOX_LARGE,
];

/// "Level %d %s" (GENRLTXT 343).
const LEVEL: &str = "map.hero.level";
/// The executable's `%d` (0x660A1C).
const NUMBER: &str = "map.hero.number";
/// The executable's `%d/%d` (0x679DC8).
const MANA: &str = "map.hero.mana";
/// The status line's texts (HeroScrn.txt's records; design §6.7).
const HINT_QUESTS: &str = "map.hero.hint.quests";
const HINT_PRIMARY: &str = "map.hero.hint.primary";
const HINT_MORALE: &str = "map.hero.hint.morale";
const HINT_LUCK: &str = "map.hero.hint.luck";
const HINT_EXPERIENCE: &str = "map.hero.hint.experience";
const HINT_SELECT: &str = "map.hero.hint.select";
const HINT_EMPTY: &str = "map.hero.hint.empty";
const HINT_SPELLS: &str = "map.hero.hint.spells";
const HINT_ARTIFACT: &str = "map.hero.hint.artifact";
const HINT_DISMISS: &str = "map.hero.hint.dismiss";
const HINT_EXIT: &str = "map.hero.hint.exit";
const HINT_SKILL: &str = "map.hero.hint.skill";
const HINT_MANA: &str = "map.hero.hint.mana";
const HINT_SPLIT: &str = "map.hero.hint.split";
/// GENRLTXT 44 ("creatures"), Split's argument.
const CREATURES: &str = "map.hero.creatures";
const HINT_FORMATION: &str = "map.hero.hint.formation";
const HINT_TACTICS: &str = "map.hero.hint.tactics";
const HINT_SPECIALTY: &str = "map.hero.hint.specialty";
/// "%s the %s" (GENRLTXT 16).
const HINT_PORTRAIT: &str = "map.hero.hint.portrait";
/// The boxes of a press (design §6.8): a primary skill's description (ARRAYTXT 2 to 5), the
/// experience's (GENRLTXT 3) and the spell points' (GENRLTXT 206).
const BOX_PRIMARY: &str = "map.hero.box.primary";
const BOX_EXPERIENCE: &str = "map.hero.box.experience";
const BOX_MANA: &str = "map.hero.box.mana";
/// A button's right-press text by the button (design §6.9: Quest Log's Help.txt 295's second
/// text, the others HeroScrn 28 to 32).
const BOX_BUTTON: &str = "map.hero.box.button";
/// The Catapult's left press (GENRLTXT 313).
const BOX_CATAPULT: &str = "map.hero.box.catapult";
/// A worn combination's question in SoD (GENRLTXT 734).
const BOX_DISASSEMBLE: &str = "map.hero.box.disassemble";
/// A part's question when its combination has every part worn (GENRLTXT 733, the combination's
/// name).
const BOX_ASSEMBLE: &str = "map.hero.box.assemble";
/// HEROSCRN 12 ("Move %s"): a stack selected, the mouse over an empty slot (T3c1).
const HINT_MOVE: &str = "map.hero.hint.move";
/// HEROSCRN 13 ("Exchange %s with %s"): over another creature.
const HINT_EXCHANGE: &str = "map.hero.hint.exchange";
/// HEROSCRN 19 ("Combine %s"): over the same creature.
const HINT_COMBINE: &str = "map.hero.hint.combine";
/// GENRLTXT 23, Dismiss's question (T3c1).
const BOX_DISMISS: &str = "map.hero.box.dismiss";
/// A drop into a full backpack (GENRLTXT 153, `backpack_refusal_text` 0x4E2ED0; T3c2a).
const BOX_FULL: &str = "map.hero.box.full";
/// A drop of a war machine into the backpack (GENRLTXT 154 with its name; T3c2a).
const BOX_LARGE: &str = "map.hero.box.large";
/// The break between an artifact's description and its question (0x6603B0).
const PARAGRAPH: &str = "\n\n";
/// The top of a primary skill's, morale's and luck's box (`message_box` 0x4F6570's y 28 at
/// 0x4D99E6, 0x4F34C4 and 0x4F3639; centred across).
pub const BOX_TOP: i32 = 28;

/// The window's corner (0x4DE743).
pub const PLACE: [i32; 2] = [64, 7];
/// Its size.
pub const SIZE: [i32; 2] = [672, 586];

/// The background (item 0).
pub const BACKGROUND: u16 = 0;
/// The name.
pub const NAME: u16 = 1;
/// The first worn position's item (position p is `WORN + p`).
pub const WORN: u16 = 2;
/// The first of the layer under each worn position (an artifact held on the cursor).
pub const UNDER: u16 = 21;
/// The backpack's first place.
pub const BACKPACK: u16 = 40;
/// The large portrait.
pub const PORTRAIT: u16 = 45;
/// The first primary skill's number (46 to 49).
pub const PRIMARY: u16 = 46;
/// The first primary skill's picture (50 to 53).
pub const PRIMARY_ICONS: u16 = 50;
/// The first army slot's picture (54 to 60).
pub const ARMY: u16 = 54;
/// The first army slot's count (61 to 67).
pub const COUNTS: u16 = 61;
/// The first army slot's selection frame (68 to 74), the item a click takes.
pub const FRAMES: u16 = 68;
/// The backpack's left arrow.
pub const LEFT: u16 = 77;
/// The backpack's right arrow.
pub const RIGHT: u16 = 78;
/// The first secondary skill's picture (79 to 86).
pub const SKILLS: u16 = 79;
/// The first secondary skill's lower line, its name (87 to 94).
pub const SKILL_NAMES: u16 = 87;
/// The first secondary skill's upper line, its level (95 to 102).
pub const SKILL_LEVELS: u16 = 95;
/// The first label (103 to 111: JKTEXT's records 1 to 9).
pub const LABELS: u16 = 103;
/// The experience's number.
pub const EXPERIENCE: u16 = 112;
/// The spell points.
pub const MANA_TEXT: u16 = 113;
/// The status line's picture.
pub const STATUS_BACK: u16 = 114;
/// The status line.
pub const STATUS: u16 = 115;
/// Morale's picture.
pub const MORALE: u16 = 116;
/// Luck's picture.
pub const LUCK: u16 = 117;
/// The specialty's picture.
pub const SPECIALTY_ICON: u16 = 118;
/// The experience's picture.
pub const EXPERIENCE_ICON: u16 = 119;
/// The spell points' picture.
pub const MANA_ICON: u16 = 120;
/// Loose formation.
pub const LOOSE: u16 = 122;
/// Tight formation.
pub const TIGHT: u16 = 124;
/// Tactics.
pub const TACTICS: u16 = 126;
/// Split.
pub const SPLIT: u16 = 127;
/// Quest Log.
pub const QUESTS: u16 = 128;
/// Dismiss.
pub const DISMISS: u16 = 129;
/// The first of the kingdom's heroes (130 to 137).
pub const LIST: u16 = 130;
/// The frame over the shown hero in the list.
pub const LIST_FRAME: u16 = 138;
/// The specialty's name.
pub const SPECIALTY: u16 = 139;
/// "Level %d %s".
pub const LEVEL_LINE: u16 = 140;
/// The crest.
pub const CREST: u16 = 141;
/// Exit (0x7800).
pub const EXIT: u16 = 0x7800;

/// The army's slots.
pub const SLOTS: usize = 7;
/// The worn positions (SoD's; 18 before it).
pub const POSITIONS: usize = 19;
/// The backpack's places shown.
pub const PLACES: usize = 5;
/// The secondary skills' places.
pub const SKILL_PLACES: usize = 8;
/// The kingdom's heroes shown.
pub const LISTED: usize = 8;
/// The Catapult's position (the fourth war machine's).
pub const CATAPULT_AT: usize = 16;
/// The Spell Book's position.
pub const BOOK_AT: usize = 17;
/// A listed hero's quick view's place (`hero_screen_proc` 0x4DE32E: (420, 370)).
pub const QUICK_AT: [i32; 2] = [420, 370];
/// The Spell Scroll's number.
const SCROLL: u32 = 1;
/// The Catapult's number, its picture's subtype.
const CATAPULT: i32 = 3;
/// The frame of a worn position that takes the artifact held on the cursor (`artifact.def`'s 144,
/// `hero_screen_worn` 0x4DB0FC; T3c2a).
const LIT: u32 = 144;

/// Each worn position's corner (0x4DFD24 to 0x4E08D0), the original's order (`ArtSlots.txt`).
pub const POSITION_AT: [[i32; 2]; POSITIONS] = [
    [444, 22],
    [503, 234],
    [444, 72],
    [318, 61],
    [497, 176],
    [444, 123],
    [366, 61],
    [545, 176],
    [450, 287],
    [318, 135],
    [334, 185],
    [350, 236],
    [366, 287],
    [499, 22],
    [545, 22],
    [545, 68],
    [545, 114],
    [545, 303],
    [316, 287],
];

/// A text's font, colour and alignment.
type Style<'a> = (&'a str, u32, u32);

/// The screen's assets and fonts (the layout's `[hero]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroLayout {
    /// The background in SoD (`heroscr4.pcx`, 672 × 586).
    pub picture: String,
    /// The background before SoD (`heroscr3.pcx`).
    pub picture_before: String,
    /// The name's font (`bigfont.fnt`).
    pub name_font: String,
    /// The level's font (`medfont.fnt`).
    pub level_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The army's counts' font (`Verd10B.fnt`).
    pub count_font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The primary skills', the experience's and the spell points' pictures (`pskil42.def`).
    pub skills: String,
    /// The four primary skills' frames in it (0, 1, 2, 5).
    pub primary_frames: [u32; 4],
    /// The experience's frame (4).
    pub experience_frame: u32,
    /// The spell points' frame (3).
    pub mana_frame: u32,
    /// The army's pictures and selection frames (`twcrport.def`: frame 1 the frame).
    pub slots: String,
    /// What a creature's number adds to give its frame in [`Self::slots`] (2).
    pub creature_frame: u32,
    /// The secondary skills' pictures (`secskill.def`).
    pub secondary: String,
    /// The artifacts' pictures (`artifact.def`).
    pub artifacts: String,
    /// A position a combination locks: its frame in [`Self::artifacts`] (145).
    pub lock: u32,
    /// Each of the 19 worn positions in the original's order (`ArtSlots.txt`'s) as the rules'
    /// slot and its rank among the slot's positions (the import's own order, `docs/formats/h3m.md`).
    pub positions: Vec<(String, u8)>,
    /// Morale's pictures (`imrlb.def`).
    pub morale: String,
    /// Luck's pictures (`ilckb.def`).
    pub luck: String,
    /// The specialties' pictures (`un44.def`, a frame per hero type).
    pub specialty: String,
    /// The crest (`crest58.def`, a frame per colour).
    pub crest: String,
    /// The frame over the shown hero in the list (`hpsyyy.pcx`).
    pub list_frame: String,
    /// The status line's picture (`HeroBar.pcx`).
    pub status: String,
    /// Split (`hsbtns9.def`).
    pub split: String,
    /// Quest Log (`hsbtns4.def`).
    pub quests: String,
    /// Dismiss (`hsbtns2.def`).
    pub dismiss: String,
    /// Exit (`hsbtns.def`).
    pub exit: String,
    /// The backpack's left arrow (`hsbtns3.def`).
    pub left: String,
    /// Its right arrow (`hsbtns5.def`).
    pub right: String,
    /// Loose formation (`hsbtns6.def`).
    pub loose: String,
    /// Tight formation (`hsbtns7.def`).
    pub tight: String,
    /// Tactics (`hsbtns8.def`).
    pub tactics: String,
}

/// A secondary skill as the screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// The skill (its original number, the rules' handle).
    pub skill: u16,
    /// Its level, 1 (Basic) to 3 (Expert).
    pub mastery: u8,
    /// Its picture's frame in `secskill.def` (3 × the skill + the level + 2), the box's picture's
    /// subtype too (`message_box_picture`'s type 20).
    pub frame: u32,
    /// Its level's name (the upper line).
    pub level: String,
    /// Its name (the lower line).
    pub name: String,
}

/// What the screen shows of a hero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    /// The hero.
    pub hero: u16,
    /// Its owner's colour (the crest's frame).
    pub owner: u8,
    /// Its name.
    pub name: String,
    /// Its class's name.
    pub class: String,
    /// Its level and class ("Level %d %s").
    pub level: String,
    /// Its large portrait.
    pub portrait: String,
    /// The kingdom's heroes' small portraits in the list's order, at most [`LISTED`].
    pub list: Vec<String>,
    /// The shown hero's place in [`Self::list`] (`hero_list_place`), the row its frame lies on; none
    /// for one in no row (a garrison hero, an ally's, a tavern's): no frame then
    /// (`hero_screen_refresh` 0x4E1BC5 hides it, and only the row of the hero's place, −1 there,
    /// shows it again, `hero_screen_list_slot` 0x4E1695: E24 M7 T9, design-m7 §7.97; recorded,
    /// `ally-garrison`, `garrison-hero-screen`).
    pub place: Option<usize>,
    /// The primary skills as shown (0x4E16D0's bounds).
    pub primary: [u8; 4],
    /// Morale held to −3..3.
    pub morale: i8,
    /// Luck held to −3..3.
    pub luck: i8,
    /// Its morale's list (`hero_morale_description` 0x4DC320: its facts' effects), its box's.
    pub morale_list: HeroList,
    /// Its luck's list (`hero_luck_description` 0x4DCAC0), its box's.
    pub luck_list: HeroList,
    /// The specialty's picture's frame (the hero type).
    pub specialty: u32,
    /// The specialty's name.
    pub specialty_name: String,
    /// The experience.
    pub experience: u32,
    /// The level (the experience box's).
    pub level_number: u8,
    /// The experience the next level needs (HER-EXP-002: the experience box's "next level").
    pub next_level: u32,
    /// The spell points and their most.
    pub mana: [u16; 2],
    /// The secondary skills in the hero's order, at most [`SKILL_PLACES`].
    pub skills: Vec<Skill>,
    /// The army by slot: the creature's original number and the count.
    pub army: [Option<(u16, u32)>; SLOTS],
    /// Each stack's creature's singular name by slot (the creature table's +0x14).
    pub names: [Option<String>; SLOTS],
    /// Each stack's creature's plural name by slot (+0x18: the selection's texts, T3c1).
    pub plurals: [Option<String>; SLOTS],
    /// Each worn position's frame in the original's order (an artifact's number, or a lock's),
    /// none an empty position.
    pub worn: [Option<u32>; POSITIONS],
    /// Each worn position's artifact's number in the original's order: none an empty position,
    /// a locked one too (the original's hero holds none there: `sub_4DAF90` draws the lock).
    pub artifacts: [Option<u32>; POSITIONS],
    /// The backpack's first artifacts' numbers shown, at most [`PLACES`].
    pub backpack: Vec<u32>,
    /// The backpack holds more than [`PLACES`]: both arrows enabled.
    pub more: bool,
    /// The tight formation.
    pub tight: bool,
    /// The hero knows Tactics: the button enabled.
    pub knows_tactics: bool,
    /// The tactics flag, whether the hero knows Tactics or not (a new hero's on): the button
    /// selected by it when enabled, the hover's text by it alone.
    pub tactics: bool,
    /// Dismiss enabled.
    pub dismiss: bool,
    /// The hero type whose biography the portrait's box shows when the hero's name is its type's
    /// (`hero_screen_proc` 0x4DD705); none: the box shows the hero's name.
    pub biography: Option<u16>,
    /// The biography the map gives the hero, an empty one too (the hero's +0x3D9 and +0x3DE,
    /// 0x4DD672; E24 L5): the portrait's box shows it before every other text. None in the view:
    /// the host asks for it as the screen opens (`GameQuery::Biography`, GAM-HER-008) and sets it.
    pub map_biography: Option<String>,
    /// Each worn position's scroll's spell in the original's order (a Spell Scroll's; none for
    /// any other artifact or none).
    pub scrolls: [Option<u16>; POSITIONS],
    /// Each backpack place's scroll's spell, beside [`Self::backpack`].
    pub backpack_scrolls: Vec<Option<u16>>,
    /// Each worn position's question in SoD ([`Ask`]): a combination's disassembly, a part's
    /// assembly when every part of its combination is worn; none for any other.
    pub asks: [Option<Ask>; POSITIONS],
    /// The listed heroes' quick views in the list's order ([`Self::list`]'s).
    pub quick: Vec<Quick>,
    /// The listed heroes in the list's order ([`Self::list`]'s): a row's press shows that
    /// hero's screen (T3c1).
    pub heroes: Vec<u16>,
    /// The engine's position of each worn position in the original's order (T3c2a: an
    /// artifact's move names it).
    pub positions: [u16; POSITIONS],
    /// The backpack's length (T3c2a: the arrows' rotation, a drop past its end).
    pub carried: usize,
    /// The positions that take the artifact held on the cursor, in the original's order
    /// (`hero_can_replace_artifact` 0x4E2840; T3c2a, design §6.12): the host's, from the engine's
    /// hero model; none lit when none is held.
    pub lit: [bool; POSITIONS],
    /// What becomes of the artifact worn at a position when the held one is dropped there, in the
    /// original's order (E24 M6 T9, design §6.57: the meeting's, a combination that does not go back
    /// to the held one's position): the host's; none where the engine's one move does it.
    pub lifts: [Option<Lift>; POSITIONS],
    /// Why the backpack refuses the artifact held on the cursor (`hero_give_backpack_artifact`
    /// 0x4E2F90; T3c2a): the host's, from the engine's hero model; none when it takes it or none
    /// is held.
    pub refusal: Option<Refusal>,
    /// What the held artifact's drop on each worn position does in SoD, in the original's order
    /// (`combination_prompt_after_equip` 0x4DC100; T3c2b1, design §6.13): the host's
    /// ([`dropped`]); none when none is held.
    pub dropped: [Option<Dropped>; POSITIONS],
    /// Shown on another player's turn in a server's view (E24 M8 T5b2c3a, design-m8 §8.25;
    /// `hero_screen_refresh` 0x4E2107, `hero_screen_proc` 0x4DDEDA and 0x4DE162): the army's
    /// slots, Split, Dismiss, Loose, Tight and Tactics disabled, no artifact picked up; the
    /// backpack's arrows disabled too and a worn combination's right press only its description
    /// (MCL-Q103 (a), the user: the original's take no test of the turn). The host's ([`of`]
    /// gives none).
    pub waiting: bool,
}

/// What becomes of a combination a held artifact is dropped on whose place does not take it back
/// ([`Screen::lifts`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lift {
    /// It goes to a backpack's end first, a move of its own, and is held there.
    To(ArtifactAt),
    /// Both backpacks are full: it is in hand and nowhere else, as in the original, and nothing is
    /// sent before nothing is in hand (`meeting::Open::steps`; design §6.68, MCL-Q264).
    InHand,
}

/// Why the backpack refuses the artifact held on the cursor (`backpack_refusal_text` 0x4E2ED0;
/// E24 M6 T3c2a, design §6.12): the box a drop there shows, the artifact still held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The backpack is full (GENRLTXT 153).
    Full,
    /// The backpack carries no such artifact: a war machine (GENRLTXT 154 with its name).
    Large,
}

/// What the held artifact's drop on a worn position does in SoD (`combination_prompt_after_equip`
/// 0x4DC100; E24 M6 T3c2b1, design §6.13): the player's memory of a combination's question (the
/// player record's bits +0xE8; the client's, per session: the user's choice at T3c2b), each by the
/// combination's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    /// The held artifact is this combination: remembered, nothing asked.
    Whole(u32),
    /// The held part completes this combination there (the position's artifact off the hero):
    /// its assembly asked once per player and combination, then remembered.
    Completes(u32),
}

/// The question a worn artifact's right press asks in SoD (E24 M6 T3b2b2, design §6.9: in a yes/no
/// box at [`BOX_TOP`] under the artifact's description); its yes the engine's (T3c2b1: [`Open`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// A combination: its disassembly (GENRLTXT 734).
    Disassemble,
    /// A part whose combination has every part worn: that combination's assembly (GENRLTXT 733
    /// with its name, its picture), by the combination's number.
    Assemble(u32),
}

/// A listed hero's quick view (E24 M6 T3b2b2, design §6.9: `hero_displayed_army` 0x52EAD0 at level
/// 2): what [`status::hero_quick_view`] draws of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quick {
    /// Its type, skills, morale, luck and army (the status window's).
    pub status: HeroStatus,
    /// Its large portrait.
    pub portrait: String,
    /// Its name.
    pub name: String,
    /// Its spell points.
    pub mana: i32,
    /// Its owner's colour (the background's).
    pub owner: u8,
    /// The level it shows at: 2 everything, 1 the army by its counts' words alone (E24 M6 T9,
    /// [`glanced`]: another player's hero).
    pub level: u8,
}

/// The portraits the screen takes from the map's tables: each by a hero's portrait
/// (`hero_info` 0x679DD0's +0x34 large, +0x30 small).
#[derive(Debug, Clone, Copy)]
pub struct Portraits<'a> {
    /// The large ones (`[map.status]`'s).
    pub large: &'a [String],
    /// The small ones (`[map.lists]`'s).
    pub small: &'a [String],
}

/// The engine's position of each of the screen's worn positions (`positions`: the original's
/// order by the rules' slot and rank): the slots' positions in their order, each its count
/// times (HER-ART-001); none for a slot the rules lack or a rank past its count.
fn engine_positions(sources: &Sources<'_>, positions: &[(String, u8)]) -> Option<Vec<usize>> {
    engine_worn(sources.rules, positions)
}

/// The engine's position of each of the original's worn positions (`positions`, the hero
/// screen's layout's: the rules' slot and rank in the original's order) by `rules`
/// ([`engine_positions`]'s; since E24 M6 T6d3b the market's screen 3, `crate::market::Sale`);
/// none for a slot the rules lack or a rank past its count.
#[must_use]
pub fn engine_worn(rules: &h3_game::GameRuleset, positions: &[(String, u8)]) -> Option<Vec<usize>> {
    let core = rules.core();
    let slots = core.artifact_slots();
    positions
        .iter()
        .map(|(key, rank)| {
            let slot = usize::from(core.artifact_slot_by_key(key)?.raw());
            let first: usize = slots.iter().take(slot).map(|s| usize::from(s.count)).sum();
            slots
                .get(slot)
                .filter(|s| *rank < s.count)
                .map(|_| first + usize::from(*rank))
        })
        .collect()
}

/// The first `positions` worn positions of `screen` and the layers under them in `shown`, the
/// positions from item `worn` on and the layers from `under` (`hero_screen_worn` 0x4DAF90, the
/// meeting's `swap_worn_refresh` 0x5AEF00): each its frame (an artifact or a lock), hidden when it
/// shows nothing, the layer hidden; a position that takes the held artifact ([`Screen::lit`],
/// 0x4DB04F, T3c2a) the lit frame, what it shows moved to the layer under it.
pub(crate) fn worn_shown(
    shown: &mut Shown,
    screen: &Screen,
    (worn, under): (u16, u16),
    positions: usize,
) {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    for (p, frame) in screen.worn.iter().enumerate().take(positions) {
        let lit = screen.lit.get(p).copied().unwrap_or_default();
        let (layer, top) = if lit {
            (*frame, Some(LIT))
        } else {
            (None, *frame)
        };
        for (id, frame) in [(under + i(p), layer), (worn + i(p), top)] {
            match frame {
                Some(frame) => {
                    shown.frames.insert(id, frame);
                }
                None => {
                    shown.states.insert(id, hidden);
                }
            }
        }
    }
}

/// The worn positions' frames of `details` in the original's order: an artifact's number, or
/// `lock` where a worn combination locks the position's slot (the slot's locks on its
/// highest-numbered empty positions, `sub_4DAF90`); none for an empty position. Beside them each
/// position's artifact (none for an empty or a locked one) and its scroll's spell (E24 M6 T3b2b2).
fn worn(
    sources: &Sources<'_>,
    details: &HeroDetails,
    (positions, lock): (&[(String, u8)], u32),
) -> Option<Worn> {
    let core = sources.rules.core();
    let engine = engine_positions(sources, positions)?;
    let mut shown = [None; POSITIONS];
    let mut kinds = [None; POSITIONS];
    let mut spells = [None; POSITIONS];
    for (p, &e) in engine.iter().enumerate().take(POSITIONS) {
        let worn = details.worn.get(e).copied().flatten();
        shown[p] = worn.map(|a| u32::from(a.artifact));
        spells[p] = scroll(core, worn);
        kinds[p] = core.artifact_slot_by_key(&positions[p].0).map(|s| s.raw());
    }
    let artifacts = shown;
    let mut locks: Vec<ArtifactSlotId> = details
        .worn
        .iter()
        .flatten()
        .filter_map(|a| core.artifact(Handle::from_raw(a.artifact)))
        .flat_map(|a| a.locks.iter().copied())
        .collect();
    for p in (0..POSITIONS).rev() {
        if shown[p].is_some() {
            continue;
        }
        let taken = locks.iter().position(|&s| Some(s.raw()) == kinds[p]);
        if let Some(i) = taken {
            locks.swap_remove(i);
            shown[p] = Some(lock);
        }
    }
    Some((shown, artifacts, spells))
}

/// The spell of `artifact`, a Spell Scroll, by the original's number (E24 M6 T9,
/// [`crate::spells`]); none for any other or none.
pub(crate) fn scroll(core: &Ruleset, artifact: Option<Artifact>) -> Option<u16> {
    let spell = artifact?.spell?;
    Some(spells::number(core, spell))
}

/// The worn positions' frames, artifacts and scrolls' spells ([`worn`]).
type Worn = (
    [Option<u32>; POSITIONS],
    [Option<u32>; POSITIONS],
    [Option<u16>; POSITIONS],
);

/// Each worn position's question in SoD (`hero_screen_proc` 0x4DDC13 to 0x4DDDDD): a combination's
/// disassembly; a part's assembly when the combination it is a part of has every part among
/// `artifacts` (the combination's parts less each worn position's artifact, none left: 0x4E64C0);
/// none for any other artifact or none.
fn asks(sources: &Sources<'_>, artifacts: &[Option<u32>; POSITIONS]) -> [Option<Ask>; POSITIONS] {
    let core = sources.rules.core();
    let combination = |number: u32| -> Option<Ask> {
        let handle = Handle::from_raw(u16::try_from(number).unwrap_or(u16::MAX));
        let artifact = core.artifact(handle)?;
        if !artifact.parts.is_empty() {
            return Some(Ask::Disassemble);
        }
        let (at, whole) = core
            .artifacts()
            .iter()
            .enumerate()
            .find(|(_, c)| c.parts.iter().any(|p| u32::from(p.raw()) == number))?;
        let worn = |part: u32| artifacts.contains(&Some(part));
        whole
            .parts
            .iter()
            .all(|p| worn(u32::from(p.raw())))
            .then(|| Ask::Assemble(u32::try_from(at).unwrap_or(u32::MAX)))
    };
    artifacts.map(|a| a.and_then(combination))
}

/// What a drop of artifact `held` on each worn position does in SoD (`combination_prompt_after_equip`
/// 0x4DC100, design §6.13), with `artifacts` the worn ones without it (the screen's while it is
/// held): a combination its own [`Dropped::Whole`] everywhere; a part, where it would complete its
/// combination with the position's artifact gone (the original swaps it onto the cursor first),
/// [`Dropped::Completes`]; none elsewhere and for any other artifact.
#[must_use]
pub fn dropped(
    sources: &Sources<'_>,
    artifacts: &[Option<u32>; POSITIONS],
    held: u32,
) -> [Option<Dropped>; POSITIONS] {
    core::array::from_fn(|p| {
        let mut after = *artifacts;
        after[p] = Some(held);
        asks(sources, &after)[p].map(|ask| match ask {
            Ask::Disassemble => Dropped::Whole(held),
            Ask::Assemble(whole) => Dropped::Completes(whole),
        })
    })
}

/// The combination the close's give-back of the held artifact to `to` remembers
/// (`hero_screen_destroy` 0x4E1550's `hero_give_artifact` 0x4E3070, which asks nothing and builds
/// nothing there; E24 M6 T3c2b2, design §6.14): a combination its own, a part the combination it
/// completes at the worn position it goes to ([`Screen::dropped`]'s, the screen's while it is
/// held: SoD's); none else (a part carried, an artifact of no combination, before SoD).
#[must_use]
pub fn given_back(screen: &Screen, to: ArtifactPlace) -> Option<u32> {
    let at = match to {
        ArtifactPlace::Worn { position } => screen.positions.iter().position(|&e| e == position),
        ArtifactPlace::Backpack { .. } => None,
    };
    screen
        .dropped
        .iter()
        .enumerate()
        .find_map(|(p, dropped)| match *dropped {
            Some(Dropped::Whole(c)) => Some(c),
            Some(Dropped::Completes(c)) if at == Some(p) => Some(c),
            _ => None,
        })
}

/// A listed hero's quick view of `map_hero` and `info` in `view` (E24 M6 T3b2b2): the status
/// window's facts as `engine::panels` gives them (its skills, morale and luck its facts', else its
/// base skills and none), its army by the creatures' original numbers, its look's name and large
/// portrait, its spell points and its owner's colour; none for a portrait past `large`.
fn quick_of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (map_hero, info): (&MapHero, &HeroInfo),
    large: &[String],
) -> Option<Quick> {
    let hero_type = info.hero_type;
    let look = view.hero_looks.of(info.id, hero_type);
    let shown = info.facts.as_ref().map_or_else(
        || HeroShown {
            skills: info.details.as_ref().map_or([0; 4], |d| {
                d.primary.map(|v| i8::try_from(v).unwrap_or(i8::MAX))
            }),
            morale: 0,
            luck: 0,
        },
        HeroShown::of,
    );
    let player = view.players.get(usize::from(map_hero.owner));
    let faction = player.and_then(|p| p.faction);
    let own: Vec<_> = (map_hero.own.iter())
        .flat_map(|o| disguised(sources, o, faction))
        .collect();
    let army = core::array::from_fn(|place| {
        (own.iter().find(|(slot, ..)| usize::from(*slot) == place))
            .and_then(|&(_, creature, count)| stack(sources, creature, count))
    });
    let portrait = large
        .get(look.portrait.map_or(usize::from(hero_type), usize::from))?
        .clone();
    Some(Quick {
        status: HeroStatus {
            hero: u8::try_from(hero_type).unwrap_or(u8::MAX),
            own_name: look.name.is_some(),
            skills: shown.skills,
            morale: shown.morale,
            luck: shown.luck,
            army,
            mana: None,
        },
        portrait,
        name: look.name.unwrap_or_else(|| {
            sources
                .catalogue
                .known(&format!("hero.{hero_type}"), &Args::new())
                .unwrap_or_default()
        }),
        mana: info.details.as_ref().map_or(0, |d| i32::from(d.mana)),
        owner: view
            .players
            .get(usize::from(map_hero.owner))
            .map_or(0, |p| p.colour),
        level: status::QUICK_WHOLE,
    })
}

/// The quick view of the hero of the record's index `index` on the map in `view` as a right press
/// on it shows it (E24 M6 T9, design §6.58: `hero_popup` 0x416590): an own hero's as [`quick`],
/// another player's as the engine tells it (`HeroInfo::quick`: its level by the viewer's team and
/// its heroes' Visions, its stacks packed and disguised already, a count's word as its first
/// count); none for a hero not on the map, or one the engine shows nothing of.
#[must_use]
pub fn glanced(
    sources: &Sources<'_>,
    view: &GameObservation,
    index: u8,
    large: &[String],
) -> Option<Quick> {
    let info = (view.heroes.iter()).find(|h| h.hero_type == u16::from(index))?;
    let on_map = view.adventure.heroes.iter().find(|h| h.id == info.id)?;
    let quick = quick_of(sources, view, (on_map, info), large)?;
    let Some(told) = &info.quick else {
        return on_map.own.is_some().then_some(quick);
    };
    let level = Some(told.level).filter(|&l| l > 0)?;
    Some(Quick {
        level,
        ..told_quick(sources, quick, told)
    })
}

/// The quick view `quick` of another player's hero with what the engine tells of it, `told` (E24
/// M6 T9, M7 T9: an ally's on a town's bars): its skills, morale, luck and points, its stacks, a
/// Disguise's too (`hero_displayed_army` 0x52EAD0).
fn told_quick(sources: &Sources<'_>, mut quick: Quick, told: &HeroQuickView) -> Quick {
    if let Some(facts) = &told.facts {
        quick.status.skills = facts.primary.map(|v| i8::try_from(v).unwrap_or(i8::MAX));
        quick.status.morale = facts.morale.clamp(-3, 3);
        quick.status.luck = facts.luck.clamp(-3, 3);
        quick.mana = i32::from(facts.mana);
    }
    quick.status.army = [None; SLOTS];
    for (place, s) in quick.status.army.iter_mut().zip(&told.stacks) {
        let word = s.count_word.map_or(0, crate::engine::first_count_of);
        *place = stack(sources, s.creature, s.count.unwrap_or(word));
    }
    quick
}

/// A stack of `count` of the creature of handle `creature` as the windows' facts have it.
fn stack(sources: &Sources<'_>, creature: u16, count: u32) -> Option<Stack> {
    (sources.manifest.keys.creatures.get(usize::from(creature)))
        .and_then(|key| sources.tables.creatures.get(key))
        .map(|known| Stack {
            creature: known.original,
            count: i32::try_from(count).unwrap_or(i32::MAX),
        })
}

/// An own hero's army as its quick view shows it (slot, creature, count): under Disguise as its
/// foes see it, to its owner too (`hero_displayed_army` 0x52EF5C asks no viewer, A-72; E24 M6 T9,
/// MCL-Q291 (a)), by the engine's own derivation ([`h3_game::shown_stacks`]), at Expert the most
/// valuable creature of the owner's `faction`, which the view tells that player alone
/// (`Player::faction`).
fn disguised(sources: &Sources<'_>, own: &OwnMapHero, faction: Option<u16>) -> Vec<(u8, u16, u32)> {
    let truly = own.army.iter().map(|s| (s.slot, s.creature, s.count));
    let Some(level) = own.spells.disguise else {
        return truly.collect();
    };
    let army: Vec<h3_contracts::ArmyStack> = (own.army.iter())
        .map(|s| h3_contracts::ArmyStack {
            slot: s.slot,
            creature: Handle::from_raw(s.creature),
            count: s.count,
        })
        .collect();
    let rules = (sources.rules.core(), sources.rules.adventure());
    let faction = faction.map(Handle::from_raw);
    let shown = h3_game::shown_stacks(rules, (&army, Some(level), faction), status::QUICK_WHOLE);
    truly
        .zip(shown)
        .map(|((slot, ..), s)| (slot, s.creature.raw(), s.count.unwrap_or(0)))
        .collect()
}

/// Each primary skill as shown (0x4E16D0): 99 above 99, else itself above 0, else 0 for Attack
/// and Defense and 1 for Power and Knowledge.
fn shown_primary(primary: [u8; 4]) -> [u8; 4] {
    let mut shown = [0; 4];
    for (k, (&value, out)) in primary.iter().zip(&mut shown).enumerate() {
        *out = match value {
            0 if k >= 2 => 1,
            v => v.min(99),
        };
    }
    shown
}

/// The quick view of own hero `hero` on the map in `view` as the kingdom's list shows it (E24 M7
/// T6d3, design-m7 §7.52: the town screen's portraits' right press, `hero_displayed_army` 0x52EAD0
/// at level 2), its portrait by `large`; since E24 M7 T8 (R3-1) an own garrison hero's too
/// ([`garrisoned`]); since E24 M7 T9 an ally's in a town's bars ([`allied`]); none for any other
/// hero, or as the list's.
#[must_use]
pub fn quick(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: u16,
    large: &[String],
) -> Option<Quick> {
    let garrisoned = garrisoned(view, hero);
    let listed = kingdom(view).into_iter().find(|(h, _)| h.id == hero);
    let listed = listed.or_else(|| garrisoned.as_ref().map(|(h, info)| (h, *info)));
    let (map_hero, info) = listed.or_else(|| allied(view, hero))?;
    quick_of(sources, view, (map_hero, info), large).map(|quick| match &info.quick {
        Some(told) => told_quick(sources, quick, told),
        None => quick,
    })
}

/// The ally's hero `hero` on the map in `view`, a town's visitor, as its bars show it (E24 M7 T9,
/// §7.93): laid into the view with its own part by the town screen's answer
/// ([`crate::town::played::with_allies`], TWN-VEW-009); none for a hero of the viewer's or an
/// ally's no answer tells.
fn allied(view: &GameObservation, hero: u16) -> Option<(&MapHero, &HeroInfo)> {
    let told = |h: &&MapHero| h.id == hero && h.owner != view.adventure.viewer && h.own.is_some();
    let map_hero = view.adventure.heroes.iter().find(told)?;
    Some((map_hero, view.heroes.iter().find(|x| x.id == hero)?))
}

/// The garrison hero `hero` in `view` as a hero on the map (E24 M7 T8, R3-1: the town screen's
/// upper portrait's hero screen and quick view; off the map, `Adventure::garrison_heroes`, in no
/// list of heroes, GAM-HER-003): its own army, points and marks, its town's owner its (the
/// viewer; since E24 M7 T9 an ally's laid in for its town's visit, [`allied`]'s) and anchor for
/// the tile it has not (unused by the screen); none for a hero not in the view's garrisons or
/// whose info the view lacks.
fn garrisoned(view: &GameObservation, hero: u16) -> Option<(MapHero, &HeroInfo)> {
    let held = (view.adventure.garrison_heroes.iter()).find(|g| g.id == hero);
    let info = view.heroes.iter().find(|x| x.id == hero);
    let (held, info) = held.zip(info)?;
    let town = view.towns.iter().find(|t| t.town == held.town);
    let owner = town.and_then(|t| t.owner);
    let map_hero = MapHero {
        id: hero,
        owner: owner.unwrap_or(view.adventure.viewer),
        pos: town.map(|t| t.anchor).unwrap_or(Pos {
            x: 0,
            y: 0,
            level: 0,
        }),
        boat: None,
        facing: 2,
        own: Some(held.own.clone()),
    };
    Some((map_hero, info))
}

/// The id of the viewer's hero at `place` in the kingdom's list of `view` (E24 M6 T3c1b: the hero
/// list's row a hosted hero screen is asked by, `crate::reach::HeroAsked`), none past the list.
#[must_use]
pub fn listed(view: &GameObservation, place: usize) -> Option<u16> {
    kingdom(view).get(place).map(|(h, _)| h.id)
}

/// The id of the viewer's hero of the record's index `index`, its type, in the kingdom's list of
/// `view` (E24 M8 T9, R4-6: `crate::reach::HeroAsked::id`), none where it holds none.
#[must_use]
pub fn of_type(view: &GameObservation, index: u8) -> Option<u16> {
    let heroes = kingdom(view);
    let hero = (heroes.iter()).find(|(_, info)| info.hero_type == u16::from(index));
    hero.map(|(h, _)| h.id)
}

/// The viewer's heroes on the map in the kingdom list's order (the view's `hero_list`, a hero it
/// lacks after, then by type and place, as `engine::panels`' list).
fn kingdom(view: &GameObservation) -> Vec<(&MapHero, &HeroInfo)> {
    let viewer = view.adventure.viewer;
    let listed = |id: u16| {
        view.hero_list
            .iter()
            .position(|&h| h == id)
            .unwrap_or(usize::MAX)
    };
    let mut heroes: Vec<(usize, &MapHero, &HeroInfo)> = view
        .adventure
        .heroes
        .iter()
        .enumerate()
        .filter(|(_, h)| h.owner == viewer)
        .filter_map(|(i, h)| Some((i, h, view.heroes.iter().find(|x| x.id == h.id)?)))
        .collect();
    heroes.sort_by_key(|&(i, h, info)| (listed(h.id), info.hero_type, i));
    heroes.into_iter().map(|(_, h, info)| (h, info)).collect()
}

/// What the screen shows of own hero `hero` on the map in `view`: its details, facts and army,
/// its look, its class and slots by the rules, its names by the catalogue, its portraits by
/// `portraits`; `visiting` the hero stands on a town's entrance as its visitor (the map's art
/// tells it: the host's). Since E24 M7 T8 (R3-1) an own garrison hero's too ([`garrisoned`]: the
/// town screen's upper portrait), in no place of the list ([`Screen::place`]); since E24 M7 T9 an
/// ally's garrison hero's at its town's visit (`hero_screen_show` 0x4E1800 tests no owner; the
/// replay's while the engine's map holds it, [`allied`]), its crest its owner's. None for any other
/// hero, one without details or facts, or with a portrait, creature or slot the tables or rules
/// lack.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: u16,
    (layout, portraits, visiting): (&HeroLayout, Portraits<'_>, bool),
) -> Option<Screen> {
    let heroes = kingdom(view);
    let garrisoned = garrisoned(view, hero);
    let listed =
        (heroes.iter().position(|(h, _)| h.id == hero)).map(|place| (heroes[place], Some(place)));
    let held = || garrisoned.as_ref().map(|(h, info)| ((h, *info), None));
    let theirs = || allied(view, hero).map(|told| (told, None));
    let ((map_hero, info), place) = listed.or_else(held).or_else(theirs)?;
    let own = map_hero.own.as_ref()?;
    let whose = Whose {
        hero: (map_hero, info),
        army: &own.army,
        own: Some(own),
        kingdom: &heroes,
        place,
    };
    screen(sources, view, whose, (layout, portraits, visiting))
}

/// What the screen shows of hero `hero` of an ally met at the viewer's open meeting in `view`
/// (E24 M6 T4b3b, design §6.19: the exchange screen's other hero, GAM-TEM-003; its details, army
/// and facts the view gives the visitor's owner while the meeting is open, `HeroInfo::details`,
/// `army` and `facts`), as [`of`] shows an own hero's but for what the viewer has not of it: no
/// kingdom's list nor quick views (its owner's), the formation loose and the tactics flag off
/// (the exchange screen shows neither), Dismiss off. None for a hero of the viewer's or not on the
/// map, or one whose details, facts or army the view lacks (no meeting with it open), or as [`of`].
#[must_use]
pub fn met(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: u16,
    (layout, portraits): (&HeroLayout, Portraits<'_>),
) -> Option<Screen> {
    let map_hero = view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == hero && h.owner != view.adventure.viewer);
    let info = view.heroes.iter().find(|x| x.id == hero);
    // An ally's army by slot, in its quick view since protocol v146 (E12 T32, GAM-TEM-004).
    let army = (info.and_then(|info| info.quick.as_ref())).and_then(|quick| quick.army.as_deref());
    let ((map_hero, info), army) = map_hero.zip(info).zip(army)?;
    let whose = Whose {
        hero: (map_hero, info),
        army,
        own: None,
        kingdom: &[],
        place: None,
    };
    screen(sources, view, whose, (layout, portraits, false))
}

/// Whose hero a screen shows ([`of`], [`met`]): the hero on the map and its info, its army, its
/// own view (the viewer's hero's: its formation and tactics flag; none for an ally's), the
/// viewer's kingdom's heroes listed and the hero's place among them (none for an ally's).
struct Whose<'v> {
    hero: (&'v MapHero, &'v HeroInfo),
    army: &'v [ArmyStack],
    own: Option<&'v OwnMapHero>,
    kingdom: &'v [(&'v MapHero, &'v HeroInfo)],
    place: Option<usize>,
}

/// The screen of `whose` hero in `view` ([`of`], [`met`]).
fn screen(
    sources: &Sources<'_>,
    view: &GameObservation,
    whose: Whose<'_>,
    (layout, portraits, visiting): (&HeroLayout, Portraits<'_>, bool),
) -> Option<Screen> {
    let texts = sources.catalogue;
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let Whose {
        hero: (map_hero, info),
        army: stacks,
        own,
        kingdom: heroes,
        place,
    } = whose;
    let hero = map_hero.id;
    let details = info.details.as_ref()?;
    let facts = info.facts.as_ref()?;
    let core = sources.rules.core();
    let hero_type = info.hero_type;
    let look = view.hero_looks.of(info.id, hero_type);
    let face = |id: u16, ty: u16| {
        view.hero_looks
            .of(id, ty)
            .portrait
            .map_or(usize::from(ty), usize::from)
    };
    let list = heroes
        .iter()
        .take(LISTED)
        .map(|(h, i)| portraits.small.get(face(h.id, i.hero_type)).cloned())
        .collect::<Option<Vec<String>>>()?;

    let class = core.hero_type(Handle::from_raw(hero_type))?.class.index();
    let type_name = named(format!("hero.{hero_type}"));
    let name = look.name.unwrap_or_else(|| type_name.clone());
    // The type's biography when the name is the type's, a byte compare (0x4DD6D8).
    let biography = (name == type_name).then_some(hero_type);
    let class = named(format!("hero-class.{class}"));
    let level = texts.text(
        LEVEL,
        &Args::new()
            .number("level", i64::from(details.level))
            .text("class", &class),
    );
    let skills = details
        .skills
        .iter()
        .take(SKILL_PLACES)
        .map(|s| Skill {
            skill: s.skill,
            mastery: s.level,
            frame: 3 * u32::from(s.skill) + u32::from(s.level) + 2,
            level: named(format!("skill-level.{}", s.level.saturating_sub(1))),
            name: named(format!("secondary-skill.{}", s.skill)),
        })
        .collect();
    let mut army = [None; SLOTS];
    let mut names: [Option<String>; SLOTS] = Default::default();
    let mut plurals: [Option<String>; SLOTS] = Default::default();
    for s in stacks {
        let key = sources
            .manifest
            .keys
            .creatures
            .get(usize::from(s.creature))?;
        let number = sources.tables.creatures.get(key)?.original;
        *army.get_mut(usize::from(s.slot))? = Some((number, s.count));
        names[usize::from(s.slot)] =
            Some(texts.text(&format!("creature.{number}"), &Args::new().count(1)));
        plurals[usize::from(s.slot)] = Some(creature::plural(texts, number));
    }
    let (worn, artifacts, scrolls) = worn(sources, details, (&layout.positions, layout.lock))?;
    let mut positions = [u16::MAX; POSITIONS];
    let engine = engine_positions(sources, &layout.positions).unwrap_or_default();
    for (p, &e) in positions.iter_mut().zip(&engine) {
        *p = u16::try_from(e).unwrap_or(u16::MAX);
    }
    let tactics_skill = core.skill_by_key("base:tactics");
    let knows_tactics = details
        .skills
        .iter()
        .any(|s| tactics_skill.is_some_and(|t| t.raw() == s.skill));
    let critical = matches!(
        view.conditions.loss,
        Loss::Hero { hero_type: Some(t) } if t == hero_type
    );
    let towns = view
        .towns
        .iter()
        .any(|t| t.owner == Some(view.adventure.viewer));
    let alone = !towns && heroes.len() == 1;
    let colour = view
        .players
        .get(usize::from(map_hero.owner))
        .map(|p| p.colour)?;
    let next_level = core.hero_params().map_or(0, |params| {
        h3_heroes::experience_for(params, details.level.saturating_add(1))
    });
    Some(Screen {
        hero,
        owner: colour,
        name,
        class,
        level,
        portrait: portraits.large.get(face(info.id, hero_type))?.clone(),
        list,
        place,
        primary: shown_primary(facts.primary),
        morale: facts.morale.clamp(-3, 3),
        luck: facts.luck.clamp(-3, 3),
        morale_list: hero_list(sources, &facts.morale_luck, Kind::Morale),
        luck_list: hero_list(sources, &facts.morale_luck, Kind::Luck),
        specialty: u32::from(hero_type),
        specialty_name: named(format!("hero-specialty.{hero_type}")),
        experience: details.experience,
        level_number: details.level,
        next_level,
        mana: [details.mana, facts.mana_max],
        skills,
        army,
        names,
        plurals,
        worn,
        asks: asks(sources, &artifacts),
        artifacts,
        scrolls,
        backpack: details
            .backpack
            .iter()
            .take(PLACES)
            .map(|a| u32::from(a.artifact))
            .collect(),
        backpack_scrolls: details
            .backpack
            .iter()
            .take(PLACES)
            .map(|a| scroll(sources.rules.core(), Some(*a)))
            .collect(),
        more: details.backpack.len() > PLACES,
        tight: own.is_some_and(|own| own.formation == Formation::Tight),
        knows_tactics,
        tactics: own.is_some_and(|own| own.tactics),
        dismiss: own.is_some() && !(critical || visiting || alone),
        biography,
        map_biography: None,
        // Last: the shown hero's own portrait is refused first.
        quick: heroes
            .iter()
            .take(LISTED)
            .map(|&listed| quick_of(sources, view, listed, portraits.large))
            .collect::<Option<Vec<Quick>>>()?,
        heroes: heroes.iter().take(LISTED).map(|(h, _)| h.id).collect(),
        positions,
        carried: details.backpack.len(),
        lit: [false; POSITIONS],
        lifts: [None; POSITIONS],
        refusal: None,
        dropped: [None; POSITIONS],
        waiting: false,
    })
}

/// The crest's frame of a hero of no player's (`hero_screen_refresh` 0x4E1A50: the owner's colour,
/// 8 for none): a tavern hero's.
pub const NO_OWNER: u8 = 8;

/// What the held view-only screen shows of the viewer's tavern hero in `slot` of `view` with its
/// `facts` (E24 M6 T6c1b, design-m6 §6.34: `tavern_dialog_proc` 0x5D7D7D, `hero_screen_show` with
/// its held flag while `hero_screen_view_only` is set): as [`of`] shows an own hero's but for what
/// a tavern hero is (TWN-TAV-002, the view's `tavern`): no kingdom's list nor quick views, the crest
/// of no player's, Dismiss off, its own formation and tactics flag; its worn artifacts by position
/// and the backpack's first places the view gives, the backpack's length its `carried`. None for
/// an empty slot, or as [`of`].
#[must_use]
pub fn tavern(
    sources: &Sources<'_>,
    view: &GameObservation,
    (slot, facts): (usize, HeroFacts),
    (layout, portraits): (&HeroLayout, Portraits<'_>),
) -> Option<Screen> {
    let offer = view.tavern.get(slot)?.as_ref()?;
    let head = &offer.hero;
    let positions = h3_heroes::positions(sources.rules.core()).len();
    let mut worn = alloc::vec![None; positions];
    let mut backpack = Vec::new();
    for (place, artifact) in &offer.artifacts {
        match *place {
            ArtifactPlace::Worn { position } => {
                *worn.get_mut(usize::from(position))? = Some(*artifact);
            }
            ArtifactPlace::Backpack { .. } => backpack.push(*artifact),
        }
    }
    let info = HeroInfo {
        id: head.id,
        hero_type: head.hero_type,
        details: Some(HeroDetails {
            hero_type: head.hero_type,
            level: head.level,
            experience: head.experience,
            offered: OfferLevels {
                wisdom: 0,
                school: 0,
            },
            primary: head.primary,
            skills: offer.skills.clone(),
            worn,
            backpack,
            spells: Vec::new(),
            mana: head.mana,
        }),
        quick: None,
        facts: Some(facts),
    };
    let map_hero = MapHero {
        id: head.id,
        owner: view.adventure.viewer,
        pos: Pos {
            x: 0,
            y: 0,
            level: 0,
        },
        boat: None,
        facing: 2,
        own: None,
    };
    let whose = Whose {
        hero: (&map_hero, &info),
        army: &offer.army,
        own: None,
        kingdom: &[],
        place: None,
    };
    let mut screen = screen(sources, view, whose, (layout, portraits, false))?;
    screen.owner = NO_OWNER;
    screen.tight = head.formation == Formation::Tight;
    screen.tactics = head.tactics;
    screen.more = usize::from(head.carried) > PLACES;
    screen.carried = usize::from(head.carried);
    Some(screen)
}

/// The screen laid out as the executable builds it (`sub_4DE710`) and the refresh fills it, its
/// background in the colours of `player` (the viewing player's); `sod` the map's: before SoD the
/// other background and no fifth misc position (items 20 and 39).
#[must_use]
pub fn layout(
    layout: &HeroLayout,
    screen: &Screen,
    (player, sod): (u8, bool),
    texts: &Catalogue,
) -> MessageBox {
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour, align): Style<'_>| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align,
            hint: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        })
    };
    let def = |id: u16, def: &str, at: [i32; 2], size: [i32; 2], frame: u32| {
        Item::Def(Def {
            id,
            def: Some(String::from(def)),
            at,
            size,
            frame,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
        })
    };
    let button = |id: u16, def: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size,
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let n = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let small = (layout.font.as_str(), 1, 0);
    let positions = if sod { POSITIONS } else { POSITIONS - 1 };
    let mut items = Vec::new();
    let background = if sod {
        &layout.picture
    } else {
        &layout.picture_before
    };
    items.push(picture(BACKGROUND, background, [0, 0], SIZE));
    items.push(label(NAME, [82, 30], [220, 40], (&layout.name_font, 7, 1)));
    items.push(label(
        LEVEL_LINE,
        [82, 57],
        [220, 30],
        (&layout.level_font, 1, 1),
    ));
    items.push(picture(PORTRAIT, "", [19, 19], [58, 64]));
    for k in 0..4 {
        items.push(label(
            LABELS + i(k),
            [20 + 70 * n(k), 91],
            [66, 18],
            (&layout.font, 7, 1),
        ));
    }
    items.push(label(LABELS + 4, [68, 184], [90, 18], small));
    items.push(label(LABELS + 5, [68, 232], [90, 18], small));
    items.push(label(LABELS + 6, [211, 232], [90, 18], small));
    items.push(label(LABELS + 7, [371, 431], [66, 40], small));
    items.push(label(LABELS + 8, [511, 431], [66, 40], small));
    for k in 0..4 {
        items.push(label(
            PRIMARY + i(k),
            [31 + 70 * n(k), 158],
            [44, 18],
            (&layout.font, 1, 1),
        ));
    }
    let slot_at = |s: usize| [15 + 66 * n(s), 485];
    for s in 0..SLOTS {
        items.push(def(ARMY + i(s), &layout.slots, slot_at(s), [58, 64], 0));
    }
    for s in 0..SLOTS {
        items.push(label(
            COUNTS + i(s),
            [15 + 66 * n(s), 534],
            [58, 18],
            (&layout.count_font, 1, 2),
        ));
    }
    for (k, &frame) in layout.primary_frames.iter().enumerate() {
        items.push(def(
            PRIMARY_ICONS + i(k),
            &layout.skills,
            [32 + 70 * n(k), 111],
            [42, 42],
            frame,
        ));
    }
    for s in 0..SLOTS {
        items.push(def(FRAMES + i(s), &layout.slots, slot_at(s), [58, 64], 1));
    }
    let column = |k: usize| 143 * n(k % 2);
    for k in 0..SKILL_PLACES {
        items.push(def(
            SKILLS + i(k),
            &layout.secondary,
            [18 + column(k), 276 + 48 * n(k / 2)],
            [44, 44],
            0,
        ));
    }
    // The lower lines' rows (0x4DF80D: 347, not 348).
    for (k, y) in [300, 300, 347, 347, 395, 395, 443, 443]
        .into_iter()
        .enumerate()
    {
        items.push(label(
            SKILL_NAMES + i(k),
            [68 + column(k), y],
            [90, 18],
            small,
        ));
    }
    for k in 0..SKILL_PLACES {
        items.push(label(
            SKILL_LEVELS + i(k),
            [68 + column(k), 280 + 48 * n(k / 2)],
            [90, 18],
            small,
        ));
    }
    for base in [UNDER, WORN] {
        for (p, &at) in POSITION_AT.iter().enumerate().take(positions) {
            items.push(def(base + i(p), &layout.artifacts, at, [44, 44], 0));
        }
    }
    for k in 0..PLACES {
        items.push(def(
            BACKPACK + i(k),
            &layout.artifacts,
            [338 + 46 * n(k), 357],
            [44, 44],
            0,
        ));
    }
    items.push(def(MORALE, &layout.morale, [182, 184], [44, 44], 0));
    items.push(def(LUCK, &layout.luck, [240, 184], [44, 44], 0));
    items.push(def(
        SPECIALTY_ICON,
        &layout.specialty,
        [18, 180],
        [44, 44],
        0,
    ));
    items.push(def(
        EXPERIENCE_ICON,
        &layout.skills,
        [19, 229],
        [42, 42],
        layout.experience_frame,
    ));
    items.push(def(
        MANA_ICON,
        &layout.skills,
        [162, 229],
        [42, 42],
        layout.mana_frame,
    ));
    items.push(def(CREST, &layout.crest, [605, 7], [58, 64], 0));
    let list = items.len();
    for k in 0..LISTED {
        items.push(picture(LIST + i(k), "", [611, 87 + 54 * n(k)], [48, 32]));
    }
    // The frame's row the shown hero's (0x200/0x35 with y 87 + 54 × its place). Of a hero the list
    // does not hold (a garrison's) the frame, hidden, takes no mouse (0x4E1BC5 removes its states 2
    // and 4): under the list, whose first row it would cover.
    let frame = picture(
        LIST_FRAME,
        &layout.list_frame,
        [611, 87 + 54 * n(screen.place.unwrap_or_default())],
        [48, 32],
    );
    let at = if screen.place.is_some() {
        items.len()
    } else {
        list
    };
    items.insert(at, frame);
    items.push(picture(STATUS_BACK, &layout.status, [8, 559], [656, 19]));
    items.push(label(STATUS, [8, 559], [656, 19], (&layout.font, 1, 1)));
    items.push(label(SPECIALTY, [68, 204], [90, 18], small));
    items.push(label(EXPERIENCE, [68, 252], [90, 18], small));
    items.push(label(MANA_TEXT, [211, 252], [90, 18], small));
    items.push(button(SPLIT, &layout.split, [539, 519], [54, 32]));
    items.push(button(QUESTS, &layout.quests, [315, 430], [52, 36]));
    items.push(button(DISMISS, &layout.dismiss, [454, 430], [52, 36]));
    items.push(button(EXIT, &layout.exit, [610, 516], [52, 36]));
    items.push(button(LEFT, &layout.left, [314, 356], [22, 46]));
    items.push(button(RIGHT, &layout.right, [567, 356], [22, 46]));
    items.push(button(LOOSE, &layout.loose, [481, 483], [54, 32]));
    items.push(button(TIGHT, &layout.tight, [481, 519], [54, 32]));
    items.push(button(TACTICS, &layout.tactics, [539, 483], [54, 32]));
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: Some(SIZE),
            items,
        },
        shown: shown(layout, screen, (player, positions), texts),
    }
}

/// What the refresh gives the items of `screen` (`hero_screen_refresh` 0x4E1A50 and
/// `hero_screen_redraw_stats` 0x4E16D0) on a screen of `positions` worn positions.
fn shown(
    layout: &HeroLayout,
    screen: &Screen,
    (player, positions): (u8, usize),
    texts: &Catalogue,
) -> Shown {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let number = |n: i64| texts.text(NUMBER, &Args::new().number("number", n));
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(NAME, screen.name.clone());
    shown.texts.insert(LEVEL_LINE, screen.level.clone());
    for k in 0..9 {
        let label = texts
            .known(&format!("hero-screen.{k}"), &Args::new())
            .unwrap_or_default();
        shown.texts.insert(LABELS + i(k), label);
    }
    // The list: the kingdom's heroes, the frame over the shown one's.
    for (k, portrait) in screen.list.iter().enumerate() {
        shown.pictures.insert(LIST + i(k), portrait.clone());
    }
    for k in screen.list.len()..LISTED {
        shown.states.insert(LIST + i(k), hidden);
    }
    if screen.place.is_none() {
        shown.states.insert(LIST_FRAME, hidden);
    }
    for s in 0..SLOTS {
        shown.states.insert(FRAMES + i(s), hidden);
    }
    shown.states.entry(DISMISS).or_default().disabled = !screen.dismiss;
    shown.pictures.insert(PORTRAIT, screen.portrait.clone());
    for (k, &value) in screen.primary.iter().enumerate() {
        shown.texts.insert(PRIMARY + i(k), number(i64::from(value)));
    }
    shown
        .frames
        .insert(LUCK, u32::try_from(i32::from(screen.luck) + 3).unwrap_or(0));
    shown.frames.insert(
        MORALE,
        u32::try_from(i32::from(screen.morale) + 3).unwrap_or(0),
    );
    shown.frames.insert(SPECIALTY_ICON, screen.specialty);
    shown.texts.insert(SPECIALTY, screen.specialty_name.clone());
    shown
        .texts
        .insert(EXPERIENCE, number(i64::from(screen.experience)));
    let selected = |on: bool| State {
        selected: on,
        ..State::default()
    };
    shown.states.insert(TIGHT, selected(screen.tight));
    shown.states.insert(LOOSE, selected(!screen.tight));
    shown.states.insert(
        TACTICS,
        State {
            disabled: !screen.knows_tactics,
            selected: screen.knows_tactics && screen.tactics,
            ..State::default()
        },
    );
    let [mana, most] = screen.mana;
    shown.texts.insert(
        MANA_TEXT,
        texts.text(
            MANA,
            &Args::new()
                .number("mana", i64::from(mana))
                .number("most", i64::from(most)),
        ),
    );
    shown.frames.insert(CREST, u32::from(screen.owner));
    for (s, stack) in screen.army.iter().enumerate() {
        match *stack {
            Some((creature, count)) => {
                shown
                    .frames
                    .insert(ARMY + i(s), u32::from(creature) + layout.creature_frame);
                shown.texts.insert(COUNTS + i(s), number(i64::from(count)));
            }
            None => {
                shown.states.insert(ARMY + i(s), hidden);
                shown.states.insert(COUNTS + i(s), hidden);
            }
        }
    }
    for k in 0..SKILL_PLACES {
        match screen.skills.get(k) {
            Some(skill) => {
                shown.frames.insert(SKILLS + i(k), skill.frame);
                shown.texts.insert(SKILL_NAMES + i(k), skill.name.clone());
                shown.texts.insert(SKILL_LEVELS + i(k), skill.level.clone());
            }
            None => {
                for base in [SKILLS, SKILL_NAMES, SKILL_LEVELS] {
                    shown.states.insert(base + i(k), hidden);
                }
            }
        }
    }
    worn_shown(&mut shown, screen, (WORN, UNDER), positions);
    for k in 0..PLACES {
        match screen.backpack.get(k) {
            Some(&artifact) => {
                shown.frames.insert(BACKPACK + i(k), artifact);
            }
            None => {
                shown.states.insert(BACKPACK + i(k), hidden);
            }
        }
    }
    for arrow in [LEFT, RIGHT] {
        shown.states.entry(arrow).or_default().disabled = !screen.more;
    }
    shown.states.entry(SPLIT).or_default().disabled = true;
    if screen.waiting {
        // Another player's turn (0x4E2107 to 0x4E2203: each by its enable, vtable +0x24 with 0,
        // which sets the state 0x20; Exit enabled): the army's slots, Split, Dismiss, Loose, Tight
        // and Tactics; the backpack's arrows too (MCL-Q103 (a)).
        let off = (0..SLOTS).map(|s| FRAMES + i(s));
        for id in off.chain([DISMISS, LOOSE, TIGHT, TACTICS, LEFT, RIGHT]) {
            shown.states.entry(id).or_default().disabled = true;
        }
    }
    shown.texts.insert(STATUS, String::new());
    shown
}

/// The specialty's label (107).
const SPECIALTY_LABEL: u16 = LABELS + 4;
/// The experience's label (108).
const EXPERIENCE_LABEL: u16 = LABELS + 5;
/// The spell points' label (109).
const MANA_LABEL: u16 = LABELS + 6;
/// The last army slot's frame (74).
const LAST_FRAME: u16 = FRAMES + 6;

/// Morale's or luck's context by the sign of its shown value.
const fn sign(value: i8) -> &'static str {
    match value {
        1.. => "good",
        0 => "neutral",
        _ => "bad",
    }
}

/// The status line's text over item `id` of `screen` (`hero_screen_hover` 0x4DB660; design
/// §6.7), none over no item: a worn position's or a backpack place's artifact ("View %s Info",
/// the Spell Book's "View Spells", an empty or locked one's "Empty"), the portrait's name and
/// class, a primary skill's picture, an army slot's "Select %s" with the creature's singular
/// name (nothing selected: [`hint_selected`] writes the moves' texts) or "Empty", a secondary
/// skill's three items' level and name (a place past the hero's skills nothing), the specialty's,
/// the experience's and the spell points' label, picture and text, morale's and luck's by the
/// sign of the value shown, the buttons' (Tactics by its flag), Exit's; any other item nothing.
#[must_use]
pub fn hint(screen: &Screen, id: Option<u16>, texts: &Catalogue) -> String {
    hint_selected(screen, id, None, texts)
}

/// An artifact place's text (`artifact_hint_text` 0x4DB350): "Empty" without one, "View Spells"
/// over the Spell Book, else "View %s Info" with its name.
pub(crate) fn artifact_hint(texts: &Catalogue, artifact: Option<u32>) -> String {
    match artifact {
        None => texts.text(HINT_EMPTY, &Args::new()),
        Some(0) => texts.text(HINT_SPELLS, &Args::new()),
        Some(n) => {
            let name = (texts.known(&format!("artifact.{n}"), &Args::new())).unwrap_or_default();
            texts.text(HINT_ARTIFACT, &Args::new().text("artifact", &name))
        }
    }
}

/// [`hint`] with the stack at slot `selected.0` selected, the split mode `selected.1` (E24 M6
/// T3c1, `hero_screen_hover` 0x4DB775): over another slot an empty one's "Split %s" in the split
/// mode, else "Move %s", the same creature's "Combine %s", each with the selected's plural;
/// another creature's "Exchange %s with %s" with the selected's singular, then the target's; over
/// the selected slot itself its "Select %s" as with nothing selected.
#[must_use]
pub fn hint_selected(
    screen: &Screen,
    id: Option<u16>,
    selected: Option<(u8, bool)>,
    texts: &Catalogue,
) -> String {
    let plain = |key: &str| texts.text(key, &Args::new());
    let context = |key: &str, context: &str| texts.text(key, &Args::new().context(context));
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let artifact = |artifact: Option<u32>| artifact_hint(texts, artifact);
    let hero = || {
        Args::new()
            .text("hero", &screen.name)
            .text("class", &screen.class)
    };
    let Some(id) = id else {
        return String::new();
    };
    let at = |first: u16| usize::from(id - first);
    match id {
        WORN..UNDER => artifact(screen.artifacts.get(at(WORN)).copied().flatten()),
        BACKPACK..PORTRAIT => artifact(screen.backpack.get(at(BACKPACK)).copied()),
        PORTRAIT => texts.text(HINT_PORTRAIT, &hero()),
        PRIMARY_ICONS..ARMY => texts.text(
            HINT_PRIMARY,
            &Args::new().text(
                "skill",
                &named(format!("primary-skill.{}", at(PRIMARY_ICONS))),
            ),
        ),
        FRAMES..=LAST_FRAME => {
            let target = at(FRAMES);
            let name = |slot: usize| {
                screen
                    .names
                    .get(slot)
                    .cloned()
                    .flatten()
                    .unwrap_or_default()
            };
            let source = selected.map(|(s, split)| (usize::from(s), split));
            match source.filter(|&(s, _)| s != target) {
                None => match screen.army.get(target).copied().flatten() {
                    Some(_) => {
                        texts.text(HINT_SELECT, &Args::new().text("creature", &name(target)))
                    }
                    None => plain(HINT_EMPTY),
                },
                Some((s, split)) => {
                    let creature = |slot: usize| screen.army.get(slot).copied().flatten();
                    let plural = screen.plurals.get(s).cloned().flatten().unwrap_or_default();
                    let of = |key: &str| texts.text(key, &Args::new().text("creature", &plural));
                    match creature(target) {
                        None if split => of(HINT_SPLIT),
                        None => of(HINT_MOVE),
                        Some((c, _)) if creature(s).is_some_and(|(d, _)| d == c) => {
                            of(HINT_COMBINE)
                        }
                        Some(_) => texts.text(
                            HINT_EXCHANGE,
                            &Args::new()
                                .text("creature", &name(s))
                                .text("other", &name(target)),
                        ),
                    }
                }
            }
        }
        SKILLS..LABELS => {
            let place = at(SKILLS) % SKILL_PLACES;
            screen.skills.get(place).map_or_else(String::new, |skill| {
                texts.text(
                    HINT_SKILL,
                    &Args::new()
                        .text("level", &skill.level)
                        .text("skill", &skill.name),
                )
            })
        }
        SPECIALTY_LABEL | SPECIALTY_ICON | SPECIALTY => plain(HINT_SPECIALTY),
        EXPERIENCE_LABEL | EXPERIENCE | EXPERIENCE_ICON => plain(HINT_EXPERIENCE),
        MANA_LABEL | MANA_TEXT | MANA_ICON => plain(HINT_MANA),
        MORALE => context(HINT_MORALE, sign(screen.morale)),
        LUCK => context(HINT_LUCK, sign(screen.luck)),
        LOOSE => context(HINT_FORMATION, "loose"),
        TIGHT => context(HINT_FORMATION, "tight"),
        TACTICS => context(HINT_TACTICS, if screen.tactics { "on" } else { "off" }),
        SPLIT => texts.text(HINT_SPLIT, &Args::new().text("creature", &plain(CREATURES))),
        QUESTS => plain(HINT_QUESTS),
        DISMISS => texts.text(HINT_DISMISS, &hero()),
        EXIT => plain(HINT_EXIT),
        _ => String::new(),
    }
}

/// The pictures of a press's box (`message_box_picture` 0x4F4EB0's types, [`crate::finds::picture`]): a
/// primary skill's (31 + the skill, `pskill.def`), a secondary skill's (20, `secsk82.def`), luck's
/// (11 good, 12 neutral, 13 bad: `ilck82.def`) and morale's (14 to 16: `imrl82.def`).
const PICTURE_PRIMARY: u32 = 31;
const PICTURE_SECONDARY: u32 = 20;
/// An artifact's picture (`message_box_picture`'s type 8, the subtype the artifact).
const PICTURE_ARTIFACT: u32 = 8;
/// A spell's picture (type 9, the subtype the spell).
const PICTURE_SPELL: u32 = 9;
const PICTURE_LUCK: u32 = 11;
const PICTURE_MORALE: u32 = 14;
/// A primary skill's picture's subtype's high word: its caption the value and the skill's name
/// (`count_name_format`, 0x4DD62C: the value | 0x10000).
const PRIMARY_COUNTED: i32 = 0x1_0000;

/// A morale or luck picture's type past the good one by the sign of `value` (0x4F32E8 to
/// 0x4F33B9: good, neutral, bad).
const fn by_sign(first: u32, value: i8) -> u32 {
    match value {
        1.. => first,
        0 => first + 1,
        _ => first + 2,
    }
}

/// A box a press on the screen shows (E24 M6 T3b2b1, design §6.8): its text, its picture's type
/// and subtype (`message_box_picture` 0x4F4EB0's, [`crate::finds::picture`]) and its top ([`BOX_TOP`];
/// none: centred on the screen), centred across. The left button's is an OK box (style 1), the
/// right button's the same held (style 4); since T3b2b2 a question a yes/no box (style 2) by either
/// (design §6.9: a combination's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The text.
    pub text: String,
    /// The picture under it, by type and subtype; none without one.
    pub picture: Option<(u32, i32)>,
    /// The box's top; none: centred on the screen.
    pub top: Option<i32>,
    /// A question: a yes/no box whatever the button.
    pub asks: bool,
}

impl Told {
    /// A box of `text` alone, centred on the screen.
    #[must_use]
    pub const fn plain(text: String) -> Self {
        Self {
            text,
            picture: None,
            top: None,
            asks: false,
        }
    }
}

/// What a press on the screen shows over it ([`pressed`], design §6.8, §6.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// A box.
    Told(Told),
    /// The army's stack at this slot in its creature dialog, held at the hero screen's place
    /// (`crate::creature::HERO_SCREEN`; `creature_dialog` 0x4C6C50 from 0x4DDA3F), no buttons.
    Creature(u8),
    /// The listed hero at this place in its quick view, held at [`QUICK_AT`] ([`quick_view`]).
    Quick(usize),
}

/// The box a press on item `id` of `screen` shows (`hero_screen_proc` 0x4DD2D0's presses, the
/// left button's 0x200/12 and the right button's 0x200/14 alike, design §6.8), none for an item
/// without one: a primary skill's picture its description (ARRAYTXT 2 to 5) with its picture
/// captioned by the value shown and the skill's name, at [`BOX_TOP`]; the specialty's label,
/// picture and name its description (HeroSpec's third column); the experience's its level, the
/// next level's experience and the experience (GENRLTXT 3); the spell points' the hero's name,
/// its points and their most (GENRLTXT 206); morale's and luck's the hero's own boxes (the header
/// by the sign of the value shown, the hero's list: `h3_ui::stats::describe::hero_morale`,
/// `hero_luck`) with the sign's picture, at [`BOX_TOP`]; a secondary skill's picture, lower or
/// upper line its description at its level (SSTRAITS' columns 1 to 3) with its picture captioned
/// by its level's and its name, a place past the hero's skills none; since T3b2b2 (design §6.9)
/// the portrait's biography (0x4DD660): the map's own when it gives one (E24 L5), else the type's
/// (HeroBios) when the hero's name is its type's, else the hero's name. The presses of one button alone are [`pressed`]'s; with an artifact
/// held ([`Open::press`]) the original shows none.
#[must_use]
pub fn told(screen: &Screen, id: u16, texts: &Catalogue) -> Option<Told> {
    let at = |first: u16| usize::from(id - first);
    let plain = |text: String| Some(Told::plain(text));
    match id {
        PORTRAIT => plain(match (&screen.map_biography, screen.biography) {
            (Some(text), _) => text.clone(),
            (None, None) => screen.name.clone(),
            (None, Some(ty)) => texts
                .known(&format!("hero-biography.{ty}"), &Args::new())
                .unwrap_or_default(),
        }),
        PRIMARY_ICONS..ARMY => {
            let k = id - PRIMARY_ICONS;
            let [attack, defense, power, knowledge] = screen.primary;
            let (context, value) = match k {
                0 => ("attack", attack),
                1 => ("defense", defense),
                2 => ("power", power),
                _ => ("knowledge", knowledge),
            };
            Some(Told {
                text: texts.text(BOX_PRIMARY, &Args::new().context(context)),
                picture: Some((
                    PICTURE_PRIMARY + u32::from(k),
                    i32::from(value) | PRIMARY_COUNTED,
                )),
                top: Some(BOX_TOP),
                asks: false,
            })
        }
        SPECIALTY_LABEL | SPECIALTY_ICON | SPECIALTY => plain(
            texts
                .known(
                    &format!("hero-specialty-text.{}", screen.specialty),
                    &Args::new(),
                )
                .unwrap_or_default(),
        ),
        EXPERIENCE_LABEL | EXPERIENCE | EXPERIENCE_ICON => plain(
            texts.text(
                BOX_EXPERIENCE,
                &Args::new()
                    .number("level", i64::from(screen.level_number))
                    .number("next", i64::from(screen.next_level))
                    .number("experience", i64::from(screen.experience)),
            ),
        ),
        MANA_LABEL | MANA_TEXT | MANA_ICON => plain(
            texts.text(
                BOX_MANA,
                &Args::new()
                    .text("hero", &screen.name)
                    .number("mana", i64::from(screen.mana[0]))
                    .number("most", i64::from(screen.mana[1])),
            ),
        ),
        MORALE => Some(Told {
            text: describe::hero_morale(texts, &screen.morale_list, i32::from(screen.morale)),
            picture: Some((by_sign(PICTURE_MORALE, screen.morale), 0)),
            top: Some(BOX_TOP),
            asks: false,
        }),
        LUCK => Some(Told {
            text: describe::hero_luck(texts, &screen.luck_list, i32::from(screen.luck)),
            picture: Some((by_sign(PICTURE_LUCK, screen.luck), 0)),
            top: Some(BOX_TOP),
            asks: false,
        }),
        SKILLS..LABELS => {
            let skill = screen.skills.get(at(SKILLS) % SKILL_PLACES)?;
            let mastery = match skill.mastery {
                1 => "basic",
                2 => "advanced",
                3 => "expert",
                _ => return None,
            };
            Some(Told {
                text: texts
                    .known(
                        &format!("secondary-skill-text.{}", skill.skill),
                        &Args::new().context(mastery),
                    )
                    .unwrap_or_default(),
                // 3 × the skill + the level + 2, the picture's frame too.
                picture: Some((
                    PICTURE_SECONDARY,
                    3 * i32::from(skill.skill) + i32::from(skill.mastery) + 2,
                )),
                top: None,
                asks: false,
            })
        }
        _ => None,
    }
}

/// What a press of the right button (`right`) or the left on item `id` of `screen` shows over it
/// (`hero_screen_proc` 0x4DD2D0's presses, design §6.8 and §6.9), none for an item without one:
/// - either button: [`told`]'s boxes;
/// - a worn position's artifact: the left button's Catapult GENRLTXT 313 in a box with its picture
///   (the Spell Book's opens the book, any other is picked up: [`Open::press`]); the right button's
///   question in SoD ([`Screen::asks`]: the description, `"\n\n"` and the question in a yes/no box
///   at [`BOX_TOP`], an assembly's with the combination's picture), else [`artifact_box`];
/// - a backpack place's artifact, the right button: [`artifact_box`] (the left picks it up);
/// - an army slot's stack, the right button: its creature dialog held ([`Pressed::Creature`]; the
///   left selects);
/// - a listed hero, the right button: its quick view held ([`Pressed::Quick`]; the left opens its
///   screen); a row past the kingdom's heroes none;
/// - Quest Log, Dismiss, Loose, Tight, Tactics and Split, the right button: the button's text
///   held, whether the button is enabled or not (`def_button_message` 0x4567AD).
#[must_use]
pub fn pressed(screen: &Screen, id: u16, right: bool, texts: &Catalogue) -> Option<Pressed> {
    let at = |first: u16| usize::from(id - first);
    let button = |context: &str| {
        right.then(|| {
            Pressed::Told(Told::plain(
                texts.text(BOX_BUTTON, &Args::new().context(context)),
            ))
        })
    };
    match id {
        WORN..UNDER => {
            let p = at(WORN);
            let artifact = screen.artifacts.get(p).copied().flatten()?;
            if !right {
                return (p == CATAPULT_AT).then(|| {
                    Pressed::Told(Told {
                        picture: Some((PICTURE_ARTIFACT, CATAPULT)),
                        ..Told::plain(texts.text(BOX_CATAPULT, &Args::new()))
                    })
                });
            }
            let spell = screen.scrolls.get(p).copied().flatten();
            let asked = |question: String, picture| {
                let text = artifact_text(texts, artifact, spell);
                Pressed::Told(Told {
                    text: format!("{text}{PARAGRAPH}{question}"),
                    picture,
                    top: Some(BOX_TOP),
                    asks: true,
                })
            };
            Some(match screen.asks.get(p).copied().flatten() {
                Some(Ask::Disassemble) => asked(texts.text(BOX_DISASSEMBLE, &Args::new()), None),
                Some(Ask::Assemble(whole)) => {
                    let Told { text, picture, .. } = assembly(texts, whole);
                    asked(text, picture)
                }
                None => Pressed::Told(artifact_box(texts, artifact, spell)),
            })
        }
        BACKPACK..PORTRAIT => {
            let k = at(BACKPACK);
            let artifact = *screen.backpack.get(k).filter(|_| right)?;
            let spell = screen.backpack_scrolls.get(k).copied().flatten();
            Some(Pressed::Told(artifact_box(texts, artifact, spell)))
        }
        FRAMES..=LAST_FRAME => {
            let slot = at(FRAMES);
            (right && screen.army.get(slot).copied().flatten().is_some())
                .then(|| Pressed::Creature(u8::try_from(slot).unwrap_or(u8::MAX)))
        }
        LIST..LIST_FRAME => {
            let k = at(LIST);
            (right && k < screen.quick.len()).then_some(Pressed::Quick(k))
        }
        QUESTS => button("quests"),
        DISMISS => button("dismiss"),
        LOOSE => button("loose"),
        TIGHT => button("tight"),
        TACTICS => button("tactics"),
        SPLIT => button("split"),
        _ => told(screen, id, texts).map(Pressed::Told),
    }
}

/// The assembly question of combination `whole` after a drop (`combination_prompt_after_equip`
/// 0x4DC100, design §6.13): GENRLTXT 733 with the combination's name and its picture in a yes/no
/// box centred on the screen, without the part's description (the right press's puts it first).
#[must_use]
pub fn assembly(texts: &Catalogue, whole: u32) -> Told {
    let name = texts
        .known(&format!("artifact.{whole}"), &Args::new())
        .unwrap_or_default();
    Told {
        text: texts.text(BOX_ASSEMBLE, &Args::new().text("combination", &name)),
        picture: Some((PICTURE_ARTIFACT, i32::try_from(whole).unwrap_or(-1))),
        top: None,
        asks: true,
    }
}

/// An artifact's description (`artifact_description_text` 0x4DB3E0, design §6.9): ARTRAITS'
/// description of `artifact` as it is (`artifact-text`); a Spell Scroll's with its first `[...]`
/// made its spell `spell`'s name (`spell`'s family; none: empty), a `[` without its `]` dropping
/// the rest.
#[must_use]
pub fn artifact_text(texts: &Catalogue, artifact: u32, spell: Option<u16>) -> String {
    let text = texts
        .known(&format!("artifact-text.{artifact}"), &Args::new())
        .unwrap_or_default();
    if artifact != SCROLL {
        return text;
    }
    let Some((before, rest)) = text.split_once('[') else {
        return text;
    };
    let name = spell
        .and_then(|n| texts.known(&format!("spell.{n}"), &Args::new()))
        .unwrap_or_default();
    let after = rest.split_once(']').map_or("", |(_, after)| after);
    format!("{before}{name}{after}")
}

/// An artifact's box (`artifact_box` 0x4D9A00, design §6.9; the altar's, the meeting's and the
/// market's too): its description ([`artifact_text`]) at [`BOX_TOP`], a Spell Scroll's with its
/// spell's picture, any other artifact none.
#[must_use]
pub fn artifact_box(texts: &Catalogue, artifact: u32, spell: Option<u16>) -> Told {
    let picture = spell
        .filter(|_| artifact == SCROLL)
        .map(|n| (PICTURE_SPELL, i32::from(n)));
    Told {
        picture,
        top: Some(BOX_TOP),
        ..Told::plain(artifact_text(texts, artifact, spell))
    }
}

/// What a listed hero's quick view shows (E24 M6 T3b2b2, design §6.9: `hero_displayed_army`
/// 0x52EAD0 at level 2, the layout's `hero_quick_view`): the status window's hero's parts with its
/// army packed ([`status::hero_quick_view`]) in its owner's colours.
#[must_use]
pub fn quick_view(art: &StatusArt, quick: &Quick, texts: &Catalogue) -> Shown {
    status::hero_quick_view(
        art,
        &quick.status,
        (&quick.portrait, quick.mana, quick.name.clone()),
        (quick.owner, quick.level),
        texts,
    )
}

mod open;
pub use open::{Answer, Child, Done, Held, Kit, Open, Opening, child};
pub(crate) use open::{
    ArmyClick, Asked, army_click, asked_after, described, framed, helped, moves, refused, rotation,
};
