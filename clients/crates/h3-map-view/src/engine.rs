//! The engine's games (E24 M4 T3a, *provisional*; ADR-0020 point 8; `docs/epics/E24-design.md`
//! §5.9): a whole game's record (`h3-server record`'s file, the record format's: its first line a
//! [`GameRecordHeader`], every further line one numbered server message the player was sent)
//! read, checked against the viewer's own rules and the map file it draws, and its first
//! observation turned into a live part as a capture of the original keeps it (`h3map.py still`'s
//! `live.toml`: `viewer`, `defs` and `classes`, `owners`, `heroes`, `boats`, `explored`; since
//! T3b1 the panels' `kingdom`, `status`, `realm` and `[chosen]`, since T3b2 the mouse-over's
//! `[hover]`), which the binary's `render --record` applies as `render --live` applies a
//! capture's (or, with `--check`, compares with it).
//!
//! - **The record is this build's game:** the manifest the protocol makes of the viewer's rules
//!   and of the map file (`h3_protocol::map::game::manifest`, the map by its content hash and the
//!   import's version) equals the record's, and the engine's import takes the map (MCL-Q21 (b):
//!   the viewer's load refuses a map the import refuses).
//! - **The record is the whole game's** (its header's `first` is 1, its first message the game's
//!   snapshot): a server's bounded record that let its oldest go begins at a later snapshot,
//!   which the start's new-game rules (the map's objects at their first) would misread, so it is refused
//!   ([`Refused::Cut`]); showing one from there is not M4's.
//! - **A live start** (E24 M5 T3b, [`live`], *provisional*): the hot seat's host sets a human's
//!   view up from its record since it last left it, its first message a snapshot of the view then
//!   (a later one than the game's): the cut is let through, each hero facing as the view tells it
//!   (E24 M8 T10, MCL-Q58 (a); before, as the host last saw it drawn).
//! - **Each object of the view** (in tile order, without an index: `docs/06-security.md`) is
//!   found in the map's file by its type, anchor and masks (two alike special grounds either
//!   way), else as a random object at its anchor (a random dwelling's also one column right of
//!   it, the Angel Portal's shift); an object the file does not hold there refuses the record. The
//!   file's objects pair with the import's static objects in order, the heroes and boats left
//!   out (`h3_map::import_map`).
//! - **What a random object became** (design §2.7): a random resource the pile of its drawn
//!   resource (`avtwood0` … `avtgold0`, 0x677958), a random monster the last template of class 54
//!   with its creature (0x505EA0), a random dwelling the last of its type's class and subclass
//!   (E24 M6 T8, [`dwellings`]), a random artifact the one the game drew (E24 L5: the view's
//!   `artifact`; `ava%04d.def` of its number, class 5).
//! - **A town's picture** (T3b2) by its faction and its view's fort and Capitol, a random town a
//!   town of its faction (class 98); a town the view does not show by the map's buildings at a
//!   new game, as the capture's.
//! - **The owners, heroes and boats** by colour (the view names players: its `players` give their
//!   colours); a hero's class its type's, facing as the view tells it (right at a new game), its
//!   boat's flag its owner's; an
//!   object the view does not show keeps the file's owner (under the fog it is not drawn).
//! - **The explored tiles** as the view's bits, `size × levels` rows of `size` tiles.
//! - **The objects gone** (E24 M5 T4c, T4's game; `gone`, only when there are some): an object
//!   of the import's (not a blocker, not an event) that the view does not show though it covers
//!   a tile the viewer has explored was taken off the map (ADV-FOG-004: an explored tile shows
//!   what objects still cover it): a later start's, the hot seat's view set up again from its
//!   record since (a pile taken, a monster beaten), which a new game's start never has.
//! - **A creature by the original's number** (E24 M5 T4c, design §5.29, *provisional*): the
//!   wire's is the engine's handle, [`Loaded::creatures`] numbers it ([`Creatures`]) at each
//!   reading (an army, a mine's guards, a random monster's picture, a week's creature, a visit's).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use h3_adventure::{Holds, ObjectKind, ObjectSetup, ObjectTypeId, Pickup, TileMask};
use h3_game::{GameRuleset, GameSetup};
use h3_kernel::Handle;
use h3_kernel::hash::StateHasher;
use h3_map::model::{Body, Pos};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, MAP_IMPORT_VERSION, RawMap};
use h3_protocol::map::game::manifest;
use h3_protocol::record::{self, RecordError};
use h3_protocol::wire::game::{
    GameEvent, GameObservation, GameRecordHeader, MapIdentity, Object, Town,
};
use h3_protocol::wire::{ServerMessage, WireU64};
use h3_protocol::{PROTOCOL_VERSION, RECORD_FORMAT_VERSION};
use toml::{Table, Value};

use crate::art::told::ToldArt;
use crate::art::{ArtError, CELLS, MapArt};
use crate::live::{BOAT_CLASS, Drawn, HERO_CLASS, TOWN_CLASS, built_at_start, owner};
use crate::objects;
use crate::record::Records;
use crate::tables::{CAPITOL, FORT, TownArt};
use crate::timeline::Sighted;

mod after;
mod changes;
mod creatures;
mod dwellings;
pub mod errands;
mod gains;
mod hover;
mod panels;
mod played;
pub mod popups;
mod resume;
mod steps;
pub mod visits;

pub(crate) use changes::word as first_count_of;

pub use after::{others_changed, town_after};
pub use changes::Grown;
pub use creatures::{Creatures, NONE};
pub use dwellings::class_of as dwelling_class;
pub use gains::Gained;
pub use hover::learnt;
pub use panels::{portal_towns, town_at, viewer_towns};

pub use played::{
    Battled, Command, Defended, Held, Leveled, OPENED, OtherEnd, OtherStep, OtherTurn, OtherWalk,
    Played, REVISIT, Taught, Visit, cut, fade, follow, follows, leveled, played, played_drawn,
    rank, told_level,
};

pub use steps::{StepTold, Walker};

/// A random hero (class 70): the import places it as a hero, not a static object.
const RANDOM_HERO: u32 = 70;
/// A hero's placeholder (class 214), placed as a hero too.
const HERO_PLACEHOLDER: u32 = 214;
/// A random resource (class 76).
const RANDOM_RESOURCE: u32 = 76;
/// A resource pile (class 79), what a random resource becomes.
const PILE: u32 = 79;
/// A wandering monster (class 54), what a random monster becomes.
const MONSTER: u32 = 54;
/// A Hole a dig leaves (class 124).
const HOLE: u32 = 124;
/// The random monsters' classes: any level, levels 1 to 4 (71 to 75), 5 to 7 (162 to 164).
const RANDOM_MONSTERS: [u32; 8] = [71, 72, 73, 74, 75, 162, 163, 164];
/// The DEF a random resource's copy names, by resource (0x677958).
const PILES: [&str; 7] = [
    "avtwood0.def",
    "avtmerc0.def",
    "avtore0.def",
    "avtsulf0.def",
    "avtcrys0.def",
    "avtgems0.def",
    "avtgold0.def",
];

