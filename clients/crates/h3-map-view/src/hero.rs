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
//!   the player's one hero with no town (the screen from the town or a tavern, and the view-only
//!   screen, not built here); Quest Log and Exit enabled.
//! - **The kingdom's heroes** at the right (`sub_4E1600`): up to eight small portraits in the hero
//!   list's order, the frame `hpsyyy.pcx` over the shown hero's.
//! - **The status line** (`HeroBar.pcx`) empty at the opening; at a mouse move over another item
//!   than the last ([`Open::moved`], T3b2a: `hero_screen_proc` 0x4DD2D0 with `hero_screen_hover`
//!   0x4DB660) that item's text ([`hint`]), the item the one that takes the mouse: the last
//!   whose area holds it and which is not disabled, a hidden one too (`dialog_item_at`
//!   0x5FF3E0).
//!
//! *Provisional* (the agent's): a hero on the map alone (a town's garrison hero, the town screen's
//! M7, not built); the list the viewer's heroes on the map in the kingdom list's order
//! (`engine::panels`'); an artifact's frame its handle (the packs list the artifacts in the
//! original's order, as the finds' and the asks' names take them).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::ArtifactSlotId;
use h3_kernel::Handle;
use h3_protocol::wire::game::{Formation, GameObservation, HeroDetails, HeroInfo, Loss, MapHero};
use h3_ui::message::MessageBox;
use h3_ui::stats::{HeroList, describe};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Frames, Item, Label, Picture, Shown, State};
use h3_view::account::Kind;
use serde::Deserialize;

use crate::creature::{Sources, hero_list};

/// The catalogue's keys the screen shows beside its families' (`hero-screen`, `hero`,
/// `hero-class`, `hero-specialty`, `secondary-skill`, `skill-level`, `primary-skill`,
/// `artifact`, `creature`).
pub const KEYS: [&str; 25] = [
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

/// Each worn position's corner (0x4DFD24 to 0x4E08D0), the original's order (`ArtSlots.txt`).
const POSITION_AT: [[i32; 2]; POSITIONS] = [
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
    /// The shown hero's place in [`Self::list`].
    pub place: usize,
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
    let core = sources.rules.core();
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

/// The worn positions' frames of `details` in the original's order: an artifact's number, or
/// `lock` where a worn combination locks the position's slot (the slot's locks on its
/// highest-numbered empty positions, `sub_4DAF90`); none for an empty position. Beside them each
/// position's artifact (none for an empty or a locked one).
fn worn(
    sources: &Sources<'_>,
    details: &HeroDetails,
    (positions, lock): (&[(String, u8)], u32),
) -> Option<Worn> {
    let core = sources.rules.core();
    let engine = engine_positions(sources, positions)?;
    let mut shown = [None; POSITIONS];
    let mut kinds = [None; POSITIONS];
    for (p, &e) in engine.iter().enumerate().take(POSITIONS) {
        shown[p] = details
            .worn
            .get(e)
            .copied()
            .flatten()
            .map(|a| u32::from(a.artifact));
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
    Some((shown, artifacts))
}

/// The worn positions' frames and artifacts ([`worn`]).
type Worn = ([Option<u32>; POSITIONS], [Option<u32>; POSITIONS]);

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
/// tells it: the host's). None for a hero not on the map or not the viewer's, without details or
/// facts, or with a portrait, creature or slot the tables or rules lack.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: u16,
    (layout, portraits, visiting): (&HeroLayout, Portraits<'_>, bool),
) -> Option<Screen> {
    let texts = sources.catalogue;
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let heroes = kingdom(view);
    let place = heroes.iter().position(|(h, _)| h.id == hero)?;
    let (map_hero, info) = heroes[place];
    let own = map_hero.own.as_ref()?;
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
    let name = look
        .name
        .unwrap_or_else(|| named(format!("hero.{hero_type}")));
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
    for s in &own.army {
        let key = sources
            .manifest
            .keys
            .creatures
            .get(usize::from(s.creature))?;
        let number = sources.tables.creatures.get(key)?.original;
        *army.get_mut(usize::from(s.slot))? = Some((number, s.count));
        names[usize::from(s.slot)] =
            Some(texts.text(&format!("creature.{number}"), &Args::new().count(1)));
    }
    let (worn, artifacts) = worn(sources, details, (&layout.positions, layout.lock))?;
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
        worn,
        artifacts,
        backpack: details
            .backpack
            .iter()
            .take(PLACES)
            .map(|a| u32::from(a.artifact))
            .collect(),
        more: details.backpack.len() > PLACES,
        tight: own.formation == Formation::Tight,
        knows_tactics,
        tactics: own.tactics,
        dismiss: !(critical || visiting || alone),
    })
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
    for k in 0..LISTED {
        items.push(picture(LIST + i(k), "", [611, 87 + 54 * n(k)], [48, 32]));
    }
    // The frame's row the shown hero's (0x200/0x35 with y 87 + 54 × its place).
    items.push(picture(
        LIST_FRAME,
        &layout.list_frame,
        [611, 87 + 54 * n(screen.place)],
        [48, 32],
    ));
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
    for (p, frame) in screen.worn.iter().enumerate().take(positions) {
        shown.states.insert(UNDER + i(p), hidden);
        match *frame {
            Some(frame) => {
                shown.frames.insert(WORN + i(p), frame);
            }
            None => {
                shown.states.insert(WORN + i(p), hidden);
            }
        }
    }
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
/// name (nothing selected: T3c's selection writes the moves' texts) or "Empty", a secondary
/// skill's three items' level and name (a place past the hero's skills nothing), the specialty's,
/// the experience's and the spell points' label, picture and text, morale's and luck's by the
/// sign of the value shown, the buttons' (Tactics by its flag), Exit's; any other item nothing.
#[must_use]
pub fn hint(screen: &Screen, id: Option<u16>, texts: &Catalogue) -> String {
    let plain = |key: &str| texts.text(key, &Args::new());
    let context = |key: &str, context: &str| texts.text(key, &Args::new().context(context));
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let artifact = |artifact: Option<u32>| match artifact {
        None => plain(HINT_EMPTY),
        Some(0) => plain(HINT_SPELLS),
        Some(n) => texts.text(
            HINT_ARTIFACT,
            &Args::new().text("artifact", &named(format!("artifact.{n}"))),
        ),
    };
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
        FRAMES..=LAST_FRAME => match screen.names.get(at(FRAMES)).cloned().flatten() {
            Some(name) => texts.text(HINT_SELECT, &Args::new().text("creature", &name)),
            None => plain(HINT_EMPTY),
        },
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
/// right button's the same held (style 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The text.
    pub text: String,
    /// The picture under it, by type and subtype; none without one.
    pub picture: Option<(u32, i32)>,
    /// The box's top; none: centred on the screen.
    pub top: Option<i32>,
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
/// by its level's and its name, a place past the hero's skills none. *Not built here* (T3b2b2,
/// T3c): the portrait's biography, an artifact's description, the buttons' right-press texts, the
/// army's creature dialog, the kingdom list's hero popup; with an artifact held (T3c's) the
/// original shows none.
#[must_use]
pub fn told(screen: &Screen, id: u16, texts: &Catalogue) -> Option<Told> {
    let at = |first: u16| usize::from(id - first);
    let plain = |text: String| {
        Some(Told {
            text,
            picture: None,
            top: None,
        })
    };
    match id {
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
        }),
        LUCK => Some(Told {
            text: describe::hero_luck(texts, &screen.luck_list, i32::from(screen.luck)),
            picture: Some((by_sign(PICTURE_LUCK, screen.luck), 0)),
            top: Some(BOX_TOP),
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
            })
        }
        _ => None,
    }
}

