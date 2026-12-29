//! The load mode's saves (E27 M4 T4b1; `docs/epics/E27-design.md` §3.3, §37, §39): the client's
//! saved games ([`crate::save`]) in its own folder, listed with their map's header, as the
//! original lists its `games` folder's `*.gm?` (`scenario_list_build` 0x582B40; never the
//! original's folder: decision 8).
//!
//! - **The folder**: `games` in the player's folder, beside the settings', the keys' and the
//!   scores' files, or in the working directory when saves of the client's lie there ([`folder()`];
//!   the window's `--games` names another); a save's file `<name>.GM<n>` as the original's
//!   (`game_save_dialog` 0x418160: `.GM` and the count of humans still playing), so the list's rows
//!   show the same names. Up to 5 000 files of the pattern `*.gm?` (any case), as the original's
//!   search, read in the order of their names.
//! - **An entry** ([`entry`]): the map the save's replay names, read from the installation's `Maps`
//!   as a new game's list reads it (`h3_battle_client::maps::entry`: its header and heroes), the save's file's
//!   name, its difficulty and its file's last-write time ([`Saved`]); for the hot seat's load (E27
//!   M4 T5b1) the colours it holds as human, each colour's choices (the replay's players' faction
//!   and hero, the table's bonus and handicap) and the turn's duration ([`saved`]).
//! - **A save the client cannot list** (the task's call): a file that does not read as a save,
//!   whose replay's header the rules refuse (other packs, profile, rules' hashes or state hash
//!   versions: `ReplayHeader::check`), or whose map is missing or moved (its content hash or
//!   import version), or past a save's most bytes (`crate::save::MOST_BYTES`, E27 M4 T6): listed
//!   as the original lists a save of another version (§3.3: GENRLTXT 431 its name and 505 its
//!   description), with no map's columns, and why told ([`Listing::unread`]). A deliberate
//!   departure (the review's B11): the original lists as broken only a save of another version
//!   and leaves out a file that fails to read (`scenario_list_build`), where the client lists
//!   every file it cannot read, so the player sees it and may Delete it. The full load (the
//!   commands replayed, `save::load`) is Load's (T4b2).
//! - **A server's game's save** (E24 M8, [`crate::save::kept`]): Save's screen lists it beside the
//!   others ([`Which::All`]: its name is taken), a load of this machine's does not ([`Which::Own`]).
//! - **Delete** (E27 M4 T4b2, [`delete`]): a listed file of the folder alone, by its plain name
//!   (the original's `DeleteFileA` in `games`, 0x58E08B).

use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use h3_contracts::PlayerId;
use h3_game::{Actor, FactionChoice, GameCommand, GameRuleset, GameState, NoopSink, apply};
use h3_map::Limits;
use h3_sim::adventure::replay::Replay;
use h3_view::shell::scenario::{self, Begun, Bonus, Entry, Heroes, Record, Saved, Seat, UNLIMITED};

use h3_battle_client::folder;
use h3_battle_client::maps::MAPS;
use h3_battle_client::writes;

/// The saves' folder, in the player's folder or in the working directory ([`folder`]).
pub const GAMES: &str = "games";

/// The folders of the saves. They are one but in an install (E22 M4 T8), whose own folder holds this
/// machine's: a server's game's file is its player's key to it (`h3_map_client::saved`), a secret, and
/// so lies in the user's own folder ([`h3_battle_client::folder`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// This machine's saves.
    pub games: PathBuf,
    /// The files of servers' games.
    pub servers: PathBuf,
}

impl Folders {
    /// The one folder `dir` for both.
    #[must_use]
    pub fn one(dir: PathBuf) -> Self {
        Self {
            servers: dir.clone(),
            games: dir,
        }
    }
}

/// The window's saves' folders without `--games` (E22 M4): `games` in the working directory when a
/// save of the client's lies in it, else the player's: `saves` in an install, and `games` in the
/// user's own folder (`h3_battle_client::folder`). Another program's `games`, or the original's own in
/// its installation, never counts: a folder of that name is common where a file of the player's is not.
///
/// # Errors
/// There is no folder of the user's, the install is not whole, or the working directory's is a link into
/// an installation.
pub fn folder() -> Result<Folders, String> {
    if holds_a_save(Path::new(GAMES)) && !folder::foreign() {
        return writes::settled(PathBuf::from(GAMES)).map(Folders::one);
    }
    folders(folder::in_install()?.as_deref(), &folder::own()?)
}