/// A whole game's record, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    /// What the game is made of and whose record it is.
    pub header: GameRecordHeader,
    /// The player's messages, in order.
    pub messages: Vec<ServerMessage>,
}

/// Why a record cannot be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The record holds no line.
    Empty,
    /// A line does not read: its number from 1 and why.
    Line(usize, String),
    /// Its format is not this viewer's.
    Format(u32),
    /// Its protocol is not this viewer's.
    Protocol(u32),
    /// Its map is not the file's: the record's identity and the file's.
    Map(MapIdentity, MapIdentity),
    /// Its game is not of the viewer's rules: the manifest the protocol makes of them differs.
    Rules,
    /// The map does not read: why.
    Read(String),
    /// The engine's import refuses the map (MCL-Q21 (b)): why.
    Import(String),
    /// Its first message is not the game's snapshot.
    NoStart,
    /// It does not begin at the game's start: its header's first message's number (a bounded
    /// record let its oldest go and begins at a later snapshot, which the start's new-game rules
    /// would misread).
    Cut(u32),
    /// The import's static objects are not the file's objects but its heroes and boats.
    Setup,
    /// The view shows an object the file holds none of there: its type and anchor.
    Object(u16, [u16; 3]),
    /// A hero the view shows whose type the view or the rules lack: its id.
    Hero(u16),
    /// A player the view names that its players do not list: its number.
    Player(u8),
    /// The pictures the view was told do not read (E24 M8 T2b3b2): why.
    Told(ArtError),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the record is empty"),
            Self::Line(line, why) => write!(f, "line {line}: {why}"),
            Self::Format(format) => {
                write!(f, "record format {format}, not {RECORD_FORMAT_VERSION}")
            }
            Self::Protocol(protocol) => write!(f, "protocol {protocol}, not {PROTOCOL_VERSION}"),
            Self::Map(theirs, ours) => write!(
                f,
                "the record's map is {:#018x} (import {}), the file is {:#018x} (import {})",
                theirs.content_hash.0,
                theirs.import_version,
                ours.content_hash.0,
                ours.import_version
            ),
            Self::Rules => f.write_str("the record's game is not of this viewer's rules"),
            Self::Read(why) => write!(f, "the map does not read: {why}"),
            Self::Import(why) => write!(f, "the engine's import refuses the map: {why}"),
            Self::NoStart => f.write_str("the record does not begin with the game's snapshot"),
            Self::Cut(first) => write!(
                f,
                "the record begins at its message {first}, not at the game's start (its bound let \
                 the oldest go): only a whole game's record is shown"
            ),
            Self::Setup => f.write_str("the import's objects are not the map's"),
            Self::Object(object_type, [x, y, z]) => write!(
                f,
                "the view shows an object of type {object_type} at ({x}, {y}, {z}) the map has none of"
            ),
            Self::Hero(id) => write!(f, "hero {id}'s type is not known"),
            Self::Player(player) => write!(f, "player {player} is not among the game's"),
            Self::Told(why) => write!(f, "the view's pictures: {why}"),
        }
    }
}

/// Reads a whole game's record's text; blank lines are skipped (`h3_protocol::record`'s reader,
/// the client lane's too: E24 M5 T2c).
///
/// # Errors
/// [`Refused::Empty`], the first line that does not read, a format or protocol not this
/// viewer's.
pub fn parse(text: &str) -> Result<GameRecord, Refused> {
    let (header, messages) = record::read_game(text)?;
    Ok(GameRecord { header, messages })
}

impl From<RecordError> for Refused {
    fn from(error: RecordError) -> Self {
        match error {
            RecordError::Empty => Self::Empty,
            RecordError::Line(line, why) => Self::Line(line, format!("{why:?}")),
            RecordError::Format(format) => Self::Format(format),
            RecordError::Protocol(protocol) => Self::Protocol(protocol),
        }
    }
}

/// A map file's content hash, as an adventure replay names its map
/// (`h3_sim::adventure::replay::map_content_hash`).
#[must_use]
pub fn content_hash(bytes: &[u8]) -> u64 {
    let mut h = StateHasher::new();
    h.write_len(bytes.len());
    h.write_bytes(bytes);
    h.finish()
}

/// A record checked against the map file it is drawn on (the record, the map read and the
/// engine's setup of it), or since E24 M8 T2b3b2 play's record, drawn from its frames alone.
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The record.
    pub record: GameRecord,
    /// The map's file, read and imported: a record's file's (the test tooling's: [`load`],
    /// [`check`]); none for play's view ([`live`]), whose objects are those its frames told
    /// ([`ToldArt`]).
    pub file: Option<MapFile>,
    /// A live start's facts (E24 M5 T3b, [`live`]); none for a record's file.
    pub live: Option<Live>,
    /// The original's number of each creature handle of the record's rules (E24 M5 T4c).
    pub creatures: Creatures,
}

/// A map file a record is drawn on: the map read and the engine's import of it.
#[derive(Debug, Clone)]
pub struct MapFile {
    /// The map, as its file holds it.
    pub raw: RawMap,
    /// The engine's import of it.
    pub setup: GameSetup,
}

/// The objects a record's view is drawn with (E24 M8 T2b3b2): its map file's (the test
/// tooling's, `MapArt::from_raw` of [`Loaded::file`]'s map) or those its frames told it (play's).
#[derive(Debug, Clone, Copy)]
pub enum Art<'a> {
    /// The map file's art.
    File(&'a MapArt),
    /// The art the view's frames told.
    Told(&'a ToldArt),
}

impl<'a> Art<'a> {
    /// The art drawn.
    #[must_use]
    pub const fn map(self) -> &'a MapArt {
        match self {
            Self::File(art) => art,
            Self::Told(told) => &told.art,
        }
    }
}

/// A live start's facts the view lacks (E24 M5 T3b, *provisional*).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Live {
    /// The seed of the client's own picks in play (E24 M5 T4b, `crate::picks`: an unnamed
    /// town's name); none: the picks in turn.
    pub picks: Option<u64>,
    /// What the host of a game on this machine shows of its computers' turns ([`HostTurn`]), by the
    /// record's numbers in order; none in a server's game.
    pub turns: Vec<HostTurn>,
    /// What the other humans at this machine were told of their own heroes by the commands whose
    /// events tell a town event's build in the viewer's towns, by those events' message's number
    /// in the viewer's record (E24 L11, `MCL-STUB-219` lifted: an ally's visitor's gifts of the
    /// building, [`crate::town::fired::of`]). None over a server.
    pub lent: Vec<(u32, Vec<GameEvent>)>,
}

impl Live {
    /// What this machine's host shows of the computer's command told as the message `n` (E24 L6):
    /// [`Live::turns`] are in their messages' order.
    pub(crate) fn turn_at(&self, n: u32) -> Option<&HostTurn> {
        let at = self.turns.binary_search_by_key(&n, |turn| turn.n).ok()?;
        self.turns.get(at)
    }

