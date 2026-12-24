//! A game in setup on the wire (E24 M8 T7b1, v150; `docs/epics/E24-design-m8.md` §8.42): the
//! original's network scenario screen held by the server, which plays its host's role of judge.
//! The lobby lists each one ([`SetupInfo`]); its state ([`SetupView`]) is told whole to every slot
//! at each change and to a joiner; the host's list of maps travels as summaries ([`MapSummary`],
//! MCL-Q113 (a): the host's word until Begin, T7b2) and the selected map's heroes
//! ([`SetupHeroes`]) apart from it, each once. The checks are [`crate::setup`]'s.
//!
//! Since v152 (E24 M8 T9, §8.51) the records are the original's sixteen (1039): each slot's own,
//! which goes with its player when the colour changes hands, and the computers' eight by colour
//! ([`SetupView::record`]); the list's look (its sort, filter and top row) is told with the state
//! ([`SetupLook`]); a game begun from a setup keeps its row in the lobby's list ([`BegunSetup`]).
//! Since v168 (§8.63) a setup may load a saved game (the original's load mode, 1024): its host's
//! list holds saves ([`MapSummary::save`], [`super::save`]), and nothing but who plays which colour
//! is chosen.
//!
//! *Provisional* (T7b1, the agent's names and bounds for the server lane's review): the shapes,
//! the bounds below; the summaries' and the heroes' fields mirror `h3-view`'s
//! `shell::scenario::Entry`, `Seat`, `MainHero`, `Heroes` and `CustomHero` (the map client's
//! reading of a map's header and import), the file's name left out (the guests have no file).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::save::SavedGame;

/// The slots of a game in setup, and the colours of a map: eight each (the original's eight human
/// records and eight colours, §8.40).
pub const SLOTS: usize = 8;

/// The factions a colour's seat names in its mask and its heroes' offers (Castle bit 0 to
/// Conflux bit 8), as `h3-view`'s scenario screen.
pub const FACTIONS: usize = 9;

/// The most characters of a game in setup's name (the Host dialog's edit room, §8.42: 1 to 19
/// characters, none of them a control character).
pub const NAME_CHARS: usize = 19;

/// The most characters of a slot's name, its player's (since v163, E24 M8 T10; as many as a game's
/// before): the Multiplayer dialog's name edit's room, §8.46: 1 to 20, none of them a control
/// character.
pub const PLAYER_CHARS: usize = 20;

/// The most bytes of a map's name in a summary, and of a hero's name in a selection's heroes (the
/// list's record's 60 bytes, `h3-view`'s `scenario::NAME_BYTES`).
pub const SUMMARY_NAME_BYTES: usize = 60;

/// The most bytes of a map's description in a summary (§8.42).
pub const DESCRIPTION_BYTES: usize = 1000;

/// The most hero types of one colour's offer for one faction (§8.42; `GameSetup::offer`'s
/// sixteen, TWN-SET-006).
pub const OFFER_TYPES: usize = 16;

/// The most customised heroes of a selected map (*provisional*: one per hero type a byte names).
pub const CUSTOM_HEROES: usize = 256;

/// The largest side of a map in a summary, in tiles (*provisional*: past HotA's 252).
pub const SIDE_TILES: u32 = 256;

/// The largest special victory's code (the original's eleven, 0 to 10).
pub const VICTORY_CODES: u8 = 10;

/// The largest special loss's code (the original's three, 0 to 2).
pub const LOSS_CODES: u8 = 2;

/// The largest difficulty, a map's and a game's (0 easy to 4 impossible).
pub const DIFFICULTIES: u8 = 4;

/// The largest handicap (0 none, 1 mild, 2 severe).
pub const HANDICAPS: u8 = 2;

/// The largest panel the host may show (0 none, 1 to 3: the original's 128 to 130).
pub const PANELS: u8 = 3;

/// The panel of the advanced options (the original's 129): while the host shows it a joiner takes
/// the first colour nobody holds and the other slots keep theirs.
pub const ADVANCED: u8 = 2;

/// The largest key the list is sorted by ([`SetupLook::key`]).
pub const SORT_KEYS: u8 = 5;

/// The sizes the list may show alone, 0 every one ([`SetupLook::size`]; the original's items 137
/// to 141).
pub const FILTER_SIZES: [u32; 5] = [0, 36, 72, 108, 144];

/// A game in setup in the lobby's list (`ServerMessage::Games`' `setups`): stage 2's row and its
/// state's frame (`muGstat`: open, or full).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupInfo {
    /// The game's id, as `JoinSetup` names it.
    pub game: u32,
    /// Its name (the Host dialog's).
    pub name: String,
    /// The server's rules for hosts' maps it is played under (`HostRules::id`).
    pub rules: String,
    /// Its host slot's name.
    pub host: String,
    /// The slots taken.
    pub slots: u8,
    /// Whether it takes no joiner: every slot is taken (`SetupFull`), or it begins (v151,
    /// `SetupBeginning`; the original's session closed to newcomers at Begin).
    pub full: bool,
}

