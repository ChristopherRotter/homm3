//! The whole games (E16 M5 T9a): the map offers, compiled at start, and a whole game's thread,
//! which hosts its `h3_protocol::session::game::GameSession` for connections: every player of the
//! map a seat, taken by account or by token as a battle's; the game starts when every seat is held.
//! Each message's entries are durable in the game's journal (`journal::whole`) before its frames
//! are sent, as a battle's.
//!
//! Its life (E16 M5 T9b), as a battle's: a start restores it from its journal (a running game
//! listed again with its seats empty, one that never started gone, a journal that does not restore
//! void). It never pauses (E24 M8, the second look; design-m8 §8.63): its timers stand while nobody
//! is in it, and once that lasted `whole_empty_ms`, or the server did not run for as long, it stops
//! ([`Prepared::stop`]): its journal is kept for an automatic save of each of its humans, from which a
//! new game goes on once its players load it together, or, where its offer keeps no saves, it is
//! over. One with a battle the server played past `[limits]
//! system_commands_per_battle` (E16 M5 T20, SRV-Q35: a battle both of whose sides the computer
//! plays, which it did not end) is void as a battle past `commands_per_game`: its connections hear
//! `Goodbye { CommandLimit }`, its journal moves to `<data>/void/`, it leaves the lobby (a
//! restored one whose journal ends there too). A drain does not wait for a running whole game (it
//! may last days): it plays on until it ends or the server stops, which keeps its journal for the
//! next start. A seat downloads its record (`FetchRecord`, the session's).
//!
//! Its end (E16 M7 T2, [`end`]): once the engine ended it (`GameOver`), its thread verifies it
//! against its journal and archives its replay, or voids it, before it sends the ending call's
//! frames; the seats download the replay (`FetchReplay`). It is listed over until its seats and
//! spectators left, as a battle's, and then leaves; a start finishes a journal whose game ended
//! at once and lists it no more. It stays `[limits] ended_game_ms` for a seat that was away at its
//! end (E24 M8 T8b, design-m8 §8.50; the session's `awaited`), whose join is answered as any, while
//! the lobby's bound on such games lets it (`Lobby::may_stay`).
//!
//! Its leaving seats (E16 M7 T3, the session's `resign` and `hand_over_after`): a seat's `Resign`
//! hands its colour to the computer and closes its connection, which the thread then lets go as
//! after `Leave`; a seat away `[limits] whole_grace_ms` in one stretch while another is held is
//! handed over by the session at its deadline (the hosting's grace, a restored game's too), the
//! stretch journaled (`Absent`, `Back`), so a restart keeps it. A game the last human's leaving
//! ends is finished as any other. After each of its steps the session tells the held seats which
//! others are away and which came back, and a new host (E24 M8 T8b, `tell_presence`), and a trade's
//! other player what the acting one holds on its cursor (E24 M6 T9, `tell_held`).
//!
//! The unowned battle sides (E16 M5 T10): the server's computer plays them, the original's battle
//! AI (`h3_battle_ai`, ADR-0027), fair by default (`choose_fair`: it reads only what its side may
//! know; the battle lane's 2026-11-02 note), all-seeing where the offer says so (`choose`). Its
//! stream is the game's secret, drawn from the OS when the thread hosts the game, new or
//! restored: never journaled, as its commands are (the system actor's), so a restore re-runs them
//! and asks no computer, and a policy's new version voids no game. The same setting names the
//! computer player of the handed-over colours (E31 T6f2, AI-Q90; [`variant`]): the fair variant
//! for `Fair` (`h3_game::computer::choose_fair`), the faithful original for `AllSeeing`
//! (`choose`), each with the same kind's battle seat.
//!
//! The clock (E16 M5 T17): each offer times its games (`config::MapOffer::clock`, shown in the
//! lobby), a game's clock kept in its journal's first line for its life. The thread reads the
//! session's clock before every event and wakes at its deadline, so that a turn, a battle side's
//! chess clock or a level-up runs out with nobody sending anything; a stop journals the time up
//! to it, so that the restart keeps the time left.
//!
//! The spectators (E16 M5 T22b; SRV-Q36: each player's view): a game takes them if its creator
//! said so (`CreateMapGame`'s flag, closed by default), within `[limits] spectators_per_game`, its
//! host opening or closing it until the start; the lobby lists whether it takes them now. A
//! spectator's connection stays bound to the game's thread while it watches, and hears the game's
//! stop with nobody in it, its void and the server's stop as the seats do; after a disconnect or a restart it
//! watches again, numbered afresh (a restored game takes them as its journal says it started).
//!
//! Its computer's colours (E24 M8 T4b): the players its creator named (`CreateMapGame`'s and
//! `UploadMap`'s `computers`) and, since E24 M8 T10 (MCL-Q100), those the map lets no human play
//! ([`kinds`]) are built as computers' (`PlayerSetup::human` false, as the original's
//! scenario screen builds them: the computer's starting resources), their seats no one's, the game
//! starting when the humans' seats are held; the session's computer player plays them as
//! handed-over colours. The journal's first line keeps them (its replay's players), and so does
//! the archived replay.
//!
//! Provisional (the 2a review list): every other seat's player human, a map's name from its header as
//! Latin-1 within 64 characters, a draining server's running whole games playing on until the
//! stop; a restored game at the difficulty its journal names; the computer's stream drawn afresh
//! at each hosting, its config key `computer` (T10).

use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use h3_battle::{BattleSide, BattleState, LegalCommands};
use h3_battle_ai::{Decision, Leaving, Sight};
use h3_content_battle::BattleRuleset;
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::computer::Variant;
use h3_game::{GameRuleset, GameSetup, GameState};
use h3_kernel::{Rng, StreamId};
use h3_protocol::map::game::{manifest, map_offer};
use h3_protocol::session::game::{
    Clock, GameEntry, GameOptions, GameRestoreError, GameSession, MapPictures, MapTexts,
    ObjectText, Spectators, TextKind, cut_text,
};
use h3_protocol::session::{Asking, Bot, ConnId, Outbound};
use h3_protocol::wire::game::{
    Computer, GameQuestion, MapGameInfo, MapIdentity, SeatKind, SeatedPlayer, TemplatePicture,
    TilePicture,
};
use h3_protocol::wire::setup::{BegunSetup, MapSummary, SetupHeroes};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, WireU64};
use h3_sim::adventure::replay::{MapRef, PlayerChoices, Replay, ReplayError, ReplayHeader};
use tokio::sync::mpsc;
use tokio::time::Instant;

use self::end::Finished;
use self::saving::{Asked, Turns};
use crate::accounts::Accounts;
use crate::fate::{Fate, Listing};
use crate::game::{
    Frame, Hosting, Outbox, Stores, ToGame, close_all, deadline, launch, os_u64, shut_down, stop,
    token, too_long, turn_away,
};
use crate::journal::Writer;
use crate::journal::whole::{self as journal, GAME_JOURNAL_FORMAT_VERSION, GameRead, GameStart};
use crate::registry::{Hosted, Shared, lock};
use crate::setup::Bound;
use crate::{Error, config, engine};

pub(crate) mod begin;
mod end;
pub(crate) mod host;
pub(crate) mod loading;
mod saving;

/// The most characters of a map's name the lobby shows.
const NAME_CHARS: usize = 64;

/// Why a whole game is void when a battle the server played reached `[limits]
/// system_commands_per_battle` (E16 M5 T20, SRV-Q35), as its log line says.
const STALLED: &str = "a battle the server played reached its limit of the server's commands \
                       in one battle without an end";

