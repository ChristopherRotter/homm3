//! A saved game (E27 M4 T3b; decisions 69 and 71, CLT-Q156 (a); `docs/epics/E27-design.md`
//! §37): the client's own file, the engine's adventure replay (`h3-files`' format, v20 on: the map by
//! its file and content hash, the seed, the difficulty, the players' choices, the commands and the
//! hashes) followed by the client's table (the save's name, the turn's duration, each colour's
//! human's name, starting bonus and handicap as its record chose them, [`Game`]: the names what
//! the engine's setup has no field for, the bonus and the handicap the load's screen's, the
//! engine's own in the replay's choices since its v35, E10 T15c; since version 2, E27 M4 T6,
//! each colour's town and first hero as the game drew them,
//! [`Drawn`], which the hot seat's load shows where the choice was Random; since E24 M8 the
//! humans' heroes' destinations, [`Goal`]; since E24 L2 who plays the other colours, with each
//! computer's memory, [`Computers`]), with its own [`VERSION`]. The original's save file (`game_save` 0x4BEEA0, the
//! game's whole memory) is not this one: the original's saves stay the original's (decision 8).
//!
//! - **The file** ([`Save::write`], [`Save::read`]; *provisional*): the replay's text as
//!   `h3_files::adventure::replay_to_toml` writes it, then, from the line `[save]` on, the client's
//!   table and its eight `[[save.colours]]`, red first, and a `[[save.goals]]` for each hero with a
//!   destination (E24 M8, design-m8 §8.62: a file without any reads as before); since E24 L2
//!   `computer` with the variant's word and a `[[save.computers]]` for each computer's memory, in
//!   hexadecimal (a file without them: the fair computer player, no memories). The replay part is the engine's file
//!   whole, read by `h3_files::adventure::parse_replay`; the replay names its map by the file's
//!   name in the installation's `Maps`, the folder it is resolved against ([`map`]).
//! - **The load** ([`load`]): the replay's header checked against the rules before anything is
//!   read; its map read again from the installation (`h3_files::adventure::read_map`'s checks: a
//!   relative path of plain components that stays below `Maps` once resolved, within `h3-map`'s
//!   size limit; the client writes plain names alone) and refused when its content hash or
//!   the import's version moved; imported as [`crate::begin::setup`] reads a map; the replay's
//!   choices set over the import (`Replay::setup`), a human only where the import lets one play
//!   (as the begin refuses it, E27 M3 T7) and a name only for a human; then the commands
//!   replayed through the engine (`h3_game::apply`, each as its actor's), with `Replay::verify`'s
//!   checks (the checkpoints, the final hash, the final day), the state kept ([`Loaded`]).
//!
//! Where a save is kept, its file's name and the list of them are Load Game's (T4) and Save's
//! (M5); a save is made from play (M5's Save, its host's replay).

use std::fs;
use std::io::Read;
use std::path::Path;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand, GameRuleset, GameSetup, GameState};
use h3_map::Limits;
use h3_map_client::computers::Computers;
use h3_map_client::play::Goal;
use h3_sim::adventure::replay::{MapRef, Replay, ReplayError};
use h3_view::shell::scenario::{Bonus, UNLIMITED};
use serde::Deserialize;

use crate::begin::Game;

pub mod kept;

/// The version of the client's table (`[save]`'s `version`, *provisional*): a file of another, or
/// of none, is refused (version 1's too: E27 M4 T6 added the colours' `town` and `hero`). The
/// replay part has its own (`h3_sim`'s `REPLAY_FORMAT_VERSION`), checked at the load.
pub const VERSION: i64 = 2;

/// The line that begins the client's table: the replay's text ends before it.
const TABLE: &str = "[save]";

/// The colours a table holds, red first.
const COLOURS: usize = 8;

/// The most destinations a table holds: one for each hero type's number.
const GOALS: usize = 256;

/// The handicaps (the record's: 0 none, 1 mild, 2 severe).
const HANDICAPS: u8 = 3;