    /// What is lent of the viewer's message numbered `n`.
    pub(crate) fn lent_at(&self, n: u32) -> &[GameEvent] {
        let lent = self.lent.iter().find(|(at, _)| *at == n);
        lent.map_or(&[], |(_, events)| events)
    }
}

/// What the host of a game on this machine shows of a computer's turn beside the record's
/// `GameEvents` numbered `n`, a command's of that computer (E24 L6, `docs/epics/E24-design-last.md`
/// §9.61): the original draws it where it plays the computers (`ai_hero_turn` 0x5261F0,
/// `status_other_turn_step` 0x4536F0), on no other machine of a network game, so no server tells it
/// and no record holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostTurn {
    /// The message's number.
    pub n: u32,
    /// The hourglass's level before the command (0 to 9, `h3_game::computer::Hourglass`); none: as
    /// it was told last.
    pub glass: Option<u8>,
    /// The heroes chosen before it, in order (`hero_select` 0x52634C): the record's id of one the
    /// viewer's view holds then, none for one it does not see.
    pub chosen: Vec<Option<u16>>,
    /// The level after each of its steps that changes it, by the tile stepped onto.
    pub steps: Vec<(Pos, u8)>,
    /// The command moves heroes between a town's entrance and its garrison (`town_visitor_to_garrison`
    /// 0x4B9FC0, `town_swap_heroes`): the one it hides (`hero_hide` 0x4D76E0) is gone at once, with no
    /// dissolve and no sound, where a viewer that does not see the garrison is told a hero leaving the
    /// map as a lost one does.
    pub garrison: bool,
}

/// Reads the record `text` of a game on the map file `map` under the viewer's `rules`.
///
/// # Errors
/// The record does not read ([`parse`]); its map is not the file; its manifest is not the one
/// the protocol makes of `rules` and the map; the map does not read; the import refuses it.
pub fn load(text: &str, map: &[u8], rules: &GameRuleset) -> Result<Loaded, Refused> {
    check(parse(text)?, map, rules)
}

/// The record `record`, already read ([`parse`]: its header names the rules to read), checked
/// as [`load`] checks it.
///
/// # Errors
/// As [`load`]'s but the reading's.
pub fn check(record: GameRecord, map: &[u8], rules: &GameRuleset) -> Result<Loaded, Refused> {
    let ours = MapIdentity {
        content_hash: WireU64(content_hash(map)),
        import_version: MAP_IMPORT_VERSION,
    };
    let theirs = record.header.manifest.map;
    if theirs != ours {
        return Err(Refused::Map(theirs, ours));
    }
    if manifest(rules, ours) != record.header.manifest {
        return Err(Refused::Rules);
    }
    let raw = h3_map::read(map, &Limits::default()).map_err(|e| Refused::Read(e.to_string()))?;
    let setup = h3_map::import(&raw, rules).map_err(|e| Refused::Import(e.to_string()))?;
    Ok(Loaded {
        record,
        file: Some(MapFile { raw, setup }),
        live: None,
        creatures: Creatures::new(rules),
    })
}

/// The record `record` of a live start (E24 M5 T3b: the hot seat's host's, a human's record since
/// it last left its view, beginning at a snapshot of that view), with the facts the host saw
/// (`live`): its first message may come after the game's start. Since E24 M8 T2b3b2 no map file
/// is read: the view is drawn from its frames ([`ToldArt`]), the record's manifest checked
/// against `rules` with the map it names.
///
/// # Errors
/// [`Refused::Rules`]: the record's manifest is not the one the protocol makes of `rules` and its
/// map.
pub fn live(record: GameRecord, rules: &GameRuleset, live: Live) -> Result<Loaded, Refused> {
    let manifest_of = manifest(rules, record.header.manifest.map);
    if manifest_of != record.header.manifest {
        return Err(Refused::Rules);
    }
    Ok(Loaded {
        record,
        file: None,
        live: Some(live),
        creatures: Creatures::new(rules),
    })
}

/// The record `record` of a live start checked against the map file `map` as [`check`] checks it,
/// with the facts the host saw (`live`): [`live`]'s on the map's file, for the test tooling (E24
/// M8 T2b3b2: a test drawing play's record on its file, as the scripted games' checks do).
///
/// # Errors
/// As [`check`]'s.
pub fn live_on_file(
    record: GameRecord,
    map: &[u8],
    rules: &GameRuleset,
    live: Live,
) -> Result<Loaded, Refused> {
    let mut loaded = check(record, map, rules)?;
    loaded.live = Some(live);
    Ok(loaded)
}

impl Loaded {
    /// The game's first observation: the record's first message, its snapshot (a live start's:
    /// the view where its host set it up, E24 M5 T3b).
    ///
    /// # Errors
    /// [`Refused::Cut`]: the record does not begin at the game's start (its header's `first` is
    /// not 1) and is no live start's; [`Refused::NoStart`]: it begins with another message, or
    /// with none.
    pub fn first(&self) -> Result<&GameObservation, Refused> {
        let first = self.record.header.first;
        if first != 1 && self.live.is_none() {
            return Err(Refused::Cut(first));
        }
        match self.record.messages.first() {
            Some(ServerMessage::GameSnapshot { observation, .. }) => Ok(observation),
            _ => Err(Refused::NoStart),
        }
    }
}

/// Each colour's team as the view's players give them (E24 M8 T2b3b2, GAM-TEM-004: the wire's,
/// not the map file's codes): a player's the lowest colour of its team's players, a colour no
/// player has its own (a map without teams each colour its own, as the file's gives them; only
/// whether two colours share a team is read).
pub(crate) fn teams(observation: &GameObservation) -> [u8; 8] {
    let players = &observation.players;
    let team_of = |colour: u8| {
        let player = players.iter().find(|p| p.colour == colour);
        player.map_or(colour, |player| {
            (players.iter())
                .filter(|p| p.team == player.team)
                .map(|p| p.colour)
                .min()
                .unwrap_or(colour)
        })
    };
    [0, 1, 2, 3, 4, 5, 6, 7].map(team_of)
}

/// The heroes' own names by type as `observation`'s looks give them (E24 M6 T3a, MCL-Q61,
/// GAM-HER-006; *provisional*: by type, as the map art's names the status window, the mouse-over
/// and the boxes read, one hero of a type in a game): each disposed hero's own name by its type
/// (the first of a type), then each hero a quest of the viewer's log names by its own (E24 L3:
/// one it never saw), then each hero the view holds whose look names it (its own over its
/// type's, `HeroLooks::of`); a type past a byte left out. Play's names in place of the map file's
/// (`crate::art::MapArt::hero_names`, the test tooling's).
#[must_use]
pub fn hero_names(observation: &GameObservation) -> BTreeMap<u8, String> {
    let looks = &observation.hero_looks;
    let mut names = BTreeMap::new();
    for typed in &looks.types {
        if let (Ok(hero), Some(name)) = (u8::try_from(typed.hero_type), &typed.look.name) {
            names.entry(hero).or_insert_with(|| name.clone());
        }
    }
    let quests = observation.quests.iter();
    names.extend(quests.filter_map(|entry| crate::quest_log::own_name(entry, looks)));
    for info in &observation.heroes {
        if let (Ok(hero), Some(name)) = (
            u8::try_from(info.hero_type),
            looks.of(info.id, info.hero_type).name,
        ) {
            names.insert(hero, name);
        }
    }
    names
}