/// A map a client may create a whole game from, compiled at start.
#[derive(Debug)]
pub struct MapOffer {
    /// The offer's id.
    pub id: String,
    /// The rules its games share.
    pub rules: GameRuleset,
    /// The game its map sets up, at the offer's difficulty, every player a human may play a seat.
    pub setup: GameSetup,
    /// The map's file, as a replay names it.
    pub map: MapRef,
    /// What the lobby shows of it.
    pub info: h3_protocol::wire::game::MapOffer,
    /// How its games are timed (E16 M5 T17).
    pub clock: Clock,
    /// Its map's pictures, which its games tell their viewers as they discover the map (E24 M8
    /// T2b2; ADR-0018 point 8): no client needs the map's file.
    pub pictures: Arc<MapPictures>,
    /// Its map as a list of saves shows it, and what its rows show of its heroes (E24 M8, the
    /// second look): the server's own reading of the file.
    pub(crate) listed: (MapSummary, SetupHeroes),
    /// The operator's seeds in place of the OS's (`config::MapOffer::seeds`: E16 M5 T13 a
    /// test's, E24 M8 T4b an operator's for test and kit servers); an accepted host's map's, its
    /// one game's (E24 M8 T9: `host::judged` started that game with them).
    pub(crate) seeds: Option<(u64, u64)>,
}

impl MapOffer {
    /// Loads the offer's map on the packs in `packs`: its file's content hash must be the
    /// configured one, its game must start (at the offer's difficulty).
    pub fn load(config: &config::MapOffer, packs: &Path) -> Result<Self, Error> {
        let at = |e: &dyn fmt::Display| {
            Error(format!(
                "map `{}`: {}: {e}",
                config.id,
                config.file.display()
            ))
        };
        // Its profile, ranking and options (E16 M7 T4): a `CompileError` refuses the offer.
        let rules = h3_files::adventure::load_rules_setup(packs, &config.packs, &config.setup())
            .map_err(|e| at(&e))?;
        let (bytes, map) = pinned(config).map_err(|e| at(&e))?;
        Self::build(config, rules, &bytes, map).map_err(|e| at(&e))
    }

    /// The offer the map file `bytes` (named `map`) makes with `config`'s setup, clock and
    /// computer under `rules` (its ruleset compiled from `config`'s setup): its pictures must
    /// build and its game start at `config`'s difficulty, every player a seat. Why not: the step
    /// that failed.
    fn build(
        config: &config::MapOffer,
        rules: GameRuleset,
        bytes: &[u8],
        map: MapRef,
    ) -> Result<Self, Failed> {
        let raw = h3_map::read(bytes, &h3_map::Limits::default()).map_err(Failed::Read)?;
        Self::seated(config, rules, (&raw, map), every_seat)?.starts(0)
    }

    /// The offer, once its game starts at `seed` (E24 M8 T9: an offered map's at one seed for
    /// all, a host's map's one game at its own), or why not.
    fn starts(self, seed: u64) -> Result<Self, Failed> {
        let started = GameState::new(&self.rules, &self.setup, seed);
        started.map_err(|e| Failed::Start(format!("{e:?}")))?;
        Ok(self)
    }

    /// The offer of the raw map `raw` (named `map`), no game of it started ([`MapOffer::starts`]),
    /// with its players seated by `seat` (E24 M8 T7b2a): what it sets over the map's import at
    /// `config`'s difficulty, or why not.
    fn seated(
        config: &config::MapOffer,
        rules: GameRuleset,
        (raw, map): (&h3_map::RawMap, MapRef),
        seat: impl FnOnce(&h3_map::RawMap, &mut GameSetup) -> Result<(), Failed>,
    ) -> Result<Self, Failed> {
        let mut setup = h3_map::import(raw, &rules).map_err(|e| Failed::Import(e.to_string()))?;
        setup.difficulty = config.difficulty;
        seat(raw, &mut setup)?;
        let pictures = map_pictures(raw).map_err(|e| Failed::Pictures(e.to_string()))?;
        let pictures = Arc::new(pictures);
        let name = (config.name.clone()).unwrap_or_else(|| latin1(raw.header.name.as_bytes()));
        let identity = MapIdentity {
            content_hash: WireU64(map.content_hash),
            import_version: map.import_version,
        };
        let computer = computer(config.computer);
        let clock = config.clock();
        let info = map_offer(
            (&config.id, name),
            (&rules, &setup, kinds(raw)),
            identity,
            (computer, &clock, config.saves),
        );
        Ok(Self {
            id: config.id.clone(),
            rules,
            setup,
            map,
            info,
            clock,
            pictures,
            listed: (begin::summary(raw), begin::heroes(raw)),
            seeds: config.seeds,
        })
    }
}

/// Every player of `setup` that `raw` lets a human play a seat, a connection's (E16 M5 2a), as
/// [`MapOffer::seated`] seats them; the others the computer's (E24 M8 T10, MCL-Q100: the original
/// offers a human's seat for no such colour).
fn every_seat(raw: &h3_map::RawMap, setup: &mut GameSetup) -> Result<(), Failed> {
    for (player, kind) in setup.players.iter_mut().zip(kinds(raw)) {
        player.human = kind != SeatKind::Computer;
    }
    Ok(())
}

/// Who `raw` lets play each player's colour, by the player's index (its import's: every colour
/// anyone may play, red first; E24 M8 T10, MCL-Q100). On a map with no colour for a human the first
/// colour is one's too, as the original's single game's (`scenario_players_init` 0x584C40): a
/// server's game has a creator's seat.
fn kinds(raw: &h3_map::RawMap) -> Vec<SeatKind> {
    let playing = raw.players.iter().filter(|p| p.human || p.computer);
    let mut kinds: Vec<SeatKind> = playing
        .map(|p| match (p.human, p.computer) {
            (true, false) => SeatKind::Human,
            (false, _) => SeatKind::Computer,
            (true, true) => SeatKind::Any,
        })
        .collect();
    if kinds.iter().all(|kind| *kind == SeatKind::Computer) {
        kinds
            .iter_mut()
            .take(1)
            .for_each(|kind| *kind = SeatKind::Any);
    }
    kinds
}

/// The players `computers` of `setup` the server's computer's (E24 M8 T4b), as the original's
/// scenario screen builds them.
fn give_computer(setup: &mut GameSetup, computers: &[u8]) {
    for (index, player) in (0..=u8::MAX).zip(&mut setup.players) {
        player.human &= !computers.contains(&index);
    }
}

/// The operator's warning at the start that the `kind` `id`'s games take `seeds` (E24 M8 T4b:
/// `config::MapOffer::seeds`), if it pins them: they repeat, and whoever knows the configuration
/// knows them (ADR-0018 point 8 as amended). Not the seeds: the log and a check's report
/// (E22 M1 T2) may be read by more than the configuration is.
pub(crate) fn pinned_seeds(kind: &str, id: &str, seeds: Option<(u64, u64)>) -> Option<String> {
    seeds.map(|_| {
        format!(
            "WARNING: {kind} `{id}` pins its games' seeds: every game of it repeats and is known \
             to whoever knows the configuration; for test and kit servers only"
        )
    })
}

/// The computer `kind` names, as the lobby shows it (an offer's or the rules for hosts' maps').
pub(crate) const fn computer(kind: config::Computer) -> Computer {
    match kind {
        config::Computer::Fair => Computer::Fair,
        config::Computer::AllSeeing => Computer::AllSeeing,
    }
}

/// The computer player's variant for the handed-over colours under the offer's computer `kind`
/// (E31 T6f2, AI-Q90; ADR-0030 point 14): the fair one on its player's world for `Fair`, the
/// faithful original for `AllSeeing`, as its battle seat ([`ComputerBot`]) reads its side's world
/// or the whole battle.
pub(crate) const fn variant(kind: Computer) -> Variant {
    match kind {
        Computer::Fair => Variant::Fair,
        Computer::AllSeeing => Variant::Faithful,
    }
}