/// What every save's file begins with, whatever the version: a save told from another program's
/// `*.gm?` (`crate::saves`).
pub(crate) const BEGINS: &str = "# A saved game of the h3-view shell";

/// The comment a save's file begins with (the program's name of M4 T3b, kept when the shell moved
/// to `h3-client`: a save's bytes do not change with a crate's name).
const HEADER: &str = "# A saved game of the h3-view shell (E27 M4 T3b): the engine's adventure replay\n\
                      # (h3-files' format), then the client's table from the line [save] on.\n";

/// A saved game: the engine's replay and the client's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Save {
    /// The save's name (the scenario screen's edit in its save mode, design §3.6).
    pub name: String,
    /// Each colour's human's name, red first; none for a computer's ([`Game::names`]).
    pub names: [Option<String>; 8],
    /// Each colour's starting bonus, red first ([`Game::bonuses`]).
    pub bonuses: [Bonus; 8],
    /// Each colour's handicap, red first ([`Game::handicaps`]).
    pub handicaps: [u8; 8],
    /// The turn's duration (`turndur.txt`'s record, [`Game::duration`]).
    pub duration: u8,
    /// Each colour's town and first hero as the game drew them, red first (E27 M4 T6: [`drawn`],
    /// at the save; none where the save does not tell).
    pub drawn: [Drawn; 8],
    /// The humans' heroes' destinations at the save ([`h3_map_client::play::Game::goals`]).
    pub goals: Vec<Goal>,
    /// Who plays the colours no human holds, with the computers' memories at the save
    /// ([`h3_map_client::play::Game::computers`]).
    pub computers: Computers,
    /// The engine's record of the game: its map, seed, difficulty, players' choices, commands and
    /// hashes.
    pub replay: Replay,
}

/// What the game gave a colour at its begin (E27 M4 T6, the review's item 38): its town's faction
/// and its first hero's type (by their indexes), a Random choice's draw; none where it has none.
/// The original's load shows them (the game's player records, design §3.14); the bonus is the
/// record's choice (the engine's draw, `GameState::bonus` since E10 T15a, is not read here).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Drawn {
    /// The town's faction.
    pub town: Option<u8>,
    /// The first hero's type.
    pub hero: Option<u8>,
}

impl Save {
    /// The save named `name` of `game` and its engine's `replay` (the record of the game `game`
    /// began, its map named by [`map`]), no draws told ([`Save::with_drawn`]).
    #[must_use]
    pub fn of(name: &str, game: &Game, replay: Replay) -> Self {
        Self {
            name: name.to_owned(),
            names: game.names.clone(),
            bonuses: game.bonuses,
            handicaps: game.handicaps,
            duration: game.duration,
            drawn: [Drawn::default(); COLOURS],
            goals: Vec::new(),
            computers: game.computers.clone(),
            replay,
        }
    }

    /// The save with each colour's draws `drawn` ([`drawn`]: the game's at the save).
    #[must_use]
    pub const fn with_drawn(mut self, drawn: [Drawn; 8]) -> Self {
        self.drawn = drawn;
        self
    }

    /// The save with the heroes' destinations `goals`.
    #[must_use]
    pub fn with_goals(mut self, goals: &[Goal]) -> Self {
        self.goals = goals.to_vec();
        self
    }

    /// The save with who plays the colours no human holds, their memories with them.
    #[must_use]
    pub fn with_computers(mut self, computers: &Computers) -> Self {
        self.computers = computers.clone();
        self
    }