/// A record's start as a live part's table.
#[derive(Debug, Clone, PartialEq)]
pub struct Start {
    /// The table, in `live.toml`'s keys.
    pub table: Table,
    /// Per map object, whether the view shows it.
    pub seen: Vec<bool>,
}

/// The live part of `loaded`'s first observation (the module's documentation), the objects it
/// is drawn with `art` (a map file's, `MapArt::from_raw` of `loaded`'s file; since E24 M8 T2b3b2
/// play's as its frames told them, [`ToldArt`]), the game's templates `templates` (`Objects.txt`:
/// a random monster's picture), towns' pictures `town_art` (`[map.towns]`) and the classes the
/// game loads the map's as `records` (`[map.records]`: the mouse-over's class rules read the
/// game's, 219 a garrison's 33 and 220 a mine's 53, as the tiles' records do) under `rules`.
///
/// # Errors
/// [`Refused::NoStart`], [`Refused::Cut`]; [`Refused::Setup`] (`art` is not of `loaded`'s map,
/// or a file's with no file loaded); an object the file does not hold where the view shows it; a
/// hero of no known type; a player the view does not list.
pub fn start(
    loaded: &Loaded,
    art: Art<'_>,
    templates: &[ObjectTemplate],
    town_art: &TownArt,
    records: &Records,
    rules: &GameRuleset,
) -> Result<Start, Refused> {
    let observation = loaded.first()?;
    let colour = |player: u8| {
        observation
            .players
            .get(usize::from(player))
            .map(|p| i64::from(p.colour))
            .ok_or(Refused::Player(player))
    };
    let numbered = (rules, &loaded.creatures);
    let shown = match (art, &loaded.file) {
        (Art::File(art), Some(file)) => file_shown(
            file,
            art,
            observation,
            (numbered, templates, town_art),
            &colour,
        )?,
        (Art::Told(told), _) => {
            told_shown(told, observation, (numbered, templates, town_art), &colour)?
        }
        (Art::File(_), None) => return Err(Refused::Setup),
    };
    let art = art.map();
    let Shown {
        defs,
        drawn,
        owners,
        views,
        seen,
        gone,
    } = shown;
    let classes: Vec<Value> = drawn.iter().map(|&(c, s)| pair(c, s)).collect();
    let mut heroes = Vec::new();
    for hero in &observation.adventure.heroes {
        let class = observation
            .heroes
            .iter()
            .find(|info| info.id == hero.id)
            .and_then(|info| rules.core().hero_type(Handle::from_raw(info.hero_type)))
            .ok_or(Refused::Hero(hero.id))?
            .class;
        let owner = colour(hero.owner)?;
        let (boat, flag) = hero.boat.map_or((-1, -1), |kind| (i64::from(kind), owner));
        let p = hero.pos;
        heroes.push(row(&[
            i64::from(p.x),
            i64::from(p.y),
            i64::from(p.level),
            int(class.index()),
            i64::from(hero.facing % 8),
            owner,
            boat,
            flag,
        ]));
    }
    let boats = observation
        .adventure
        .boats
        .iter()
        .map(|b| {
            let p = b.tile;
            row(&[
                i64::from(p.x),
                i64::from(p.y),
                i64::from(p.level),
                i64::from(b.kind),
                i64::from(b.facing),
            ])
        })
        .collect();
    let mut table = Table::new();
    table.insert(
        "viewer".to_string(),
        Value::Integer(colour(observation.adventure.viewer)?),
    );
    table.insert("defs".to_string(), Value::Array(defs));
    table.insert("classes".to_string(), Value::Array(classes));
    table.insert("owners".to_string(), Value::Array(owners));
    table.insert("heroes".to_string(), Value::Array(heroes));
    table.insert("boats".to_string(), Value::Array(boats));
    table.insert("explored".to_string(), explored(observation, art));
    if !gone.is_empty() {
        table.insert("gone".to_string(), Value::Array(gone));
    }
    // The panels (E24 M4 T3b1, design §5.10).
    let picks = loaded.live.as_ref().and_then(|l| l.picks);
    let numbered = (rules, &loaded.creatures);
    panels::insert(&mut table, observation, picks, art, numbered);
    // The mouse-over's facts (E24 M4 T3b2, design §5.11).
    let sight = hover::Sight {
        creatures: &loaded.creatures,
        views,
        classes: drawn
            .iter()
            .map(|&(c, s)| (records.game_class(c), s))
            .collect(),
        selected: None,
    };
    let facts = hover::table(observation, picks, art, rules, &sight);
    table.insert("hover".to_string(), Value::Table(facts));
    Ok(Start { table, seen })
}

/// The art the view `observation` was told (E24 M8 T2b3a, [`ToldArt::of`]), with the objects added
/// in play it shows (E24 M8 T9, the review's R3-7: a creature month's monsters, dug Holes; no
/// picture of the map's is told for one) and its random dwellings as what they became
/// ([`changes::resolve_dwellings`]), drawn from the game's `templates` under `rules`, the
/// creatures numbered by `creatures`.
///
/// # Errors
/// [`ToldArt::of`]'s.
pub fn told(
    observation: &GameObservation,
    (rules, creatures, templates): (&GameRuleset, &Creatures, &[ObjectTemplate]),
) -> Result<ToldArt, ArtError> {
    let mut told = ToldArt::of(&observation.adventure)?;
    let by = changes::Drawing {
        rules,
        creatures,
        templates,
        towns: None,
    };
    changes::resolve_dwellings(&mut told, 0, by);
    changes::add_missing(&mut told, &observation.adventure.objects, by);
    Ok(told)
}

/// What a view shows of a map's objects, one each by the art's index (E24 M8 T2b3b2: a file's
/// objects or those its frames told), as [`start`]'s table gives them.
struct Shown<'a> {
    /// Each one's DEF.
    defs: Vec<Value>,
    /// Each one's class and subclass as drawn.
    drawn: Vec<(u32, u32)>,
    /// Each one's owner's colour, -1 for none.
    owners: Vec<Value>,
    /// The view's object each one is, where the view shows it.
    views: Vec<Option<&'a Object>>,
    /// Whether the view shows it.
    seen: Vec<bool>,
    /// The ones off the map (`live.toml`'s `gone`), by index in the map's order.
    gone: Vec<Value>,
}