/// Why a map file makes no offer (E24 M8 T2c1): the step of [`MapOffer::build`] that refused it.
#[derive(Debug)]
pub(crate) enum Failed {
    /// The file does not read within the bounds (`h3_map::read`).
    Read(h3_map::ReadError),
    /// The map does not import under the rules.
    Import(String),
    /// Its game does not start (`GameState::new`).
    Start(String),
    /// Its pictures do not build (`h3_map::pictures`).
    Pictures(String),
    /// It is not the map its game in setup showed (E24 M8 T7b2a; [`begin`]).
    OtherMap,
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(e) => e.fmt(f),
            Self::Import(why) | Self::Start(why) | Self::Pictures(why) => f.write_str(why),
            Self::OtherMap => f.write_str("the file is not the selected map"),
        }
    }
}

/// A `[[map]]`'s file and its reference, its content hash the configured one.
fn pinned(config: &config::MapOffer) -> Result<(Vec<u8>, MapRef), String> {
    // `read_map` takes a path below a root: the file's name below its directory.
    let root = crate::parent(&config.file);
    let name = (config.file.file_name().and_then(|name| name.to_str()))
        .ok_or_else(|| String::from("not a file's name"))?;
    let (bytes, map) = h3_files::adventure::read_map(root, name).map_err(|e| e.to_string())?;
    let pinned = (config.hash.strip_prefix("0x"))
        .filter(|hex| hex.len() == 16)
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
        .ok_or_else(|| String::from("its hash is not `0x` and 16 hex digits"))?;
    if pinned != map.content_hash {
        return Err(format!(
            "its content hash is {:#018x}, not the configured {}",
            map.content_hash, config.hash
        ));
    }
    Ok((bytes, map))
}

/// A map's pictures as a game's session tells them (E24 M8 T2b2): `h3_map::pictures`' layer in
/// the protocol's terms, an event's and the Grail's left untold
/// (`h3_map::pictures::TemplatePicture::shown`). `h3-server record`'s games get them too.
/// Refactoring target (the user, E24 M8 T2b3a; not in E24): the same conversion is copied in
/// `h3-map-client`'s hot seat host and `h3-protocol`'s tests, as `h3-protocol` (pure) does not
/// read `h3-map`; one place once a crate may read both.
pub(crate) fn map_pictures(raw: &h3_map::RawMap) -> Result<MapPictures, h3_map::PicturesError> {
    let layer = h3_map::pictures(raw)?;
    let tiles = (layer.tiles.iter())
        .map(|t| {
            TilePicture([
                t.terrain,
                t.view,
                t.river,
                t.river_dir,
                t.road,
                t.road_dir,
                t.flags,
            ])
        })
        .collect();
    let shown = |template: u32| {
        usize::try_from(template)
            .ok()
            .and_then(|t| layer.templates.get(t))
            .is_some_and(h3_map::pictures::TemplatePicture::shown)
    };
    let objects = (layer.objects.iter())
        .map(|o| shown(o.template).then_some(o.template))
        .collect();
    let cells = layer.templates.iter().map(|t| t.cells).collect();
    let templates = (layer.templates.into_iter())
        .map(|t| TemplatePicture {
            def: t.def,
            passable: t.passable,
            visitable: t.visitable,
            class: t.class,
            subclass: t.subclass,
            priority: t.priority,
        })
        .collect();
    Ok(MapPictures {
        tiles,
        templates,
        cells,
        objects,
        // The texts refuse what the pictures refused already (an object without its template).
        texts: map_texts(h3_map::texts(raw).unwrap_or_default()),
    })
}

/// A map's texts as a game's session tells them (E24 M8 T3b): `h3_map::texts` in the protocol's
/// terms (the refactoring target's fourth part, as [`map_pictures`]), each cut to what is ever told
/// of it (E24 M8 T9: a game keeps them for its life, and a host's map may write 64 KiB a text).
pub(crate) fn map_texts(texts: h3_map::Texts) -> MapTexts {
    use h3_map::texts::TextKind as Kind;
    let cut = |text: String| match cut_text(&text) {
        whole if whole.len() == text.len() => text,
        cut => String::from(cut),
    };
    let all = |texts: Vec<String>| texts.into_iter().map(cut).collect();
    let objects = (texts.objects.into_iter())
        .map(|o| ObjectText {
            index: o.index,
            kind: match o.kind {
                Kind::Pandora => TextKind::Pandora,
                Kind::Guards => TextKind::Guards,
                Kind::Sign => TextKind::Sign,
                Kind::Event => TextKind::Event,
                Kind::QuestFirst => TextKind::QuestFirst,
                Kind::QuestNext => TextKind::QuestNext,
                Kind::QuestDone => TextKind::QuestDone,
            },
            text: cut(o.text),
        })
        .collect();
    MapTexts {
        objects,
        timed: all(texts.timed),
        towns: texts.towns.into_iter().map(all).collect(),
        rumours: all(texts.rumours),
    }
}

/// A map file's name as the lobby shows it: its bytes as Latin-1, control characters left out,
/// at most [`NAME_CHARS`].
fn latin1(bytes: &[u8]) -> String {
    let chars = bytes.iter().map(|&b| char::from(b));
    chars.filter(|c| !c.is_control()).take(NAME_CHARS).collect()
}

/// The server's computer for a whole game's unowned battle sides (E16 M5 T10): the original's
/// battle AI as the offer names it, drawing from its own stream. Since E24 M8 T6c it decides a
/// human's side too ([`Bot::human`]: Auto Combat's request, a hidden battle's turn, a run-out).
#[derive(Debug)]
pub(crate) struct ComputerBot {
    /// Fair or all-seeing.
    pub kind: Computer,
    /// Its stream: the game's secret, never journaled.
    pub rng: Rng,
}

impl Bot for ComputerBot {
    fn command(
        &mut self,
        state: &BattleState,
        ruleset: &BattleRuleset,
        side: BattleSide,
        _: &LegalCommands,
    ) -> h3_battle::Command {
        match self.kind {
            Computer::Fair => h3_battle_ai::choose_fair(state, ruleset, side, &mut self.rng),
            Computer::AllSeeing => h3_battle_ai::choose(state, ruleset, side, &mut self.rng),
        }
    }

    /// The original's computer as of a human's side (E24 M8 T6c; design-m8 §8.39, the in-process
    /// host's `Local::auto_choice` and `answered`, design §5.36): `h3_battle_ai::Decision::human`
    /// on the whole battle whatever the offer's sight (MCL-Q98 (b): the original's Auto Combat is
    /// all-seeing), with the side's retreat facts (MCL-Q111 as the user refined it). A turn: the
    /// hero's cast when `cast` asks it, then the retreat test, whose yes is the question while the
    /// battle `may_ask`, else the stack's action. An answer: the offer's OK the Surrender, its
    /// Cancel the Retreat; the question's Cancel the stack's action, its OK the computer's leaving
    /// (the Retreat, or the offer asked in turn).
    fn human(
        &mut self,
        state: &BattleState,
        ruleset: &BattleRuleset,
        (side, facts): (BattleSide, RetreatFacts),
        _: &LegalCommands,
        asking: Asking,
    ) -> Result<h3_battle::Command, GameQuestion> {
        use h3_battle::Command;
        let rng = &mut self.rng;
        // The whole battle: a decision for every battle the engine holds.
        let Some(decision) = Decision::new(state, ruleset, side, Sight::AllSeeing, rng) else {
            return Ok(Command::Defend);
        };
        let decision = decision.human().facts(facts);
        match asking {
            Asking::Turn { cast, may_ask } => {
                if cast && let Some(command) = decision.hero_cast(rng) {
                    return Ok(command);
                }
                if decision.retreat_test(rng) && may_ask {
                    return Err(GameQuestion::Retreat {});
                }
                Ok(decision.action(rng))
            }
            Asking::Answer {
                asked: GameQuestion::Offer { .. },
                ok,
            } => Ok(if ok {
                Command::Surrender
            } else {
                Command::Retreat
            }),
            Asking::Answer {
                asked: GameQuestion::Retreat {},
                ok: false,
            } => Ok(decision.action(rng)),
            Asking::Answer {
                asked: GameQuestion::Retreat {},
                ok: true,
            } => Ok(match decision.leaving() {
                Leaving::Retreat => Command::Retreat,
                Leaving::Offer { price } => return Err(GameQuestion::Offer { price }),
            }),
        }
    }
}