    /// The save's file: the replay's text, then the client's table ([`Save::read`]).
    ///
    /// # Errors
    /// The replay's writer's (none for a replay the engine recorded).
    pub fn write(&self) -> Result<String, String> {
        let replay =
            h3_files::adventure::replay_to_toml(&self.replay).map_err(|e| e.to_string())?;
        let mut text = String::from(HEADER);
        text.push_str(&replay);
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&format!(
            "\n{TABLE}\nversion = {VERSION}\nname = {}\nduration = {}\ncomputer = \"{}\"\n",
            quoted(&self.name),
            self.duration,
            self.computers.name()
        ));
        for colour in 0..COLOURS {
            text.push_str("\n[[save.colours]]\n");
            if let Some(name) = &self.names[colour] {
                text.push_str(&format!("name = {}\n", quoted(name)));
            }
            text.push_str(&format!(
                "bonus = \"{}\"\nhandicap = {}\n",
                word(self.bonuses[colour]),
                self.handicaps[colour]
            ));
            let Drawn { town, hero } = self.drawn[colour];
            for (key, value) in [("town", town), ("hero", hero)] {
                if let Some(value) = value {
                    text.push_str(&format!("{key} = {value}\n"));
                }
            }
        }
        for Goal { colour, hero, to } in &self.goals {
            text.push_str(&format!(
                "\n[[save.goals]]\ncolour = {colour}\nhero = {hero}\nto = {to:?}\n"
            ));
        }
        for (colour, memory) in &self.computers.memories {
            text.push_str(&format!(
                "\n[[save.computers]]\ncolour = {colour}\nmemory = \"{}\"\n",
                hexadecimal(memory)
            ));
        }
        Ok(text)
    }

    /// The save of a file's `text` ([`Save::write`]'s format): the replay's text up to the line
    /// `[save]`, the client's table from it on: its `version` the [`VERSION`], the `name`, the
    /// `duration` (at most unlimited's), eight `colours`, each with a `bonus` (`artifact`, `gold`,
    /// `resource` or `random`), a `handicap` (0 to 2), for a human's its `name`, and the `town`
    /// and `hero` the game drew, where it drew them ([`Drawn`]); the `goals`, at most a hero type's
    /// number of them, each a `colour`, a `hero` and the tile `to`; the `computer` that plays the
    /// other colours, by its word (none, a save of before E24 L2: the fair one), and the `computers`'
    /// memories, at most one a colour, each a `colour` and its `memory`.
    ///
    /// # Errors
    /// No line `[save]`; the table not TOML, of another version or none, not as above; the
    /// replay's text not the engine's format.
    pub fn read(text: &str) -> Result<Self, String> {
        let at = table_start(text)
            .ok_or_else(|| format!("no line `{TABLE}`: not a saved game of this client"))?;
        let (replay, table) = text.split_at(at);
        let file: toml::Table = toml::from_str(table).map_err(|e| format!("[save]: {e}"))?;
        let version = file
            .get("save")
            .and_then(toml::Value::as_table)
            .and_then(|t| t.get("version"))
            .map(toml::Value::as_integer);
        match version {
            Some(Some(VERSION)) => {}
            Some(Some(v)) => {
                return Err(format!(
                    "[save]: version {v}: this client reads version {VERSION}"
                ));
            }
            _ => return Err(String::from("[save]: no `version` number")),
        }
        let file: File = toml::from_str(table).map_err(|e| format!("[save]: {e}"))?;
        let table = file.save;
        if table.duration > UNLIMITED {
            return Err(format!(
                "[save]: duration {}, past unlimited's {UNLIMITED}",
                table.duration
            ));
        }
        let colours: [Colour; COLOURS] = table
            .colours
            .try_into()
            .map_err(|c: Vec<Colour>| format!("[save]: {} colours, not {COLOURS}", c.len()))?;
        let mut bonuses = [Bonus::Random; COLOURS];
        let mut handicaps = [0; COLOURS];
        for (colour, entry) in colours.iter().enumerate() {
            bonuses[colour] = bonus(&entry.bonus)
                .ok_or_else(|| format!("[save]: colour {colour}: bonus `{}`", entry.bonus))?;
            if entry.handicap >= HANDICAPS {
                return Err(format!(
                    "[save]: colour {colour}: handicap {}",
                    entry.handicap
                ));
            }
            handicaps[colour] = entry.handicap;
        }
        if table.goals.len() > GOALS {
            return Err(format!("[save]: {} goals, past {GOALS}", table.goals.len()));
        }
        let goals = table.goals.iter().map(|g| Goal {
            colour: g.colour,
            hero: g.hero,
            to: g.to,
        });
        let mut computers = match &table.computer {
            None => Computers::default(),
            Some(word) => Computers::told(word).map_err(|e| format!("[save]: {e}"))?,
        };
        if table.computers.len() > COLOURS {
            let n = table.computers.len();
            return Err(format!("[save]: {n} computers, past {COLOURS}"));
        }
        for ComputerEntry { colour, memory } in &table.computers {
            let memory = bytes(memory)
                .ok_or_else(|| format!("[save]: colour {colour}: its memory does not read"))?;
            computers.memories.push((*colour, memory));
        }
        let replay = h3_files::adventure::parse_replay(replay).map_err(|e| e.to_string())?;
        Ok(Self {
            goals: goals.collect(),
            computers,
            name: table.name,
            drawn: colours.each_ref().map(|c| Drawn {
                town: c.town,
                hero: c.hero,
            }),
            names: colours.map(|c| c.name),
            bonuses,
            handicaps,
            duration: table.duration,
            replay,
        })
    }
}