/// What the lobby lists of the game in setup a whole game was (`MapGameInfo::setup`; v152): the
/// original keeps a session closed at Begin in stage 2's list, its row's texts as they were
/// (`muGstat`'s frame 0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BegunSetup {
    /// Its name.
    pub name: String,
    /// Its host slot's name.
    pub host: String,
    /// The slots seated when it began.
    pub slots: u8,
}

/// A map's format (`h3-view`'s `scenario::Format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapFormat {
    /// The Restoration of Erathia's.
    RoE,
    /// Armageddon's Blade's.
    Ab,
    /// The Shadow of Death's.
    SoD,
}

/// A colour's main hero as the map's header customises it (`h3-view`'s `scenario::MainHero`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MainHero {
    /// Its hero type.
    pub hero_type: u8,
    /// Its portrait, none for its type's own.
    pub portrait: Option<u8>,
}

/// Who may play a colour of a map and what the advanced options offer it (`h3-view`'s
/// `scenario::Seat`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummarySeat {
    /// A human may.
    pub human: bool,
    /// The computer may.
    pub computer: bool,
    /// The factions it may start with (bit per faction, Castle bit 0 to Conflux bit 8): below
    /// `1 << FACTIONS`.
    pub factions: u16,
    /// The map's random-town flag (the dialog then offers a choice of town).
    pub random_town: bool,
    /// Its main town generates its starting hero.
    pub generates: bool,
    /// The random-hero flag.
    pub random_hero: bool,
    /// The main hero the map customises, if any.
    pub main_hero: Option<MainHero>,
}

impl SummarySeat {
    /// Whether anyone plays the colour.
    pub const fn plays(&self) -> bool {
        self.human || self.computer
    }
}

/// A map of the host's list (MCL-Q113 (a)): the scenario list's row and the selected map's panel,
/// as `h3-view`'s `scenario::Entry` reads them from the host's files; the host's word until Begin
/// imports the file and refuses a mismatch (T7b2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSummary {
    /// The name: at most [`SUMMARY_NAME_BYTES`] bytes.
    pub name: String,
    /// The description: at most [`DESCRIPTION_BYTES`] bytes.
    pub description: String,
    /// The side's length in tiles: 1 to [`SIDE_TILES`].
    pub size: u32,
    /// Its levels: 1, or 2 with the underground.
    pub levels: u8,
    /// The format, none for another.
    pub format: Option<MapFormat>,
    /// The map's difficulty: at most [`DIFFICULTIES`].
    pub difficulty: u8,
    /// The special victory's code (at most [`VICTORY_CODES`]), none for the standard victory
    /// alone.
    pub victory: Option<u8>,
    /// With a special victory, whether the standard victory counts too.
    pub standard: bool,
    /// The special loss's code (at most [`LOSS_CODES`]), none for the standard loss alone.
    pub loss: Option<u8>,
    /// Who may play each colour, red first.
    pub seats: [SummarySeat; SLOTS],
    /// Each colour's team (a map without teams: each its own): below [`SLOTS`].
    pub teams: [u8; SLOTS],
    /// The saved game it is of (v168; the load mode's list): none for a map.
    pub save: Option<Box<SavedGame>>,
}

/// A hero type the selected map customises (its disposed heroes; `h3-view`'s
/// `scenario::CustomHero`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomHero {
    /// The hero type.
    pub hero_type: u8,
    /// Its portrait, none for its type's own.
    pub portrait: Option<u8>,
    /// Its name, empty for its type's own: at most [`SUMMARY_NAME_BYTES`] bytes.
    pub name: String,
}

/// What the selected map's import gives the advanced options of its heroes (`h3-view`'s
/// `scenario::Heroes`), from the host's client: each colour's offer by faction, the main heroes'
/// names and the customised heroes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupHeroes {
    /// Each colour's offer by faction, red and Castle first (`h3_game::GameSetup::offer` with
    /// that faction chosen: at most [`OFFER_TYPES`] hero types); empty where none is offered.
    pub offers: [[Vec<u8>; FACTIONS]; SLOTS],
    /// Each colour's main hero's name of the map, empty for none: at most [`SUMMARY_NAME_BYTES`]
    /// bytes.
    pub main_names: [String; SLOTS],
    /// The map's customised heroes, in the map's order: at most [`CUSTOM_HEROES`].
    pub custom: Vec<CustomHero>,
}

/// A record's starting bonus (GAM-BON-001; `h3-view`'s `advanced::Bonus`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupBonus {
    /// Random.
    #[default]
    Random,
    /// An artifact.
    Artifact,
    /// Gold.
    Gold,
    /// A resource of the town's.
    Resource,
}

/// A record (one of the original's 1039's sixteen; `h3-view`'s `advanced::Record` without its
/// colour): what a row chooses, a slot's own ([`SetupSlot::record`]) or a computer's
/// ([`SetupView::computers`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupRecord {
    /// The town, a faction; none for Random.
    pub town: Option<u8>,
    /// The hero type, none for Random.
    pub hero: Option<u8>,
    /// The starting bonus.
    pub bonus: SetupBonus,
    /// The handicap: at most [`HANDICAPS`].
    pub handicap: u8,
}