/// A whole game ready to run: its offer, its secrets and how it is hosted.
#[derive(Debug)]
pub(crate) struct Prepared {
    offer: Arc<MapOffer>,
    game: u32,
    /// Where its creation came from.
    origin: IpAddr,
    /// The game's seed.
    seed: u64,
    /// The setup it is built from: the offer's, the colours its creator named the computer's (E24
    /// M8 T4b) not human; a restored game's as its journal's first line has it over the offer's
    /// (its difficulty and its players' choices: E16 M5 T9b, E24 M8 T7b2a).
    setup: GameSetup,
    /// A token per player's seat.
    tokens: Vec<String>,
    /// The seed of its computer's stream (E16 M5 T10): drawn from the OS for each hosting.
    computer_seed: u64,
    options: GameOptions,
    /// The data directory.
    data: PathBuf,
    /// The server's books.
    stores: Stores,
    /// How long nobody may be in it while it runs before it stops (E24 M8, the second look): `[limits]
    /// whole_empty_ms`.
    empty_game: Option<Duration>,
    /// How long a seat may stay away before its player is the computer's (E16 M7 T3): the
    /// hosting's `[limits] whole_grace_ms`, whatever it was.
    grace: Option<u64>,
    /// How long it stays once it ended for a seat that was away then (E24 M8 T8b): `[limits]
    /// ended_game_ms`.
    ended: Option<Duration>,
    /// A new game or a restored one (E16 M5 T9b).
    begin: Begin,
    /// A host's map's game (E24 M8 T2c1): the key its journal names it by and, for a new game, its
    /// bytes, stored before its journal. `None`: an offer's map.
    host: Option<(host::Key, Option<Arc<[u8]>>)>,
    /// The game in setup it was (E24 M8 T9), for its row in the lobby after a restart.
    begun: Option<BegunSetup>,
    /// Its players' names, by player (E24 M8, the second look); none for a game no setup named.
    names: Vec<String>,
}

/// How a whole game's thread begins (E16 M5 T9b).
#[derive(Debug)]
enum Begin {
    /// A new game: its thread creates its journal.
    New,
    /// A game restored from its journal.
    Restored(Restored),
}

/// What a restored whole game's thread needs to re-run its journal and list the game again (E16
/// M5 T9b), as a battle's (`game::Restored`).
#[derive(Debug)]
struct Restored {
    /// The journal's file.
    path: PathBuf,
    /// Its entries after the first line.
    entries: Vec<GameEntry>,
    /// The length of its complete lines.
    complete: u64,
    /// The state hash the game started with, as its first line says (E24 M8 T9).
    started: u64,
    /// At start: the game's inbox, for the registry once the game is listed again, and what is
    /// dropped when the re-run is done, however it went. `None` for one just made of a save (E24 M8;
    /// [`loading`]), whose setup is listed: it waits for the setup's seats, as a new one, where a
    /// restart removes one that never started.
    listing: Option<Listing>,
    /// At a start: whether nobody was in it for longer than it may stand empty (E24 M8, the second
    /// look; `Restorer::away`), so that it stops at once.
    stops: bool,
}

/// The replay's first part a journal's first line `start` holds, if this build plays it on `rules`; why
/// not, otherwise.
fn replayed(start: &GameStart, rules: &GameRuleset) -> Result<Replay, String> {
    // The replay holds the seed: its parser's errors, which may quote it, stay out of the log (as a
    // battle's, E16 M2 T5e); the header's name a field only.
    let replay = h3_files::adventure::parse_replay(&start.replay)
        .map_err(|_| String::from("the journal's replay does not read"))?;
    replay.header.check(rules).map_err(|e| match e {
        ReplayError::Incompatible(field) => engine::unlike(field),
        other => other.to_string(),
    })?;
    Ok(replay)
}

impl Prepared {
    /// Draws game `game`'s secrets from the OS (ADR-0018 point 8): its seed and a token per
    /// player's seat; the game's id is the game's for the server's life before anything names it.
    /// Created at `origin`, it takes spectators if its creator said so (`watchable`, E16 M5 T22b),
    /// within `[limits] spectators_per_game`.
    pub(crate) fn new(
        offer: Arc<MapOffer>,
        game: u32,
        (origin, watchable): (IpAddr, bool),
        (server, limits, stores): (&config::Server, &config::Limits, Stores),
    ) -> Result<Self, Error> {
        let (seed, computer_seed) = match offer.seeds {
            Some(seeds) => seeds,
            None => (os_u64()?, os_u64()?),
        };
        let tokens = (offer.setup.players.iter().map(|_| token())).collect::<Result<_, _>>()?;
        (stores.ids.reach(game)).map_err(|e| Error(format!("game {game}'s id: {e}")))?;
        let options = GameOptions {
            game,
            checkpoint_every: server.whole_checkpoint_every,
            record_bytes: limits.record_bytes,
            clock: offer.clock,
            commands: limits.commands(),
            spectators: Spectators {
                limit: limits.spectators_per_game,
                open: watchable,
            },
        };
        Ok(Self {
            setup: offer.setup.clone(),
            offer,
            game,
            origin,
            seed,
            tokens,
            computer_seed,
            options,
            data: server.data.clone(),
            stores,
            empty_game: deadline(limits.whole_empty_ms),
            grace: limits.whole_grace(),
            ended: deadline(limits.ended_game_ms),
            begin: Begin::New,
            host: None,
            begun: None,
            names: Vec::new(),
        })
    }

    /// The game with the players `computers` the computer's (E24 M8 T4b; the lobby checked them:
    /// other players of the map than the creator's, each once).
    pub(crate) fn computers(mut self, computers: &[u8]) -> Self {
        give_computer(&mut self.setup, computers);
        self
    }

    /// The game of a host's map `map` accepted for it (E24 M8 T2c1; `host::accept`, its offer
    /// this game's): its thread stores the map before the journal, which names it.
    pub(crate) fn of_host(mut self, map: &host::HostMap) -> Self {
        self.host = Some((map.key, Some(Arc::clone(&map.bytes))));
        self
    }

    /// The game that was the game in setup `begun` (E24 M8 T9): its journal keeps it.
    /// Its slots' names, by player, are its players' (E24 M8, the second look).
    pub(crate) fn of_setup(mut self, begun: BegunSetup, names: Vec<String>) -> Self {
        self.begun = Some(begun);
        self.names = names;
        self
    }