/// The byte where the line `[save]` begins in `text`, if it has one.
fn table_start(text: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == TABLE {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// The client's table as [`Save::read`] takes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    save: Table,
}

/// The `[save]` table.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    /// Checked before (a number of any version).
    #[serde(rename = "version")]
    _version: i64,
    name: String,
    duration: u8,
    colours: Vec<Colour>,
    #[serde(default)]
    goals: Vec<GoalEntry>,
    #[serde(default)]
    computer: Option<String>,
    #[serde(default)]
    computers: Vec<ComputerEntry>,
}

/// A computer's memory in the table ([`Computers::memories`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ComputerEntry {
    colour: u8,
    memory: String,
}

/// A hero's destination in the table ([`Goal`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoalEntry {
    colour: u8,
    hero: u8,
    to: [u8; 3],
}

/// A colour's entry of the table.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Colour {
    #[serde(default)]
    name: Option<String>,
    bonus: String,
    handicap: u8,
    #[serde(default)]
    town: Option<u8>,
    #[serde(default)]
    hero: Option<u8>,
}

/// `bytes` in hexadecimal, two digits each.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes of hexadecimal `text` ([`hexadecimal`]); none for another text.
fn bytes(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = (text.chars())
        .map(|c| c.to_digit(16).and_then(|d| u8::try_from(d).ok()))
        .collect();
    let digits = digits.filter(|d| d.len() % 2 == 0)?;
    Some(digits.chunks(2).map(|d| d[0] << 4 | d[1]).collect())
}

/// A bonus's word in the file.
const fn word(bonus: Bonus) -> &'static str {
    match bonus {
        Bonus::Artifact => "artifact",
        Bonus::Gold => "gold",
        Bonus::Resource => "resource",
        Bonus::Random => "random",
    }
}

/// The bonus of a file's `text`, none for another word.
pub(crate) fn bonus(text: &str) -> Option<Bonus> {
    [Bonus::Artifact, Bonus::Gold, Bonus::Resource, Bonus::Random]
        .into_iter()
        .find(|b| word(*b) == text)
}

/// `text` as a TOML basic string: `"` and `\` escaped, each control character as `\uXXXX`.
pub(crate) fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// The most bytes a save file may hold (E27 M4 T6, the review's item 20 and B3, *provisional*):
/// the list reads every save of its folder (up to `crate::saves::MOST`), so a larger file is
/// refused by its size before it is read (listed as broken, its Load refused). The scores and
/// settings files, one each, have none.
pub const MOST_BYTES: u64 = 64 << 20;