fn folders(here: Option<&Path>, own: &Path) -> Result<Folders, String> {
    let servers = own.join(GAMES);
    Ok(match here {
        Some(here) => Folders {
            games: writes::settled(here.join(folder::SAVES))?,
            servers,
        },
        None => Folders::one(servers),
    })
}

/// Whether the file `path` begins with `begins`.
fn begins_as(path: &Path, begins: &str) -> bool {
    let mut head = vec![0; begins.len()];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .is_ok_and(|()| head == begins.as_bytes())
}

/// This machine's saves in `dir`, by their names; none without the folder.
#[must_use]
pub fn own(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = files(dir).unwrap_or_default();
    files.retain(|(_, path)| begins_as(path, crate::save::BEGINS));
    files
}

/// Whether a save of the client's lies in `dir`: a listed file ([`listed`]) that begins as one,
/// this machine's or a server's game's.
fn holds_a_save(dir: &Path) -> bool {
    let begins = |path: &Path| {
        [crate::save::BEGINS, h3_map_client::saved::BEGINS]
            .iter()
            .any(|b| begins_as(path, b))
    };
    fs::read_dir(dir).is_ok_and(|files| {
        files
            .filter_map(Result::ok)
            .any(|f| f.file_name().to_str().is_some_and(listed) && begins(&f.path()))
    })
}

/// The most files listed (`scenario_list_build` 0x582B40: 5 000).
pub const MOST: usize = 5_000;

/// What a save the client cannot list shows (GENRLTXT 431 and 505).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Broken {
    /// Its name (GENRLTXT 431).
    pub name: String,
    /// Its description (GENRLTXT 505).
    pub description: String,
}

/// The saves' folder listed (E27 M4 T6): its entries, and a line for each thing the listing
/// could not read, for the caller to tell once (the window on standard error): the folder's
/// error but its absence (the review's B5: the list then empty, the notice with no saves) and
/// each save listed broken, the file and why (B7: CLT-Q173 (a), the strict refusal kept).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// The entries, in the list's order.
    pub entries: Vec<Entry>,
    /// What could not be read, a line each.
    pub unread: Vec<String>,
}

/// Which saves a listing shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// This machine's games', which it can load.
    Own,
    /// Every one, servers' games' among them (Save's screen: E24 M8).
    All,
    /// Servers' games' alone (E22 M4 T8: Save's screen, where they have a folder of their own).
    Servers,
}

/// The saves of both of `folders` listed: every one, as [`Which::All`] of one folder.
#[must_use]
pub fn every(
    (games, servers): (&Path, &Path),
    install: &Path,
    rules: &GameRuleset,
    broken: &Broken,
) -> Listing {
    let mut listing = listing(games, install, rules, broken, Which::All);
    if servers != games {
        let theirs = self::listing(servers, install, rules, broken, Which::Servers);
        listing.entries.extend(theirs.entries);
        listing.unread.extend(theirs.unread);
        scenario::sort(&mut listing.entries);
    }
    listing
}

/// This machine's saves in `dir` listed ([`listing`]): their entries alone.
#[must_use]
pub fn entries(dir: &Path, install: &Path, rules: &GameRuleset, broken: &Broken) -> Vec<Entry> {
    listing(dir, install, rules, broken, Which::Own).entries
}