/// A held slot of a game in setup: its name, its colour and its record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupSlot {
    /// The name its join gave.
    pub name: String,
    /// The colour it plays, none.
    pub colour: Option<u8>,
    /// Its own record (v152), which it keeps whatever its colour: another colour takes its town
    /// and hero back to Random, its bonus and handicap stay.
    pub record: SetupRecord,
}

/// How the host's screen shows its list (v152; the original's 1031 the sort, 1032 the filter and
/// 1027's top row), so that the guests' show it alike. The list itself stays as it was sent: a
/// selection's entry is an index into that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupLook {
    /// The key it is sorted by (`h3-view`'s `scenario::sort_by`): 0 the name, 1 the size, 2 the
    /// format, 3 the players, 4 the victory, 5 the loss.
    pub key: u8,
    /// Whether it is sorted descending.
    pub descending: bool,
    /// The one size shown, 0 for every one: one of [`FILTER_SIZES`].
    pub size: u32,
    /// The first row shown, of the rows sorted and filtered.
    pub top: u32,
}

impl Default for SetupLook {
    /// The list as built: by format, every size, from its first row.
    fn default() -> Self {
        Self {
            key: 2,
            descending: false,
            size: 0,
            top: 0,
        }
    }
}

/// A game in setup's state as a slot sees it (`SetupState`): the original's 1039, 1026 and 1027
/// at once, the screen redrawn from it. The host's list is not in it (`SetupList`), nor the
/// selected map's heroes (`ServerMessage::SetupHeroes`; until v151 they were).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupView {
    /// The game's id.
    pub game: u32,
    /// Its name.
    pub name: String,
    /// The server's rules for hosts' maps it is played under.
    pub rules: String,
    /// The slots, each held or not.
    pub slots: [Option<SetupSlot>; SLOTS],
    /// The host's slot.
    pub host: u8,
    /// The receiver's slot.
    pub you: u8,
    /// The computers' records by colour, red first (v152): a colour's while no slot holds it.
    pub computers: [SetupRecord; SLOTS],
    /// The game's difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// The turn's duration: a record of `turndur.txt`, below the server's
    /// `[limits] setup_durations`.
    pub duration: u8,
    /// The selected entry of the host's list, none: then no heroes either.
    pub selection: Option<u32>,
    /// How the host's screen shows its list (v152).
    pub look: SetupLook,
    /// The host's open panel: 0 none, 1 to 3.
    pub panel: u8,
    /// Whether it begins (E24 M8 T7b2b, v151; `SetupBegin`): the host's map on its way, the guests
    /// waiting (GENRLTXT 534), the state held but for a slot's leaving.
    pub beginning: bool,
    /// Whether it loads a saved game (v168): the list's entries are saves, the selected one the
    /// server's own summary (`SetupEntry`), and only the colours can be changed. The lobby's list
    /// does not tell such a setup from another, as the original's: a guest's screen takes its mode
    /// from here.
    pub load: bool,
}

impl SetupView {
    /// Colour `colour`'s record as its row shows it: its slot's, else the computer's.
    pub fn record(&self, colour: u8) -> SetupRecord {
        let holder = self.slots.iter().flatten();
        let mut held = holder.filter(|slot| slot.colour == Some(colour));
        let computers = || self.computers.get(usize::from(colour)).copied();
        held.next()
            .map(|slot| slot.record)
            .or_else(computers)
            .unwrap_or_default()
    }
}

/// Why a game in setup's state is told (`SetupState`): what the client shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SetupCause {
    /// Its host opened it (`OpenSetup`).
    Opened {},
    /// A slot joined (GENRLTXT 526).
    Joined {
        /// The slot.
        slot: u8,
    },
    /// A guest's slot left (GENRLTXT 527).
    Left {
        /// The slot.
        slot: u8,
    },
    /// The host's slot left (GENRLTXT 529): the lowest held slot is the host, the list and the
    /// selection gone until its client sends its own.
    HostLeft {
        /// The slot that left.
        slot: u8,
    },
    /// A request changed it, or its Begin ended without a game (`beginning` false again; v151).
    Changed {},
    /// Its host began it (E24 M8 T7b2b, v151): the guests wait (GENRLTXT 534).
    Beginning {},
}

/// What `SetupSet` changes of a colour's record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupChoice {
    /// The town: a faction of the seat's mask, or Random; the hero back to Random (TWN-SET-006).
    Town(Option<u8>),
    /// The hero: a type of the colour's offer for its shown town (which must be fixed), or Random;
    /// a computer's Random alone.
    Hero(Option<u8>),
    /// The starting bonus (GAM-BON-001).
    Bonus(SetupBonus),
    /// The handicap: at most [`HANDICAPS`].
    Handicap(u8),
}