/// The screen on the map (E24 M6 T3b2a): its window and what it shows, and the item under the
/// mouse at the last move (the window manager's +0x3C, which `hero_screen_proc` 0x4DD2D0
/// compares at each mouse move).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The laid-out screen ([`layout`]).
    pub window: MessageBox,
    /// What it shows ([`of`]).
    pub screen: Screen,
    last: Option<Option<u16>>,
}

impl Open {
    /// The screen `window` showing `screen`, no mouse move yet.
    #[must_use]
    pub const fn new(window: MessageBox, screen: Screen) -> Self {
        Self {
            window,
            screen,
            last: None,
        }
    }

    /// The item a mouse move at `point` on the screen names (`dialog_item_message` 0x5FE4F0's
    /// type 4: the newest whose area holds it and whose state has the flag 2): the last in the
    /// executable's order whose area holds it, a hidden one (the refresh's flag 4: an empty worn
    /// position, an army slot's frame) and a disabled one (0x1000: Dismiss, Tactics, Split, the
    /// backpack's arrows) too. The kingdom's rows past its heroes lose the flag 2
    /// (`hero_screen_list_slot` 0x4E1600): the background under them shows the same nothing.
    #[must_use]
    pub fn item_at(&self, point: [i32; 2]) -> Option<u16> {
        self.window.dialog.item_at(point).map(Item::id)
    }

    /// The mouse moved to `point`: over another item than at the last move, the status line
    /// takes that item's [`hint`] (`hero_screen_hover` 0x4DB660, items 114 and 115 drawn again).
    /// Whether it did.
    pub fn moved(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        let now = self.item_at(point);
        if self.last == Some(now) {
            return false;
        }
        self.last = Some(now);
        let text = hint(&self.screen, now, texts);
        self.window.shown.texts.insert(STATUS, text);
        true
    }

    /// A button pressed at `point`, the left (an OK box) or the right (the same box held): the
    /// box it shows over the screen ([`told`] of the item there, [`Self::item_at`]), none for an
    /// item without one. As every 0x200 message (`hero_screen_proc` 0x4DD3BC), it makes the next
    /// mouse move write the status line again, over the same item too.
    pub fn press(&mut self, point: [i32; 2], texts: &Catalogue) -> Option<Told> {
        self.last = None;
        told(&self.screen, self.item_at(point)?, texts)
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }
}