/// The saves in `dir` (none without the folder) whose maps `install`'s `Maps` holds, imported
/// under `rules`, in the list's order ([`scenario::sort`]); one the client cannot list shows
/// `broken`; what could not be read told ([`Listing::unread`]). The servers' games' among them with
/// [`Which::All`].
#[must_use]
pub fn listing(
    dir: &Path,
    install: &Path,
    rules: &GameRuleset,
    broken: &Broken,
    which: Which,
) -> Listing {
    let files = match files(dir) {
        Ok(files) => files,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Listing::default(),
        Err(e) => {
            return Listing {
                entries: Vec::new(),
                unread: vec![format!("{}: {e}", dir.display())],
            };
        }
    };
    let mut unread = Vec::new();
    let mut entry_told = |name: String, path: &Path| {
        let (entry, why) = entry_or_why(name, path, install, rules, broken);
        unread.extend(why.map(|why| format!("{}: listed broken: {why}", path.display())));
        entry
    };
    // A server's game's by its own file's text; one of those that does not read is broken as any.
    let kept = |name: &str, path: &Path| {
        let kept = crate::save::kept::read(path).transpose()?;
        Some(
            kept.ok()
                .map(|kept| crate::save::kept::entry(name.to_owned(), &kept)),
        )
    };
    let mut entries: Vec<Entry> = files
        .into_iter()
        .filter_map(|(name, path)| match (kept(&name, &path), which) {
            (Some(_), Which::Own) | (None, Which::Servers) => None,
            (Some(Some(entry)), _) => Some(entry),
            _ => Some(entry_told(name, &path)),
        })
        .collect();
    scenario::sort(&mut entries);
    Listing { entries, unread }
}

/// The saves' files in `dir` ([`listed`]), by their names, at most [`MOST`].
///
/// # Errors
/// The folder does not read.
pub(crate) fn files(dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| Some((e.file_name().to_str()?.to_owned(), e.path())))
        .filter(|(name, _)| listed(name))
        .collect();
    files.sort();
    files.truncate(MOST);
    Ok(files)
}

/// Deletes the save `name` of the folder `dir` (E27 M4 T4b2: Delete's OK): a plain file name the
/// list shows ([`listed`]), never a path out of the folder nor a folder.
///
/// # Errors
/// The name is not a listed file's, or the file does not delete.
pub fn delete(dir: &Path, name: &str) -> Result<(), String> {
    if !plain(name) {
        return Err(format!("{name}: not a save of {}", dir.display()));
    }
    let path = dir.join(name);
    if !path.is_file() {
        return Err(format!("{}: not a file", path.display()));
    }
    writes::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether `name` is a save's plain file name in the folder (E27 M5 T4b: Save's write, Delete's):
/// one component of the path, no folder above or below it, the list's pattern ([`listed`]).
#[must_use]
pub fn plain(name: &str) -> bool {
    Path::new(name).file_name().is_some_and(|n| n == name) && listed(name)
}

/// Whether a file of the name `name` is listed (`*.gm?`, any case: the original's pattern of a
/// single load, `scenario_file_patterns` 0x683458).
#[must_use]
pub fn listed(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x.len() == 3 && x.is_char_boundary(2) && x[..2].eq_ignore_ascii_case("gm"))
}

/// The entry of the save file `file` at `path`: its map's, the save's difficulty and the file's
/// time (and the zone's offset at that time, E27 M4 T6: `h3_sdl::local_offset_at`, CLT-Q166
/// (b)); `broken`'s for a save the client cannot list.
#[must_use]
pub fn entry(
    file: String,
    path: &Path,
    install: &Path,
    rules: &GameRuleset,
    broken: &Broken,
) -> Entry {
    entry_or_why(file, path, install, rules, broken).0
}

/// [`entry`], and why a save is listed broken.
fn entry_or_why(
    file: String,
    path: &Path,
    install: &Path,
    rules: &GameRuleset,
    broken: &Broken,
) -> (Entry, Option<String>) {
    let time = modified(path);
    let offset = h3_sdl::local_offset_at(time);
    match map_of(path, install, rules) {
        Ok((map, saved)) => (
            Entry {
                file,
                saved: Some(Saved {
                    time,
                    offset,
                    ..saved
                }),
                ..map
            },
            None,
        ),
        Err(why) => (
            Entry {
                file,
                format: None,
                name: broken.name.clone(),
                description: broken.description.clone(),
                size: 0,
                levels: 1,
                difficulty: 0,
                victory: None,
                standard: false,
                loss: None,
                seats: [Seat::default(); 8],
                teams: [0, 1, 2, 3, 4, 5, 6, 7],
                heroes: Heroes::default(),
                saved: Some(Saved {
                    time,
                    offset,
                    ..Saved::default()
                }),
            },
            Some(why),
        ),
    }
}

/// The file's last-write time in seconds from 1970 UTC (0 when the system cannot tell).
fn modified(path: &Path) -> i64 {
    let Ok(at) = fs::metadata(path).and_then(|m| m.modified()) else {
        return 0;
    };
    match at.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_secs()).map_or(i64::MIN, |s| -s),
    }
}