/// The rules and creature numbers, the game's templates and the towns' pictures a start draws a
/// shown object's picture by.
type Pictured<'a> = (
    (&'a GameRuleset, &'a Creatures),
    &'a [ObjectTemplate],
    &'a TownArt,
);

/// What the view `observation` shows of the map file `file`'s objects (its art `art`): each by
/// the import's entry it is ([`find`]: type, anchor and masks, or drawn when the game was built),
/// an object the import kept that covers a tile the view explored and that it does not show gone
/// ([`takeable`], [`covers`]); one it does not show drawn as the file has it (a town by its
/// buildings at a new game's start, design §2.9), its owner the file's.
///
/// # Errors
/// [`Refused::Setup`]: `art` is not the file's; [`Refused::Object`]: the view shows an object the
/// file does not hold; [`Refused::Player`].
fn file_shown<'a>(
    file: &MapFile,
    art: &MapArt,
    observation: &'a GameObservation,
    pictured: Pictured<'_>,
    colour: &dyn Fn(u8) -> Result<i64, Refused>,
) -> Result<Shown<'a>, Refused> {
    let (numbered, _, town_art) = pictured;
    // An art of another map (its objects not the file's) would index past the file's below.
    if art.objects.len() != file.raw.objects.len() {
        return Err(Refused::Setup);
    }
    let count = art.objects.len();
    let class = |index: usize| objects::template(art, index).map(|t| t.class);
    let kept = kept(art);
    let entries = &file.setup.map.objects;
    if kept.len() != entries.len() {
        return Err(Refused::Setup);
    }
    let mut defs: Vec<Value> = Vec::with_capacity(count);
    let mut drawn: Vec<(u32, u32)> = Vec::with_capacity(count);
    for index in 0..count {
        let (mut def, (c, s)) = objects::template(art, index)
            .map_or((String::new(), (0, 0)), |t| {
                (t.def.clone(), (t.class, t.subclass))
            });
        // A town the view does not show: its picture at a new game by the map's buildings, as
        // the capture's (design §2.9; E24 M4 T3b2), the view's below for one it shows.
        if let (TOWN_CLASS, Some(Body::Town(town))) =
            (c, file.raw.objects.get(index).map(|o| &o.body))
            && let Some(picture) = town_art.picture(s, built_at_start(&town.buildings))
        {
            def = picture.into();
        }
        defs.push(Value::String(def));
        drawn.push((c, s));
    }
    let mut views: Vec<Option<&Object>> = vec![None; count];
    let mut owners: Vec<Value> = (file.raw.objects.iter())
        .map(|o| Value::Integer(owner(&o.body).map_or(-1, i64::from)))
        .collect();
    let mut seen = vec![false; count];
    let mut taken = vec![false; entries.len()];
    let shift = |id: Option<ObjectTypeId>| drawn_shift(numbered.0, id);
    for object in &observation.adventure.objects {
        let k = find(entries, &taken, object, &shift).ok_or_else(|| {
            let a = object.anchor;
            Refused::Object(object.object_type, [a.x, a.y, u16::from(a.level)])
        })?;
        taken[k] = true;
        let index = kept[k];
        seen[index] = true;
        views[index] = Some(object);
        owners[index] = Value::Integer(object.owner.map_or(Ok(-1), colour)?);
        if let Some((def, c, s)) = drawn_as(observation, object, class(index), pictured) {
            defs[index] = Value::String(def);
            drawn[index] = (c, s);
        }
    }
    let bits = (
        &observation.adventure.explored[..],
        usize::from(observation.adventure.stride),
    );
    let gone: Vec<Value> = (0..entries.len())
        .filter(|&k| !taken[k] && takeable(&entries[k]))
        .filter(|&k| covers(&entries[k], bits, art))
        .map(|k| Value::Integer(int(kept[k])))
        .collect();
    Ok(Shown {
        defs,
        drawn,
        owners,
        views,
        seen,
        gone,
    })
}

/// What the view `observation` shows of the objects its frames told it (`told`; E24 M8 T2b3b2,
/// *provisional*): each of the view's objects the told one it is ([`ToldArt::find`]: its type and
/// anchor, as the session tells them), drawn as the view shows it; a told typed object the view
/// does not show gone (a view is told a typed object when it shows it, so it was taken since);
/// scenery drawn as told; no owner but the view's. Since E24 M8 T9 (R3-7) an object it was not
/// told is not drawn, in place of a refused view, which ended play: the server tells every
/// object of the map's, and [`told`] adds those come in play.
///
/// # Errors
/// [`Refused::Player`].
fn told_shown<'a>(
    told: &ToldArt,
    observation: &'a GameObservation,
    pictured: Pictured<'_>,
    colour: &dyn Fn(u8) -> Result<i64, Refused>,
) -> Result<Shown<'a>, Refused> {
    let art = &told.art;
    let count = art.objects.len();
    let class = |index: usize| objects::template(art, index).map(|t| t.class);
    let (mut defs, mut drawn): (Vec<Value>, Vec<(u32, u32)>) = (0..count)
        .map(|index| {
            objects::template(art, index).map_or((Value::String(String::new()), (0, 0)), |t| {
                (Value::String(t.def.clone()), (t.class, t.subclass))
            })
        })
        .unzip();
    let mut views: Vec<Option<&Object>> = vec![None; count];
    let mut owners = vec![Value::Integer(-1); count];
    let mut seen = vec![false; count];
    for object in &observation.adventure.objects {
        // stub: MCL-STUB-71 (an object neither told nor drawn from the game's templates)
        let Some(index) = told.find(object, &seen) else {
            continue;
        };
        seen[index] = true;
        views[index] = Some(object);
        owners[index] = Value::Integer(object.owner.map_or(Ok(-1), colour)?);
        if let Some((def, c, s)) = drawn_as(observation, object, class(index), pictured) {
            defs[index] = Value::String(def);
            drawn[index] = (c, s);
        }
    }
    let gone = (art.in_order())
        .filter(|&i| told.types.get(i).copied().flatten().is_some() && !seen[i])
        .map(|i| Value::Integer(int(i)))
        .collect();
    Ok(Shown {
        defs,
        drawn,
        owners,
        views,
        seen,
        gone,
    })
}

/// What the view's object `object`, of the art's class `class`, is drawn as where its picture is
/// not its template's: a random one what it became ([`became`]), a town by its faction and its
/// view's fort and Capitol ([`town_picture`]; a random town a town of its faction, as the
/// original's copy, design §2.9): its DEF, class and subclass.
fn drawn_as(
    observation: &GameObservation,
    object: &Object,
    class: Option<u32>,
    (numbered, templates, town_art): Pictured<'_>,
) -> Option<(String, u32, u32)> {
    let town = town_picture(observation, object, town_art)
        .map(|(def, faction)| (String::from(def), TOWN_CLASS, faction));
    town.or_else(|| class.and_then(|c| became(c, object, numbered, templates)))
}