    /// The whole game a journal holds, to restore (E16 M5 T9b): the map offer `offer` its first
    /// line names, read from `path`. Why the journal is void otherwise: its replay does not read,
    /// its header does not match the offer's content and this build's formats
    /// (`ReplayHeader::check`; its engine's identity was checked as it was read), its map
    /// is not the offer's, or its seats are not the map's players. At start (`listing`), the
    /// thread drops `done` when its re-run is done, and lists the game with the inbox `to` if it
    /// goes on; without, it resumes a paused game.
    pub(crate) fn restored(
        offer: Arc<MapOffer>,
        path: &Path,
        read: GameRead,
        (server, limits, stores): (&config::Server, &config::Limits, Stores),
        listing: Option<Listing>,
    ) -> Result<Self, String> {
        let replay = replayed(&read.start, &offer.rules)?;
        let map = (replay.map.content_hash, replay.map.import_version);
        if map != (offer.map.content_hash, offer.map.import_version) {
            return Err(String::from("the journal's map is not the offer's"));
        }
        if read.start.tokens.len() != offer.setup.players.len() {
            return Err(String::from(
                "the journal's seats are not the map's players",
            ));
        }
        // Its difficulty and its players' choices (E24 M8 T4b: the computer's colours; T7b2a: a
        // begun game's towns, heroes, bonuses and handicaps) over the offer's.
        let setup = replay.setup(&offer.setup).map_err(|e| e.to_string())?;
        let game = read.start.game;
        let options = GameOptions {
            game,
            checkpoint_every: replay.checkpoint_every,
            record_bytes: limits.record_bytes,
            // Its own clock, whatever the offer's is now (E16 M5 T17).
            clock: read.start.clock.into(),
            // The hosting's bounds, whatever they were (E16 M5 T18).
            commands: limits.commands(),
            // The hosting's limit; whether it takes them is its journal's (E16 M5 T22b: a
            // restored game started, `GameEntry::Watchable`).
            spectators: Spectators {
                limit: limits.spectators_per_game,
                open: false,
            },
        };
        let computer_seed = match offer.seeds {
            Some((_, computer)) => computer,
            None => os_u64().map_err(|e| e.0)?,
        };
        Ok(Self {
            offer,
            game,
            origin: read.start.origin,
            seed: replay.seed,
            setup,
            tokens: read.start.tokens,
            computer_seed,
            options,
            data: server.data.clone(),
            stores,
            empty_game: deadline(limits.whole_empty_ms),
            grace: limits.whole_grace(),
            ended: deadline(limits.ended_game_ms),
            begin: Begin::Restored(Restored {
                path: path.to_path_buf(),
                entries: read.entries,
                complete: read.complete,
                started: replay.final_hash,
                listing,
                stops: false,
            }),
            host: (read.start.map.as_deref().and_then(host::Key::parse)).map(|key| (key, None)),
            begun: read.start.setup,
            names: read.start.names,
        })
    }

    /// The game as a start restores it after nobody was in it for longer than it may stand empty (E24
    /// M8, the second look): it stops at once if it runs.
    pub(crate) fn stopping(mut self) -> Self {
        if let Begin::Restored(restored) = &mut self.begin {
            restored.stops = true;
        }
        self
    }

    /// Runs the game on its own OS thread until it leaves the lobby (E16 M5 T9b: a restored one).
    pub(crate) fn spawn(
        self,
        inbox: mpsc::Receiver<ToGame>,
        registry: Shared,
    ) -> Result<(), Error> {
        launch(self.game, move || Some(self), inbox, registry)
    }

    /// The journal's first line for the game as `session` began it.
    fn start(&self, session: &GameSession<'_>) -> Result<GameStart, String> {
        let offer = &self.offer;
        let replay = Replay {
            header: ReplayHeader::current(&offer.rules),
            map: offer.map.clone(),
            seed: self.seed,
            difficulty: self.setup.difficulty,
            // Every player's choices (E24 M8 T7b2a), which a restore sets over the offer's setup:
            // the computer's colours (T4b), a begun game's towns, heroes, bonuses and handicaps.
            players: PlayerChoices::of(&self.setup),
            // A hosted game always ends (E10 decision 26).
            endless: false,
            // A trade between allied humans is a network game's (GAM-TEM-005; E24 M6 T9).
            networked: session.state().is_networked(),
            commands: Vec::new(),
            checkpoint_every: self.options.checkpoint_every,
            checkpoints: Vec::new(),
            final_day: session.state().day(),
            final_hash: session.state().state_hash(),
        };
        let replay = h3_files::adventure::replay_to_toml(&replay).map_err(|e| e.to_string())?;
        Ok(GameStart {
            format: GAME_JOURNAL_FORMAT_VERSION,
            game: self.game,
            offer: offer.id.clone(),
            map: self.host.as_ref().map(|(key, _)| key.text()),
            origin: self.origin,
            tokens: self.tokens.clone(),
            replay,
            clock: self.options.clock.into(),
            setup: self.begun.clone(),
            names: self.names.clone(),
            loaded: None,
        })
    }
}

/// What a start makes of the re-run game `session` (E22 M1 T2), as a battle's (`game::fate`), which
/// `stops` if it runs ([`Restored::stops`]), as one an older server paused does.
fn fate(session: &GameSession<'_>, stops: bool) -> Fate {
    if session.over() {
        Fate::Over
    } else if !session.started() {
        Fate::Unstarted
    } else if session.void() {
        Fate::Void(String::from(STALLED))
    } else if stops || session.paused() {
        Fate::Stopped
    } else {
        Fate::Running
    }
}

impl Prepared {
    /// What a start makes of the restored game (E22 M1 T2, `h3-server check`), as a battle's
    /// (`game::Prepared::fate`). What the server's computer plays once a game is back is new play,
    /// not the journal's, and is not told here.
    pub(crate) fn fate(mut self) -> Fate {
        let Begin::Restored(restored) = std::mem::replace(&mut self.begin, Begin::New) else {
            return Fate::Unstarted;
        };
        let offer = Arc::clone(&self.offer);
        let mut session = match self.rerun(&offer, &restored) {
            Ok(session) => session,
            Err(why) => return Fate::Void(why),
        };
        match fate(&session, restored.stops) {
            Fate::Over => {
                // What the journal lacks, which the start appends before it verifies.
                let lacks: Vec<GameEntry> = session.drain_entries().collect();
                (end::judged(&offer, (&restored.path, &self.data), lacks, &session))
                    .map_or_else(Fate::Void, |()| Fate::Over)
            }
            fate => fate,
        }
    }