/// The save at `path`'s map's entry (as a new game's list reads it) and what the save shows of
/// itself ([`saved`], its time the caller's), or why it cannot be listed.
fn map_of(path: &Path, install: &Path, rules: &GameRuleset) -> Result<(Entry, Saved), String> {
    let save = crate::save::read_file(path)?;
    let replay = &save.replay;
    replay.header.check(rules).map_err(|e| e.to_string())?;
    let (bytes, map) = h3_files::adventure::read_map(&install.join(MAPS), &replay.map.path)
        .map_err(|e| e.to_string())?;
    if map.content_hash != replay.map.content_hash
        || map.import_version != replay.map.import_version
    {
        return Err(format!("{}: not the save's map", replay.map.path));
    }
    let raw = h3_map::read(&bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let entry = h3_battle_client::maps::entry(replay.map.path.clone(), &raw, rules);
    Ok((entry, saved(&save)))
}

/// What `save` shows of itself on the scenario screen (E27 M4 T5b1; design §41.1), its file's
/// time 0: its difficulty, the colours its replay's players hold as human, each colour's town
/// (a fixed faction's choice, else the game's draw the table tells, E27 M4 T6: the original
/// shows the game's, else Random) and first hero (the pick, else the draw, else Random), bonus
/// (the choice: the engine draws none yet) and handicap (its table's), and the turn's duration.
#[must_use]
pub fn saved(save: &crate::save::Save) -> Saved {
    let mut saved = Saved {
        difficulty: save.replay.difficulty,
        duration: save.duration,
        ..Saved::default()
    };
    for (record, (&bonus, &handicap)) in saved
        .records
        .iter_mut()
        .zip(save.bonuses.iter().zip(&save.handicaps))
    {
        record.bonus = bonus;
        record.handicap = handicap;
    }
    for player in &save.replay.players {
        let c = usize::from(player.colour);
        let (Some(human), Some(record), Some(drawn)) = (
            saved.humans.get_mut(c),
            saved.records.get_mut(c),
            save.drawn.get(c),
        ) else {
            continue;
        };
        *human = player.human;
        record.town = match player.faction {
            Some(FactionChoice::Fixed(f)) => u8::try_from(f.index()).ok(),
            Some(FactionChoice::Random) | None => drawn.town,
        };
        record.hero = player
            .hero
            .and_then(|h| u8::try_from(h.index()).ok())
            .or(drawn.hero);
    }
    saved
}

/// The game's seed of a made save ([`made`]).
pub const MADE_SEED: u64 = 1;

/// A save named `name` of a single game begun on the installation's map `map` at `difficulty`,
/// the turns ended until day `day` begins (E27 M4 T4b1: the harness's made saves, `h3-client save`,
/// matching the original's the maker recipes make, design §38.2): the single player's colour the
/// map's (`Entry::local`, as the screen's Begin with the advanced options untouched: Random
/// town, hero and bonus, no handicap, unlimited turns), every other colour the computer's; each
/// player's End Turn in turn, its replay checkpointed every 10 commands.
///
/// # Errors
/// The map's read, the begin's or the engine's refusal.
pub fn made(
    install: &Path,
    rules: &GameRuleset,
    map: &str,
    at: (u8, u32),
    name: &str,
) -> Result<crate::save::Save, String> {
    made_with(install, rules, map, at, &Seated::default(), name)
}

/// A hot seat's player of a made save (E27 M4 T5b1: the hot-seat makers' `viewer` tables, design
/// §41.2): its colour, its name and its choices as the advanced options' arrows chose them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Its colour (0 red to 7 pink).
    pub colour: u8,
    /// Its name.
    pub name: String,
    /// Its town's faction, none for Random (or the map's own town).
    pub town: Option<u8>,
    /// Its first hero's type, none for Random.
    pub hero: Option<u8>,
    /// Its starting bonus.
    pub bonus: Bonus,
    /// Its handicap (0 none, 1 mild, 2 severe; E27 M4 T6, the review's C9).
    pub handicap: u8,
}