/// The picture of the town `object` (its view among `observation`'s towns) by its faction and
/// its view's fort and Capitol (`town_art`'s lists: a Capitol's, a Fort's to a Castle's, a
/// village's; design §2.9), the buildings the original's picture reads (0x4C9ADE); none for
/// another object or a faction without one; with its faction.
fn town_picture<'a>(
    observation: &GameObservation,
    object: &Object,
    town_art: &'a TownArt,
) -> Option<(&'a str, u32)> {
    let town = observation
        .towns
        .iter()
        .find(|t| Some(t.town) == object.town)?;
    town_drawn(town, town_art)
}

/// The picture of the view's town `town` by its faction, fort and Capitol (`town_art`'s lists, as
/// [`town_picture`]; E24 M7 T4d2: a build's new picture at the town screen's close, `after`);
/// none for a faction without one; with its faction.
fn town_drawn<'a>(town: &Town, town_art: &'a TownArt) -> Option<(&'a str, u32)> {
    let bit = |id: u32| 1u64 << id;
    let built =
        if town.capitol { bit(CAPITOL) } else { 0 } | if town.fort > 0 { bit(FORT) } else { 0 };
    let faction = u32::from(town.faction);
    town_art.picture(faction, built).map(|def| (def, faction))
}

/// The entry of `entries` not yet `taken` that `object` is: its type, anchor and masks; else one
/// drawn when the game was built at its anchor, or as far left of it as `shift` allows.
fn find(
    entries: &[ObjectSetup],
    taken: &[bool],
    object: &Object,
    shift: &dyn Fn(Option<ObjectTypeId>) -> Option<u16>,
) -> Option<usize> {
    let pick = |test: &dyn Fn(&ObjectSetup) -> bool| {
        (0..entries.len()).find(|&k| !taken[k] && test(&entries[k]))
    };
    pick(&|e| is(e, object, None)).or_else(|| pick(&|e| is(e, object, Some(shift))))
}

/// Whether `object` is one of the import's `entries` ([`find`]).
fn in_file(entries: &[ObjectSetup], rules: &GameRuleset, object: &Object) -> bool {
    let shift = |id: Option<ObjectTypeId>| drawn_shift(rules, id);
    find(entries, &vec![false; entries.len()], object, &shift).is_some()
}

/// Whether the import's `entry` is the object of the type `object_type` on `anchor`, as an event
/// names it (E24 M8 T9).
fn is_at(entry: &ObjectSetup, object_type: u16, anchor: h3_protocol::wire::game::Pos) -> bool {
    let e = entry.anchor;
    (e.x, e.y, e.level) == (anchor.x, anchor.y, anchor.level)
        && entry.object_type.map(ObjectTypeId::raw) == Some(object_type)
}

/// Whether `object` is the import's `entry`: without `shift` its type, anchor and masks; with it
/// drawn when the game was built at its anchor, or as far left of it as `shift` allows ([`find`]).
fn is(
    entry: &ObjectSetup,
    object: &Object,
    shift: Option<&dyn Fn(Option<ObjectTypeId>) -> Option<u16>>,
) -> bool {
    let a = object.anchor;
    let at = |shift: u16| {
        let e = entry.anchor;
        (e.x.saturating_add(shift), e.y, e.level) == (a.x, a.y, a.level)
    };
    match shift {
        None => {
            at(0)
                && entry.object_type.map(ObjectTypeId::raw) == Some(object.object_type)
                && [
                    entry.blocked.bits(),
                    entry.visitable.bits(),
                    entry.drawn.bits(),
                ] == [object.blocked.0, object.visitable.0, object.drawn.0]
        }
        Some(shift) => shift(entry.object_type).is_some_and(|s| (0..=s).any(at)),
    }
}

/// The file's objects the import kept as static ones, in order (`import_map`): each one's place
/// in the map's order, the heroes and boats left out.
fn kept(art: &MapArt) -> Vec<usize> {
    let class = |index: usize| objects::template(art, index).map(|t| t.class);
    (0..art.objects.len())
        .filter(|&i| {
            !matches!(
                class(i),
                Some(HERO_CLASS | RANDOM_HERO | HERO_PLACEHOLDER | BOAT_CLASS)
            )
        })
        .collect()
}

/// What a reveal shows of the map's objects (E24 M5 T8, the reviewer's R2-10,
/// [`crate::timeline::Sighted`]): of the import's objects (`entries`, each one's place in the
/// map's order `kept[k]`) that covered no tile the viewer had explored before it (`before`, the
/// view's bits then: the view drew the map file's there) and cover one now (`observation`'s, the
/// reveal folded in), those `observation` does not show are gone (as a start's, [`takeable`]).
/// Of the objects the reveal newly shows (`shown`, its own: on the tiles it explored and on the
/// fringe, ADV-FOG-005), those owned by a player the map's file does not name (`raw`'s) take its
/// colour; since E24 M5 T9a (`MCL-STUB-18` lifted) a random one becomes what a start's becomes
/// ([`became`]: a random monster its creature's picture by the original's number, `creatures`,
/// from the game's templates `templates`), and a monster gives the mouse-over its word (the
/// start's: the first count of the view's size word). Each as the start pairs a view's object with
/// the file's ([`find`]); one it does not pair, nothing.
pub(crate) fn sighted(
    (raw, entries, kept): (&RawMap, &[ObjectSetup], &[usize]),
    art: &MapArt,
    (rules, creatures, templates): (&GameRuleset, &Creatures, &[ObjectTemplate]),
    (observation, shown): (&GameObservation, &[Object]),
    before: &[WireU64],
) -> Sighted {
    let stride = usize::from(observation.adventure.stride);
    let now = &observation.adventure.explored;
    let shift = |id: Option<ObjectTypeId>| drawn_shift(rules, id);
    let mut sighted = Sighted::default();
    let objects = &observation.adventure.objects;
    for (entry, &index) in entries.iter().zip(kept) {
        let newly = covers(entry, (now, stride), art) && !covers(entry, (before, stride), art);
        // A blocker or an event, never in the view, stays as the file has it.
        if newly
            && takeable(entry)
            && !objects
                .iter()
                .any(|o| is(entry, o, None) || is(entry, o, Some(&shift)))
        {
            sighted.gone.push(index);
        }
    }
    let none = vec![false; entries.len()];
    for object in shown {
        let Some(&index) = find(entries, &none, object, &shift).and_then(|k| kept.get(k)) else {
            continue;
        };
        let colour = object
            .owner
            .and_then(|p| observation.players.get(usize::from(p)))
            .map(|p| p.colour);
        // One unowned now that the file gives an owner too (E24 M8 T9, R3-2: a beaten player's).
        let file = raw.objects.get(index).and_then(|o| owner(&o.body));
        if colour != file {
            sighted.owners.push((index, colour));
        }
        let class = objects::template(art, index).map(|t| t.class);
        let became = class.and_then(|c| became(c, object, (rules, creatures), templates));
        let class = became.as_ref().map_or(class, |&(_, c, _)| Some(c));
        if let Some(became) = became {
            sighted
                .pictures
                .push((index, drawn_became(became, templates)));
        }
        if let (Some(MONSTER), Some(monster)) = (class, object.monster) {
            let word = hover::first_count(monster.count_word);
            sighted
                .words
                .push((index, u32::try_from(word).unwrap_or(u32::MAX)));
        }
    }
    sighted
}