    /// The journal's entries re-run (E16 M5 T9b), or why it is void: `GameSession::reopen` with the
    /// offer's pictures before the re-run, which tells the players into their records (E24 M8
    /// T2b2), of the game its journal started, not another that takes its commands (E24 M8 T9: a
    /// short journal has no checkpoint).
    fn rerun<'r>(
        &self,
        offer: &'r MapOffer,
        restored: &Restored,
    ) -> Result<GameSession<'r>, String> {
        let manifest = manifest(&offer.rules, offer.info.map);
        let token = |player: PlayerId| self.tokens[player.index()].clone();
        // An entry's line in the file: after the first, counted from 1.
        let line = |at: usize| at.saturating_add(2);
        let why = |e: GameRestoreError| match e {
            GameRestoreError::Setup(e) => format!("its game does not start: {e}"),
            GameRestoreError::Pictures(e) => format!("its map's pictures: {e}"),
            GameRestoreError::Rejected { at, error } => format!(
                "its journal does not re-run: the command in line {} is rejected ({error})",
                line(at)
            ),
            GameRestoreError::Diverged { at } => format!(
                "its journal does not re-run to what was played: line {} differs",
                line(at)
            ),
        };
        let session = GameSession::new(
            &offer.rules,
            &self.setup,
            self.seed,
            manifest,
            self.options,
            token,
        )
        .map_err(GameRestoreError::Setup)
        .and_then(|session| {
            let pictured = session.pictured(Arc::clone(&offer.pictures));
            pictured.map_err(GameRestoreError::Pictures)
        })
        .map_err(why)?;
        let session = session.named(self.names.clone(), offer.info.saves);
        if session.state().state_hash() != restored.started {
            return Err(String::from("its start is not the one its journal says"));
        }
        session.reopened(&restored.entries).map_err(why)
    }

    /// Re-runs a restored game's journal (E16 M5 T9b, as a battle's `game::resume`) and appends
    /// what it lacks. A journal that does not re-run is void; a game that never started leaves,
    /// its journal with it, but one just made of a save, which waits for its setup's seats. A running
    /// one is listed again, its seats empty; one nobody was in for too long stops
    /// ([`Prepared::stop`]), never listed.
    fn resume<'r>(
        &self,
        offer: &'r MapOffer,
        restored: Restored,
        registry: &Shared,
    ) -> Option<(GameSession<'r>, Writer)> {
        let rerun = self.rerun(offer, &restored);
        let Restored {
            path,
            complete,
            listing,
            stops,
            ..
        } = restored;
        let game = self.game;
        let gone = || lock(registry).leave(game);
        let mut session = match rerun {
            Ok(session) => session,
            Err(why) => {
                (self.stores.saves).void(&path, &game.to_string(), &why);
                gone();
                return None;
            }
        };
        let written = Writer::reopen(&path, complete)
            .and_then(|mut j| j.append_game(session.drain_entries()).map(|()| j));
        let unwritten = |e: std::io::Error| {
            eprintln!("h3-server: game {game}: the journal does not write ({e}): not restored");
            lock(registry).stopped(game, None);
        };
        let mut journal = written.map_err(unwritten).ok()?;
        let fate = fate(&session, stops);
        if fate == Fate::Stopped {
            let stopped = self.stop((offer, &mut session), journal, &mut Vec::new());
            let Some(over) = stopped.map_err(unwritten).ok()? else {
                gone();
                return None;
            };
            journal = over;
        }
        match fate {
            // A stop between its end and its archive (E16 M7 T2): finished now, as a battle's; or
            // over as nobody is in it.
            Fate::Over | Fate::Stopped => {
                end::finish(
                    (offer, game, &self.data),
                    (registry, &self.stores),
                    &session,
                    journal,
                );
                gone();
                return None;
            }
            Fate::Unstarted if listing.is_none() => {
                eprintln!("h3-server: game {game} loaded");
                return Some((session, journal));
            }
            Fate::Unstarted => {
                journal.remove();
                self.released();
                gone();
                return None;
            }
            // The caller voids one whose battle passed its bound.
            Fate::Running | Fate::Paused | Fate::Void(_) => {}
        }
        let named = owned(&session);
        let info = MapGameInfo {
            game,
            offer: offer.id.clone(),
            // Its own clock, the journal's (E16 M5 T19).
            clock: h3_protocol::map::game::offer_clock(&self.options.clock),
            phase: session.phase(),
            open: session.open_seats(),
            seated: seated(&named, &self.stores.accounts),
            spectators: session.takes_spectators(),
            setup: self.begun.clone(),
        };
        if let Some((to, done)) = listing {
            let hosted = Hosted::Live { to, bound: 0 };
            lock(registry).reopen_map(self.origin, info, hosted);
            drop(done);
        }
        eprintln!("h3-server: game {game} restored");
        Some((session, journal))
    }

    /// Nobody was in the running game for too long (E24 M8, the second look; design-m8 §8.63): it
    /// stops, and no colour is the computer's for it. With saves, the automatic save of each human
    /// still in it is made where it stands and its journal kept for them: `None`. Else, or where the
    /// server has no room for its saves, it is over, its humans handed over ([`GameSession::forsaken`],
    /// to `out`): its `journal` back, for [`end::finish`]. Why the journal does not write, otherwise.
    fn stop(
        &self,
        (offer, session): (&MapOffer, &mut GameSession<'_>),
        mut journal: Writer,
        out: &mut Vec<Outbound>,
    ) -> std::io::Result<Option<Writer>> {
        let game = self.game;
        if offer.info.saves {
            let humans = saving::playing(session).collect();
            self.save((session, &mut journal), (humans, Vec::new()), out)?;
            let (path, complete) = (journal.path().to_path_buf(), journal.len());
            drop(journal);
            if self.stores.saves.keep(game, &path) {
                eprintln!("h3-server: game {game}: nobody is in it: it stops, kept for its saves");
                return Ok(None);
            }
            journal = Writer::reopen(&path, complete)?;
        }
        eprintln!("h3-server: game {game}: nobody is in it, and it has no save: it is over");
        session.forsaken(out);
        journal.append_game(session.drain_entries())?;
        Ok(Some(journal))
    }
}

impl Hosting for Prepared {
    /// The game's loop from its first connection's opening ([`Prepared::run`]).
    fn host(self, inbox: mpsc::Receiver<ToGame>, registry: &Shared) {
        self.run(inbox, registry, (Bound::default(), Vec::new()));
    }
}