/// Each colour's town and first hero as the game `state` begun from `setup` drew them, red first
/// (E27 M4 T6, the review's item 38), by their indexes: play's [`h3_map_client::play::drawn`]
/// (moved there at E27 M5 T1a for the restart): the player's faction (`GameState::player_tavern`'s,
/// a Random choice's draw, TWN-SET-001) and the type of the hero its hero choice gave: the
/// player's first random hero (TWN-SET-008), else its main town's generated one (TWN-SET-009),
/// a pick's or the draw's.
#[must_use]
pub fn drawn(setup: &GameSetup, state: &GameState) -> [Drawn; 8] {
    let mut drawn = [Drawn::default(); COLOURS];
    for start in h3_map_client::play::drawn(setup, state) {
        if let Some(slot) = drawn.get_mut(usize::from(start.colour)) {
            *slot = Drawn {
                town: start.town.and_then(|f| u8::try_from(f.index()).ok()),
                hero: start.hero.and_then(|h| u8::try_from(h.index()).ok()),
            };
        }
    }
    drawn
}

/// The save file at `path`, read whole ([`Save::read`]) when it holds at most [`MOST_BYTES`]
/// (its size checked before it is read, and the read stopped past it).
///
/// # Errors
/// The file does not read, is larger, or is not a save.
pub fn read_file(path: &Path) -> Result<Save, String> {
    let named = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = fs::File::open(path).map_err(|e| named(&e))?;
    let size = file.metadata().map_err(|e| named(&e))?.len();
    let over = |size: u64| named(&format!("{size} bytes, past a save's most, {MOST_BYTES}"));
    if size > MOST_BYTES {
        return Err(over(size));
    }
    let mut text = String::new();
    file.take(MOST_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|e| named(&e))?;
    // Grown since its size was read.
    let read = u64::try_from(text.len()).unwrap_or(u64::MAX);
    if read > MOST_BYTES {
        return Err(over(read));
    }
    Save::read(&text).map_err(|e| named(&e))
}

/// Writes `save` to `path` whole or not at all (as the settings file: a sibling renamed over it).
///
/// # Errors
/// The save's writer's, or the file does not write.
pub fn write_file(path: &Path, save: &Save) -> Result<(), String> {
    write_save(path, save).map_err(|e| e.message)
}

/// Why a save was not written ([`write_save`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unwritten {
    /// The drive had no room for it (the system's `StorageFull` or `QuotaExceeded`: E27 M5 T4b,
    /// Save's GENRLTXT 709).
    pub no_room: bool,
    /// What went wrong, the file named.
    pub message: String,
}

/// [`write_file`], telling a want of room apart (E27 M5 T4b: Save in play).
///
/// # Errors
/// The save's writer's, or the file does not write ([`Unwritten::no_room`] when the drive is
/// full).
pub fn write_save(path: &Path, save: &Save) -> Result<(), Unwritten> {
    write_save_by(path, save, h3_battle_client::writes::write_whole)
}

/// [`write_save`] with the file written by `write` (E27 M5 T7, B7: a test's want of room;
/// *provisional*, the agent's name).
///
/// # Errors
/// As [`write_save`].
pub fn write_save_by(
    path: &Path,
    save: &Save,
    write: impl FnOnce(&Path, &str) -> std::io::Result<()>,
) -> Result<(), Unwritten> {
    let text = save.write().map_err(|message| Unwritten {
        no_room: false,
        message,
    })?;
    write(path, &text).map_err(|e| Unwritten {
        no_room: no_room(e.kind()),
        message: format!("{}: {e}", path.display()),
    })
}

/// Whether an error of `kind` is the drive's want of room.
fn no_room(kind: std::io::ErrorKind) -> bool {
    matches!(
        kind,
        std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded
    )
}

/// The checkpoints' spacing of a save made from play (the made saves', `crate::saves`).
pub const CHECKPOINT_EVERY: u32 = 10;

/// Play's game recorded at a save (E27 M5 T4b): its engine's replay and its state after the
/// commands it played.
#[derive(Debug)]
pub struct Recorded {
    /// The replay: the map by its file in the installation's `Maps`, the setup's choices, the
    /// seed and the commands, recorded by the engine (`Replay::record_commands`).
    pub replay: Replay,
    /// The state after the commands, as a load replays them ([`load`]'s checks).
    pub state: GameState,
    /// The map's file in the installation's `Maps`.
    pub file: String,
}