/// What a reveal shows of the objects the view was told (E24 M8 T2b3b2, *provisional*: play's
/// [`sighted`]): `told` the art with the reveal's objects told; of its typed objects that covered
/// no tile the viewer had explored before (`before`) and cover one now (`observation`'s, the
/// reveal folded in), those the view does not show are gone (a tile hidden again and shown again:
/// its objects taken meanwhile); each object the reveal newly shows (`shown`) takes its owner's
/// colour, a random one becomes what a start's becomes ([`became`]), a monster gives the
/// mouse-over its word. Each by the told object it is ([`ToldArt::find`]); one not told, nothing.
/// Since E24 M8 T9 a town is drawn by its view as a start's ([`town_picture`], where `by` names the
/// towns' pictures), and an object told before (`held` of them: hidden and shown again) loses an
/// owner it lost meanwhile.
pub(crate) fn sighted_told(
    (told, held): (&ToldArt, usize),
    by: changes::Drawing<'_>,
    (observation, shown): (&GameObservation, &[Object]),
    before: &[WireU64],
) -> Sighted {
    let changes::Drawing {
        rules,
        creatures,
        templates,
        towns,
    } = by;
    let art = &told.art;
    let stride = usize::from(observation.adventure.stride);
    let now = &observation.adventure.explored;
    let mut sighted = Sighted::default();
    let objects = &observation.adventure.objects;
    // Each object its own told one, of alike ones on one anchor too (E24 M8 T9, R3-4: two special
    // grounds, as [`told_shown`] pairs them).
    let mut in_view = vec![false; art.objects.len()];
    for object in objects {
        if let Some(i) = told.find(object, &in_view) {
            in_view[i] = true;
        }
    }
    for index in art.in_order() {
        let typed = told.types.get(index).copied().flatten().is_some();
        let newly =
            told_covers(art, index, (now, stride)) && !told_covers(art, index, (before, stride));
        if typed && newly && !in_view[index] {
            sighted.gone.push(index);
        }
    }
    let mut taken = vec![false; art.objects.len()];
    for object in shown {
        let Some(index) = told.find(object, &taken) else {
            continue;
        };
        taken[index] = true;
        let colour = object
            .owner
            .and_then(|p| observation.players.get(usize::from(p)))
            .map(|p| p.colour);
        if colour.is_some() || index < held {
            sighted.owners.push((index, colour));
        }
        let class = objects::template(art, index).map(|t| t.class);
        let town = towns.and_then(|towns| town_picture(observation, object, towns));
        let town = town.map(|(def, faction)| (String::from(def), TOWN_CLASS, faction));
        let became = || class.and_then(|c| became(c, object, (rules, creatures), templates));
        let became = town.or_else(became);
        let class = became.as_ref().map_or(class, |&(_, c, _)| Some(c));
        if let Some(became) = became {
            sighted
                .pictures
                .push((index, drawn_became(became, templates)));
        }
        if let (Some(MONSTER), Some(monster)) = (class, object.monster) {
            let word = hover::first_count(monster.count_word);
            sighted
                .words
                .push((index, u32::try_from(word).unwrap_or(u32::MAX)));
        }
    }
    sighted
}

/// Whether a tile the told object `index` covers (its template's blocked and visitable cells, as
/// [`covers`] takes an import's) is one the view's bits `explored` (`stride` words a row) hold.
fn told_covers(art: &MapArt, index: usize, (explored, stride): (&[WireU64], usize)) -> bool {
    let placed = art.objects.get(index).zip(objects::template(art, index));
    placed.is_some_and(|(object, template)| {
        let bit = |(x, y): (usize, usize)| {
            let row = usize::from(object.anchor.z) * art.size + y;
            explored
                .get(row * stride + x / 64)
                .is_some_and(|w| w.0 >> (x % 64) & 1 == 1)
        };
        (0..CELLS.1)
            .flat_map(|dy| (0..CELLS.0).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| !template.passable(dx, dy) || template.visitable(dx, dy))
            .any(|(dx, dy)| {
                let x = usize::from(object.anchor.x).checked_sub(usize::from(dx));
                let y = usize::from(object.anchor.y).checked_sub(usize::from(dy));
                x.zip(y)
                    .filter(|&(x, y)| x < art.size && y < art.size)
                    .is_some_and(bit)
            })
    })
}

/// How far right of its file's anchor a view may show an object of the type `id` that the game
/// draws when it is built: a random dwelling one column (the Angel Portal's shift, the adventure
/// lane's E08 T94a), a random monster, artifact or resource none; none for every other type.
fn drawn_shift(rules: &GameRuleset, id: Option<ObjectTypeId>) -> Option<u16> {
    let kind = id
        .and_then(|id| rules.adventure().object_type(id))
        .map(|t| &t.kind);
    match kind {
        Some(ObjectKind::RandomDwelling) => Some(1),
        Some(
            ObjectKind::Monster { levels: Some(_) }
            | ObjectKind::Artifact { classes: Some(_) }
            | ObjectKind::Pickup(Pickup::OneOf(_)),
        ) => Some(0),
        _ => None,
    }
}

/// What a random object `became` is drawn as: a dwelling its own template's picture whole (E24 M6
/// T8: the game gives it that template, 0x502B60, no copy of the random one), an artifact the
/// game's last of `templates` for it (MCL-Q3: the copy's DEF is of the artifact before it from 128
/// on), every other its DEF with its random template's masks.
fn drawn_became((def, class, subclass): (String, u32, u32), templates: &[ObjectTemplate]) -> Drawn {
    let own = match class {
        dwellings::DWELLING | dwellings::DWELLINGS => Some(def.clone()),
        visits::ARTIFACT => last_template(templates, (class, subclass)).map(|t| t.def.clone()),
        _ => None,
    };
    Drawn {
        def,
        own,
        class,
        subclass,
    }
}

/// The last of the game's `templates` of a class and subclass (0x505EA0's find).
fn last_template(templates: &[ObjectTemplate], of: (u32, u32)) -> Option<&ObjectTemplate> {
    (templates.iter().rev()).find(|t| (t.class, t.subclass) == of)
}