impl Prepared {
    /// The game's loop: one message at a time through the session, each call's entries made
    /// durable before its frames are sent (a journal that does not write stops the game: its
    /// players are told the server shuts down, its journal stays). After each, the lobby hears
    /// where the game is and who holds its seats. A game that never started and whose seats are
    /// all empty again is abandoned: its journal goes and it leaves the lobby. A running game nobody
    /// was in for `whole_empty_ms` at a sweep's tick stops ([`Prepared::stop`]): kept for its saves
    /// it leaves the lobby, its spectators told `Goodbye { Abandoned }`; without, it is over.
    ///
    /// A game in setup's Begin (E24 M8 T7b2b) hosts it on the setup's thread and inbox with the
    /// connections `bound` to it already, `seats` their players: their joins come before anything
    /// the inbox holds.
    pub(crate) fn run(
        mut self,
        mut inbox: mpsc::Receiver<ToGame>,
        registry: &Shared,
        (bound, mut seats): (Bound, Vec<(ConnId, u8)>),
    ) {
        let (game, offer) = (self.game, Arc::clone(&self.offer));
        // How many messages each connection passed the game (E16 M2 T5b).
        let Bound {
            outboxes: mut conns,
            mut passed,
            logins,
        } = bound;
        let begun = match std::mem::replace(&mut self.begin, Begin::New) {
            Begin::New => self.create(&offer, registry),
            Begin::Restored(restored) => self.resume(&offer, restored, registry),
        };
        let Some((mut session, journal)) = begun else {
            close_all(&conns, &[], GoodbyeReason::Shutdown);
            return turn_away(&mut inbox, GoodbyeReason::Shutdown);
        };
        for (conn, login) in logins {
            session.logged_in(conn, login);
        }
        // None once the game ended and its thread finished it (E16 M7 T2): it journals nothing
        // more.
        let mut journal = Some(journal);
        // The computer plays the unowned sides (E16 M5 T10): at once for a restored game whose
        // journal a crash cut before its answers (no seat is held yet: nothing to send).
        let computer = ComputerBot {
            kind: offer.info.computer,
            rng: Rng::for_stream(self.computer_seed, StreamId::AGENT),
        };
        let mut out = Vec::new();
        // A seat away beyond the grace is handed over (E16 M7 T3): at once for a restored game
        // whose journal a crash cut between a stretch's end and its hand-over.
        session.hand_over_after(self.grace);
        // The handed-over colours' turns are the computer player's (E31 T5d1): each from its
        // seat's stream under the same secret seed, in the offer's variant (T6f2).
        let kind = variant(computer.kind);
        session.computer(Box::new(computer), self.computer_seed, kind, &mut out);
        // The game's clock (E16 M5 T17): the milliseconds since this thread hosts it, read before
        // every call; its first reading counts nothing (a restore's downtime never counts). The
        // thread wakes at the session's deadline, on a timer of its own.
        let begun = Instant::now();
        let elapse = |session: &mut GameSession<'_>, out: &mut Vec<Outbound>| {
            let now = u64::try_from(begun.elapsed().as_millis()).unwrap_or(u64::MAX);
            let mut frames = Vec::new();
            session.elapse(now, &mut frames);
            session.route(frames, out);
        };
        // A stop counts the time up to it and journals it, so that the restore does too: the
        // steps it leaves due are journaled and told to nobody (the restore re-runs them).
        let settle = |session: &mut GameSession<'_>, journal: &mut Option<Writer>| {
            elapse(session, &mut Vec::new());
            session.flush_time();
            if let Err(e) = append(journal, session) {
                eprintln!("h3-server: game {game}: the journal does not write ({e}) at the stop");
            }
        };
        elapse(&mut session, &mut out);
        if let Err(e) = append(&mut journal, &mut session) {
            eprintln!("h3-server: game {game}: the journal does not write ({e}): it stops");
            return stop(&conns, registry, game);
        }
        // A restored game whose journal ends at the command that voided it, or one the computer's
        // first steps void (E16 M5 T20): no seat is held yet.
        if session.void() {
            self.stalled(journal);
            let host = (self.data.as_path(), registry);
            return too_long(game, (&conns, &[]), None, host, (&mut inbox, STALLED));
        }
        let timer = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build();
        let timer = match timer {
            Ok(timer) => timer,
            Err(e) => {
                eprintln!("h3-server: game {game}: no timer ({e}): it stops");
                return stop(&conns, registry, game);
            }
        };
        // Whether it takes spectators too (E16 M5 T22b: the host's `SetSpectators`).
        let status = |s: &GameSession<'_>| (s.phase(), s.open_seats(), s.takes_spectators());
        let mut reported = status(&session);
        // The seats' accounts the lobby names; a restored game was listed with them.
        let mut named = owned(&session);
        let mut empty_since = (!session.seated()).then(Instant::now);
        // Until when an ended game stays for a seat that was away at its end (E24 M8 T8b).
        let mut stays: Option<Instant> = None;
        // The seats' turns, at whose ends their automatic saves are made (E24 M8, the second look):
        // a game that started before has its saves.
        let mut turns = Turns::of(&session);
        loop {
            // `None` at the session's deadline (E16 M5 T17; none once it ended: then while it stays
            // for an absent seat), and first for a begun setup's seats.
            let deadline = session.deadline();
            let due = deadline.map(|at| begun + Duration::from_millis(at));
            let event = match due.or(stays) {
                _ if !seats.is_empty() => Some(None),
                Some(due) => {
                    // The timer is made inside its runtime.
                    let next =
                        timer.block_on(async { tokio::time::timeout_at(due, inbox.recv()).await });
                    next.map_or(Some(None), |event| event.map(Some))
                }
                None => inbox.blocking_recv().map(Some),
            };
            let Some(event) = event else {
                break;
            };
            let mut left = None;
            let mut asked = Vec::new();
            match event {
                // A timer's end, or the time counted to journal: the system's steps. A begun setup's
                // slots take their seats, all in one step.
                None => {
                    elapse(&mut session, &mut out);
                    for (conn, player) in seats.drain(..) {
                        let token = None;
                        let join = ClientMessage::GameJoin {
                            game,
                            player,
                            token,
                        };
                        session.handle(conn, join, &mut out);
                    }
                }
                // Nothing changes for the session until the connection's join.
                Some(ToGame::Open { conn, to, login }) => {
                    conns.insert(conn, to);
                    if let Some(login) = login {
                        session.logged_in(conn, login);
                    }
                    continue;
                }
                Some(ToGame::Message { conn, message }) => {
                    elapse(&mut session, &mut out);
                    let k = passed.entry(conn).or_default();
                    *k += 1;
                    match message {
                        // A save is this thread's to make (E24 M8, the second look).
                        ClientMessage::SaveGame { seq, name } => {
                            let player = session.may_save(conn, (seq, &name), &mut out);
                            asked.extend(player.map(|player| Asked {
                                conn,
                                player,
                                seq,
                                name,
                            }));
                        }
                        message => session.handle(conn, message, &mut out),
                    }
                    left = (!in_game(&session, conn)).then_some((conn, *k));
                }
                Some(ToGame::Closed { conn }) => {
                    elapse(&mut session, &mut out);
                    conns.remove(&conn);
                    passed.remove(&conn);
                    session.disconnected(conn);
                }
                // A whole game is in no setup (E24 M8 T7b2b): its Begin came late, or none's.
                Some(ToGame::Begin { asked, .. }) => {
                    let _ = asked.send(Err(Refusal::NoSuchGame));
                    continue;
                }
                Some(ToGame::File { .. }) => continue,
                // A running game nobody was in for too long stops (E24 M8, the second look).
                Some(ToGame::Tick) => {
                    elapse(&mut session, &mut out);
                    let due = (self.empty_game.zip(empty_since))
                        .is_some_and(|(after, since)| since.elapsed() >= after);
                    if due
                        && fate(&session, true) == Fate::Stopped
                        && let Some(running) = journal.take()
                    {
                        match self.stop((&offer, &mut session), running, &mut out) {
                            Ok(Some(over)) => journal = Some(over),
                            Ok(None) => {
                                close_all(&conns, &[], GoodbyeReason::Abandoned);
                                lock(registry).leave(game);
                                return turn_away(&mut inbox, GoodbyeReason::Abandoned);
                            }
                            Err(e) => {
                                eprintln!(
                                    "h3-server: game {game}: the journal does not write ({e}): it \
                                     stops"
                                );
                                return stop(&conns, registry, game);
                            }
                        }
                    }
                }
                // A running game plays on until it ends or the server stops (E16 M5 T9b), an ended
                // one until its seats and spectators left (E16 M7 T2).
                Some(ToGame::Drain) if session.started() => continue,
                Some(ToGame::Drain | ToGame::Stop) => {
                    let started = session.started();
                    settle(&mut session, &mut journal);
                    return self.shut_down((&conns, started, journal), registry, &mut inbox);
                }
            }
            empty_since = if session.seated() {
                None
            } else {
                empty_since.or_else(|| Some(Instant::now()))
            };
            if let Err(e) = append(&mut journal, &mut session) {
                eprintln!("h3-server: game {game}: the journal does not write ({e}): it stops");
                return stop(&conns, registry, game);
            }
            // The automatic saves of the seats whose turns ended, and those asked for (E24 M8, the
            // second look).
            if offer.info.saves
                && let Some(journal) = &mut journal
            {
                let due = Turns::due(&mut turns, &session);
                if let Err(e) = self.save((&mut session, journal), (due, asked), &mut out) {
                    eprintln!("h3-server: game {game}: the journal does not write ({e}): it stops");
                    return stop(&conns, registry, game);
                }
            }
            // Over (E16 M7 T2): verified and archived before its end is told.
            if session.over()
                && let Some(journal) = journal.take()
            {
                let finished = end::finish(
                    (&offer, game, &self.data),
                    (registry, &self.stores),
                    &session,
                    journal,
                );
                match finished {
                    Finished::Published(text, map) => session.publish_replay(text, map),
                    Finished::Withheld => session.withhold_replay(),
                    Finished::Kept => session.hold_replay(),
                }
                stays = self.ended.map(|ms| Instant::now() + ms);
            }
            // What the seats' connections were not told of each other's yet (E24 M8 T8b).
            session.tell_presence(&mut out);
            // What a trade's acting player holds on its cursor (E24 M6 T9).
            session.tell_held(&mut out);
            // The seats it stayed for came, or its time is over.
            stays = stays.filter(|until| session.awaited() && Instant::now() < *until);
            let closed: Vec<ConnId> = out.iter().filter(|o| o.close).map(|o| o.to).collect();
            let last =
                left.and_then(|(conn, k)| Some((out.iter().rposition(|o| o.to == conn)?, k)));
            for (i, outbound) in out.drain(..).enumerate() {
                let left = last.filter(|&(at, _)| at == i).map(|(_, k)| k);
                deliver(&mut conns, &mut session, outbound, left);
            }
            if session.void() {
                // A battle the server played past its bound (E16 M5 T20), its frames delivered.
                self.stalled(journal);
                let host = (self.data.as_path(), registry);
                return too_long(game, (&conns, &closed), None, host, (&mut inbox, STALLED));
            }
            if session.phase() == Phase::Waiting && !session.seated() {
                // A joiner whose join is still on its way hears it; a connection whose join it
                // refused leaves at its refusal and never reads the goodbye.
                close_all(&conns, &closed, GoodbyeReason::Abandoned);
                // Its files first: a game the lobby no longer lists has left none. Outside the
                // registry's lock (E16 M2 T5e): a removal is file I/O.
                self.discard(journal);
                lock(registry).leave(game);
                turn_away(&mut inbox, GoodbyeReason::Abandoned);
                return eprintln!("h3-server: game {game} abandoned before it started");
            }
            let now = status(&session);
            let accounts = owned(&session);
            // Outside the registry's lock: the accounts' lock waits on the player log's writes.
            let renamed = (accounts != named).then(|| seated(&accounts, &self.stores.accounts));
            let (left_all, signal) = {
                let mut registry = lock(registry);
                if now != reported {
                    registry.report_map(game, now.clone());
                    reported = now;
                }
                if let Some(seated) = renamed {
                    registry.seat_map(game, seated);
                    named = accounts;
                }
                // An ended game leaves once no connection is bound to it (E16 M7 T2, as a
                // battle's), but for a seat it stays for (E24 M8 T8b).
                let stays = stays.is_some() && registry.may_stay(game);
                let idle = reported.0 == Phase::Over && !stays && registry.close_if_idle(game);
                (idle, registry.signal())
            };
            if left_all {
                return eprintln!("h3-server: game {game} ended: its seats and spectators left");
            }
            // A drain or a stop the full inbox missed (M2 T5e's review).
            let started = session.started();
            if matches!(signal, Some(ToGame::Stop)) || (signal.is_some() && !started) {
                settle(&mut session, &mut journal);
                return self.shut_down((&conns, started, journal), registry, &mut inbox);
            }
        }
        lock(registry).leave(game);
    }
}