/// Play's game `game` (its setup, seed and the commands it played: play's `Game` at Save,
/// `HotSeat::saved`) recorded over the installation `install`'s map under `rules`: the engine's
/// replay of it, then its commands replayed as a load replays them, so a save of it loads.
///
/// # Errors
/// The map is not one of the installation's `Maps` or does not read, the engine refuses the
/// setup or a command, or the replay does not check (as [`load`]'s).
pub fn recorded(
    game: &h3_map_client::play::Game,
    install: &Path,
    rules: &GameRuleset,
) -> Result<Recorded, String> {
    let file = file_of(game, install)?;
    let map_ref = map(install, &file)?;
    let (replay, state) = engine(game, map_ref, rules).map_err(|e| format!("{file}: {e}"))?;
    Ok(Recorded {
        replay,
        state,
        file,
    })
}

/// The file in the installation `install`'s `Maps` play's game `game` is on.
///
/// # Errors
/// Its map is none of them.
fn file_of(game: &h3_map_client::play::Game, install: &Path) -> Result<String, String> {
    let maps = install.join(h3_battle_client::maps::MAPS);
    let file = game.map.strip_prefix(&maps).ok().and_then(Path::to_str);
    file.map(str::to_owned)
        .ok_or_else(|| format!("{}: not a map of {}", game.map.display(), maps.display()))
}

/// Play's game `game` recorded as [`recorded`]'s from what its host holds of it (E24 L2): its
/// journal's replay, the map named as a save names it, and its state; no command run again (a game
/// against computers has thousands: a month on the largest map took a second or more).
///
/// # Errors
/// The map is not one of the installation's `Maps` or does not read.
pub fn standing(
    game: &h3_map_client::play::Game,
    held: h3_map_client::play::Standing,
    install: &Path,
) -> Result<Recorded, String> {
    let file = file_of(game, install)?;
    let mut replay = held.replay;
    replay.map = map(install, &file)?;
    Ok(Recorded {
        replay,
        state: held.state,
        file,
    })
}

/// Play's game `game` on the map `map_ref` recorded by the engine under `rules`, then replayed
/// ([`recorded`]).
///
/// # Errors
/// The engine refuses the setup or a command, or the replay does not check.
fn engine(
    game: &h3_map_client::play::Game,
    map_ref: MapRef,
    rules: &GameRuleset,
) -> Result<(Replay, GameState), Box<dyn std::error::Error>> {
    let replay = Replay::record_commands(
        rules,
        (&game.setup, map_ref),
        game.seed,
        game.played.clone(),
        CHECKPOINT_EVERY,
    )?;
    let state = replay.play(rules, &game.setup)?;
    Ok((replay, state))
}