impl Player {
    /// Parses `<colour>:<name>:<town>:<hero>:<bonus>[:<handicap>]`: the colour 0 to 7, a name
    /// without a colon, the town's faction and the hero's type by their indexes or `random`, the
    /// bonus `artifact`, `gold`, `resource` or `random`, the handicap 0 to 2 (none: 0; E27 M4 T6).
    ///
    /// # Errors
    /// Not five or six fields, or a field out of its range.
    pub fn parse(text: &str) -> Result<Self, String> {
        let bad = || {
            format!("save: player `{text}` (<colour>:<name>:<town>:<hero>:<bonus>[:<handicap>])")
        };
        let fields: Vec<&str> = text.split(':').collect();
        let ([colour, name, town, hero, bonus], handicap) = match *fields.as_slice() {
            [c, n, t, h, b] => ([c, n, t, h, b], None),
            [c, n, t, h, b, k] => ([c, n, t, h, b], Some(k)),
            _ => return Err(bad()),
        };
        let handicap = match handicap {
            None => 0,
            Some(h) => h.parse().ok().filter(|h| *h <= 2).ok_or_else(bad)?,
        };
        let index = |field: &str| -> Result<Option<u8>, String> {
            match field {
                "random" => Ok(None),
                n => n.parse().map(Some).map_err(|_| bad()),
            }
        };
        Ok(Self {
            colour: colour.parse().ok().filter(|c| *c < 8).ok_or_else(bad)?,
            name: name.to_owned(),
            town: index(town)?,
            hero: index(hero)?,
            bonus: crate::save::bonus(bonus).ok_or_else(bad)?,
            handicap,
        })
    }
}

/// Who plays a made save and its turn's duration (E27 M4 T5b1): no players, the single player's
/// game of [`made`]; else the hot seat's, each player a human of its colour, every other colour
/// the computer's (Random choices).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seated {
    /// The hot seat's players, none for a single game.
    pub players: Vec<Player>,
    /// The turn's duration (`turndur.txt`'s record, at most unlimited's).
    pub duration: u8,
}

impl Default for Seated {
    /// A single game of unlimited turns.
    fn default() -> Self {
        Self {
            players: Vec::new(),
            duration: UNLIMITED,
        }
    }
}

/// [`made`] played by `seated` (E27 M4 T5b1): a single game's, or the hot seat's players with
/// their names and choices; the turn's duration `seated`'s.
///
/// # Errors
/// As [`made`]'s; two players of one colour.
pub fn made_with(
    install: &Path,
    rules: &GameRuleset,
    map: &str,
    (difficulty, day): (u8, u32),
    seated: &Seated,
    name: &str,
) -> Result<crate::save::Save, String> {
    let raw = crate::begin::read(&crate::begin::map_path(install, map))?;
    let (records, names) = if seated.players.is_empty() {
        let local = h3_battle_client::maps::entry(map.to_owned(), &raw, rules).local();
        let records = core::array::from_fn(|c| Record {
            colour: local.filter(|&l| l == c).and_then(|l| u8::try_from(l).ok()),
            town: None,
            hero: None,
            bonus: Bonus::Random,
            handicap: 0,
        });
        (records, Default::default())
    } else {
        let mut records = [Record {
            colour: None,
            town: None,
            hero: None,
            bonus: Bonus::Random,
            handicap: 0,
        }; 8];
        let mut names: [Option<String>; 8] = Default::default();
        for player in &seated.players {
            let c = usize::from(player.colour & 7);
            if names[c].is_some() {
                return Err(format!("{map}: two players of colour {c}"));
            }
            records[c] = Record {
                colour: Some(player.colour & 7),
                town: player.town,
                hero: player.hero,
                bonus: player.bonus,
                handicap: player.handicap,
            };
            names[c] = Some(player.name.clone());
        }
        (records, names)
    };
    let begun = Begun {
        file: map.to_owned(),
        difficulty,
        records,
        names,
        duration: seated.duration.min(UNLIMITED),
    };
    let setup = crate::begin::setup(&raw, &begun, rules)?;
    crate::begin::validated(&setup, rules)?;
    let game = crate::begin::game(setup, &begun);
    let mut state = GameState::new(rules, &game.setup, MADE_SEED).map_err(|e| e.to_string())?;
    let mut commands = Vec::new();
    while state.day() < day {
        let actor = (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .find(|&p| state.is_acting(p))
            .map(Actor::Player)
            .ok_or_else(|| format!("{map}: no player's turn on day {}", state.day()))?;
        apply(
            &mut state,
            rules,
            actor,
            GameCommand::EndTurn,
            &mut NoopSink,
        )
        .map_err(|e| format!("{map}: End Turn: {e:?}"))?;
        commands.push((actor, GameCommand::EndTurn));
    }
    let map_ref = crate::save::map(install, map)?;
    let replay = Replay::record_commands(
        rules,
        (&game.setup, map_ref),
        MADE_SEED,
        commands,
        crate::save::CHECKPOINT_EVERY,
    )
    .map_err(|e| format!("{map}: {e:?}"))?;
    // The game's draws at the save (E27 M4 T6): the hot seat's load shows them.
    let drawn = crate::save::drawn(&game.setup, &state);
    Ok(crate::save::Save::of(name, &game, replay).with_drawn(drawn))
}

/// `h3-client save`'s options (E27 M4 T4b1: the harness's made saves, `h3shell.py drawn`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    map: String,
    difficulty: u8,
    day: u32,
    seated: Seated,
    name: String,
    out: PathBuf,
    install: PathBuf,
}