impl Prepared {
    /// It is void for a battle the server played past its bound: its journal moves away, or is kept
    /// for its saves (E24 M8), before anyone hears it.
    fn stalled(&self, journal: Option<Writer>) {
        if let Some(journal) = journal {
            let path = journal.path().to_path_buf();
            drop(journal);
            (self.stores.saves).void(&path, &self.game.to_string(), STALLED);
        }
    }

    /// Its journal left `<data>/whole/` with no void journal (abandoned, or never started): a
    /// host's stored map goes unless another journal names it (E24 M8 T2c3a).
    fn released(&self) {
        if let Some((key, _)) = &self.host {
            self.stores.maps.release(*key);
        }
    }

    /// The game ends without having started: its journal goes, then a host's stored map
    /// ([`Prepared::released`]). Before it leaves the lobby.
    fn discard(&self, journal: Option<Writer>) {
        journal.into_iter().for_each(Writer::remove);
        self.released();
    }

    /// The server stops, or drains and the game never `started` ([`shut_down`]): the files of one
    /// that never started go first.
    fn shut_down(
        &self,
        (conns, started, mut journal): (&BTreeMap<ConnId, Outbox>, bool, Option<Writer>),
        registry: &Shared,
        inbox: &mut mpsc::Receiver<ToGame>,
    ) {
        if !started {
            self.discard(journal.take());
        }
        shut_down(self.game, (conns, started, journal), registry, inbox);
    }

    /// A new game's session for connections, its journal created with its first line (E16 M5
    /// T9a); `None`, the game gone from the lobby, if either fails.
    fn create<'r>(
        &self,
        offer: &'r MapOffer,
        registry: &Shared,
    ) -> Option<(GameSession<'r>, Writer)> {
        let game = self.game;
        let manifest = manifest(&offer.rules, offer.info.map);
        let token = |player: PlayerId| self.tokens[player.index()].clone();
        let session = GameSession::new(
            &offer.rules,
            &self.setup,
            self.seed,
            manifest,
            self.options,
            token,
        );
        // A host's map's started already, with these seeds (E24 M8 T9: `host::judged`); an offered
        // map's at another seed (`MapOffer::load`), so a map whose heroes run out at this one is
        // told here.
        let session = session.map_err(|e| format!("{e:?}")).and_then(|session| {
            let pictured = session.pictured(Arc::clone(&offer.pictures));
            pictured.map_err(|e| format!("{e:?}"))
        });
        let session = match session {
            Ok(session) => session.named(self.names.clone(), offer.info.saves),
            Err(e) => {
                eprintln!("h3-server: game {game} of `{}` not created: {e}", offer.id);
                lock(registry).leave(game);
                return None;
            }
        };
        let journal = || {
            (self.start(&session))
                .and_then(|start| journal::create(&self.data, &start).map_err(|e| e.to_string()))
                .map_err(|e| format!("its journal: {e}"))
        };
        // A host's map is stored before the journal that names it (E24 M8 T2c1), the two one step
        // against another game's release of the same map (E24 M8 T2c3a).
        let journal = match &self.host {
            Some((key, Some(bytes))) => self.stores.maps.keep((*key, &bytes[..]), journal),
            _ => journal(),
        };
        match journal {
            Ok(journal) => Some((session, journal)),
            Err(e) => {
                eprintln!("h3-server: game {game} not created: {e}");
                lock(registry).leave(game);
                None
            }
        }
    }
}

/// The seats of `session` that belong to accounts, each player with its account's login name.
fn owned(session: &GameSession<'_>) -> Vec<(u8, String)> {
    let accounts = session.accounts().into_iter();
    accounts
        .map(|(player, login)| (player, login.to_owned()))
        .collect()
}

/// The seats of a whole game that belong to accounts (`accounts`: each player with its login
/// name), with the accounts' display names as they stand. Blocks on the player log: never under
/// the registry's lock.
fn seated(accounts: &[(u8, String)], books: &Accounts) -> Vec<SeatedPlayer> {
    let named = accounts.iter().filter_map(|(player, login)| {
        Some(SeatedPlayer {
            player: *player,
            display: books.get(login)?.display,
        })
    });
    named.collect()
}

/// Whether the connection `conn` is in the game: it holds a seat or watches (E16 M5 T22b, as a
/// battle's `Session::holds`). One that is not after its message left the game (a refused join or
/// watch, `Leave`, a seat re-taken by another).
fn in_game(session: &GameSession<'_>, conn: ConnId) -> bool {
    session.holds(conn) || session.watches(conn)
}

/// Queues a frame for its connection, with its mark `left` ([`Frame::left`]), as a battle's
/// (`game::deliver`): a full queue drops the connection, and the session forgets it.
fn deliver(
    conns: &mut BTreeMap<ConnId, Outbox>,
    session: &mut GameSession<'_>,
    outbound: Outbound,
    left: Option<u64>,
) {
    let Some(to) = conns.get(&outbound.to) else {
        return;
    };
    let frame = Frame {
        text: outbound.frame,
        close: outbound.close,
        left,
        held: in_game(session, outbound.to),
    };
    if !to.offer(frame) {
        conns.remove(&outbound.to);
        session.disconnected(outbound.to);
    }
}

/// Makes the entries `session` made since the last drain durable in `journal`; an ended game's
/// thread, which finished its journal (E16 M7 T2), drops them (a late seat's `Back`, E24 M8 T8b).
fn append(journal: &mut Option<Writer>, session: &mut GameSession<'_>) -> std::io::Result<()> {
    let entries = session.drain_entries();
    match journal {
        Some(journal) => journal.append_game(entries),
        None => Ok(()),
    }
}