impl Recorded {
    /// The humans still playing (`game_save_dialog` 0x41819E: a player not out, +0x1F636, and
    /// human), the original's `.GM<n>` (CLT-Q169 (b): its profile's; the client's counts the
    /// humans at the begin).
    #[must_use]
    pub fn humans_playing(&self) -> usize {
        let state = &self.state;
        (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .filter(|&p| state.human(p) == Some(true) && state.defeated(p).is_none())
            .count()
    }

    /// The save named `name` of play's game `game` so recorded, each colour's starting bonus and
    /// handicap `table`'s (the begin's records; the engine's are in the setup since E10 T15c),
    /// the draws its state shows ([`drawn`]).
    #[must_use]
    pub fn save(
        &self,
        name: &str,
        game: &h3_map_client::play::Game,
        (bonuses, handicaps): ([Bonus; 8], [u8; 8]),
    ) -> Save {
        let begun = Game {
            file: self.file.clone(),
            setup: game.setup.clone(),
            names: game.names.clone(),
            bonuses,
            handicaps,
            duration: game.duration,
            computers: game.computers.begun(),
        };
        Save::of(name, &begun, self.replay.clone())
            .with_drawn(drawn(&game.setup, &self.state))
            .with_goals(&game.goals)
            .with_computers(&game.computers)
    }
}

/// How a save's replay names the installation's map `file` (the file's name in `Maps`, the folder
/// [`load`] resolves it against): the name, the file's content hash, the import's version.
///
/// # Errors
/// Not a relative path that stays below `install`'s `Maps` (`h3_files`' `check_map_path`: its
/// plain components, resolved there), the file does not read, or is over `h3-map`'s size limit.
pub fn map(install: &Path, file: &str) -> Result<MapRef, String> {
    h3_files::adventure::read_map(&install.join(h3_battle_client::maps::MAPS), file)
        .map(|(_, map)| map)
        .map_err(|e| e.to_string())
}

/// A game loaded: begun again as the save's, its state after the save's commands.
#[derive(Debug)]
pub struct Loaded {
    /// The game as [`crate::begin::game`] makes one: the map's file, the setup rebuilt and
    /// validated, the client's table.
    pub game: Game,
    /// The game's state after the save's commands, replayed by the engine.
    pub state: GameState,
    /// The save's seed (its replay's: the game's, which play restores it with; E27 M5 T1a).
    pub seed: u64,
    /// The save's commands, each with its actor, in order (its replay's; E27 M5 T1a).
    pub played: Vec<(Actor, GameCommand)>,
    /// The heroes' destinations ([`Save::goals`]).
    pub goals: Vec<Goal>,
    /// Who plays the colours no human holds, with the memories ([`Save::computers`]).
    pub computers: Computers,
}

/// Who is human in a loaded game, as the scenario screen's Load hands it on (E27 M4 T6): the
/// save's humans played (E27 M5 T5a: [`Loaded::played_as`]); others wait for the engine's step
/// that sets a loaded game's humans (`CLT-STUB-13`, narrowed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Humans {
    /// The hot seat's load (E27 M4 T5b1, CLT-Q160 (a)): the names by the colour each holds, red
    /// first; the colours they hold the humans, every other the computer's.
    Named([Option<String>; 8]),
    /// A single load (CLT-Q170 (a); `scenario_load_begin`, design §41.1: the local record's colour
    /// set to the loaded game's current player): the colour whose turn it is the only human,
    /// every other the computer's (a hot seat's save played on alone).
    Alone(u8),
}

impl Loaded {
    /// The loaded game as play takes it (E27 M5 T1a, decision 82: `h3_map_client::play::Game`
    /// with its commands, [`h3_map_client::play::Game::played`]): the map the installation copy
    /// `install` holds, the save's setup (its humans the save's), names, turn's duration and seed,
    /// and its commands, which play re-runs before it goes on. A load whose names change the
    /// humans waits for the engine's step (`CLT-STUB-13`, narrowed: [`Loaded::played_as`]).
    #[must_use]
    pub fn for_play(&self, install: &Path) -> h3_map_client::play::Game {
        h3_map_client::play::Game {
            played: self.played.clone(),
            goals: self.goals.clone(),
            computers: self.computers.clone(),
            loaded: true,
            ..self.game.for_play(install, self.seed)
        }
    }

    /// The loaded game as play takes it ([`Loaded::for_play`]) when the load's `humans` are the
    /// save's (E27 M5 T5a, decision 82): the colours a human holds after the load ([`Humans`]:
    /// the hot seat's names' colours, a single load's current player alone) exactly the setup's
    /// humans; a hot seat's names then the game's (the original's records take the screen's
    /// names, CLT-Q160 (a); *provisional*). None where the load changes them (a hot-seat save
    /// loaded single, fewer or more names than its humans): the engine has no step that sets a
    /// loaded game's humans (`CLT-STUB-13`, narrowed). No humans told (no player's turn runs in
    /// the loaded game) play it as saved.
    #[must_use]
    pub fn played_as(
        &self,
        install: &Path,
        humans: Option<&Humans>,
    ) -> Option<h3_map_client::play::Game> {
        let saved = self
            .game
            .setup
            .players
            .iter()
            .filter(|p| p.human)
            .fold(0u8, |set, p| set | 1 << (p.colour & 7));
        let names = match humans {
            None => None,
            Some(Humans::Alone(colour)) => (saved == 1 << (colour & 7)).then_some(None)?,
            Some(Humans::Named(names)) => {
                let held = (0..8u8)
                    .filter(|&c| names[usize::from(c)].is_some())
                    .fold(0u8, |set, c| set | 1 << c);
                (saved == held).then(|| Some(names.clone()))?
            }
        };
        let mut game = self.for_play(install);
        if let Some(names) = names {
            game.names = names;
        }
        Some(game)
    }