impl Options {
    /// Parses `--map <file> --difficulty <0..4> [--day <n>] [--player <p>]... [--duration <0..10>]
    /// --name <name> --out <file> [--install <dir>]`: the day 1 by default; each `--player` a hot
    /// seat's ([`Player::parse`], E27 M4 T5b1; none: a single game), the duration unlimited (10)
    /// by default; the installation as the viewers' (`h3_battle_client::install::default_dir`).
    ///
    /// # Errors
    /// An unknown argument, a flag without its value, a value out of its range, or a flag missing.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let env = std::env::var_os("H3_INSTALL").map(PathBuf::from);
        let (mut map, mut difficulty, mut day, mut name, mut out, mut install) =
            (None, None, 1, None, None, None);
        let mut seated = Seated::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("save: `{arg}` needs a value"))
            };
            match arg.as_str() {
                "--map" => map = Some(value()?),
                "--difficulty" => {
                    let v = value()?;
                    difficulty = Some(
                        v.parse::<u8>()
                            .ok()
                            .filter(|d| *d <= 4)
                            .ok_or_else(|| format!("save: difficulty `{v}` (0 to 4)"))?,
                    );
                }
                "--day" => {
                    let v = value()?;
                    day = v
                        .parse::<u32>()
                        .ok()
                        .filter(|d| *d >= 1)
                        .ok_or_else(|| format!("save: day `{v}` (1 on)"))?;
                }
                "--player" => seated.players.push(Player::parse(&value()?)?),
                "--duration" => {
                    let v = value()?;
                    seated.duration = v
                        .parse::<u8>()
                        .ok()
                        .filter(|d| *d <= UNLIMITED)
                        .ok_or_else(|| format!("save: duration `{v}` (0 to {UNLIMITED})"))?;
                }
                "--name" => name = Some(value()?),
                "--out" => out = Some(PathBuf::from(value()?)),
                "--install" => install = Some(PathBuf::from(value()?)),
                other => return Err(format!("save: unknown argument `{other}`")),
            }
        }
        let missing = |flag: &str| format!("save: {flag} is needed");
        Ok(Self {
            map: map.ok_or_else(|| missing("--map"))?,
            difficulty: difficulty.ok_or_else(|| missing("--difficulty"))?,
            day,
            seated,
            name: name.ok_or_else(|| missing("--name"))?,
            out: writes::settled(out.ok_or_else(|| missing("--out"))?)?,
            install: install
                .or(env)
                .unwrap_or_else(h3_battle_client::install::default_dir),
        })
    }
}

/// Writes the save the options name ([`made`]).
#[must_use]
pub fn run(options: &Options) -> std::process::ExitCode {
    let done = h3_battle_client::maps::rules().and_then(|rules| {
        let at = (options.difficulty, options.day);
        let (map, seated) = (&options.map, &options.seated);
        let save = made_with(&options.install, &rules, map, at, seated, &options.name)?;
        crate::save::write_file(&options.out, &save)
    });
    match done {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            say!("save: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