/// What a random object of the file's class `class` became, as the original's copy of its
/// template names it (design §2.7): its DEF, class and subclass; none for every other object and
/// for a random artifact whose draw found none. A monster's creature by the original's number
/// (`creatures`, E24 M5 T4c). Since E24 M6 T8 (R1-1) a random dwelling the game's last template of
/// its type's class and subclass ([`dwellings::class_of`]: the view's type is the drawn one's), so
/// that its visit, its names and its hint are a placed one's.
fn became(
    class: u32,
    object: &Object,
    (rules, creatures): (&GameRuleset, &Creatures),
    templates: &[ObjectTemplate],
) -> Option<(String, u32, u32)> {
    if class == RANDOM_RESOURCE {
        let kind = rules
            .adventure()
            .object_type(ObjectTypeId::from_raw(object.object_type))
            .map(|t| &t.kind);
        let Some(ObjectKind::Pickup(Pickup::Resource { resource, .. })) = kind else {
            return None;
        };
        let index = resource.index();
        return PILES.get(index).map(|def| {
            let subclass = u32::try_from(index).unwrap_or(u32::MAX);
            ((*def).to_string(), PILE, subclass)
        });
    }
    let last = |(class, subclass): (u32, u32)| {
        last_template(templates, (class, subclass)).map(|t| (t.def.clone(), class, subclass))
    };
    if (dwellings::RANDOM_DWELLING..=dwellings::RANDOM_FACTION_DWELLING).contains(&class) {
        return rules
            .adventure()
            .object_type(ObjectTypeId::from_raw(object.object_type))
            .and_then(|t| dwellings::class_of(t.key.as_str()))
            .and_then(last);
    }
    // The artifact the game drew, by its own DEF (E24 L5: `Object::artifact`; design §2.7:
    // `ava%04d.def` of its number, class 5 with it as the subclass).
    if (visits::RANDOM_ARTIFACT..=visits::RANDOM_RELIC).contains(&class) {
        return object.artifact.map(|artifact| {
            let def = alloc::format!("ava{artifact:04}.def");
            (def, visits::ARTIFACT, u32::from(artifact))
        });
    }
    if !RANDOM_MONSTERS.contains(&class) {
        return None;
    }
    let creature = |monster: &h3_protocol::wire::game::Monster| {
        last((MONSTER, u32::from(creatures.number(monster.creature))))
    };
    object.monster.as_ref().and_then(creature)
}

/// Whether the import's object `entry`, when the view does not show it though it covers a tile
/// the viewer has explored ([`covers`]), was taken off the map (the module's documentation): it
/// is no blocker and no event.
fn takeable(entry: &ObjectSetup) -> bool {
    entry.object_type.is_some() && !matches!(entry.holds, Holds::Event(_))
}

/// Whether a tile the import's object `entry` covers (its blocked, visitable and drawn tiles, as
/// the engine's `MapObject::tiles`) is one the view's bits `explored` (`stride` words a row) hold,
/// where the view would show it standing.
fn covers(entry: &ObjectSetup, (explored, stride): (&[WireU64], usize), art: &MapArt) -> bool {
    let mask =
        TileMask::from_bits(entry.blocked.bits() | entry.visitable.bits() | entry.drawn.bits());
    let explored = |(x, y): (usize, usize)| {
        let row = usize::from(entry.anchor.level) * art.size + y;
        explored
            .get(row * stride + x / 64)
            .is_some_and(|w| w.0 >> (x % 64) & 1 == 1)
    };
    // A tile off the map (left of or above it, or past its size) is none.
    mask.offsets().any(|(column, row)| {
        let x = usize::from(entry.anchor.x).checked_sub(usize::from(column));
        let y = usize::from(entry.anchor.y).checked_sub(usize::from(row));
        x.zip(y)
            .filter(|&(x, y)| x < art.size && y < art.size)
            .is_some_and(explored)
    })
}

/// The view's explored tiles as `live.toml`'s rows: per level and row, a `0` or `1` per tile.
fn explored(observation: &GameObservation, art: &MapArt) -> Value {
    let a = &observation.adventure;
    let stride = usize::from(a.stride);
    let mut rows = Vec::with_capacity(art.size * art.levels);
    for row in 0..art.size * art.levels {
        let text: String = (0..art.size)
            .map(|x| {
                let word = a.explored.get(row * stride + x / 64).map_or(0, |w| w.0);
                if word >> (x % 64) & 1 == 1 { '1' } else { '0' }
            })
            .collect();
        rows.push(Value::String(text));
    }
    Value::Array(rows)
}

/// A class and subclass as `live.toml` gives them.
fn pair(class: u32, subclass: u32) -> Value {
    row(&[i64::from(class), i64::from(subclass)])
}

/// A row of numbers.
fn row(numbers: &[i64]) -> Value {
    Value::Array(numbers.iter().map(|&n| Value::Integer(n)).collect())
}

/// A small index as a table's number.
fn int(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// What differs between two live parts' tables where the engine's start says something
/// (`ours` the engine's [`Start`], `theirs` a capture's): the viewer, the explored rows, each
/// object the view shows (its picture, by its DEF's name in any case, and its owner) and the
/// heroes and boats on explored tiles (`theirs` holds every one in the game's memory). A key
/// missing on one side differs from the other's.
#[must_use]
pub fn differences(ours: &Start, theirs: &Table) -> Vec<String> {
    let mut found = Vec::new();
    let mine = &ours.table;
    for key in ["viewer", "explored"] {
        if mine.get(key) != theirs.get(key) {
            found.push(format!("`{key}` differs"));
        }
    }
    let column = |t: &Table, key: &str| {
        t.get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    // A DEF's name in any case; an owner as it is.
    let fold = |v: Option<&Value>| {
        v.map(|v| {
            v.as_str()
                .map_or_else(|| v.clone(), |s| Value::String(s.to_ascii_lowercase()))
        })
    };
    for key in ["defs", "owners"] {
        let (a, b) = (column(mine, key), column(theirs, key));
        for (index, _) in ours.seen.iter().enumerate().filter(|(_, s)| **s) {
            if fold(a.get(index)) != fold(b.get(index)) {
                found.push(format!("object {index}: `{key}` differ"));
            }
        }
    }
    for key in ["heroes", "boats"] {
        if on_explored(mine, key) != on_explored(theirs, key) {
            found.push(format!("`{key}` on explored tiles differ"));
        }
    }
    panels::differences(mine, theirs, &mut found);
    found
}

/// The rows of `key` (`[x, y, level, …]`) on tiles `table`'s `explored` marks, in order.
fn on_explored(table: &Table, key: &str) -> Vec<Vec<i64>> {
    let rows: Vec<&str> = table
        .get("explored")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
    let size = rows.first().map_or(0, |r| r.len());
    let explored = |n: &[i64]| {
        let at = |i: usize| {
            n.get(i)
                .and_then(|&v| usize::try_from(v).ok())
                .unwrap_or(usize::MAX)
        };
        rows.get(at(2).saturating_mul(size).saturating_add(at(1)))
            .is_some_and(|r| r.as_bytes().get(at(0)) == Some(&b'1'))
    };
    let mut kept: Vec<Vec<i64>> =
        table
            .get(key)
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .map(|v| {
                        v.as_array().map_or_else(Vec::new, |r| {
                            r.iter().filter_map(Value::as_integer).collect()
                        })
                    })
                    .filter(|n| explored(n))
                    .collect()
            });
    kept.sort_unstable();
    kept
}