    /// Who is human after the load: the hot seat's `names` where its Load handed them on, else
    /// a single load's (the colour whose turn runs in the loaded game; none where none does).
    #[must_use]
    pub fn humans(&self, names: Option<[Option<String>; 8]>) -> Option<Humans> {
        if let Some(names) = names {
            return Some(Humans::Named(names));
        }
        let state = &self.state;
        (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .find(|&p| state.is_acting(p))
            .and_then(|p| state.colour(p))
            .map(Humans::Alone)
    }
}

/// `save`'s game under `rules` over the installation `install`'s map (the module's docs).
///
/// # Errors
/// The save's replay does not fit the rules, its map is missing or not the one it names, the
/// import fails, a choice is refused (a human where the map lets none play, a name for a
/// computer's colour, the engine's refusal of the setup), a command is rejected, or a hash or the
/// day differs.
pub fn load(save: &Save, install: &Path, rules: &GameRuleset) -> Result<Loaded, String> {
    let replay = &save.replay;
    let refused = |e: ReplayError| format!("the save's replay: {e}");
    // The rules first: a save of other rules is refused before its map is read (as the engine's
    // `verify_file`).
    replay.header.check(rules).map_err(refused)?;
    // The map by its name and hash before its bytes are parsed.
    let (bytes, map) = h3_files::adventure::read_map(
        &install.join(h3_battle_client::maps::MAPS),
        &replay.map.path,
    )
    .map_err(|e| e.to_string())?;
    if map.content_hash != replay.map.content_hash {
        return Err(refused(ReplayError::Incompatible("map.hash")));
    }
    if map.import_version != replay.map.import_version {
        return Err(refused(ReplayError::Incompatible("map.import_version")));
    }
    let raw = h3_map::read(&bytes, &Limits::default())
        .map_err(|e| format!("{}: {e}", replay.map.path))?;
    let import = h3_map::import(&raw, rules).map_err(|e| format!("the import: {e}"))?;
    // The import's `human` the only may-be-human mark, which the engine cannot check again (as
    // `begin::setup`).
    for choices in replay.players.iter().filter(|c| c.human) {
        if !import
            .players
            .iter()
            .any(|p| p.colour == choices.colour && p.human)
        {
            return Err(format!(
                "the save makes colour {} human, which the map gives the computer alone",
                choices.colour
            ));
        }
    }
    let setup = replay.setup(&import).map_err(refused)?;
    for (colour, name) in save.names.iter().enumerate() {
        let human = setup
            .players
            .iter()
            .any(|p| usize::from(p.colour & 7) == colour && p.human);
        if name.is_some() && !human {
            return Err(format!(
                "the save names colour {colour}, which no human holds"
            ));
        }
    }
    let state = replay.play(rules, &setup).map_err(refused)?;
    Ok(Loaded {
        game: Game {
            file: replay.map.path.clone(),
            setup,
            names: save.names.clone(),
            bonuses: save.bonuses,
            handicaps: save.handicaps,
            duration: save.duration,
            computers: save.computers.begun(),
        },
        state,
        seed: replay.seed,
        played: replay.commands.clone(),
        goals: save.goals.clone(),
        computers: save.computers.clone(),
    })
}

#[cfg(test)]
mod tests;
