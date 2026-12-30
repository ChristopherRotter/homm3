//! `h3-map-view window` (E24 M2 T4a, `h3-view window`'s way: E17 design §8.1, ADR-0024): a
//! recorded sequence or a situation in a window at the original's frame times. The map is set up
//! as `sequences` sets it up (`crate::paint`): a sequence's inputs replayed at their milliseconds
//! (its scrolls, edge cursors and walks), a situation standing still. The timeline runs forward as
//! the map's clock needs (`h3_map_view::replay`, `h3_ui::clock`); the frame of each change is
//! composed and widened ahead of its time and presented when it falls due, a change overtaken by a
//! later one passed over. During a sequence's inputs the cursor is the recording's, drawn in the
//! frame (the system's is hidden over the window).
//!
//! A computer's steps at Computer Walk Speed 4 (E24 M4 T1b2, *provisional*) are drawn inside one
//! millisecond of the map's clock: the window shows each of those draws (`Change::held`) for
//! [`HOLD_MS`] of its own clock before the change itself, the map's clock held meanwhile, so the
//! walk shows tile by tile; the check reads each back and compares it with the headless loop's
//! draw of the same place in that millisecond (`timeline::play_held`).
//!
//! The map's live input (M2 T4b, *provisional*; design §3.10): past a sequence's inputs, and in a
//! situation from the start, the keys and the mouse are the timeline's actions, given at the
//! clock's millisecond (after the change shown: `Replay::give`) — the table's scroll and step
//! keys (a held key's repeats too, as the original's: design §3.4), the pointer's moves (the last
//! of a batch of events; off the window a point off the frame) and the left button's presses. The
//! timeline plays them live (`Start::live`): the pointer over the view shows the arrow, a click it
//! cannot play only moves the pointer (M3's). The cursor then is the hardware one with the
//! timeline's frame (hidden while a walk hides it), or drawn in the frame at the timeline's point
//! (`--drawn-cursor`; not while that point lies off the frame); the cursor command switches.
//!
//! Every key goes through the table of commands (`h3_map_view::keys` in the common `h3_ui::keys`;
//! *provisional*): the defaults, or a user's file over them (`--keys`, else `keys.toml` in the
//! working directory, else in the player's folder, when there is one); each key it names must be one the adapter knows (`h3_sdl::Key`), Control held with
//! `Ctrl+`. `--check <s>` and `--measure <s>` run unattended for that many seconds (the window's
//! own keys but quit do nothing; the map's input is taken) and report when each frame showed
//! against its time and how long the frames took to make (the view composed, the cursor drawn,
//! the frame widened: E24 M2 T4b3) and how much of them went to the texture; `--check` also
//! compares every frame made with the same frame composed afresh and widened pixel by pixel (E24
//! M3 T2b2: a frame draws, widens and uploads only what changed), reads every frame back before
//! presenting it and compares it with the composed frame at the window's scale (the black around
//! it included), and at the end plays every action (the recorded and the given) headless
//! (`timeline::play`) and compares each change shown with the headless loop's at its time. An
//! adapter: the window is `h3-sdl`'s.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use h3_battle_client::audio::HostSound;
use h3_battle_client::folder;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_map_view::asks::Ask;
use h3_map_view::clock::{self, ChatLine, Said};
use h3_map_view::damage::{Held, tidy};
use h3_map_view::ending;
use h3_map_view::engine::{Creatures, GameRecord, Leveled, Live, OPENED, REVISIT};
use h3_map_view::finds::HeroShown;
use h3_map_view::keys::{Command, Context, Keys, Playback, refuse_shift};
use h3_map_view::live::{Stack, Status};
use h3_map_view::notice::{self, Notice};
use h3_map_view::overview;
use h3_map_view::popup::Popup;
use h3_map_view::reach::{
    Closing, Fought, Hosted, LevelAsked, Pick, Reach, TownAfter, TownAsked, TownOpened, WalkAsked,
};
use h3_map_view::replay::{Change, Replay};
use h3_map_view::sequence::Sequences;
use h3_map_view::sound;
use h3_map_view::timeline::screens::{Leave, Screen, ScreensHost, Shut};
use h3_map_view::timeline::{
    self, Action, Answer, CURSOR_TYPE, Cursor, Fight, Found, Hero, LevelBox, NextTurn, Rules,
    SeenHero, Start, Typed, Unplayable,
};
use h3_map_view::town::sequence::BUILD_SAMPLE;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, ArenaChoice, ArmyStack, ArtifactPlace, BookSpell, CastReject,
    ChestChoice, ChoiceKind, Consent, Decision, GameCommand, GameEvent, GameManifest,
    GameObservation, HeldStep, HeroFacts, HeroInfo, HireTarget, MapHero, MonsterGlance,
    MovedArtifact, Moves, Pos as WirePos, Puzzle, Rumour, Scenario, SchoolChoice, SkillOffer,
    ThievesGuild, TileGlance, TownCommand, TownOffer, TownScreen, Trade, TradeHeld, Ways,
};
use h3_render::Bugs;
use h3_sdl::{Config, CursorImage, Event, Key, ReadBack, Window};
use h3_ui::book::Memory as BookMemory;
use h3_ui::clock::Clock;
use h3_ui::keys::Window as Own;
use h3_view::shell::scenario::Informed;

use crate::altar;
use crate::altar_play;
use crate::army_play;
use crate::audio::{Library, OPENING_MS, Player};
use crate::battles::{self, Battles};
use crate::book_play;
use crate::cast_play;
use crate::dialogs::{self, Attended, Closed, Dialog as _, Graphics, Settings, Sounds};
use crate::files;
use crate::gain_play::{self, Gains, Shown};
use crate::hero_play;
use crate::hill_fort_play;
use crate::leaving::{self, Leaving};
use crate::market_play;
use crate::meeting_play;
use crate::others_play;
use crate::overview_play;
use crate::page_turn::{self, PageTurns};
use crate::paint::{self, Assets, Painter, Setup, Widened};
use crate::play::{End, Strode};
use crate::popup_play;
use crate::puzzle_play;
use crate::quest_play;
use crate::recruit_play;
use crate::screens_play::{self, Opened, Undug};
use crate::shipyard_play;
use crate::start_gain::Completed;
use crate::tavern_play;
use crate::thieves_play;
use crate::town_play;
use crate::town_screen::Kit;
use crate::university_play;
use crate::world_play;
use h3_battle_client::writes;

pub(crate) mod after;
mod ahead;
pub(crate) mod before;
mod front;
mod grafts;
pub(crate) mod met;
pub(crate) mod opened;
pub(crate) mod options;
mod parting;
mod strides;
pub(crate) mod talk;
mod thinking;
pub(crate) mod unseen;
pub(crate) mod watch;
mod ways;
use talk::Talk;

/// How far past a change the window looks for the next one before it waits for input only: a
/// record's view, whose next change may be far off.
const LOOK_AHEAD_MS: u32 = 600_000;

/// The longest wait for input, so that the clock is read now and then.
const WAIT_MS: u32 = 250;

/// The longest wait for input while a question to a server's host is open (E24 M8 T5a,
/// *provisional*): its answer is looked for at each pass.
const POLL_MS: u32 = 10;

/// The pointer's point once it left the window: off the frame, where no edge scrolls.
const OFF: [i32; 2] = [-1, -1];

/// Why a dialog hosted on the viewer's own turn closes once the turn is over ([`Session::passed`],
/// in play's report).
pub(crate) const TURN_OVER: &str = "the turn is over";

/// How long the window shows each draw a millisecond of the map's clock holds before its last
/// (E24 M4 T1b2, *provisional*, a review item: a computer's steps at speed 4, which the original
/// shows as fast as it draws them), in milliseconds of the window's own clock.
pub const HOLD_MS: u64 = 20;

/// How long after the others' walks shown again, or the viewer's own, an unattended view's quit key is
/// still meant for them, ms (E24 M8 T11, *provisional*: it ends the view a moment later). In play the
/// key asks the original's question, right after a walk too.
const LATE_MS: u32 = 1_000;

/// The command's options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    id: String,
    keys: Option<PathBuf>,
    scale: Option<u32>,
    vsync: bool,
    fullscreen: bool,
    /// The cursor drawn into the frames, no hardware cursor (`--drawn-cursor`; since E24 M6
    /// T3c2b2 play's too).
    pub(crate) drawn_cursor: bool,
    pub(crate) bugs: Bugs,
    pub(crate) install: PathBuf,
    pub(crate) map: PathBuf,
    /// Unattended for this many seconds; whether each frame is read back.
    pub(crate) run: Option<(u32, bool)>,
    /// No sound (E24 M2 T5).
    mute: bool,
    /// Where each cue played is written (the cue's line and the clock's millisecond it played at;
    /// since E24 M5 T6a also `<ms> heard <track>` where the music heard changes, `-` silence).
    pub(crate) cues: Option<PathBuf>,
    /// Where each of the map's frames shown is written (E24 M6 T9, design-m6 §6.59: play's
    /// `--frames`, `h3play.py against`'s): `t<ms>.xrgb`, the frame's pixels as the window takes
    /// them, the later of two at one millisecond.
    pub(crate) frames: Option<PathBuf>,
    /// A whole game's record played without a recording (E24 M4 T4c): the record, its map file
    /// and the packs' folder.
    record: Option<(PathBuf, PathBuf, PathBuf)>,
    /// Play's battles by hand in an unattended run (E24 M5 T7b, play's `--by-hand`,
    /// *provisional*): a live battle's humans take the window's mouse and keys, no presses.
    pub(crate) by_hand: bool,
    /// The map faded in at the view's start after the host's black (E27 M5 T2a, decision 89:
    /// the first view of a single human's game the host began, [`crate::play::play`]): see
    /// [`fade_in`].
    pub(crate) fade_in: bool,
    /// The graphics options (E27 M5 T7, decision 116): play's host's ([`crate::play::Folders`]),
    /// the default's elsewhere.
    graphics: Graphics,
    /// The sound options (E24 M6 T9), likewise.
    sounds: Sounds,
    /// Who looks on as the map plays (E24, the soak: [`crate::soak`]), a window's with no display.
    pub(crate) watch: Option<watch::Watcher>,
}

/// How long a record may play before it must be at its end (E24 M4 T4c), ms: an hour.
pub const RECORD_LIMIT: u32 = 3_600_000;

impl Options {
    /// Parses `<sequence | situation> [--keys <file>] [--scale <n>] [--vsync] [--fullscreen]
    /// [--drawn-cursor] [--mute] [--cues <file>] [--bugs fixed|original] [--install <dir>]
    /// [--map <dir>] [--check <s> | --measure <s>]`.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut id, mut keys, mut scale, mut install, mut map) = (None, None, None, None, None);
        let (mut vsync, mut fullscreen, mut drawn_cursor) = (false, false, false);
        let (mut mute, mut cues) = (false, None);
        let (mut bugs, mut run) = (Bugs::Fixed, None);
        let (mut record, mut record_map, mut packs) = (None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("window: `{arg}` needs a value"))
            };
            let number = |v: String| {
                v.parse::<u32>()
                    .map_err(|_| format!("window: bad number `{v}` for `{arg}`"))
            };
            match arg.as_str() {
                "--keys" => keys = Some(PathBuf::from(value()?)),
                "--scale" => scale = Some(number(value()?)?.clamp(1, 16)),
                "--vsync" => vsync = true,
                "--fullscreen" => fullscreen = true,
                "--drawn-cursor" => drawn_cursor = true,
                "--mute" => mute = true,
                "--cues" => cues = Some(PathBuf::from(value()?)),
                "--bugs" => {
                    bugs = match value()?.as_str() {
                        "fixed" => Bugs::Fixed,
                        "original" => Bugs::Original,
                        _ => return Err("window: --bugs takes fixed or original".into()),
                    };
                }
                "--install" => install = Some(PathBuf::from(value()?)),
                "--map" => map = Some(PathBuf::from(value()?)),
                "--check" => run = Some((number(value()?)?, true)),
                "--measure" => run = Some((number(value()?)?, false)),
                "--record" => record = Some(PathBuf::from(value()?)),
                "--record-map" => record_map = Some(PathBuf::from(value()?)),
                "--packs" => packs = Some(PathBuf::from(value()?)),
                flag if flag.starts_with("--") => {
                    return Err(format!("window: unknown option `{flag}`"));
                }
                name if id.is_none() => id = Some(name.to_owned()),
                extra => return Err(format!("window: unexpected `{extra}`")),
            }
        }
        let record = match (record, record_map) {
            (Some(r), Some(m)) => Some((r, m, packs.unwrap_or_else(files::default_packs))),
            (None, None) => None,
            _ => return Err("window: --record and --record-map go together".into()),
        };
        if record.is_some() && id.is_some() {
            return Err("window: a record plays alone, without a sequence or a situation".into());
        }
        let id = match &record {
            Some((r, _, _)) => r.display().to_string(),
            None => id.ok_or("window: needs a sequence, a situation or --record")?,
        };
        Ok(Self {
            id,
            record,
            by_hand: false,
            fade_in: false,
            graphics: Graphics::default(),
            watch: None,
            sounds: Sounds::default(),
            keys,
            scale,
            vsync,
            fullscreen,
            drawn_cursor,
            bugs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            run,
            mute,
            cues,
            frames: None,
        })
    }
}

/// The viewer's own side's chess clock in a battle against another player's side, as its host
/// tells it ([`Session::side_clock`]; E24 M8 T6b2): the allowance's base (each side's time at the
/// battle's start), the time left now (as told, less what ran since it was read) and whether it
/// runs (the side to act's alone; a side at 0 is the computer's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SideClock {
    /// The allowance's base, ms.
    pub base: u32,
    /// The time left, ms.
    pub left: u32,
    /// Whether it runs.
    pub running: bool,
}

/// What a view's screen has begun that a server's timer waits for ([`Session::begun`]). A shown
/// battle's is its own seat's to tell ([`GameSeat::begin`]), a meeting's its window's as it opens
/// ([`Session::trade_shown`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Begun {
    /// The viewer's hidden battle: its question over the map.
    Battle,
    /// The viewer's level-up's dialog.
    LevelUp,
    /// The map in the viewer's turn, back after a battle.
    Map,
}

/// Where the window's map comes from (E24 M5 T2b): the command's options (a sequence, a
/// situation or a record's file), or a human's view in the hot seat's session (E24 M5 T3b, play's:
/// [`crate::play`]), set up from its record since the view was last left as a record's file is
/// (the live start, `paint::for_live`).
pub(crate) enum Source<'a> {
    Options,
    Session(&'a mut (dyn Session + 'a)),
}

/// The hot seat's session as a human's view in the window sees it (E24 M5 T3b, play's
/// `crate::play::Viewed`): the view set up from the seat's record since it was last left, its End
/// Turn played there, the session's clock read from the window's, and where the view was left
/// once the turn passed from it.
/// Play's cast through the session (E24 M6 T5f1, [`Session::cast`]): the events the viewer was
/// told of it, or why it was refused.
pub(crate) type Cast = Result<Vec<GameEvent>, Refusal>;

/// The targets of play's cast with a target (E24 M6 T5f2, [`Session::cast_targets`]): the
/// engine's targets, or why the cast is refused whatever its target (the engine's refusal before
/// it, `GameAnswer::CastTargets::refused`; the host's words).
pub(crate) type Targets = Result<Vec<WirePos>, Refusal>;

/// Why play's cast was refused (E24 M6 T5f1): the engine's `GameReject::Cast`, or another
/// refusal in words (the host's: the turn's time ran out, a level-up holds the game; another of
/// the engine's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The engine's refusal of the cast.
    Cast(CastReject),
    /// Another, in words.
    Other(String),
}

/// Another human's part of the last command at a machine they share ([`Session::lent`]; E24 M7 T9).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Lent {
    /// Its colour.
    pub colour: u8,
    /// Its own view after the command.
    pub view: GameObservation,
    /// What it was told of it, in order.
    pub events: Vec<GameEvent>,
}

pub(crate) trait Session {
    /// The computer's attack on a human of this hot seat that the view's record numbers `battle`
    /// (E24 L2, design §5.34): its cover's box's facts; none for no attack, or where the original
    /// shows none (a game of one human, a server's).
    fn attacked(&self, _battle: u32) -> Option<Attack> {
        None
    }
    /// The map file the game was begun on (its name in play's report).
    fn map(&self) -> &Path;
    /// Whether the game is played by SoD's version (`map_kind`, the game's +0x1F698, 2: the hero
    /// screen, the meeting, the Altar and the combinations' questions). Every single scenario, hot
    /// seat and server's game is, **whatever its map's format** (`new_game_start` 0x58C570 takes
    /// the players' editions' version, never the map's; recorded on an RoE and an AB map: E24 M6 T9,
    /// design-m6 §6.59); only an RoE's or AB's campaign is not (0x4BFF24), and none is hosted.
    fn sod(&self) -> bool {
        true
    }
    /// The game's rules.
    fn rules(&self) -> &GameRuleset;
    /// The viewer's colour.
    fn colour(&self) -> u8;
    /// The players' own names by their colours, those without one shown by their colour's (E24 M8
    /// T7e, MCL-Q107 (c): a network game's from its setup; since E24 M6 T9 a hot seat's typed
    /// ones). None by default.
    fn names(&self) -> BTreeMap<u8, String> {
        BTreeMap::new()
    }
    /// The viewer's record since its view was last left, and the facts the host saw.
    ///
    /// # Errors
    /// No record; it does not read.
    fn record(&self) -> Result<(GameRecord, Live), String>;
    /// The record of whoever fights the battle [`Session::record`] numbers `battle`, with its number
    /// there: the viewer's own, or another human's of a hot seat, whom a computer attacks while this
    /// view waits (E24 L2, R-l2-2: the viewer's record has its start and its end alone).
    ///
    /// # Errors
    /// As [`Session::record`].
    fn fought(&self, battle: u32) -> Result<(GameRecord, u32), String> {
        Ok((self.record()?.0, battle))
    }
    /// What the engine shows the viewer now (E24, the soak, which compares the seat's view with it);
    /// none without the engine on this machine.
    fn truth(&self) -> Option<GameObservation> {
        None
    }
    /// The viewer's End Turn played at the host's clock `now` (ms; read first: a turn whose time
    /// ran out is not ended again): whether its turn runs again in this view (its next day: the
    /// view kept, its turns' starts given from its record); not after the turn's time ran out
    /// (E24 M5 T8, F1, R1-1: the view is left, the next set up from it); since E24 M5 T8 (F3,
    /// R3-1) the engine's refusal (a decision of the viewer's open), which leaves all as it was.
    ///
    /// # Errors
    /// The session's.
    fn end_turn(&mut self, now: u64) -> Result<Ended, String>;
    /// What came since an End Turn that waits ([`Ended::Waits`], E24 M8 T5a) at the host's clock
    /// `now`: the viewer's next turn ([`Ended::Again`], its turns' starts from its record), the
    /// game's end or a turn passed on that leaves the view ([`Ended::Left`]); since E24 M8 T5b1
    /// more of the others' turns told since the last ask ([`Ended::Grew`]: the view grafts its
    /// record's turns on), else it waits on.
    ///
    /// # Errors
    /// The session's (the connection dropped, a frame that does not fold).
    fn waited(&mut self, _now: u64) -> Result<Ended, String> {
        Ok(Ended::Left)
    }
    /// Whether the view opens waiting through another player's turn (E24 M8 T5b2a, design-m8
    /// §8.23: a server's seat joined in it, its record starting in it, which the view's start
    /// plays at once): [`Session::waited`] asked from the first pass, as after an End Turn that
    /// waits.
    fn waits(&self) -> bool {
        false
    }
    /// The message a server's session kept since the view last waited, its frames read on at the
    /// host's `now` (E24 M8 T5b2c3c, design-m8 §8.28; MCL-Q104 (b)): while a screen, a box or a
    /// hosted dialog runs on another player's turn, the network read on as the original's
    /// dialogs read it; one kept closes what is open. Asking changes nothing but the frames read:
    /// [`Session::waited`] then tells the viewer's turn or the game's end as before. None on the
    /// viewer's own turn, and none by default (a hot seat's humans share one machine).
    ///
    /// # Errors
    /// The session's (the connection dropped, a frame that does not fold).
    fn kept(&mut self, _now: u64) -> Result<Option<KeptMessage>, String> {
        Ok(None)
    }
    /// The viewer's trade in a network game and what its seat's view shows of the two heroes now
    /// (GAM-TEM-005; E24 M6 T9, design-m6 §6.61): the hosted meeting lays itself out again as it
    /// changes, and closes with it. None without one.
    fn trade(&self) -> Option<Traded> {
        None
    }
    /// The viewer's exchange screen in a trade holds the artifact at `place` of its hero on the
    /// cursor, or nothing (E24 M6 T9, design-m6 §6.61): told to the trade's other player alone,
    /// whose [`Traded::held`] it is. The screen says it at each pass; nobody is told in any other
    /// game.
    ///
    /// # Errors
    /// The session's (the connection dropped).
    fn hold(&mut self, _place: Option<ArtifactPlace>) -> Result<(), String> {
        Ok(())
    }
    /// The last meeting an ally's hero opened with the viewer's on another player's turn that is not
    /// shown yet (E24 M6 T9): its number among the seat's trades and whether it is open still. The
    /// view hosts it once the map stands idle and showed the walks before it ([`met`]), what the
    /// viewer had open closed by [`KeptMessage::Trade`].
    fn trade_due(&self) -> Option<(u32, bool)> {
        None
    }
    /// The viewer's game as the last meeting an ally's hero opened with the viewer's since its own
    /// last turn's start opened, and as it closed (the first again while it is open): E24 M8.
    fn traded(&self) -> Option<&[GameObservation; 2]> {
        None
    }
    /// That meeting shown (E24 M6 T9), so due no more; or, not `shown`, closed by a message while
    /// the trade goes on: due again.
    fn trade_shown(&mut self, _shown: bool) {}
    /// The viewer's towns by their ids as its seat's view lists them now (E24 M8 T9, R4-2: an open
    /// town screen ends once they are not those it opened with); none without a host.
    fn towns(&self) -> Option<Vec<u16>> {
        None
    }
    /// Whether its seat's view still tells the buildings of the town `town` (E24 M8, MCL-Q195: an
    /// open screen of an ally's town ends once its owner lost it); true without a host.
    fn tells(&self, _town: u16) -> bool {
        true
    }
    /// The connection dropped and the seat re-taken by its token at the host's `now` (ms) once
    /// the drop planned is due (E24 M8 T5c2, design-m8 §8.32: a server's seat, `connect --window
    /// --drop`): what happened, a line each (none: nothing dropped). The view lives on through
    /// it: what the seat missed is told as any frame ([`Session::waited`] grafts the others'
    /// turns), the seat's clock told anew. None by default (a hot seat's, a record's).
    ///
    /// # Errors
    /// The session's (the dial, the welcome, the re-join's record).
    fn dropped(&mut self, _now: u64) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
    /// The host's clock read at `now` (ms) when the session's deadline is due (its first reading
    /// too): whether the turn the view shows still runs (E24 M5 T8, F1, R1-1: not when its time
    /// ran out and the viewer's next turn runs).
    ///
    /// # Errors
    /// The session's.
    fn tick(&mut self, now: u64) -> Result<bool, String>;
    /// The session read on under a dialog hosted over the view at the host's `now` (E24 M6 T8,
    /// design-m6 §6.50, `crate::dialogs::attend`): why the dialog closes now, a message kept on
    /// another player's turn ([`Session::kept`]) or the turn it was opened in over
    /// ([`Session::tick`]: its time ran out, the game ended, the viewer's next turn begun; a
    /// battle of the viewer's or the next turn then waits for the view); none while it stays.
    /// Reading a server's session sends its seat's keep-alive too.
    ///
    /// # Errors
    /// The session's.
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        if let Some(kept) = self.kept(now)? {
            return Ok(Some(kept.told()));
        }
        Ok((!self.tick(now)?).then_some(TURN_OVER))
    }
    /// The view left, the turn passed from it.
    fn leave(&mut self);
    /// The viewer's hero `hero`'s moves now (`GameQuery::Moves`, E24 M5 T4a): none outside its
    /// turn, with a decision of its open, or for a hero not its own on the map. Since E24 M8 T5a
    /// asked without waiting (the user: the queries asynchronous): none outside while its answer
    /// has not come (a server's), the window asking again at its next passes.
    ///
    /// # Errors
    /// The session's (the connection dropped, a frame that does not fold).
    fn moves(&mut self, hero: u16) -> Result<Option<Option<Moves>>, String>;
    /// The viewer's hero `hero`'s ways to every tile now (`GameQuery::Ways`, E24 M8, design-m8 §8.70):
    /// as [`Session::moves`]'s.
    ///
    /// # Errors
    /// The session's, as [`Session::moves`]'s.
    fn ways(&mut self, _hero: u16) -> Result<Option<Option<Ways>>, String> {
        Ok(Some(None))
    }
    /// The destinations of the viewer's heroes as its last view left them, or its save (E24 M8).
    fn goals(&self) -> Vec<(u8, Pos)> {
        Vec::new()
    }
    /// The destinations as the view leaves them kept, for the next view and a save.
    fn keep_goals(&mut self, _goals: &[(u8, Pos)]) {}
    /// The viewer's hero `hero` walked along `path` (`MoveHero`, E24 M5 T4a) at the host's clock
    /// `now` (ms; read first, E24 M5 T8: a turn whose time ran out refuses it): why the game or
    /// the host refused it, none when it took it.
    ///
    /// # Errors
    /// The session's (a frame that does not read).
    fn walk(&mut self, now: u64, hero: u16, path: Vec<WirePos>) -> Result<Option<String>, String>;
    /// The viewer's hero walked off along the path as one streamed command, each step shown
    /// `step_ms` (E24's last task, L7: `Walk`, one step's `MoveHero`), as [`Session::walk`] else.
    ///
    /// # Errors
    /// As [`Session::walk`]'s.
    fn walk_off(
        &mut self,
        now: u64,
        (hero, path): (u16, Vec<WirePos>),
        _step_ms: u32,
    ) -> Result<Option<String>, String> {
        self.walk(now, hero, path)
    }
    /// What the walk's host told of it past the viewer's message `after` (L7), without waiting: with
    /// `ask` its next step asked of a host that takes it so, or (`true`) its stop given.
    ///
    /// # Errors
    /// The session's.
    fn stride(&mut self, _after: u32, _ask: Option<bool>) -> Result<Strode, String> {
        Ok(Strode::Over)
    }
    /// The number of the viewer's last message (L7).
    fn last_told(&self) -> u32 {
        0
    }
    /// The viewer's first open decision but a battle as its frames told it (E24 M5 T4b: a
    /// visit's question's facts; since E24 M8 T3a the session's `GameDecision`, the view's
    /// `decision`), none without one.
    fn decision(&self) -> Option<Decision>;
    /// The viewer's `answer` to its first open decision (`GameCommand::Answer`, E24 M5 T4b) at the
    /// host's clock `now` (as [`Session::walk`]'s): why the game or the host refused it, none
    /// when it took it.
    ///
    /// # Errors
    /// The session's (a frame that does not read).
    fn answer(&mut self, now: u64, answer: WireAnswer) -> Result<Option<String>, String>;
    /// The viewer's hero `hero` visits the entered object under it again (`Revisit`, E24 M5
    /// T4b: Space) at the host's clock `now` (as [`Session::walk`]'s): why the game or the host
    /// refused it, none when it took it.
    ///
    /// # Errors
    /// The session's (a frame that does not read).
    fn revisit(&mut self, now: u64, hero: u16) -> Result<Option<String>, String>;
    /// Another human's level-up that holds the game in the viewer's turn (E24 M5 T9b, design
    /// §5.42, `MCL-STUB-19` lifted: a two humans' battle's defender that won, GAM-BAT-008, a
    /// decision of its owner's outside its turn, `hero_level_up` 0x4AE42C): its dialog's facts as
    /// its owner's decision gives them (`h3_map_view::engine::leveled`) and its owner's colour;
    /// none without one. While it holds, [`Session::answer`] answers it through its owner's
    /// seat, and the viewer's turn runs on in the view.
    fn held_level(&self) -> Option<(Leveled, u8)> {
        None
    }
    /// Another human's level-ups as the last command told them (E24 L4, `MCL-STUB-26` lifted: a two
    /// humans' battle's defender that won), in order, each with its owner's colour: those the engine
    /// took at once (no offer or one, GAM-BAT-008), then the one it holds open; after the answer to
    /// the level `answered`, those after it.
    fn held_levels(&self, _answered: Option<u8>) -> Vec<(Leveled, u8)> {
        self.held_level().into_iter().collect()
    }
    /// A hot seat begun with more than one human (E24 M5 T5, design §5.31): the view's hand-over
    /// (`paint::Seated`); none: its turn starts uncovered.
    fn seated(&self) -> Option<&paint::Seated> {
        None
    }
    /// Whether the view is a game's first, begun or begun again and not covered (E24 M5 T9b,
    /// design §5.42): `game_main` plays the first day's `newday.wav` once the adventure manager
    /// started (0x4EFE53, a new game or a restart; a load none), which the view does not; a hot
    /// seat's covered start sounds it among its start's.
    fn first_day(&self) -> bool {
        false
    }
    /// A timed game's clock for the view (E24 M5 T5 part five, design §5.32): the turn's limit
    /// and the time the session gives the view's turn now, ms; none: unlimited turns.
    fn clock(&self) -> Option<(u32, Option<u32>)> {
        None
    }
    /// The turn's warning's sound's length, ms, by `read` the first time play asks (E24 M5 T8,
    /// F4, R4-7: kept for its later views; none: unknown).
    fn warning_sample(&mut self, read: &mut dyn FnMut() -> Option<u32>) -> Option<u32> {
        read()
    }
    /// The screen chat's lines the view before left (MCL-Q70), each first drawn by the clock of
    /// a view whose 0 is the host's `now` (ms); taken.
    fn chat(&mut self, _now: u64) -> Vec<ChatLine> {
        Vec::new()
    }
    /// The view's screen chat `lines` as it is left at its millisecond `ms`, the host's `now`.
    fn keep_chat(&mut self, _lines: Vec<ChatLine>, _ms: u32, _now: u64) {}
    /// The chat's sounds' lengths, ms (`chat.wav`, `sysmsg.wav`, `playexit.wav`), by `read` the
    /// first time play asks (E24 M8 T5b2c4b; none: unknown).
    fn chat_samples(&mut self, read: &mut dyn FnMut() -> [Option<u32>; 3]) -> [Option<u32>; 3] {
        read()
    }
    /// The colours of the human players (E24 M8 T5b2c4b: a whisper's addressee named, else
    /// `???`), the viewer's alone by default.
    fn humans(&self) -> Vec<u8> {
        Vec::from([self.colour()])
    }
    /// The viewer's chat line `typed` (E24 M8 T5b2c4b, design-m8 §8.30): over a server sent to
    /// the other players or a whisper's; a hot seat's shown only.
    ///
    /// # Errors
    /// The connection dropped.
    fn say(&mut self, _typed: &Typed) -> Result<(), String> {
        Ok(())
    }
    /// The chat's lines from outside the view since the last call (E24 M8 T5b2c4b): another
    /// player's, another human's turn begun, the ping's answer; none in a hot seat.
    fn heard(&mut self) -> Vec<Said> {
        Vec::new()
    }
    /// The view's turn's timer started at the host's `now` (ms): the session's clock, held while
    /// no human's turn ran on the screen, runs again.
    fn started(&mut self, _now: u64) {}
    /// The view's screen shows `what`, which a server's timer waits for, 15 s at most (E24 M8,
    /// design-m8 §8.68): told it where its clock says so, once. Given at every pass while it shows;
    /// nothing without a server.
    fn begun(&mut self, _what: Begun) {}
    /// The time the host's clock gives the view's turn at the host's `now` (ms), when the host
    /// runs its clock on its own (E24 M8 T5c1, design-m8 §8.31: a server's, from its own start of
    /// the turn): the view's timer started then is placed by it. None: the view's own clock is
    /// the host's (the hot seat's session held until the view's timer starts).
    fn turn_left(&mut self, _now: u64) -> Option<u32> {
        None
    }
    /// The viewer's battle the host holds (E24 M5 T6a, design §5.33: a walk's or an answer's
    /// battle against a monster, guards or a neutral), asked once the walk or the answer that
    /// began it was played: its battle client's seat, opened (the window loads it with
    /// `h3_battle_client::battle::Ground::load_game` and hosts the element), the session's clock
    /// held from the host's `now` (ms) until [`Session::returned`] (MCL-Q75 (b), the user at
    /// T6a, *provisional* in play's host: every battle pauses the turn's timer and gives its time
    /// back, no battle clock); a server's not held (E24 M8 T6a: its turn's timer runs on,
    /// [`Session::battle_ran`]). None without one (each source but play's).
    /// `battle` names it (E24 M8 T8a, design-m8 §8.50): the number of the record's `GameEvents`
    /// that began it, another of the viewer's perhaps begun since.
    fn battle(&mut self, _now: u64, _battle: u32) -> Option<GameSeat> {
        None
    }
    /// A hidden battle of the viewer's handed over at the host's `now` (ms; E24 M8 T9, R6-4: none
    /// of its passes calls [`Session::battle`]): whether the session's clock is held until
    /// [`Session::returned`] as through a shown one (a hot seat's, MCL-Q75 (b)); a server's turn's
    /// timer runs on, the map's clock with it. Not held by default. `battle` names it as
    /// [`Session::battle`]'s.
    fn hidden_battle(&mut self, _now: u64, _battle: u32) -> bool {
        false
    }
    /// The viewer's hero `hero`'s army as its host tells it now (E24 M5 T6a: after its battle;
    /// since E24 M8 T3d the seat's view, its `GameArmies`), by slot; none for a hero not the
    /// viewer's on the map, and a record's (its fights carry the armies it told).
    fn army(&self, _hero: u16) -> Option<Vec<ArmyStack>> {
        None
    }
    /// The viewer's game as the engine projects it now (E24 M6 T1c2: the army dialog drawn
    /// from it, again after each of its moves); none without one (each source but play's).
    fn view(&self) -> Option<GameObservation> {
        None
    }
    /// The record and the battle's number in it of whom the hidden battle `battle` asks its question
    /// ([`Session::hidden_question`]; R-join-3: of two humans of this machine the one whose side is to
    /// act): its hero the text's.
    ///
    /// # Errors
    /// The record does not read.
    fn asked_in(&self, battle: u32) -> Result<(GameRecord, u32), String> {
        self.fought(battle)
    }

    /// The viewer's game as the messages before the one numbered `n` left it (E24 L3, R-l3-5: a popup's
    /// over a map behind what it was told, `h3_map_view::timeline::Loop::behind`); none without a
    /// host's record of them.
    fn view_before(&self, _n: u32) -> Option<GameObservation> {
        None
    }
    /// The viewer's game as a window's close tells it to the map (E24 M6 T8, design-m6 §6.54): as
    /// [`Session::view`], or as the shown turn left it where its time ran out under the window with
    /// the viewer's next turn running (that day's income and movement are told as it begins, after
    /// the expiry's box).
    fn closing_view(&self) -> Option<GameObservation> {
        self.view()
    }
    /// The viewer's treasury in the resource bar's order, as [`Session::closing_view`] holds it (E24
    /// L1, `crate::purse`: read at every pass, the view not copied); none without a host's view.
    fn treasury(&self) -> Option<[i32; 7]> {
        None
    }
    /// Whether the viewer's quest log lists a quest, as [`Session::treasury`] (E24 L9: the Quest Log
    /// button after a visit); none without a host's view.
    fn log_lit(&self) -> Option<bool> {
        None
    }
    /// The viewer's hero `hero`'s facts as its seat was told them (E24 M6 T3a, MCL-Q65: the
    /// status window's primary skills, morale and luck after a reply; since E24 M8 T3c its
    /// `GameFacts`, `MCL-STUB-100` lifted); none for a hero not its own, or without a host (each
    /// source but play's).
    fn facts(&self, _hero: u16) -> Option<HeroFacts> {
        None
    }
    /// Whether the hero screen takes the artifacts' moves here (E24 M6 T3c2b2, design-m6 §6.14:
    /// the session reads [`Session::artifact_held`]); not without a host (each source but
    /// play's): its worn and carried artifacts then take no left press but the Catapult's box.
    fn artifact_moves(&self) -> bool {
        false
    }
    /// What the viewer's hero `.0`'s screen reads of the engine while the artifact `held` is on
    /// its cursor, dropped on hero `.1` (E24 M6 T3c2b2; since T9 the host's `GameQuery::Held`; the
    /// hero itself on the hero screen, since E24 M6 T4b4 either hero of a meeting), after the
    /// meeting's `steps`; none for a hero not its own, steps the host would refuse, or without a host
    /// (each source but play's).
    fn artifact_held(
        &self,
        _heroes: (u16, u16),
        _held: &h3_map_view::hero::Held,
        _steps: &[HeldStep],
    ) -> Option<crate::held::Read> {
        None
    }
    /// The combination the viewer's starting bonus completed, asked about first thing in its first
    /// turn (E24 M6, design-m6 §6.70), while it is not answered and its hero wears the parts; none by
    /// default.
    fn start_asks(&self) -> Option<Completed> {
        None
    }
    /// That question answered: asked no more, whatever the answer.
    fn start_answered(&mut self) -> Option<Completed> {
        None
    }
    /// The assemblies the viewer's yes asked for over its battle's screen since the last call (E24
    /// design-m6 §6.48: hero and combination), the host's to play; none while its turn does not run
    /// (E24 L2, R-l2-6: kept for its next one's view). None by default.
    fn spoils(&mut self) -> Vec<(u16, u32)> {
        Vec::new()
    }
    /// The details of the hero `hero` by the view of the human of this machine it belongs to, with the
    /// combinations that human was asked of so far (E24 L4: a hidden battle's winner, the viewer's
    /// hero or, in a hot seat, another human's whom a computer attacked); none by default.
    fn winner(&self, _hero: u16) -> Option<(h3_protocol::wire::game::HeroDetails, BTreeSet<u32>)> {
        None
    }
    /// The combinations that human was asked of now `combinations`.
    fn winner_asked(&mut self, _hero: u16, _combinations: BTreeSet<u32>) {}
    /// That human's yes to the combination `whole` on `hero`, which [`Session::spoils`] gives in his own
    /// turn.
    fn winner_assembles(&mut self, _hero: u16, _whole: u32) {}
    /// The combinations the viewer's hero screens asked of after a drop or saw equipped (E24 M6
    /// T3c2b2: the original's player record bits +0xE8, the client's per session); none without a
    /// host.
    fn combinations(&self) -> BTreeSet<u32> {
        BTreeSet::new()
    }
    /// The viewer's hero screens' combinations now `combinations`, kept for its next screen (E24
    /// M6 T3c2b2); nothing kept without a host.
    fn remember(&mut self, _combinations: BTreeSet<u32>) {}
    /// The viewer's management `command` (`GameCommand::Manage`, E24 M6 T1c2: the army dialog's
    /// moves) at the host's clock `now` (as [`Session::walk`]'s): why the game or the host
    /// refused it, none when it took it.
    ///
    /// # Errors
    /// The session's; none taken (each source but play's).
    fn manage(&mut self, _now: u64, _command: GameCommand) -> Result<Option<String>, String> {
        Err("no management is played here".into())
    }
    /// The viewer's town `command` (E24 M7 T3a: the town screen's opening, `TownCommand::Open`)
    /// at the host's clock `now` (as [`Session::walk`]'s): why the game or the host refused it,
    /// none when it took it.
    ///
    /// # Errors
    /// The session's; none taken (each source but play's).
    fn town(&mut self, _now: u64, _command: TownCommand) -> Result<Option<String>, String> {
        Err("no town command is played here".into())
    }
    /// The hall's offer of the viewer's town `town` now (`GameQuery::TownOffer`, E24 M7 T4d1: the
    /// hall's never, not now, now and paid); none for a town not its own, or without a host (each
    /// source but play's). Since E24 M8 T5a asked without waiting, as [`Session::moves`]: none
    /// outside while its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn offer(&mut self, _town: u16) -> Result<Option<Option<TownOffer>>, String> {
        Ok(Some(None))
    }
    /// The town screen's facts of the town `town` now (`GameQuery::TownScreen`, E24 M7's T90
    /// read-in, design-m7 §7.56; E09 design §168: the ship, each index's week of growth and the
    /// growth box's map parts): none for a town neither the viewer's nor its hero's visit of an
    /// ally's, or without a host (each source but play's). Asked without waiting, as
    /// [`Session::offer`]: none outside while its answer has not come; a query, so asked on
    /// another player's turn too.
    ///
    /// # Errors
    /// The session's.
    fn town_screen(&mut self, _town: u16) -> Result<Option<Option<TownScreen>>, String> {
        Ok(Some(None))
    }
    /// The spells in the book of the viewer's hero `hero` now (`GameQuery::Book`, E24 M6 T5c2,
    /// design-m6 §6.22: the cast button's book and the hero screen's Spell Book), each at its
    /// mastery and cost on the hero's ground; none for a hero not its own, or without a host
    /// (each source but play's). `moved`: its artifacts as the window that opens the book holds
    /// them (the Altar's; E24 M6 T9), none elsewhere. Asked without waiting, as
    /// [`Session::moves`]: none outside while its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn book(
        &mut self,
        _hero: u16,
        _moved: &[MovedArtifact],
    ) -> Result<Option<Option<Vec<BookSpell>>>, String> {
        Ok(Some(None))
    }
    /// The biography the map gives the hero `hero` (`GameQuery::Biography`, protocol v171,
    /// GAM-HER-008; E24 L5: asked as its hero screen opens): none where the map gives it none, for
    /// a hero whose screen the viewer may not open, and without a host (each source but play's).
    /// Asked without waiting, as [`Session::book`]: none outside while its answer has not come; a
    /// look, so on any player's turn.
    ///
    /// # Errors
    /// The session's.
    fn biography(&mut self, _hero: u16) -> Result<Option<Option<String>>, String> {
        Ok(Some(None))
    }
    /// The viewer's hero `hero` casts the spell `spell` at `target` (`GameCommand::Cast`, E24 M6
    /// T5f1, design-m6 §6.29: the hosted book's close on Fly, Water Walk, Summon Boat, Town Portal
    /// below Advanced, Visions, Disguise, no target; since E24 M6 T5f2, design-m6 §6.30, the
    /// target chosen in Dimension Door's or Scuttle Boat's dialog or Town Portal's list) at the
    /// host's clock `now` (as [`Session::walk`]'s): the events the viewer was told of it, or why
    /// it was refused.
    ///
    /// # Errors
    /// The session's; none taken (each source but play's).
    fn cast(
        &mut self,
        _now: u64,
        _hero: u16,
        _spell: u16,
        _target: Option<WirePos>,
    ) -> Result<Cast, String> {
        Err("no cast is played here".into())
    }
    /// Where the viewer's hero `hero` may cast `spell` now, a spell with a target, or why not
    /// (`GameQuery::CastTargets`, E24 M6 T5f2, design-m6 §6.30: asked as the hosted book closes
    /// on Dimension Door, Scuttle Boat or Town Portal from Advanced); the host's words where its
    /// turn's time ran out or a level-up holds the game. Asked without waiting, as
    /// [`Session::book`]: none while its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn cast_targets(&mut self, _hero: u16, _spell: u16) -> Result<Option<Targets>, String> {
        Ok(Some(Err(Refusal::Other("no cast is played here".into()))))
    }
    /// What the Visions of the viewer's hero `hero` tell of the monster at `at` now
    /// (`GameQuery::Monster`, protocol v144, ADV-INF-006; E24 M6 T9, design-m6 §6.58: its popup's):
    /// none where the engine tells nothing, and without a host (each source but play's). Asked
    /// without waiting, as [`Session::book`]: none outside while its answer has not come; a look,
    /// so on any player's turn.
    ///
    /// # Errors
    /// The session's.
    fn glance(
        &mut self,
        _hero: u16,
        _at: WirePos,
    ) -> Result<Option<Option<MonsterGlance>>, String> {
        Ok(Some(None))
    }
    /// What the tile `at` tells the viewer beside its view now (`GameQuery::Tile`, protocol v171,
    /// ADV-INF-009; E24 L3: its popup's): none where the engine tells nothing, and without a host.
    /// Asked without waiting, as [`Session::book`]: none outside while its answer has not come; a
    /// look, so on any player's turn.
    ///
    /// # Errors
    /// The session's.
    fn tile_glance(&mut self, _at: WirePos) -> Result<Option<Option<TileGlance>>, String> {
        Ok(Some(None))
    }
    /// The looks asked ([`Session::glance`], [`Session::tile_glance`]) and not taken no longer wanted:
    /// their popup is gone, an answer still to come not the next press's.
    fn forget_looks(&mut self) {}
    /// The colours the last town's quick view gave its picture, which a map garrison's popup shows
    /// (E24 L3, design-last §9.31, MCL-Q518): one per play session, every view's and player's, as the
    /// original's loaded picture; none before the first.
    fn quick_colours(&self) -> Option<u8> {
        None
    }
    /// A town's quick view shown in `colours` ([`Session::quick_colours`]).
    fn keep_quick_colours(&mut self, _colours: u8) {}
    /// The tavern's rumour as the viewer is told it now (`GameQuery::Rumour`, protocol v149,
    /// GAM-RUM-005; E24 M6 T6c2a, design-m6 §6.35: asked as a map Tavern's dialog opens): none
    /// unless the viewer is human, its turn runs and its tavern may open, and none without a host
    /// (each source but play's). Asked without waiting, as [`Session::book`]: none outside while
    /// its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn rumour(&mut self) -> Result<Option<Option<Rumour>>, String> {
        Ok(Some(None))
    }
    /// The viewer's day's income (`GameQuery::Income`, protocol v171, GAM-RES-003; E24 L10: asked as
    /// the Kingdom Overview opens and after what changes it): none for a player not in the game, and
    /// none without a host (each source but play's). Asked without waiting, as [`Session::rumour`].
    ///
    /// # Errors
    /// The session's.
    fn income(&mut self) -> Result<Option<Option<Vec<Amount>>>, String> {
        Ok(Some(None))
    }
    /// The Thieves' Guild the viewer may open now (`GameQuery::ThievesGuild`, TWN-TAV-007; E24 M6
    /// T6c2b, design-m6 §6.36: asked at a map Tavern's dialog's Thieves' Guild button, the
    /// engine's guild at the viewer's tavern count, level 0 where it owns no Tavern: a map Tavern
    /// counts nothing): none outside the viewer's turn or without a Tavern of its own or a map
    /// Tavern's decision open, and none without a host (each source but play's). Asked without
    /// waiting, as [`Session::rumour`]: none outside while its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn thieves_guild(&mut self) -> Result<Option<Option<ThievesGuild>>, String> {
        Ok(Some(None))
    }
    /// The viewer's puzzle map (E24 L8: `GameQuery::Puzzle`, `h3_game::puzzle`; decision 284: never
    /// its place on the map), on another player's turn too: none without a host (each source but
    /// play's) or a puzzle. Asked without waiting, as [`Session::rumour`].
    ///
    /// # Errors
    /// The session's.
    fn puzzle(&mut self) -> Result<Option<Option<Puzzle>>, String> {
        Ok(Some(None))
    }
    /// The viewer's hero `hero` digs where it stands at the host's `now` (E24 L8:
    /// `AdventureCommand::Dig`): its events as the viewer sees them, or why it was not taken.
    ///
    /// # Errors
    /// The session's.
    fn dig(&mut self, _now: u64, _hero: u16) -> Result<Result<Vec<GameEvent>, Undug>, String> {
        Ok(Err(Undug::Other("no host".to_owned())))
    }
    /// What the viewer was told of the others' last turns before its own that runs, as a record from
    /// its last turn's end to its own turn's start (E24 L8, `crate::others_play`), for a view that has
    /// not all of them, since it began after that end: a loaded game's, a seat's taken again, a hot
    /// seat's left as a computer's turn before another human's was over. None else.
    fn others(&self) -> Option<(GameRecord, Live)> {
        None
    }
    /// Whether the host has the scenario information (E24 L8b, `crate::dialogs::Dialogs::informs`).
    fn informs(&self) -> bool {
        false
    }
    /// What the scenario information tells beside the view (E24 L8b: `GameQuery::Scenario`,
    /// GAM-SCN-001), on another player's turn too. Asked without waiting, as [`Session::puzzle`].
    ///
    /// # Errors
    /// The session's.
    fn scenario(&mut self) -> Result<Option<Option<Scenario>>, String> {
        Ok(Some(None))
    }
    /// The turn's duration (`turndur.txt`'s record; unlimited without a host's).
    fn duration(&self) -> u8 {
        crate::host::UNLIMITED
    }
    /// The scenario information over the map, telling `informed`.
    ///
    /// # Errors
    /// The host has none.
    fn information(&mut self, _informed: Informed) -> Result<Box<dyn Attended + '_>, String> {
        Err("the host has no scenario information".to_owned())
    }
    /// The spell book's memory as the last book on the map left it (E24 M6 T5c2, design-m6
    /// §6.22: the original's one 0x684B40, shared by the cast button's book and the hero
    /// screens'); none before the first book, or without a host (each source but play's).
    fn book_memory(&self) -> Option<BookMemory> {
        None
    }
    /// The spell book's memory now `memory`, kept for the next book on the map (E24 M6 T5c2);
    /// nothing kept without a host.
    fn keep_book(&mut self, _memory: BookMemory) {}
    /// The Kingdom Overview's page and top rows as the last one left them (E24 L10: the original's
    /// globals 0x69CC54 and 0x69CC58, every view's and player's); its heroes' page from the first
    /// before the first one, or without a host.
    fn overview_memory(&self) -> overview::Memory {
        overview::Memory::default()
    }
    /// They are now `memory`, kept for the next one; nothing kept without a host.
    fn keep_overview(&mut self, _memory: overview::Memory) {}
    /// The spell book's page turns' clips (E24 M6 T9, design-m6 §6.58) while the host's Animate
    /// SpellBook is on; none (the turns at once) while it is off, before they are read, or without
    /// a host (each source but play's).
    fn page_turns(&self) -> Option<Arc<PageTurns>> {
        None
    }
    /// The page turns' clips read by `read` unless they were (once a play); what to tell of them.
    fn read_page_turns(&mut self, _read: &dyn Fn() -> PageTurns) -> Vec<String> {
        Vec::new()
    }
    /// The events the viewer was told of its last command, in order (E24 M7 T3a2: the town
    /// screen's visit's boxes, an `Open`'s or a hero's entry's walk's); none (each source but
    /// play's).
    fn last_events(&self) -> Vec<GameEvent> {
        Vec::new()
    }
    /// What the ally's hero `hero` of another human of this machine's was told of the last command
    /// (E24 M7 T9, MCL-Q325 (b), design-m7 §7.95): the original shows a town's visit's boxes and
    /// level-ups to their hero's owner when that player is human here (`player_id_is_human_here`
    /// 0x4CE970). A hot seat's host holds every seat, so it lends the owner's own events and view;
    /// none for a hero of the viewer's, a computer's or, over a server, any other seat's (each
    /// source but play's in a hot seat).
    fn lent(&self, _hero: u16) -> Option<Lent> {
        None
    }
    /// The viewer's battle the host holds as [`Session::battle`] gives it, the clock not held (E24
    /// M5 T6a: its first frame, which a switch fades in before the battle is handed over), by the
    /// number `battle`; none without it.
    fn opening(&mut self, _battle: u32) -> Option<GameSeat> {
        None
    }
    /// What the report has to tell of the connection since the last call (E24 M8 T8a), as
    /// [`Session::dropped`] gives it on the map: a battle's host pass reads it between.
    fn notes(&mut self) -> Vec<String> {
        Vec::new()
    }
    /// Whether the view must be left to open again ([`Session::anew`]).
    fn reopens(&self) -> bool {
        false
    }
    /// Why the view must be left to open again (E24 M8 T8a, design-m8 §8.50 step 4), taken: over a
    /// server the seat re-joined and its messages do not follow those the view laid out. The host
    /// leaves the view as it stands and opens the next from there.
    fn anew(&mut self) -> Option<String> {
        None
    }
    /// The viewer's battle open as its view opens (E24 M8 T8a, [`before`]): the record's number of
    /// the message that told it, as [`Session::battle`] takes it, and whether it is hidden; none
    /// without one.
    fn open_battle(&self) -> Option<(u32, bool)> {
        None
    }
    /// A host pass for the viewer's battle `seat` (E24 M5 T6a), between the battle's passes (as
    /// the battle client's own test host serves its seat): what it sent played as the viewer's
    /// and answered, the other side's turns played (the original's battle AI), the viewer's
    /// messages since handed to it; the engine's refusals of its commands (told to the seat too).
    ///
    /// # Errors
    /// No battle held; the session's.
    fn serve(&mut self, _seat: &mut GameSeat) -> Result<Vec<String>, String> {
        Err("no battle is held here".into())
    }
    /// The viewer's battle handed back at the host's `now` (ms; E24 M5 T6a), once the battle
    /// client closed (the result window's OK): the session's clock running again, the battle's
    /// messages no longer kept (another human's level-up it left holding the game, a two humans'
    /// battle's defender that won, asked in the view since E24 M5 T9b: [`Session::held_level`]);
    /// whether the viewer's turn still runs (a battle's end may pass it on: a player left with
    /// no hero and no town). Its aftermath (a level-up's offer, the hero
    /// lost) is the viewer's record's, as a walk's; a level-up after it runs on its own time over
    /// a server (E24 M8 T6b3: [`Session::level_clock`]), the turn's timer held meanwhile
    /// ([`Session::turn_held`]; the hot seat's session stops it, as the original's pause holds
    /// it).
    ///
    /// # Errors
    /// The session's.
    fn returned(&mut self, _now: u64) -> Result<bool, String> {
        Ok(true)
    }
    /// The turn's time the viewer's battle just handed back took on the host's clock at the
    /// host's `now` (ms; E24 M8 T6a, design-m8 §8.35): a server runs the turn's timer on through
    /// a battle against monsters (SRV-Q31), which takes none of the map's time, so the view's
    /// timer is moved on by it ([`h3_map_view::replay::Replay::timer_ran`]); once per battle;
    /// all the turn had left at the hand-over where the turn passed on in the battle (E24 M8
    /// T6b2), only the time since the battle's end where the battle stopped the timer (another
    /// player's side, SRV-Q32). None where the battle holds the clock (a hot seat's, MCL-Q75 (b))
    /// or no turn's timer ran at the hand-over.
    fn battle_ran(&mut self, _now: u64) -> Option<u32> {
        None
    }
    /// The viewer's own side's chess clock in its battle against another player's side at the
    /// host's `now` (ms), `attacker` its side (E24 M8 T6b2, design-m8 §8.37; SRV-Q32): asked at
    /// each host pass of the battle after [`Session::serve`], a clock told since stamped as read
    /// then (the turn's resumed at the battle's end counts from there, [`Session::battle_ran`]).
    /// None outside such a battle (a battle against monsters, an unlimited game's) and without a
    /// server (each source but play's over one).
    fn side_clock(&mut self, _now: u64, _attacker: bool) -> Option<SideClock> {
        None
    }
    /// The viewer's own level-up's time at the host's `now` (ms) while it holds the game (E24 M8
    /// T6b3, design-m8 §8.38: the server's `GameClock::level_up`): its base (the listed level-up
    /// time), the time left (as told, less what ran since it was read), whether it runs; the
    /// window polls its warnings into the chat by the turn timer's schedule. None while none of
    /// the viewer's holds the game, or the game does not time it (each source but a server's).
    fn level_clock(&mut self, _now: u64) -> Option<SideClock> {
        None
    }
    /// Whether the viewer's turn's timer is held by a level-up that holds the game while its turn
    /// runs (E24 M8 T6b3: its own, or another player's it waits for; the server stops every other
    /// timer meanwhile): the view's timer held too, placed by the server's time left after it
    /// ([`Session::turn_left`]). Never by default.
    fn turn_held(&mut self) -> bool {
        false
    }
    /// Whether the game waits for another player's level-up in the viewer's turn (E24 M8 T6b3:
    /// the server's `GameClock::waits`, no command of the viewer's taken meanwhile): the wait's
    /// box at the return of the battle that began it ([`timeline::Fight::defender_wait`]), the
    /// commands held. Never by default.
    fn level_wait(&self) -> bool {
        false
    }
    /// Whether the viewer's level-up of `hero` (by its id, where the view knows it: two heroes of a
    /// town may reach the same level) to `level` is still its open decision (E24 M8 T6b3): a hosted
    /// level-up's dialog open once it is not was answered by the server's default at its time's
    /// run-out. Always by default.
    fn level_open(&self, _hero: Option<u16>, _level: u8) -> bool {
        true
    }
    /// Whether the host's dialogs are lent (E27 M5 T1b, decision 79: play's with the shell's):
    /// the System Options button asks for them (`Hosted::dialogs`). None by default.
    fn dialogs(&self) -> bool {
        false
    }
    /// Whether the game is a server's (E24 M8 T5b2c1, design-m8 §8.24): the view takes the map's
    /// own input on every turn not the viewer's (`Hosted::others`), as the original's network
    /// game on a machine that does not play it. None by default (a hot seat's computer turns
    /// take none, as the original's on its one machine).
    fn online(&self) -> bool {
        false
    }
    /// The host's system options opened over the map at the host's `now` (ms; E27 M5 T1b).
    ///
    /// # Errors
    /// None lent, or the host's dialog does not open.
    fn system_options(&mut self, _now: u64) -> Result<Box<dyn Attended + '_>, String> {
        Err("no dialogs are lent".into())
    }
    /// The host's Save screen opened over the map at the host's `now` (ms; E27 M5 T1b, after the
    /// system options closed with Save), the game so far handed over.
    ///
    /// # Errors
    /// None lent, the session keeps no commands, or the host's screen does not open.
    fn save(&mut self, _now: u64) -> Result<Box<dyn Attended + '_>, String> {
        Err("no dialogs are lent".into())
    }
    /// The viewer's whole record, what its view was set up after among it (a battle's start:
    /// [`unseen`]); [`Session::record`]'s by default.
    ///
    /// # Errors
    /// The session's.
    fn whole_record(&self) -> Result<GameRecord, String> {
        self.record().map(|(record, _)| record)
    }
    /// The question or offer the viewer's hidden battle waits on (E24 M8 T6c, design-m8 §8.39:
    /// `Seats::hidden_question`); none without one.
    fn hidden_question(&self) -> Option<h3_battle_client::live::Question> {
        None
    }
    /// The viewer's answer `ok` to its hidden battle's question, played by the host (E24 M8 T6c,
    /// `Seats::answer_hidden`).
    ///
    /// # Errors
    /// No hidden battle is held; the host's.
    fn answer_hidden(&mut self, _ok: bool) -> Result<(), String> {
        Err("no hidden battle is held".into())
    }
    /// Whether the viewer's battle held is over (E24 M8 T6c: a hidden battle's end, which no
    /// battle seat shows).
    fn fight_over(&self) -> bool {
        false
    }
    /// A hosted dialog closed as `closed` (E27 M5 T1b): the host's settings read again (since E24
    /// M8 T6c a changed Quick Combat sent, design-m8 §8.39); play's end where it ends play, none to
    /// go on.
    ///
    /// # Errors
    /// The game rejects the setting; the connection dropped.
    fn dialog_closed(&mut self, _closed: Closed) -> Result<Option<End>, String> {
        Ok(None)
    }
    /// The host's settings as last read (E27 M5 T1b); none without its dialogs. The map's play
    /// takes the volumes ([`Session::volumes`]), Quick Combat and Town Outlines from them, since
    /// E24 M8 T10 the speeds, Show Route and Move Reminder too (`window::options`).
    fn settings(&self) -> Option<Settings> {
        None
    }
    /// The volumes' settings as the host keeps them now, the music's and the effects' (0 to 9;
    /// E24 M8, design-m8 §8.53), read again where a battle's combat options write them; none
    /// without its dialogs: the map at its loudest.
    fn volumes(&mut self) -> Option<(u8, u8)> {
        None
    }
    /// The viewer, by its place among the map's players (E24 M8 T8b).
    fn player(&self) -> PlayerId {
        PlayerId::new(0)
    }
    /// What the viewer is told of the players' eliminations since the last call (E24 M8 T8b,
    /// design-m8 §8.50: `h3_map_view::ending`), `ended` as its End Turn was just played; what is
    /// told of another player's turn once its walks were given ([`Session::waited`]). Nothing by
    /// default.
    fn told(&mut self, _ended: bool) -> Vec<ending::Fact> {
        Vec::new()
    }
    /// The next of those that another player's machine tells at once over what is open over the map
    /// (E24 M6 T9, `play/leave.rs`' `told_over`), the walks before it given or not; the rest stay
    /// [`Session::told`]'s. None by default.
    fn told_over(&mut self) -> Option<ending::Fact> {
        None
    }
    /// Why the view ends by the game's word (E24 M8 T8b), once all that was told before was given
    /// to it: its commands are refused from then. Never by default.
    fn leaving(&self) -> Option<Leaving> {
        None
    }
    /// Why the game cannot be saved, by the key of the words for it (E24 M8, design-m8 §8.63: a
    /// server's under rules without saves); none where Save's screen opens.
    fn saveless(&self) -> Option<&'static str> {
        None
    }
    /// What became of the save asked of the game's server as its screen closed with
    /// [`Closed::Saving`] (E24 M8, design-m8 §8.63): the text of its box, or the key of the words for
    /// why there is none; the automatic saves told meanwhile are kept. None while nothing is told.
    fn saved(&mut self) -> Option<Result<String, &'static str>> {
        None
    }
}

/// The viewer's trade as its seat's view has it ([`Session::trade`]): who acts, and the two heroes'
/// place, army and facts, the visitor's first.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Traded {
    /// The trade.
    pub trade: Trade,
    /// The heroes as the view shows them, on the map and their details.
    pub heroes: Vec<(MapHero, Option<HeroInfo>)>,
    /// The other player's hero without the artifact on that player's cursor (`swap_network_sync`
    /// 0x5AFBF0); none: nothing held.
    pub held: Option<TradeHeld>,
}

/// A computer's attack on a human of a hot seat ([`Session::attacked`]; E24 L2): whose it is and the
/// original's word for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Attack {
    pub colour: u8,
    /// The human's name as the hot seat was set up; none, its colour's.
    pub name: Option<String>,
    pub kind: h3_map_view::turn::Attacked,
}

/// What a view's End Turn did ([`Session::end_turn`]; E24 M5 T3b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    /// The viewer's turn runs again in this view: its next day.
    Again,
    /// The view is left: the turn passed on, or its time ran out.
    Left,
    /// The engine refused it (E24 M5 T8, F3, R3-1: a decision of the viewer's open), why: the
    /// view goes on as it was, a line in play's report.
    Refused(String),
    /// Another player's turn runs on a server (E24 M8 T5a): the view stays and asks
    /// [`Session::waited`] at its next passes until the viewer's next turn or the game's end.
    Waits,
    /// Another player's turn runs on a server and the host told more of it since the last ask
    /// (E24 M8 T5b1, [`Session::waited`]): the turns told since grafted on, the view waits on.
    Grew,
    /// Another human's turn of a game on this machine runs (E24 L2, [`Session::waited`]): the view
    /// is left once it showed the computers' turns it waited through.
    Passed,
    /// The game is over, or the viewer out of it, at the End Turn (E24 M8 T8b): the view goes on to
    /// its end ([`Session::leaving`]).
    Over,
}

/// A message a server's session keeps while a screen, a box or a hosted dialog runs on another
/// player's turn (E24 M8 T5b2c3c, design-m8 §8.25, §8.28; MCL-Q104 (b)): the original's held
/// network messages that close the open dialog (`dialog_end_on_time_expired`, the town screen's
/// exit 0x5D32C7). What is open closes with its cancel; the message is then played as the main
/// loop reads it (the others' walks first, step by step).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeptMessage {
    /// The viewer's next turn came (the original's 1000, this machine's turn).
    Turn,
    /// A battle the viewer fights (1005).
    Battle,
    /// The game ended (1019, 1020, 1078).
    End,
    /// The player in turn handed over to the computer (1014, the drop of the player in turn: a
    /// server tells no absence, only the hand-over its grace or a resignation ends in).
    Drop,
    /// The seat re-joined and its view opens again (E24 M8 T8a, [`Session::anew`]; the original
    /// has none).
    Anew,
    /// An ally's hero met the viewer's (1064, a trade: E24 M6 T9, design-m6 §6.61).
    Trade,
}

impl KeptMessage {
    /// Its words in play's report.
    pub(crate) const fn told(self) -> &'static str {
        match self {
            Self::Turn => "the viewer's turn came",
            Self::Battle => "a battle of the viewer's",
            Self::End => "the game ended",
            Self::Drop => "the player in turn handed over",
            Self::Anew => "the view opens again",
            Self::Trade => "an ally's hero met the viewer's",
        }
    }
}

/// The view of the session `s` left at the map's `t` and the host's `now` where it must open again
/// (E24 M8 T8a, [`Session::anew`]): its chat kept for the next, a line in play's report; none where
/// it goes on.
fn left_anew(s: &mut dyn Session, replay: &Replay, t: u32, now: u64) -> Option<String> {
    let why = s.anew()?;
    s.keep_chat(replay.chat(), t, now);
    s.leave();
    Some(format!("{t} ms: the view opens again: {why}"))
}

/// Whether a battle winner's level-ups, each by whether the host asks it (`LevelBox::hosted`),
/// hold a decision (E24 M5 T8, F5, R5-3: GAM-BAT-008, a level with no offer or one is taken at
/// once, one with two opens a decision; the engine's reward after the last, GAM-DEC-007): the
/// battle's rest waits for it.
fn levels_hold(hosted: impl IntoIterator<Item = bool>) -> bool {
    hosted.into_iter().any(|h| h)
}

/// Whether the decision `was` a hosted window opened on is closed, `open` the viewer's now (E24 M6
/// T8, design-m6 §6.50): none, or one of another kind (the next of its visit's).
pub(crate) fn settled(was: Option<&Decision>, open: Option<&Decision>) -> bool {
    use core::mem::discriminant;
    was.map(discriminant) != open.map(discriminant)
}

/// The battle DEF of the creature a network game's wait for another player's level-up shows
/// (E24 M8 T6b3, design-m8 §8.38, MCL-Q109 as the original's meanwhile: `network_wait_run`
/// 0x556BA0 seeds the game's generator with the clock and draws `random_between(0, 111)` again
/// while it is 54 or 55, the Devils), drawn from the window's clock `ticks_ns` among the same
/// creatures of the battle's asset tables `tables`; none where they lack it.
fn wait_creature(tables: &h3_view::tables::Tables, ticks_ns: u64) -> Option<String> {
    let drawn = (ticks_ns / 1_000_000) % 110;
    let original = u16::try_from(if drawn >= 54 { drawn + 2 } else { drawn }).ok()?;
    (tables.creatures.values())
        .find(|c| c.original == original)
        .map(|c| c.def.clone())
}

/// A pass of the window over a server's game for the level-ups that hold it (E24 M8 T6b3,
/// design-m8 §8.38) at the map's `t` and the host's `host`: the turn's timer held (`held`: it was)
/// while one holds the game and placed by the server's time left once it runs again; the viewer's
/// own level-up's warnings (`warned`, made at its first reading from the listed time) said into
/// the chat; a wait for another's ended once the server's clock no longer says it waits. Each
/// fact given to the replay and kept in `start` for the headless check; whether the timer is held
/// now and the report's lines.
fn level_pass(
    s: &mut dyn Session,
    replay: &mut Replay,
    start: &mut Start,
    (t, host): (u32, u64),
    (held, warned, texts): (
        bool,
        &mut Option<clock::DuelWarnings>,
        &h3_ui::text::Catalogue,
    ),
) -> (bool, Vec<String>) {
    let mut lines = Vec::new();
    // What its timers wait for (E24 M8, design-m8 §8.68).
    let shows = [
        (Begun::Battle, replay.hidden_open()),
        (Begun::LevelUp, replay.level_open().is_some()),
        (Begun::Map, !replay.fights()),
    ];
    for (what, _) in shows.into_iter().filter(|&(_, open)| open) {
        s.begun(what);
    }
    let holds = s.turn_held();
    if holds && !held {
        replay.timer_hold(t);
        if let Some(turn) = start.clock.as_mut() {
            turn.holds.push((t, None));
        }
        let why = if s.level_clock(host).is_some() || s.level_wait() {
            "by a level-up"
        } else {
            "through a battle until the map is back"
        };
        lines.push(format!("{t} ms: the turn's timer held {why}"));
    } else if !holds
        && held
        && let Some(left) = s.turn_left(host)
    {
        replay.timer_resume(t, left);
        if let Some(turn) = start.clock.as_mut() {
            turn.holds.push((t, Some(left)));
        }
        lines.push(format!(
            "{t} ms: the turn's timer runs again, {left} ms left"
        ));
    }
    match s.level_clock(host) {
        Some(c) => {
            let warnings = warned.get_or_insert_with(|| clock::DuelWarnings::new(c.base));
            if let Some(clock::DuelSaid::Warning(w)) = warnings.poll(c.left, c.running) {
                let said = Said::Warning(w);
                lines.push(format!(
                    "{t} ms: the level-up's warning in the chat: {}",
                    clock::text(texts, w)
                ));
                replay.hear(t, &said);
                start.chat.heard.push((t, said));
            }
        }
        None => *warned = None,
    }
    if let Some(battle) = replay.wait_open()
        && !s.level_wait()
    {
        replay.wait_end(battle, t);
        hosted(start).waited.push((battle, t));
        lines.push(format!(
            "{t} ms: the wait for another player's level-up ended (the battle's events {battle})"
        ));
    }
    (holds, lines)
}

/// The levels laid out after the viewer's level-up to `level` once the engine took its answer
/// (E24 M5 T4b; since E24 M8 T6b1 a defended battle's, `defending`; since E24 M8 T6b3 the server's
/// default at its time's run-out too): the record laid out again, the levels after it in the
/// defended battle's end or the visit's find, and the offer the record's answer took. Since E24
/// M7's review (item 3) one asked over the map ([`opened::levels`]: another hero's level of the
/// same number may lie in another find) by the find of the decision open as the view opened, else
/// by what its answer told ([`opened::levels_after`]).
///
/// # Errors
/// The record does not lay out.
fn laid_after(
    painter: &mut Painter<'_>,
    s: &mut dyn Session,
    (start, opened, defending): (&Start, &[(usize, Decision)], Option<u32>),
    (hero, id, level): (usize, Option<u16>, u8),
) -> Result<(Vec<LevelBox>, Option<usize>), String> {
    let label = format!("play: colour {}'s view", s.colour());
    let (record, live) = s.record()?;
    let levels = match defending {
        Some(battle) => paint::live_defended(painter, (record, s.rules(), live), battle, label)?
            .map(|d| d.levels)
            .unwrap_or_default(),
        None => {
            let hover = start.hover.as_deref();
            let (_, finds) =
                paint::live_walks(painter, (record, s.rules(), live), (hover, opened), label)?;
            let over = opened::levels(start, (hero, level));
            let found = (finds.iter().rev())
                .filter(|f| (f.walk == Some(OPENED)) == over)
                .flat_map(after::groups)
                .find(|levels| levels.iter().any(|l| l.level == level));
            match found {
                Some(levels) => levels,
                None if over => {
                    let next = opened::levels_after(&*s, painter, (id, level))?;
                    return Ok((next, None));
                }
                None => Vec::new(),
            }
        }
    };
    let k = levels.iter().position(|l| l.level == level);
    let chosen = k.and_then(|k| levels[k].chosen);
    let next = k.map(|k| levels[k + 1..].to_vec()).unwrap_or_default();
    Ok((next, chosen))
}

/// Another human's level-ups after a battle in the viewer's turn (E24 M5 T9b, design §5.42,
/// `MCL-STUB-19` lifted: [`Session::held_level`]; since E24 L4 those without a decision too,
/// [`Session::held_levels`], after the one `answered`) laid out by `painter` as level boxes in their
/// owner's colours, the one held open the host's to answer; none without one.
///
/// # Errors
/// The painter's.
fn held_boxes(
    painter: &mut Painter<'_>,
    s: &dyn Session,
    answered: Option<u8>,
) -> Result<Vec<LevelBox>, String> {
    (s.held_levels(answered).into_iter())
        .map(|(leveled, colour)| painter.defender_level(&leveled, colour))
        .collect()
}

/// The assemblies the player of `s` answered yes over its battle's screen (E24 design-m6 §6.48,
/// [`Session::spoils`]) played at the view's `t` and the host's `now`, or once the game holds nothing
/// open ([`Gains::assemble`]), each hero's status with them; whether there was one.
///
/// # Errors
/// The session's.
fn spoiled(
    s: &mut dyn Session,
    gains: &mut Gains,
    (start, replay): (&mut Start, &mut Replay),
    (t, now): (u32, u64),
    lines: &mut Vec<String>,
) -> Result<bool, String> {
    let asked = s.spoils();
    for &(hero, whole) in &asked {
        gains.start(hero, whole);
        gains.assemble(s, (now, &mut *lines))?;
        if let Some(equipped) = equipped(s, hero) {
            hosted(start).equipped.push((t, equipped));
            replay.equipped(t, equipped);
        }
    }
    Ok(!asked.is_empty())
}

/// The rest of the guards' battle `battle` laid out again from the record of `s` once the last of its
/// winner's level-ups is answered, by its player or by the server at its time's run-out (E24 M5 T6e2,
/// design §5.37: the engine gives the reward then, GAM-DEC-007), given to the replay and kept with
/// `start`'s facts, the status its hero `visitor`'s: whether it asks more (a question, a reward's
/// level-up); none where the record tells no rest of it.
///
/// # Errors
/// The record or a box of it does not lay out.
fn rested(
    s: &mut dyn Session,
    (painter, start, replay): (&mut Painter<'_>, &mut Start, &mut Replay),
    opened: &mut Vec<(usize, Decision)>,
    gains: &mut Gains,
    (battle, visitor): (u32, Option<u16>),
) -> Result<Option<bool>, String> {
    // (A walk's fight's own rest since E24 L4.)
    let fought = fought_after(painter, s, (start, opened), battle)?.map(|f| {
        let own = f.fight.wake.rest.map(|rest| *rest);
        (f.fight.after, f.answer.or(own))
    });
    let Some((after, Some(mut answer))) = fought else {
        return Ok(None);
    };
    paint::shown_late(&mut answer, status_of(s, visitor), Some(after));
    let granted = gain_play::of_battle(start, battle, painter);
    gains.pose(painter, s, Shown::Answer(&mut answer, granted))?;
    start.add_rest(battle, &answer);
    // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
    if let Some(grown) = painter.grown()? {
        start.tell(&grown);
        replay.tell(&grown);
    }
    replay.add_rest(battle, &answer);
    Ok(Some(after::asks_on(Some(&answer), &[])))
}

/// How long the map and the town wait for the sound `name` in play, ms (E24 M6 T9, design-m6 §6.58
/// and §6.62: `wait_for_sample` 0x59A4C0): its length where it is heard ([`Player::effects_heard`]:
/// `play_sample` 0x59A210 starts none without a device or at the effects' volume 0) and the player's
/// `sounds` wait; none else, and for a name the installation does not hold.
fn waited(audio: Option<&(Library, Player)>, name: Option<&str>, sounds: Sounds) -> Option<u32> {
    let (library, _) = audio.filter(|(_, player)| player.effects_heard())?;
    let pcm = library.sample(name.filter(|_| sounds.wait_for_sounds)?)?;
    Some(paint::length_of(pcm))
}

/// The host's facts a live start keeps (E24 M5 T4a): the headless check plays them as the loop did.
fn hosted(start: &mut Start) -> &mut Hosted {
    start.host.get_or_insert_default()
}

/// What the `run` of a dialog hosted at `t` leaves besides its close: its `report` and the lines of
/// the boxes told over it in play's report, what it showed in the map's status window in the start
/// kept for the headless loop (R-l9-7).
fn hosted_told(
    lines: &mut Vec<String>,
    host: &mut Hosted,
    (t, report): (u32, Vec<String>),
    run: &dialogs::Run,
) {
    let told = report.into_iter().chain(run.told.iter().cloned());
    lines.extend(told.map(|line| format!("{t} ms: {line}")));
    host.enlisted.extend(run.enlisted.iter().cloned());
}

/// The factions' keys by their numbers, of the manifest beside the battle's tables; none without.
fn factions(sources: Option<&(h3_view::tables::Tables, GameManifest)>) -> &[String] {
    sources.map_or(&[], |(_, manifest)| &manifest.keys.factions)
}

/// Whether `decision` is one the view asks at a visit (E24 M5 T4b): an offer or a choice; since
/// E24 M5 T4c (design §5.28) every other window too, as its notice (`h3_map_view::notice`); a
/// level-up rides on the record's `LevelUpOpened`, a walk in progress on its steps (L7).
// stub: MCL-STUB-7 (the screens of M6 and M7 a notice in play)
fn asks(decision: &Decision) -> bool {
    !matches!(decision, Decision::LevelUp { .. } | Decision::Walk { .. })
}

/// The engine's answer of `decision` by the button `pick` (E24 M5 T4b, design §5.27): an offer's
/// OK its consent, any other button its refusal; a treasure chest's first picture its gold, its
/// second its experience (no Cancel: the original's plain OK takes the gold); the Arena's first
/// its first skill, its second the second, its Cancel the first (MCL-Q33); a School's the same,
/// its Cancel leaving. Since E24 M5 T4c (design §5.28) a notice's every button its closing
/// answer (`notice::closing`: an offer of a boat or a hire declined, a window left or closed),
/// and since E24 M5 T8 (F3, R3-1) where the view showed its question as a notice (`notice`: a
/// visit's, `Notice::Visit`) the engine's default for it. Since E24 M5 T6e1 (design §5.37) a
/// guards' question is asked: its OK accepts the fight (a mine's, a bank's, a dwelling's, a
/// guarded pile's), its Cancel declines it. None for another decision.
pub(crate) fn wire_answer(decision: &Decision, pick: Pick, notice: bool) -> Option<WireAnswer> {
    if notice || Notice::of(decision).is_some() {
        return notice::closing(decision);
    }
    match decision {
        Decision::Offer { .. } => {
            let consent = match pick {
                Pick::Yes => Consent::Accept,
                Pick::Second | Pick::No => Consent::Decline,
            };
            Some(WireAnswer::Offer { consent })
        }
        Decision::Choice { choice } => match &choice.kind {
            ChoiceKind::Chest { .. } => {
                let choice = match pick {
                    Pick::Second => ChestChoice::Experience,
                    Pick::Yes | Pick::No => ChestChoice::Gold,
                };
                Some(WireAnswer::Chest { choice })
            }
            ChoiceKind::Primary { leave: false, .. } => {
                let choice = match pick {
                    Pick::Second => ArenaChoice::Defense,
                    Pick::Yes | Pick::No => ArenaChoice::Attack,
                };
                Some(WireAnswer::Arena { choice })
            }
            ChoiceKind::Primary { leave: true, .. } => {
                let choice = match pick {
                    Pick::Yes => SchoolChoice::First,
                    Pick::Second => SchoolChoice::Second,
                    Pick::No => SchoolChoice::Leave,
                };
                Some(WireAnswer::School { choice })
            }
        },
        _ => None,
    }
}

/// A window play hosts over the map in place of its notice (E24 M6 T1c2, T2b, T4b4), with its
/// hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HostedWindow {
    /// The army dialog (`crate::army_play`).
    Army(u16),
    /// The recruit dialog (`crate::recruit_play`).
    Recruit(u16),
    /// The meeting (`crate::meeting_play`), with its visitor.
    Meeting(u16),
    /// The University's dialog (`crate::university_play`), with its student (E24 M6 T6b).
    University(u16),
    /// A map Tavern's dialog (`crate::tavern_play`), with its visitor (E24 M6 T6c2a).
    Tavern(u16),
    /// A map market's window (`crate::market_play`), with its visitor: a Trading Post's (E24 M6
    /// T6d1), a Freelancer's Guild's (T6d2) or a Black Market's (T6d3a).
    Market(u16),
    /// A Hill Fort's window (`crate::hill_fort_play`), with its visitor (E24 M6 T6e).
    HillFort(u16),
    /// The Altar of Sacrifice's window (`crate::altar_play`), with its visitor (E24 M6 T6f).
    Altar(u16),
}

impl HostedWindow {
    /// Its name in play's report.
    const fn name(self) -> &'static str {
        match self {
            Self::Army(_) => "army",
            Self::Recruit(_) => "recruit",
            Self::Meeting(_) => "meeting",
            Self::University(_) => "University",
            Self::Tavern(_) => "tavern",
            Self::Market(_) => "market",
            Self::HillFort(_) => "Hill Fort",
            Self::Altar(_) => "Altar",
        }
    }

    /// Its hero: the army's, the recruit's, the meeting's visitor (the status window's after the
    /// close).
    const fn hero(self) -> u16 {
        match self {
            Self::Army(hero)
            | Self::Recruit(hero)
            | Self::Meeting(hero)
            | Self::University(hero)
            | Self::Tavern(hero)
            | Self::Market(hero)
            | Self::HillFort(hero)
            | Self::Altar(hero) => hero,
        }
    }
}

/// A kind of the host's questions a live view answers (E24 M5 T8, R2-5), in the order a
/// millisecond's are answered: the reach first (it changes nothing, and every question of a run
/// is of the state before the first answered), then the commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Asked {
    /// The selected hero's reach.
    Reach,
    /// A walk.
    Walk,
    /// A question's answer.
    Answer,
    /// A level-up's offer.
    Level,
    /// Space's revisit.
    Revisit,
    /// A click on a Shipyard of the player's team (E24 M6 T9).
    Shipyard,
    /// A dig (E24 L8).
    Dig,
}

/// The kind of `asked` (each kind with the millisecond it was asked at, if it was) answered
/// first (E24 M5 T8, R2-5): the earliest, in one millisecond by [`Asked`]'s order.
fn first_asked(asked: [(Asked, Option<u32>); 7]) -> Option<Asked> {
    asked
        .into_iter()
        .filter_map(|(kind, at)| Some((at?, kind)))
        .min()
        .map(|(_, kind)| kind)
}

/// The reach of the host's `Moves` answer `moves` asked at `t` (E24 M5 T4a; `table` the walk's
/// arrows) and play's report line for it (E24 M5 T8, R2-7): the engine's none (not the viewer's
/// turn, a decision of its open: an empty reach) told apart from a reach of no tile.
///
/// # Errors
/// An answer whose tree does not read (malformed, a tile off the map's 256 columns or rows, a
/// pair of steps the table has no arrow for): play ends, as at a record that does not read.
fn reach_of(t: u32, moves: Option<&Moves>, table: &[u8]) -> Result<(Reach, String), String> {
    let Some(moves) = moves else {
        let line = format!("{t} ms: the selected hero's reach: none (the engine answered none)");
        return Ok((Reach::default(), line));
    };
    let reach = Reach::of(moves, table).ok_or_else(|| {
        format!(
            "{t} ms: the engine's reach of the selected hero does not read ({} steps from {:?})",
            moves.steps.len(),
            moves.origin
        )
    })?;
    let line = format!(
        "{t} ms: the selected hero's reach: {} tiles",
        reach.paths.len()
    );
    Ok((reach, line))
}

/// Whether `command` is one of the window's own keys that run the view's clock apart from the
/// host's (E24 M5 T8, F4, R4-5, *provisional*: Pause, Frame, Restart and the record's playback);
/// in play (a session hosts the view) they do nothing, the session's clock and the view's one.
fn clock_key(command: Command) -> bool {
    matches!(
        command,
        Command::Window(Own::Pause | Own::Frame | Own::Restart) | Command::Playback(_)
    )
}

/// The view's turn's timer started at `at` (the map's ms, as far as the loop ran) told to the
/// host at the map's `ms`, once a start (`told`: the start told last; E24 M5 T5 part five, since
/// E24 M5 T8, F4, R4-1, each start's: a turn added in place starts its own after its cover): how
/// long ago it started, ms, when it is to be told now. An earlier one than the last told is one of a turn
/// before, met again by a loop that runs again from 0 (E24's soak: told again it began the next turn's
/// clock at once, and in a turn over already put that turn's expiry at 0, which play ended on).
fn timer_told(told: &mut Option<u32>, at: Option<u32>, ms: u32) -> Option<u32> {
    let at = at.filter(|&at| at <= ms && told.is_none_or(|told| at > told))?;
    *told = Some(at);
    Some(ms - at)
}

/// The window's clock in milliseconds (the session's host's clock, E24 M5 T3b).
fn host_ms(win: &Window) -> u64 {
    win.ticks_ns() / 1_000_000
}

/// The first battle against the waiting viewer that `start`'s turns tell and whose first frame was
/// not begun to load yet (`defends`: those that were), by its number (E24 M8 T8a); a hidden one shows
/// no battle (E24 M8 T6c): nothing of it is loaded.
fn unloaded(start: &Start, defends: &[u32]) -> Option<u32> {
    let walks = start.turns.iter().flat_map(|n| &n.walks);
    let shown = walks.flat_map(|w| w.defends.iter().filter(|d| d.hidden.is_none()));
    shown.map(|d| d.battle).find(|n| !defends.contains(n))
}

/// Whether `command` is the window's own while the others' walks show again (E24 M8 T11), which a
/// key else ends: all of them but quit, whose key the player means the walks by.
fn window_s(command: Option<Command>) -> bool {
    matches!(command, Some(Command::Window(own)) if own != Own::Quit)
}

/// The first millisecond after the frame `shown` and the player's last input: where a box the host tells
/// over the map opens at the earliest. One told in an input's own millisecond (a reply that took less, or
/// none on a script's clock) opened before it, and the walk the input began was never shown (the soak's
/// find on `Knee Deep in the Dead`).
fn after(shown: Option<&Frame>, replay: &Replay) -> u32 {
    let given = replay.actions().keys().next_back().copied().unwrap_or(0);
    let seen = shown.map_or(0, |f| f.change.t);
    seen.max(given).saturating_add(1)
}

/// What a key's down is to the map while the viewer's own hero walks (E24's last task, L7's review,
/// R-l7-1; [`h3_map_view::timeline::Loop::walks`]), where it is not `command`'s own action: a
/// message all the same, which ends a path's walk and does nothing more (`hero_move_loop`
/// 0x407FA7 takes a key down whichever the key), quit's too, whose key the player means the walk
/// by. None for the window's own keys, and for Alt, a system key the original's window queues no
/// message for.
fn in_a_walk(key: Key, command: Option<Command>) -> Option<Action> {
    let own = command.and_then(Command::action).is_some() || window_s(command);
    (!own && key != Key::Alt).then_some(Action::Down)
}

/// The report's line at `ms` as the others' walks begin to show again (`now`) or are over, `told`
/// what it said last (E24 M8 T11).
fn again_told(now: bool, told: bool, ms: u32) -> Option<String> {
    (now != told).then(|| {
        let how = if now {
            "show again before the viewer's turn"
        } else {
            "are shown"
        };
        format!("{ms} ms: the others' walks {how}")
    })
}

/// The report's line of the turns `added` grafted on at `g` (E24 M8 T5b1): each another
/// player's (its colour, its walks so far, an open one marked) or the viewer's own; none when
/// nothing was added.
fn told_since(added: &[NextTurn], g: u32) -> Option<String> {
    let turns: Vec<String> = added
        .iter()
        .map(|n| match n.turn.status {
            Status::Turn(_) => {
                let open = if n.open { ", open" } else { "" };
                format!("colour {}: {} walks{open}", n.turn.player, n.walks.len())
            }
            _ => "the viewer's".to_owned(),
        })
        .collect();
    (!turns.is_empty()).then(|| format!("{g} ms: turns told since: {}", turns.join("; ")))
}

/// The highest human's colour of a hot seat (`viewing_player` 0x4CEA20 in a computer's turn, MCL-Q79
/// (a)): what the screen's boxes are framed in then; none in a game of one human.
fn highest(s: &dyn Session) -> Option<u8> {
    let names = &s.seated()?.names;
    names.iter().map(|&(colour, _)| colour).max()
}

/// The colour whose view the battle `battle` of `s`'s record shows where a computer began it against
/// a hot seat's human (E24 L2, R-l2-4: recorded, `seat-defend-hero`'s result window in Blue's
/// frame, Red the defender), as `Start::viewing` gives a record's; none: the battle's own.
pub(crate) fn viewing(s: &dyn Session, battle: u32) -> Option<u8> {
    s.attacked(battle).and_then(|_| highest(s))
}

/// The computers' attacks laid on `turns`, a game's of this machine (E24 L2, design §5.34): each
/// shown one of a hot seat's with its cover's box ([`Session::attacked`]), framed in the highest
/// human's colours; none sends the view to what it attacks ([`Defend::at`] none: a network game's
/// alone, `network_battle` 0x4ACF06 and 0x4ACF1E; `adventure_battle` 0x4AD470 selects nothing, the
/// view on the attacker as `ai_hero_turn` 0x52634C left it; R-l2-7).
///
/// # Errors
/// A box that does not lay out.
pub(crate) fn attacks_told(
    painter: &mut Painter<'_>,
    turns: &mut [NextTurn],
    s: &dyn Session,
) -> Result<(), String> {
    let framed = highest(s);
    for walk in turns.iter_mut().flat_map(|n| &mut n.walks) {
        for defend in &mut walk.defends {
            defend.at = None;
            let attack = s.attacked(defend.battle);
            if let (Some(attack), Some(framed), None) = (&attack, framed, &defend.hidden) {
                let name = attack.name.as_deref();
                let told = painter.attack_box((attack.colour, name), attack.kind, framed)?;
                defend.told = Some(told);
            }
        }
    }
    Ok(())
}

/// The turns a server's host told since grafted onto `start`'s (E24 M8 T5b1, design-m8 §8.20):
/// `turns` the record's, `known` the view's turns of which `vanished` the record no longer lists.
/// When the view's last is open (another player's turn under way) the record's one there grown
/// ([`timeline::grows`]), its walks and close taken; one with no walk seen that the record no
/// longer lists (its close keeps no table: no walk the viewer saw) closed once a turn after it
/// came, counted among the vanished. What the replay takes ([`Replay::grow_turns`]): the open one
/// grown first, then the turns after it; none when nothing is new. Since E24 M8 T5b3 (design-m8
/// §8.21) a hero come into sight while the view waits walks in them as a known one's
/// (`timeline::Steps::came`: added to the map as its walk begins).
///
/// # Errors
/// The record's turn there is another than the open one with walks.
pub(crate) fn grafted(
    start: &mut Start,
    turns: &[NextTurn],
    (known, vanished): (usize, &mut usize),
) -> Result<Vec<NextTurn>, String> {
    let known = known.saturating_sub(*vanished);
    let Some(open) = start.turns.last_mut().filter(|n| n.open) else {
        let added = turns.get(known..).unwrap_or_default().to_vec();
        start.turns.extend_from_slice(&added);
        return Ok(added);
    };
    let grown = turns.get(known.saturating_sub(1)..).unwrap_or_default();
    match grown.split_first() {
        Some((first, rest)) if timeline::grows(open, first) => {
            if rest.is_empty() && first.open && first.walks == open.walks {
                return Ok(Vec::new());
            }
            open.walks.clone_from(&first.walks);
            open.open = first.open;
            start.turns.extend_from_slice(rest);
            Ok(grown.to_vec())
        }
        // (Or with nothing in sight but what it told aside, E24 M8 T9: the next table's too then.)
        Some(_) if open.walks.iter().all(timeline::Steps::bare) => {
            open.open = false;
            let mut added = vec![open.clone()];
            added.extend_from_slice(grown);
            start.turns.extend_from_slice(grown);
            *vanished += 1;
            Ok(added)
        }
        None => Ok(Vec::new()),
        Some(_) => Err("another player's turn told since does not grow the one shown".to_owned()),
    }
}

/// The viewer's heroes on the map in `after` and not in `before` (E24 M7 T3b2b: come out of a
/// town's garrison on its screen), and since E24 M7 T8c those in both that the screen `placed`
/// (gone in and come out again, `h3_map_view::engine::town_after`), by their ids and tiles.
fn come_out(before: &GameObservation, after: &GameObservation, placed: &[u16]) -> Vec<(u16, Pos)> {
    let viewer = after.adventure.viewer;
    after
        .adventure
        .heroes
        .iter()
        .filter(|h| {
            h.owner == viewer
                && (placed.contains(&h.id) || !before.adventure.heroes.iter().any(|b| b.id == h.id))
        })
        .filter_map(|h| {
            let at = Pos {
                x: u8::try_from(h.pos.x).ok()?,
                y: u8::try_from(h.pos.y).ok()?,
                z: h.pos.level,
            };
            Some((h.id, at))
        })
        .collect()
}

/// The heroes `came` out of a garrison noted in `ids` (E24 M7 T3b2b): each one's map hero the
/// newest on its tile among the view's `heroes` after the close (the loop adds it after the
/// map's), in place of an older one of the same id (one gone in before, off the map).
fn note_come_out(ids: &mut Vec<(u16, usize)>, heroes: &[Hero], came: &[(u16, Pos)]) {
    for &(id, at) in came {
        if let Some(index) = heroes.iter().rposition(|h| h.at == at) {
            ids.retain(|&(i, _)| i != id);
            ids.push((id, index));
        }
    }
}

/// The hero `freed` from a Prison (E24 L1) noted in `ids` for its walks once it stands on the map
/// among the view's `heroes` (the Prison's dissolve puts it there), its id by its type in the
/// session's `view`; whether it does.
fn note_freed(
    ids: &mut Vec<(u16, usize)>,
    heroes: &[Hero],
    freed: &SeenHero,
    view: impl FnOnce() -> Option<GameObservation>,
) -> bool {
    let stands = heroes.iter().any(|h| h.at == freed.hero.at);
    if let Some(view) = stands.then(view).flatten() {
        let info = (view.heroes.iter()).find(|i| i.hero_type == u16::from(freed.id));
        let came = info.map(|i| (i.id, freed.hero.at));
        note_come_out(ids, heroes, came.as_slice());
    }
    stands
}

/// Where the window's map is shown (E24 M5 T2b): a window of its own and the sound's device opened
/// by the map (the command's), or a host's window and sound lent to it (the shell's, for play:
/// [`crate::play`]), the sound handed back as the map ends, an error's end too.
pub(crate) enum Host<'h> {
    Own,
    Lent {
        window: &'h mut Window,
        sound: &'h mut Option<HostSound>,
    },
}

/// The map's sound (none: none played) and, lent by a host, where its sound goes back as the map
/// ends (E24 M5 T2b): at [`Sound::close`], or when it is dropped on an error's way out.
struct Sound<'s> {
    audio: Option<(Library, Player)>,
    back: Option<&'s mut Option<HostSound>>,
}

impl Sound<'_> {
    /// The map's player: on the host's sound if one was lent (taken from its place), else on the
    /// device opened now.
    fn player(&mut self, bugs: Bugs) -> Result<Player, String> {
        let Some(back) = self.back.as_deref_mut() else {
            return Player::open(bugs);
        };
        let host = back.take().ok_or("no sound lent")?;
        Player::over(host, bugs).map_err(|failed| {
            let (e, host) = *failed;
            *back = Some(host);
            e
        })
    }

    /// The map's sound ended: the device closed, or the host's sound handed back (its map
    /// streams removed).
    fn close(&mut self) {
        let player = self.audio.take().map(|(_, player)| player);
        if let (Some(back), Some(player)) = (self.back.as_deref_mut(), player) {
            *back = player.release();
        }
    }
}

impl Drop for Sound<'_> {
    fn drop(&mut self) {
        self.close();
    }
}

impl std::ops::Deref for Sound<'_> {
    type Target = Option<(Library, Player)>;

    fn deref(&self) -> &Self::Target {
        &self.audio
    }
}

impl std::ops::DerefMut for Sound<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.audio
    }
}

impl Options {
    /// Play's options (E24 M5 T2b, [`crate::play`]): `game`'s map file its name, `folders`' files
    /// and drawing, unattended for `run` (the command's check), muted or not; the window's own
    /// settings (its scale, vsync and fullscreen) the host's.
    pub(crate) fn for_play(
        map: &Path,
        folders: &crate::play::Folders,
        run: Option<(u32, bool)>,
        mute: bool,
    ) -> Self {
        Self {
            id: map.display().to_string(),
            keys: folders.keys.clone(),
            scale: None,
            vsync: false,
            fullscreen: false,
            drawn_cursor: false,
            bugs: folders.bugs,
            install: folders.install.clone(),
            map: folders.map.clone(),
            run,
            mute,
            cues: None,
            frames: None,
            record: None,
            by_hand: false,
            fade_in: false,
            graphics: folders.graphics,
            sounds: folders.sounds,
            watch: None,
        }
    }
}

/// Runs the command.
pub fn run(options: &Options) -> ExitCode {
    match window(options, Source::Options, Host::Own) {
        Ok((lines, ok, _)) => {
            for line in lines {
                println!("{line}");
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            eprintln!("window: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The table of keys: the user's file (`--keys`, else the player's `keys.toml` if there is one,
/// `h3_battle_client::folder`; its `[map]` table) over the defaults, every key it binds one the
/// adapter knows; and where it came from, with the default keys that gave way to it.
fn load_keys(path: Option<&Path>) -> Result<(Keys, String), String> {
    let (keys, from) = match folder::to_read(path, folder::KEYS)? {
        Some(path) => {
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let keys = Keys::with_file(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let from = keys.told(&path.display().to_string());
            (keys, from)
        }
        None => (Keys::original(), "the defaults".to_owned()),
    };
    let known: Vec<&str> = Key::ALL.iter().map(|k| k.name()).collect();
    keys.check(&known).map_err(|e| format!("{from}: {e}"))?;
    refuse_shift(&keys).map_err(|e| format!("{from}: {e}"))?;
    Ok((keys, from))
}

/// The map `id` names set up: a recorded sequence of `<map>/sequences.toml`, else a situation of
/// `<map>/situations/`; and what it is.
fn set_up<'a>(assets: &'a Assets<'a>, options: &Options) -> Result<(Setup<'a>, String), String> {
    if let Some((path, map, packs)) = &options.record {
        let record = paint::Record {
            path,
            map,
            packs,
            install: &options.install,
        };
        let (setup, end) = paint::for_record(assets, record, RECORD_LIMIT)?;
        let what = format!(
            "the record {} ({} inputs to its end at {end} ms)",
            path.display(),
            setup.actions.values().map(Vec::len).sum::<usize>()
        );
        return Ok((setup, what));
    }
    let path = options.map.join("sequences.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let sequences = Sequences::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(sequence) = sequences.get(&options.id) {
        let packs = files::default_packs();
        let setup = paint::for_sequence(
            assets,
            (&options.map, &options.install, &packs),
            sequence,
            None,
            None,
        )?;
        let what = format!(
            "the sequence {} ({} inputs to {} ms)",
            sequence.id,
            sequence.inputs.len(),
            sequence.ms
        );
        return Ok((setup, what));
    }
    let situation = options
        .map
        .join("situations")
        .join(format!("{}.toml", options.id));
    if !situation.exists() {
        return Err(format!(
            "`{}` is no sequence of {} and no situation of {}",
            options.id,
            path.display(),
            options.map.join("situations").display()
        ));
    }
    let setup = paint::for_situation(assets, &options.map, &options.install, &options.id)?;
    Ok((setup, format!("the situation {}", options.id)))
}

/// The keys held (a key down again before its release repeats), each with the command its down
/// gave last, and either Control key: a key's up releases that command whatever Ctrl did since,
/// as the original matches a key's up by its scan code alone (0x4564D6; E24 M3 T7's review,
/// F4-1). A repeat that gives nothing (Ctrl pressed meanwhile) keeps the command before it.
#[derive(Debug, Default)]
struct HeldKeys {
    keys: BTreeMap<Key, Option<Command>>,
    ctrl: [bool; 2],
}

impl HeldKeys {
    /// A key's down: whether it repeats and the command the table gives it in `context` with
    /// Ctrl as held; none for a Control key itself.
    fn down(
        &mut self,
        table: &Keys,
        key: Key,
        context: Context,
    ) -> Option<(bool, Option<Command>)> {
        let repeat = self.keys.contains_key(&key);
        if matches!(key, Key::LeftCtrl | Key::RightCtrl) {
            self.keys.insert(key, None);
            self.ctrl[usize::from(key == Key::RightCtrl)] = true;
            return None;
        }
        let command = table.command(context, self.ctrl.contains(&true), key.name());
        if command.is_some() || !repeat {
            self.keys.insert(key, command);
        }
        Some((repeat, command))
    }

    /// Brought up to date with the keys `down` in the window (`Window::held`), those a hosted
    /// dialog or a battle took since the map's last pass (E24 M6 T8, R7-2, design-m6 §6.52): one
    /// still down is held here too, with no command, so that its repeats are repeats (Escape held
    /// past the spell book's close quit play); one released there is let go, a Control key with
    /// its state (every plain hotkey of the map was dead until it was pressed again).
    fn follow(&mut self, down: &BTreeSet<Key>) {
        self.keys.retain(|key, _| down.contains(key));
        for &key in down {
            self.keys.entry(key).or_insert(None);
        }
        self.ctrl = [Key::LeftCtrl, Key::RightCtrl].map(|key| down.contains(&key));
    }

    /// A key's up: the command its down gave (none for a key whose down the window never saw).
    fn up(&mut self, key: Key) -> Option<Command> {
        if matches!(key, Key::LeftCtrl | Key::RightCtrl) {
            self.ctrl[usize::from(key == Key::RightCtrl)] = false;
        }
        self.keys.remove(&key).flatten()
    }
}

/// A coordinate held on the frame (0 to `size` - 1).
fn clamp(v: i32, size: u32) -> i32 {
    v.clamp(
        0,
        i32::try_from(size)
            .unwrap_or(i32::MAX)
            .saturating_sub(1)
            .max(0),
    )
}

/// The main loop's wait for input, ms: until the next draw is `due` (ns from now; none: nothing
/// due), at most [`WAIT_MS`]; none at all while the map is to be drawn `whole` (after a hosted
/// dialog or battle closed, which drops the next frame: E24 M5 T11d, the third hand test's
/// "Return to game" that closed only at the next input or `WAIT_MS` later). A still mouse would
/// otherwise keep the dialog's last frame on the screen.
fn wait_ms(due: Option<u64>, whole: bool) -> u32 {
    if whole {
        return 0;
    }
    due.map_or(WAIT_MS, |ns| {
        u32::try_from(ns / 1_000_000)
            .unwrap_or(WAIT_MS)
            .min(WAIT_MS)
    })
}

/// How a frame shows the cursor: the recording's in the frame until the map is live, then the
/// hardware cursor (none in the frame) or the drawn one (not while its point lies off the frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Look {
    /// The map takes the player's input.
    live: bool,
    /// The hardware cursor chosen.
    hardware: bool,
    /// The frame's size.
    frame: [u32; 2],
}

impl Look {
    /// The cursor drawn in the frame for the timeline's; one drawn nowhere is one hidden cursor,
    /// whatever the timeline's point and frame (M2 T6a, the reviewer's R2-9: a hidden cursor's
    /// moves made frames the same as the one shown).
    fn cursor(self, cursor: Cursor) -> Cursor {
        let [x, y] = cursor.at;
        let on = u32::try_from(x).is_ok_and(|x| x < self.frame[0])
            && u32::try_from(y).is_ok_and(|y| y < self.frame[1]);
        if cursor.shown && (!self.live || (!self.hardware && on)) {
            cursor
        } else {
            Cursor {
                kind: CURSOR_TYPE,
                shown: false,
                at: OFF,
                frame: 0,
            }
        }
    }

    /// Whether the hardware cursor shows the timeline's.
    fn hardware(self) -> bool {
        self.live && self.hardware
    }
}

/// A frame composed ahead of its time: the change it shows, the cursor drawn in it and the frame
/// widened.
struct Frame {
    change: Change,
    cursor: Cursor,
    widened: Widened,
    /// Its place among its millisecond's held draws (E24 M4 T1b2); none for the change itself.
    held: Option<usize>,
}

/// What making frames keeps (E24 M3 T2b1, T2b2): the microseconds each took, the widened frames
/// no longer shown (made again into, not allocated afresh: only what changed since the frame each
/// holds widened), and with `--check` the frames compared with the same frame composed afresh and
/// widened pixel by pixel (`Screen::xrgb`), and those the same.
#[derive(Debug, Default)]
struct Maker {
    made_us: Vec<u64>,
    spare: Vec<Widened>,
    check: bool,
    afresh: [usize; 2],
}

impl Maker {
    /// A frame no longer kept: its vector made into again.
    fn recycle(&mut self, frame: Option<Frame>) {
        self.spare.extend(frame.map(|f| f.widened));
    }
}

impl Frame {
    /// The frame `look` shows `change` in, the microseconds it took to make pushed to the maker's.
    fn of(
        painter: &mut Painter<'_>,
        change: Change,
        look: Look,
        (win, maker): (&Window, &mut Maker),
    ) -> Result<Self, String> {
        let started = win.ticks_ns();
        let cursor = look.cursor(change.cursor);
        let mut widened = maker.spare.pop().unwrap_or_default();
        painter.frame_into(&change.drawn, change.buttons, cursor, &mut widened)?;
        maker
            .made_us
            .push(win.ticks_ns().saturating_sub(started) / 1000);
        if maker.check {
            let screen = painter.fresh(&change.drawn, change.buttons, cursor)?;
            maker.afresh[0] += 1;
            maker.afresh[1] += usize::from(screen.xrgb() == widened.xrgb);
        }
        Ok(Self {
            change,
            cursor,
            widened,
            held: None,
        })
    }

    /// Whether it shows what `change` shows as `look` draws it.
    fn shows(&self, change: &Change, look: Look) -> bool {
        self.change
            .shows(self.cursor, change, look.cursor(change.cursor))
    }
}

/// A single game's map faded in at play's start, after the host's black (E27 M5 T2a, decision
/// 89; E27 design §32.2, recorded `scr-fine`, `scr-start`): the map's first draw `first` shown with
/// each channel shifted down 2, then 1 bit (`screen_fade_in` 0x6032E0, not read: as
/// [`timeline::Switch`]'s map fade in after a battle), 50 ms apart, the mouse hidden (no cursor
/// drawn; the system's still hidden as the host's loading screen left it, the loop's first frame
/// sets it); the map's loop and its cursor from the fade's end, 100 ms after the black (the
/// caller's clock starts there). The window's events meanwhile, for the loop to take first (the
/// original's queue, taken after the fade); a close ends the fade.
///
/// The original draws the fade's picture before the start's selection sets Move Hero's state:
/// its horseman shown under the fade, gone once the map is whole (recorded `scr-fine`; E27 M5
/// T5b, decision 108: `scn-load`'s, `adv-begin`'s and `scn-begin-filter`'s two fade frames). So
/// the fade draws the map's first draw with Move Hero as the adventure dialog was built,
/// enabled, as a hot seat's first cover does (E24 M5 T9b, `Loop::hand_over`); the map's loop
/// then shows the start's choice from the path.
fn fade_in(
    win: &mut Window,
    painter: &mut Painter<'_>,
    first: &Change,
    look: Look,
    (maker, texture): (&mut Maker, &mut Texture),
) -> Result<Vec<Event>, String> {
    let start = win.ticks_ns();
    let mut events = Vec::new();
    for (step, shift) in (1_u64..).zip([2_u8, 1]) {
        let mut change = first.clone();
        change.drawn.switch = Some(timeline::Switch {
            battle: None,
            shift,
            ended: false,
        });
        change.cursor.shown = false;
        change.buttons.move_hero = true;
        let frame = Frame::of(painter, change, look, (&*win, maker))?;
        texture.show(win, painter, &frame, false)?;
        maker.recycle(Some(frame));
        let due = start.saturating_add(step * u64::from(timeline::FADE_MS) * 1_000_000);
        while win.ticks_ns() < due {
            let left = (due - win.ticks_ns()).div_ceil(1_000_000);
            let waited = win.wait(u32::try_from(left).unwrap_or(u32::MAX));
            let quit = waited.contains(&Event::Quit);
            events.extend(waited);
            if quit {
                return Ok(events);
            }
        }
    }
    Ok(events)
}

/// Sets the hardware cursor to the timeline's (`None`: the system's hidden over the window, as the
/// cursor a walk hides), unless `set` holds it already; whether SDL made it (if not, the system's
/// is hidden and `set` is `None`).
pub(crate) fn hardware(
    win: &mut Window,
    painter: &mut Painter<'_>,
    set: &mut Option<([u32; 2], bool)>,
    cursor: Option<Cursor>,
) -> Result<bool, String> {
    let want = cursor.map(|c| ([c.kind, c.frame], c.shown));
    if *set == want {
        return Ok(true);
    }
    let image = match cursor {
        Some(c) if c.shown => Some(cursor_image(painter.cursor_image(c.kind, c.frame)?)),
        _ => None,
    };
    let made = win.set_cursor(image).is_ok();
    *set = if made { want } else { None };
    Ok(made)
}

/// A cursor's image as the window takes it.
pub(crate) fn cursor_image(image: h3_ui::cursor::Image) -> CursorImage {
    CursorImage {
        width: image.width,
        height: image.height,
        hot_x: image.hot.0,
        hot_y: image.hot.1,
        rgba: image.rgba,
    }
}

/// The view's last frame, `change`'s, shown whole before play ends, with its hardware cursor (the
/// drawn one from then on where SDL makes none): what the host fades out
/// (`h3_sdl::Window::shown`).
fn last_frame(
    win: &mut Window,
    painter: &mut Painter<'_>,
    change: Change,
    (look, hw): (&mut Look, &mut Option<([u32; 2], bool)>),
    (texture, maker): (&mut Texture, &mut Maker),
) -> Result<(), String> {
    if look.hardware() && !hardware(win, painter, hw, Some(change.cursor))? {
        look.hardware = false;
    }
    let f = Frame::of(painter, change, *look, (&*win, maker))?;
    texture.held = None;
    texture.show(win, painter, &f, false).map(|_| ())
}

/// A replay's error as a message.
fn unplayable((t, why): (u32, Unplayable)) -> String {
    format!("at {t} ms: {why}")
}

/// What the run measured.
#[derive(Debug, Default)]
struct Report {
    /// Per frame shown at its time: how late, in microseconds.
    late_us: Vec<u64>,
    /// The same for the frames at a millisecond the player's input was given at (composed once it
    /// came, not ahead).
    input_late_us: Vec<u64>,
    /// Times the frame due was passed over because a later change was due already: one each
    /// time, however many changes lay between the two (T7b2, F6-5).
    skipped: usize,
    /// Frames read back, and those that matched.
    read: usize,
    exact: usize,
    /// The first difference found.
    difference: Option<String>,
    /// The last read-back's output, the frame's place in it and its scale.
    geometry: Option<String>,
    /// The frames shown of a millisecond's held draws (E24 M4 T1b2).
    held: usize,
}

/// The changes shown checked against a headless play of the same start and actions: how many are
/// the headless loop's at their times, and the first that is not.
fn headless(
    rules: &Rules,
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
    shown: &[(Change, Option<usize>)],
) -> Result<(usize, Option<String>), String> {
    let until = shown.iter().map(|(c, _)| c.t).max().unwrap_or(0);
    let (states, held) =
        timeline::play_held(rules.clone(), start, actions, until).map_err(unplayable)?;
    let mut same = 0;
    let mut first = None;
    for (c, i) in shown {
        // A held draw against the headless loop's of the same place in its millisecond (E24 M4
        // T1b2).
        let s = match i {
            Some(i) => held.get(&c.t).and_then(|h| h.get(*i)),
            None => usize::try_from(c.t).ok().and_then(|t| states.get(t)),
        };
        if s.is_some_and(|s| s.drawn == c.drawn && s.cursor == c.cursor) {
            same += 1;
        } else {
            first.get_or_insert_with(|| {
                format!(
                    "{} ms: shown {:?} {:?}, headless {:?}",
                    c.t,
                    c.drawn,
                    c.cursor,
                    s.map(|s| (&s.drawn, s.cursor))
                )
            });
        }
    }
    Ok((same, first))
}

/// Whether the session's map is SoD's (E24 M6 T3c1b: the hero screen's background and fifth misc
/// position, design-m6 §6.6): [`Session::sod`].
fn sod_map(s: &dyn Session) -> bool {
    s.sod()
}

/// Opens the window and plays the map until a quit, a close, or the unattended run's end: its
/// report, whether its check held and how play ended.
pub(crate) fn window(
    options: &Options,
    source: Source<'_>,
    host: Host<'_>,
) -> Result<(Vec<String>, bool, End), String> {
    let mut lines = Vec::new();
    let (ok, end) = reported(options, source, host, &mut lines)?;
    Ok((lines, ok, end))
}

/// [`window`], its report's lines in `lines`: those told so far where it fails too (E24 M8 T8b: a
/// server's seat gone ends its view so).
///
/// # Errors
/// As [`window`]'s.
#[allow(clippy::too_many_lines)]
pub(crate) fn reported(
    options: &Options,
    source: Source<'_>,
    host: Host<'_>,
    lines: &mut Vec<String>,
) -> Result<(bool, End), String> {
    let (keys, keys_from) = load_keys(options.keys.as_deref())?;
    let mut tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let archive_bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&archive_bytes)?;
    tables.texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let templates = files::templates(&archives)?;
    let assets = Assets {
        tables: &tables,
        layout: &layout,
        archives: &archives,
        templates: &templates,
        bugs: options.bugs,
    };
    // The hot seat's session (E24 M5 T3b), and each start hero's map hero.
    let mut session: Option<&mut (dyn Session + '_)> = None;
    let mut ids: Vec<(u16, usize)> = Vec::new();
    // The engine's decisions the view's walks and answers left open (E24 M5 T4b, design §5.27),
    // by the walk whose visit asks them, in order: each question's facts.
    let mut opened: Vec<(usize, Decision)> = Vec::new();
    // The gains' combination questions (E24 M6 T6h, design-m6 §6.48).
    let mut gains = Gains::default();
    // How many of the visits' freed heroes are noted (E24 L1).
    let mut freed = 0;
    // The treasury the resource bar follows (E24 L1, `crate::purse`).
    let mut purse = crate::purse::Purse::default();
    // The Quest Log button's state, told the same way (E24 L9).
    let mut lights = crate::purse::Purse::default();
    // A battle whose rest waits for the winner's hosted level-ups (E24 M5 T6e2; since E24 M5 T8,
    // F5, R5-3, the hosted ones', `levels_hold`): its number and whether it is an answer's (a
    // guards', its rest laid out again after them; a find's has none, F5's R3-1 (b) alone).
    let mut resting: Option<(u32, bool)> = None;
    // The battles the viewer defends over a server (E24 M8 T6b1, design-m8 §8.36): those whose
    // first frame the graft that told them began to load, and the one whose end's hosted
    // level-ups the view asks (its next ones laid out from the record as each is answered).
    let mut defends: Vec<u32> = Vec::new();
    let mut defending: Option<u32> = None;
    // The viewer's hidden battle handed over last and what a hot seat's turn's timer, held since,
    // had left then (E24 M8 T9, R6-4).
    let mut hidden_since: Option<(u32, Option<u32>)> = None;
    // Space's revisits the engine took in this view: the next one's key past them (E24 M5 T8,
    // F3, R3-2: `REVISIT` plus the revisits before it, as the record's).
    let mut revisits = 0;
    // The Shipyards clicked in this view (E24 M6 T9), by the finds their use tells.
    let mut shipyards: BTreeMap<usize, shipyard_play::Used> = BTreeMap::new();
    // The seed of the client's own picks in play (E24 M5 T4b, the hot seat's).
    let mut picks = None;
    // Play's casts with a target given to the loop and their casters (E24 M6 T5f2): the cast's
    // place among `start.casts` and the hero, for its target's answer.
    let mut cast_heroes: Vec<(usize, u16)> = Vec::new();
    // The game's first day's sound (E24 M5 T9b), played at the view's 0 after the start's cues.
    let mut first_day: Option<String> = None;
    // The game's manifest in play (E24 M6 T1c2's army dialog's keys).
    let mut manifest = None;
    let (setup, what) = match source {
        Source::Options => set_up(&assets, options)?,
        // A human's view in play (E24 M5 T3b): its record since it was last left, set up as a
        // record's file is.
        Source::Session(s) => {
            let label = format!("play: colour {}'s view", s.colour());
            // How long the view takes to set up (M5's follow-up, design §5.56: the loads left
            // in play's loop, measured).
            #[expect(
                clippy::disallowed_types,
                reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
            )]
            let setting = std::time::Instant::now();
            let (record, live) = s.record()?;
            picks = live.picks;
            // The game's manifest as its record names it (E24 M8 T2b3b2: no map file read).
            manifest = Some(record.header.manifest.clone());
            first_day = s.first_day().then(|| tables.map.status.date.sound.clone());
            let (setup, heroes) = paint::for_live(&assets, (record, s.rules(), live), label)?;
            ids = heroes;
            // The warning's length from the installation (none: no warning's sound held), read
            // once a play (E24 M5 T8, F4, R4-7: play keeps it), a failure a line of play's
            // report. The cover's sound's is its player's own clip's ([`waited`]).
            let warning = if s.clock().is_some() {
                let name = &tables.map.clock.sound;
                s.warning_sample(&mut || {
                    paint::sample_length(&options.install, name)
                        .map_err(|e| lines.push(format!("sound {name}: {e}; its length unknown")))
                        .ok()
                })
            } else {
                None
            };
            // A hot seat's hand-over (E24 M5 T5): the view's turn covered first.
            let mut setup = setup;
            let names = s.names();
            setup.painter.name_players(&mut setup.start, names)?;
            // What its starting bonus completed, asked first thing in its first turn (E24 M6).
            if let Some(asked) = s.start_asks() {
                let asked = (asked.whole, s.waits());
                setup.painter.asks_start(&mut setup.start, asked)?;
            }
            if let Some(seated) = s.seated() {
                setup.painter.play_seat(&mut setup.start, seated)?;
            }
            // A timed game's clock (E24 M5 T5 part five, design §5.32): the session ends the
            // turn, the view shows its warnings and the expiry's box (the viewer's); a
            // hand-over's starts at its cover's start, an uncovered view's runs at 0; the chat the
            // view before left.
            if let Some((limit, left)) = s.clock() {
                let viewer = [s.colour()];
                let mut clock = setup.painter.turn_clock(limit, warning, &viewer)?;
                // A server's view that opens waiting (E24 M8 T5c1) starts its timer at its turn.
                clock.running = s.seated().is_none() && !s.waits();
                clock.left = left;
                clock.hosted = true;
                setup.start.clock = Some(clock);
            }
            let what = format!(
                "play on {}, colour {}'s view, set up in {} ms",
                s.map().display(),
                s.colour(),
                setting.elapsed().as_millis()
            );
            session = Some(s);
            (setup, what)
        }
    };
    // A host's window and sound lent (E24 M5 T2b: the shell's, for play), else the window's own.
    let (lent_window, lent_sound) = match host {
        Host::Own => (None, None),
        Host::Lent { window, sound } => (Some(window), Some(sound)),
    };
    // The mouse where the host's window last saw it (E27 M5 T2a, decision 90): the original's
    // cursor shows there at the view's start (Begin's click after a single game's fade in,
    // recorded `scr-start`), not at the harness's park; a frame's point, off the frame its
    // nearest. None known: the park, as before.
    let host_mouse = lent_window
        .as_deref()
        .and_then(Window::pointer)
        .map(|(x, y)| [clamp(x, layout.frame[0]), clamp(y, layout.frame[1])]);
    // A record's battles (E24 M4 T5b1, design §5.20): hosted where the map hands each over.
    let mut battles = match &options.record {
        Some((path, _, packs)) => {
            let keys = folder::to_read(options.keys.as_deref(), folder::KEYS)?;
            Some(Battles::read(
                path,
                packs,
                &options.install,
                keys.as_deref(),
            )?)
        }
        None => None,
    };
    // Play's battles (E24 M5 T6a, design §5.33): each of the viewer's hosted live from the
    // session's seat, with the game's packs (play's rules', `h3_battle_client::maps::rules`).
    let mut live_battles = match &session {
        Some(_) => {
            let keys = folder::to_read(options.keys.as_deref(), folder::KEYS)?;
            let packs = h3_battle_client::assets::packs_dir();
            let mut live = Battles::live(&packs, &options.install, keys.as_deref())?;
            live.waits = options.sounds.wait_for_sounds;
            lines.extend(live.keys_yielded());
            live.draws = picks.unwrap_or_default();
            Some(live)
        }
        None => None,
    };
    // The army dialog's sources in play (E24 M6 T1c2, `crate::army_play`): the battle's asset
    // tables (the creatures' DEFs and original numbers) and the game's manifest (its keys),
    // read at the start: no freeze at its opening.
    // A hidden battle's result window's layout in play (E24 M8 T6c, `crate::hidden`), with the
    // army dialog's battle tables below.
    let result_layout = match &session {
        Some(_) => Some(crate::hidden::layout()?),
        None => None,
    };
    let army_sources = match (&session, manifest) {
        (Some(_), Some(manifest)) => {
            let battle_tables = h3_battle_client::assets::load(
                &options.map.join("../assets"),
                h3_battle_client::assets::ALL,
            )?;
            Some((battle_tables, manifest))
        }
        _ => None,
    };
    // A hidden battle's boxes' words in play (E24 M8 T6c): the battle client's catalogue, read at
    // the start with its tables.
    let hidden_texts = match (&army_sources, &result_layout) {
        (Some((battle_tables, _)), Some(_)) => {
            Some(crate::hidden::catalogue(battle_tables, &options.install)?)
        }
        _ => None,
    };
    // The archives of its result window's clip (E24 M8, design-m8 §8.54).
    let result_videos = hidden_texts
        .as_ref()
        .map(|_| h3_battle_client::videos::Videos::open(&options.install));
    // The town screen's tables and layout in play (E24 M7 T3a, `crate::town_play`), read at the
    // start: no freeze at its opening (its DEFs decoded as it opens).
    // The next town screen opens over a black screen (E24 L10: from the Kingdom Overview).
    let mut town_from_black = false;
    let town_tables = match &session {
        Some(_) => Some((
            crate::town::load_table(&options.map)?,
            crate::town::load_town_layout(&options.map)?,
        )),
        None => None,
    };
    // The battles handed over so far (their places among the replay's, the walks', and among the
    // answers'), and a whole redraw after one; since E24 M4 T6 (R5-5) the mouse given again after
    // one, and (R5-9) how many came due and how many of them closed.
    let mut handed = (0, 0);
    let mut after_battle = false;
    // The viewer's battle loaded ahead with its first frame, by its number (E24 M5 T12b); since
    // M5's follow-up loaded on a thread of its own until taken (design §5.56).
    let mut ahead: Option<(u32, battles::Ahead)> = None;
    // The frames shown before the viewer's battle's load began (M5's follow-up, design §5.56:
    // the frames since measured at its hand-over).
    let mut load_began: Option<usize> = None;
    let mut loading: Option<battles::Loading> = None;
    // A hosted battle's map cursor to set again once its first frame after it shows (E24 M5
    // T12c).
    let mut cursor_after = false;
    // The millisecond a battle was handed over at, until the map's next frame after it is made: the
    // clock goes on from there then (E24 M8, the second look).
    let mut returned: Option<u32> = None;
    // The steps shown of the dissolve under way, the last of them, for the report.
    let mut dissolved = (0_usize, None::<u8>);
    // The hero of the last walk asked (E24 M5 T6a): a battle's visitor, whose army the engine
    // projects after it.
    let mut fighter: Option<u16> = None;
    // The hero of the last walk or Space's visit asked (E24 M6 T3a): whose status a reply's
    // facts give (`Gain::shown`).
    let mut visitor: Option<u16> = None;
    let mut mouse_again = false;
    let mut hosting = Hosting::default();
    let Setup {
        mut painter,
        mut start,
        actions,
        battles: answered,
        ..
    } = setup;
    start.live = true;
    if let Some(at) = host_mouse {
        start.pointer = at;
    }
    // The chat the view before left (E24 M5 T5 part five, MCL-Q70), by the host's clock now;
    // since E24 M8 T5b2c4b with every game's chat, its sounds' lengths (read once a play, a
    // failure a line of play's report) and the human players.
    if let (Some(s), Some(win)) = (session.as_deref_mut(), lent_window.as_deref()) {
        start.chat.lines = s.chat(host_ms(win));
        start.chat.humans = s.humans();
        let clock = &tables.map.clock;
        start.chat.samples = s.chat_samples(&mut || {
            let names = [&clock.chat, &clock.system, &clock.exit].map(String::as_str);
            let read = paint::sample_lengths(&options.install, names);
            let mut lengths = [None; 3];
            for ((length, read), name) in lengths.iter_mut().zip(read).zip(names) {
                *length = read
                    .map_err(|e| lines.push(format!("sound {name}: {e}; its length unknown")))
                    .ok();
            }
            lengths
        });
    }
    // The spell book's page turns' clips (E24 M6 T9), read once a play.
    if let Some(s) = session.as_deref_mut() {
        let videos = page_turn::archives_of(&options.install);
        lines.extend(s.read_page_turns(&|| PageTurns::read(&videos)));
    }
    // In play the walks and the reach are the hot seat's host's (E24 M5 T4a); the screens without
    // a decision their notices (E24 M5 T4c).
    if session.is_some() {
        if let Some(sound) = &mut start.sound {
            sound.on_roads(options.sounds.road_step_sounds);
        }
        start.host = Some(Hosted {
            lifted: session.as_deref().is_some_and(|s| !s.waits()),
            learning: painter.learning(),
            picks,
            notices: painter.notices()?,
            // The host's dialogs (E27 M5 T1b): the System Options button asks for them; the map
            // under them as the graphics option says (E27 M5 T7, decision 116).
            dialogs: session.as_deref().is_some_and(|s| s.dialogs()),
            animated_under_dialogs: options.graphics.animated_map_under_dialogs,
            // No wait's end cuts a sound where the player's program waits for none (E24 M6 T9).
            runs_on: !options.sounds.wait_for_sounds,
            // The town screen hosted (E24 M7 T3a, `crate::town_play`; `MCL-STUB-7` narrowed).
            towns: town_tables.is_some(),
            // The hero screen hosted (E24 M6 T3c1b, `crate::hero_play`; `MCL-STUB-7` narrowed).
            heroes: army_sources.is_some(),
            // The cast button's spell book hosted (E24 M6 T5c2, `crate::book_play`; `MCL-STUB-7`
            // narrowed).
            books: army_sources.is_some(),
            // V's plain view of the world hosted (E24 M6 T9, `crate::world_play`).
            worlds: true,
            // The adventure options, the puzzle map, the scenario information and the dig (E24 L8,
            // `crate::screens_play`).
            screens: ScreensHost {
                options: army_sources.is_some(),
                puzzles: army_sources.is_some(),
                scenarios: session.as_deref().is_some_and(Session::informs),
                digs: true,
                // N's and L's questions, in a game of one human on this machine alone (E24 L11).
                leaves: (start.seat.is_none() && !session.as_deref().is_some_and(Session::online))
                    .then(|| painter.leaves())
                    .transpose()?,
                ..ScreensHost::default()
            },
            // The Quest Log's button's dialog hosted (E24 L9, `crate::quest_play`).
            quests: true,
            // The Kingdom Overview hosted (E24 L10, `crate::overview_play`; `MCL-STUB-7` narrowed).
            kingdoms: town_tables.is_some() && army_sources.is_some(),
            // The ways past today's reach (E24 M8, `GameQuery::Route`), the heroes' destinations.
            routes: true,
            goals: session.as_deref().map(Session::goals).unwrap_or_default(),
            popups: army_sources.is_some(),
            // A Den of Thieves' window hosted (E24 M7 T6b4, `crate::thieves_play`; `MCL-STUB-7`
            // narrowed).
            thieves: town_tables.is_some() && army_sources.is_some(),
            // A server's view takes the input on the others' turns (E24 M8 T5b2c1).
            others: session.as_deref().is_some_and(|s| s.online()),
            ..Hosted::default()
        });
        // The host's system options (E24 M8 T10, design-m8 §8.60).
        options::begin(&mut start, session.as_deref().and_then(Session::settings));
    }
    // The others' last turns that a view beginning in its own turn has not all of (E24 L8).
    let mut others = None;
    if let Some(s) = session.as_deref() {
        others = others_play::before(&assets, s, &mut start)?;
    }
    // A decision the game holds open for the viewer: its box at the view's start (E24 M8 T10,
    // design-m8 §8.57); one that does not lay out there once the map stands idle (`opened::over`).
    if let Some(s) = session.as_deref().filter(|_| lent_window.is_some()) {
        visitor = opened::lay(s, &mut painter, (&mut start, &ids), &mut opened)?;
        fighter = visitor;
        if visitor.is_some() {
            lines.push("0 ms: a decision open as the view opens: its box asks it".to_owned());
        }
    }
    let mut unseen = session.as_deref().and_then(unseen::Unseen::of);
    let mut parting = parting::Parting::default();
    let mut asking = ways::Asking::default();
    // The viewer's walk its host takes step by step (E24's last task, L7), and how soon the loop is
    // to look again, ms.
    let mut strides = strides::Strides::default();
    // The walk asked last, for what the loop knew of its last step (`WalkAsked::settle`).
    let mut tried: Option<WalkAsked> = None;
    let mut grafts = grafts::Grafts::default();
    let mut hurry = None;
    // The battles' first frames the switches fade in (E24 M4 T5b2, design §5.21).
    if let Some(list) = &battles {
        for n in start.fights() {
            if let Some(k) = list.began(n)
                && let Some(screen) = battles::first_frame(list, k, &mut *lines)?
            {
                painter.battle_frame(n, false, screen);
            }
        }
    }
    let rules = Rules::new(&tables, &layout, options.bugs);
    // Made again at a restart from the start as it stands (E24 M5 T3b: the session's turns
    // added).
    let new_replay = |start: &Start| {
        Replay::new(rules.clone(), start, actions.clone()).map_err(|why| unplayable((0, why)))
    };
    let mut replay = new_replay(&start)?;
    // The chat's lines typed the session was given (E24 M8 T5b2c4b, [`Replay::typed`]).
    let mut said = 0_usize;
    // The start's questions answered that the session was told of ([`Replay::start_answers`]).
    let mut start_answers = 0_usize;
    // Those answered yes over the battle hosted before the view (`before`).
    if let (Some(s), Some(win)) = (session.as_deref_mut(), lent_window.as_deref()) {
        let view = (&mut start, &mut replay);
        spoiled(s, &mut gains, view, (1, host_ms(win)), &mut *lines)?;
    }
    // The sound (E24 M2 T5): the WAVs decoded now, the device opened; none muted, without the
    // tables' sounds, or without a device (noted).
    let mut audio = Sound {
        audio: None,
        back: lent_sound,
    };
    // With the town screen play's, its samples too (E24 M7 T8b: a build's `buildtwn`, the
    // Transformer's death sounds).
    let town_rules = (tables.sound.as_ref()).map(|rules| {
        let mut rules = rules.clone();
        if let (Some(_), Some((battle_tables, _))) = (&town_tables, &army_sources) {
            rules.effects.extend(town_play::samples(battle_tables));
        }
        // The roads' step sounds where the player's option plays them (E24 L11).
        if options.sounds.road_step_sounds {
            rules.effects.extend(rules.road_wavs());
        }
        rules
    });
    audio.audio = match (&town_rules, options.mute) {
        (Some(rules), false) => match Library::load(&options.install, rules, &mut *lines)
            .and_then(|library| Ok((library, audio.player(options.bugs)?)))
        {
            Ok(audio) => Some(audio),
            Err(e) => {
                lines.push(format!("sound: {e}; none played"));
                None
            }
        },
        _ => None,
    };
    if let (Some((library, player)), Some(levels)) = (
        &mut *audio,
        session.as_deref_mut().and_then(Session::volumes),
    ) {
        player.set_volumes(library, levels, &mut *lines);
    }
    // How long a hand-over's cover's sound is heard, as last told the loop (E24 M6 T9, MCL-Q89):
    // before its first cover, then at each change (the volumes, the window's own key).
    // Since E24 L1 a monolith's too (its jump waits for it).
    let waited_for = [&tables.map.turn.cover, &tables.map.cast.town_portal];
    let mut cover_heard = None;
    if session.is_some() {
        let lengths = waited_for.map(|name| waited(audio.as_ref(), Some(name), options.sounds));
        hosted(&mut start).covers.push((0, lengths[0]));
        hosted(&mut start).leaps.push((0, lengths[1]));
        replay.cover_heard(0, lengths[0]);
        replay.leap_heard(0, lengths[1]);
        cover_heard = Some(lengths);
    }
    let mut cue_lines: Vec<String> = Vec::new();
    // The track the music plays as heard, for the cues' log (E24 M5 T6a: a fade's end shows as
    // the next track's line).
    let mut heard: Option<String> = None;
    // The cues at 0 taken now, their music decoded before the window opens; played at its first
    // turn.
    let mut first_cues = Vec::new();
    if let Some((library, player)) = &mut *audio {
        first_cues = replay.take_cues(0).map_err(unplayable)?;
        // (Not on another player's turn, which hears its tune alone: E24 M8, design-m8 §8.53.)
        let first_day = first_day.filter(|_| replay.map().hears());
        first_cues.extend(first_day.map(|name| (0, sound::Cue::effect(name))));
        library.prepare(&first_cues, player, &mut *lines);
    }
    // The map is live after a sequence's last input (from the start without one).
    let live_after = actions.keys().next_back().copied();
    let [width, height] = layout.frame;
    let mut own_window = None;
    let win: &mut Window = match lent_window {
        Some(win) => {
            win.set_text_input(false);
            win
        }
        None => own_window.insert(Window::open(&Config {
            title: format!("h3-map-view — {}", options.id),
            width,
            height,
            scale: options.scale,
            vsync: options.vsync,
            fullscreen: options.fullscreen,
        })?),
    };
    win.set_key_repeats(true);
    let mut look = Look {
        live: live_after.is_none(),
        hardware: !options.drawn_cursor,
        frame: layout.frame,
    };
    // The hardware cursor as set (`None`: the system's hidden, as `Window::open` leaves it).
    let mut hw: Option<([u32; 2], bool)> = None;
    let mut shown: Option<Frame> = None;
    // The session's expiry given to the view (one a view: since E24 M5 T8, F1, R1-1, a turn run
    // out leaves it), and the timer's start told to the host, each turn's once (E24 M5 T5 part
    // five; since F4, R4-1, a turn in place's too: [`timer_told`]).
    let (mut expired, mut released) = (false, None);
    // The last timer's start a host's time left was told for (E24 M8 T5c1): a replay run again
    // from before it gives an earlier start again, which keeps what it was told.
    let mut placed: Option<u32> = None;
    // A level-up's own time and the wait for another's over a server (E24 M8 T6b3): whether the
    // turn's timer is held by one, and the viewer's own level-up's warnings.
    let (mut level_held, mut level_warned) = (false, None::<clock::DuelWarnings>);
    let read = options.run.is_some_and(|(_, read)| read);
    let mut maker = Maker {
        check: read,
        ..Maker::default()
    };
    let mut texture = Texture {
        size: layout.frame,
        kept: options.frames.clone(),
        ..Texture::default()
    };
    let first = replay.at(0).map_err(unplayable)?;
    // The map faded in first (E27 M5 T2a, decision 89), the inputs meanwhile the loop's first;
    // the map's clock from its end.
    let mut backlog = if options.fade_in {
        fade_in(win, &mut painter, &first, look, (&mut maker, &mut texture))?
    } else {
        Vec::new()
    };
    let mut clock = Clock::new(win.ticks_ns(), 0);
    let mut next = Some(Frame::of(&mut painter, first, look, (&*win, &mut maker))?);
    let mut held = HeldKeys::default();
    // The mouse's last point (the host's window's at the start), and the changes shown (the
    // headless check's).
    let mut mouse: Option<[i32; 2]> = host_mouse;
    // Whether the window had the focus at the last look (the edge scroll's `app_active`).
    // As a host's window stands (E24 M8, design-m8 §8.53: a guest's behind the host's as its game
    // begins; before, taken as in front, the map played on in it until the next loss).
    let mut focused = win.focused();
    if let Some((library, player)) = &mut *audio {
        player.focus(library, focused, &mut *lines);
        if !focused {
            lines.push("without the focus at its start: the sound held".to_owned());
        }
    }
    let mut log: Vec<(Change, Option<usize>)> = Vec::new();
    // A change's held draws still to show (E24 M4 T1b2), with their places, the change's own
    // last; when the next is due on the window's clock, and the map's millisecond held meanwhile.
    let mut pending: VecDeque<(Change, Option<usize>)> = VecDeque::new();
    let mut hold: Option<(u64, u32)> = None;
    // The actions given: scrolls, steps, the pointer's moves, the mouse's button, hotkeys.
    let mut given = [0_usize; 5];
    let mut given_at: BTreeSet<u32> = BTreeSet::new();
    let mut renew = look.live;
    let mut report = Report::default();
    let started = win.ticks_ns();
    let stop_ns = options
        .run
        .map(|(seconds, _)| u64::from(seconds) * 1_000_000_000);
    let unattended = options.run.is_some();
    // How play ends (E24 M5 T2b): the window closed (a hosted battle's too) quits, the quit key
    // and an unattended run's end go back to the main menu.
    let mut end = End::MainMenu;
    // Over a server (E24 M8 T5a): a question to the host open this pass (the window wakes soon),
    // an End Turn played that waits for the viewer's next turn, and what it came to.
    let mut polls = false;
    let mut looks = popup_play::Looks::default();
    // A seat joined in another player's turn (E24 M8 T5b2a) waits through it from 0.
    let mut waits = session.as_deref().is_some_and(|s| s.waits());
    // In play the next change is looked for a little ahead at a time (`ahead`), on the viewer's own
    // turn too (E24 L3): under a held popup nothing on the map moves.
    let near = session.is_some();
    if waits {
        lines.push("0 ms: another player's turn runs: the view waits".into());
    }
    let mut ended_turn: Option<Ended> = None;
    // Another human's turn came (E24 L2): the view left once it showed what came before it.
    let mut passing = false;
    // How the loop fares while the computers think (E24 L2).
    let mut thinking = thinking::Thinking::default();
    let mut looked = ahead::Looked::default();
    // The view's end by the game's word (E24 M8 T8b, `crate::leaving`).
    let mut ending = leaving::Ending::default();
    // An ally's hero that met the waiting viewer's, the map told so (E24 M8).
    let mut met: Option<met::Met> = None;
    // How many screens of the host's had closed over the map as the others' turns were last asked
    // for: what was told under one is laid at once (E24 M8, design-m8 §8.69).
    let mut closed = 0;
    // The last battle against the waiting viewer the window was called to the front for (E24 M8 T10).
    let mut called: Option<u32> = None;
    // The window's button flashing for the viewer's turn (E24 M8, MCL-Q186 (b)).
    let mut flash = front::Flash::default();
    // The others' walks shown again before the viewer's turn (E24 M8 T11): whether the report told
    // they began, and the millisecond they last showed at.
    let mut again_shown = false;
    let mut again_at: Option<u32> = None;
    // Whether the last pass showed one as it happens (design-m8 §8.69).
    let mut aside_shown = false;
    // Another player's turns grafted on that the record no longer lists (E24 M8 T5b1: closed with
    // no walk the viewer saw): the view's turns past the record's.
    let mut vanished = 0_usize;
    // What the record told of the map in the viewer's own turns apart that the map was given or a
    // turn's start carries (E24 M8 T9, R3-1), and whether the town screen's builds revealed any.
    let mut learnt = painter.loose().len();
    // The item the adventure options' window last had entered (E24 L8: 0x65F46C).
    let mut hovered = None;
    let mut town_revealed = false;
    'run: loop {
        let now = win.ticks_ns();
        if stop_ns.is_some_and(|s| now.saturating_sub(started) >= s) {
            break;
        }
        // The session's clock on the window's (E24 M5 T3b): a turn whose time ran out shows the
        // expiry's box (E24 M5 T5 part five, design §5.32), its close asking the End Turn that
        // leaves the view; with no clock shown, the view left at once. Over a server (E24 M8
        // T5c1, design-m8 §8.31) the End Turn waits and the view lives on: its turns once they run
        // again each show their own expiry.
        // A drop and re-join (E24 M8 T5c2, design-m8 §8.32): at the main loop's first pass at the
        // day planned, outside a battle; the view lives on through it.
        if let Some(s) = session.as_deref_mut() {
            let t = clock.ms(now);
            let dropped = s.dropped(host_ms(win))?;
            lines.extend(dropped.into_iter().map(|line| format!("{t} ms: {line}")));
        }
        let runs = match session.as_deref_mut() {
            Some(s) => s.tick(host_ms(win))?,
            None => true,
        };
        // The view opened again (E24 M8 T8a, design-m8 §8.50 step 4), before anything reads the
        // record told anew.
        if let Some(s) = session.as_deref_mut()
            && let Some(line) = left_anew(s, &replay, clock.ms(now), host_ms(win))
        {
            lines.push(line);
            break 'run;
        }
        expired &= !runs;
        // Not while the others' walks before the viewer's turn still play (E24 M8 T9, R5-3): told
        // where its timer starts, below.
        let walks_play = (shown.as_ref()).is_some_and(|f| f.change.drawn.waiting);
        if let Some(s) = session.as_deref_mut()
            && unseen.is_none()
            && !expired
            && !runs
            && !walks_play
        {
            if start.clock.is_none() {
                s.leave();
                lines.push(format!("{} ms: the turn's time ran out", clock.ms(now)));
                break 'run;
            }
            let t = clock
                .ms(now)
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            replay.expire(t);
            // Kept for the headless check, as the host's other facts.
            if let Some(turn) = start.clock.as_mut() {
                turn.expiries.push(t);
            }
            expired = true;
            renew = true;
            lines.push(format!("{t} ms: the turn's time ran out: the expiry's box"));
        }
        // The view's turn's timer started on the screen (E24 M5 T5 part five): the session's
        // clock, held since the turn passed, runs again from then.
        if let Some(s) = session.as_deref_mut()
            && let Some(ago) = timer_told(&mut released, replay.timer_at(), clock.ms(now))
        {
            let host = host_ms(win).saturating_sub(u64::from(ago));
            s.started(host);
            // A server's time left then (E24 M8 T5c1): the timer placed by it, kept for the
            // headless check as the host's other facts.
            let at = replay
                .timer_at()
                .filter(|&at| placed.is_none_or(|p| at > p));
            if let Some(at) = at
                && let Some(left) = s.turn_left(host)
            {
                placed = Some(at);
                lines.push(format!("{at} ms: the turn's timer started, {left} ms left"));
                replay.timer_left(at, left);
                if let Some(turn) = start.clock.as_mut() {
                    turn.lefts.push((at, left));
                }
                renew = true;
            }
            // The turn's time ran out on the server before the view began it (E24 M8 T9, R5-3: the
            // others' walks played on through it): its expiry told at its start, or the view would
            // stand in a dead turn with a whole clock.
            if !runs && let Some(at) = replay.timer_at() {
                replay.expire(at);
                if let Some(turn) = start.clock.as_mut() {
                    turn.expiries.push(at);
                }
                expired = true;
                renew = true;
                lines.push(format!(
                    "{at} ms: the turn's time ran out before the view began it: the expiry's box"
                ));
            }
        }
        // The others' walks shown again before the viewer's turn (E24 M8 T11, design-m8 §8.64), told in
        // the report as they begin and end.
        let again = (shown.as_ref()).is_some_and(|f| f.change.drawn.replaying);
        if let Some(line) = again_told(again, again_shown, clock.ms(now)) {
            lines.push(line);
            again_shown = again;
        }
        // One shown as it happens (design-m8 §8.69), told as it begins; a key ends one that leads to what
        // opens on the viewer's screen, as it ends those shown again.
        let aside = (shown.as_ref()).is_some_and(|f| f.change.drawn.aside);
        if aside && !aside_shown {
            let ms = clock.ms(now);
            lines.push(format!("{ms} ms: another's walk shows as it happens"));
        }
        aside_shown = aside;
        let again = again || aside && replay.leads();
        if again || replay.map().walks() {
            again_at = Some(clock.ms(now));
        }
        // A level-up holding a server's game (E24 M8 T6b3, design-m8 §8.38).
        if let Some(s) = session.as_deref_mut().filter(|s| s.online()) {
            let t = clock
                .ms(now)
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            let held = (level_held, &mut level_warned, &tables.texts);
            let (holds, said) = level_pass(s, &mut replay, &mut start, (t, host_ms(win)), held);
            level_held = holds;
            renew |= !said.is_empty();
            lines.extend(said);
            // Its run-out: the open hosted level-up the server answered by its default, laid out
            // as an answer (its offer the server's) and closed with it, no box.
            if replay.level_asked().is_none()
                && let Some((hero, level)) = replay.level_open()
                && let id =
                    opened::leveler(&start, &ids, &opened, hero).filter(|_| defending.is_none())
                && !s.level_open(id, level)
            {
                let of = (hero, id, level);
                let (next, chosen) = laid_after(&mut painter, s, (&start, &opened, defending), of)?;
                let offer = chosen.unwrap_or(0);
                lines.push(format!(
                    "{t} ms: the level-up to level {level} run out: the server's choice, offer {offer}, \
                     {} more",
                    next.len()
                ));
                if defending.is_some() && !levels_hold(next.iter().map(|l| l.hosted)) {
                    defending = None;
                }
                let asked = LevelAsked {
                    at: t,
                    hero,
                    level,
                    offer,
                };
                // An assembly that waited for it (E24 M6 T6h), as after an answer.
                gains.assemble(s, (host_ms(win), &mut *lines))?;
                let status = status_of(s, id);
                // The guards' battle's rest after the last of them, as after an answer (E24 M7's
                // review, item 3: the reward's boxes; a question it opened then asked over the map).
                if !levels_hold(next.iter().map(|l| l.hosted))
                    && let Some((battle, true)) = resting.take()
                {
                    let view = (&mut painter, &mut start, &mut replay);
                    let rest = (battle, visitor);
                    if rested(s, view, &mut opened, &mut gains, rest)?.is_some() {
                        lines.push(format!(
                            "{t} ms: the battle's rest laid out after its level-ups"
                        ));
                    }
                }
                let host = hosted(&mut start);
                host.outs.push(((hero, level), t, offer));
                host.levels.push(((hero, level), next.clone()));
                host.shown
                    .extend(status.map(|status| ((hero, level), status)));
                if let Some(grown) = painter.grown()? {
                    start.tell(&grown);
                    replay.tell(&grown);
                }
                replay.level_out(t, (hero, level), offer);
                replay.add_level(&asked, &next, status);
                renew = true;
            }
        }
        // A hidden battle open as the view opened (E24 M7's review, item 3): its question and its
        // result over the map, then the view opens again (the end's own way where the game is over).
        if let Some(open) = &mut unseen
            && let Some(s) = session.as_deref_mut()
            && s.leaving().is_none()
        {
            let ms = clock.ms(now);
            let t = ms.max(after(shown.as_ref(), &replay));
            let words = hidden_texts.as_ref().zip(result_videos.as_ref());
            let (Some((tables, _)), Some(layout), Some((texts, videos))) =
                (&army_sources, &result_layout, words)
            else {
                return Err("a hidden battle's boxes: their tables are not read".to_owned());
            };
            let sources = (tables, layout, texts, videos);
            let view = (&mut painter, &mut replay, &mut start);
            match open.pass(s, sources, view, (t, host_ms(win)), &mut *lines)? {
                unseen::Step::On => {}
                unseen::Step::Said => renew = true,
                unseen::Step::Left => {
                    // (A record told anew at its end is where the next view begins.)
                    s.anew();
                    s.keep_chat(replay.chat(), ms, host_ms(win));
                    s.leave();
                    lines.push(format!(
                        "{t} ms: the view opens again: its hidden battle is over"
                    ));
                    break 'run;
                }
            }
            polls = true;
        }
        // The quit question's answer ([`parting`]): OK ends play to the main menu.
        let t = clock.ms(now);
        if let Some((at, answer)) = parting.answered(|k| replay.box_closed(k, t)) {
            lines.push(format!("{at} ms: the quit question answered: {answer:?}"));
            if answer == parting::Answer::Parts {
                break 'run;
            }
        }
        // What the player is told of the eliminations and of the end (E24 M8 T8b, design-m8
        // §8.50): each a box over the map; the view left once the game is over, or the viewer out
        // of a server's, and all of it was shown.
        if let Some(s) = session.as_deref_mut() {
            let ms = clock.ms(now);
            let t = ms.max(after(shown.as_ref(), &replay));
            let view = (&mut painter, &mut replay, &mut start);
            match leaving::pass(s, view, (t, ms), &mut ending, &mut *lines)? {
                leaving::Pass::On => {}
                leaving::Pass::Said => renew = true,
                leaving::Pass::Ends => polls = true,
                leaving::Pass::Left(why) => {
                    s.keep_chat(replay.chat(), ms, host_ms(win));
                    // The map without the last box, which the host fades out (E24 M8, design-m8
                    // §8.54), as after a dialog that ends play.
                    let change = replay.at(ms).map_err(unplayable)?;
                    let screen = (&mut texture, &mut maker);
                    last_frame(
                        &mut *win,
                        &mut painter,
                        change,
                        (&mut look, &mut hw),
                        screen,
                    )?;
                    match why {
                        Leaving::Eliminated => {
                            let day = s.view().map_or(0, |v| v.day);
                            end = End::Eliminated { day };
                        }
                        _ => s.leave(),
                    }
                    lines.push(format!("{ms} ms: the view left: {why:?}"));
                    break 'run;
                }
            }
        }
        // The waiting viewer attacked (E24 M8 T10, design-m8 §8.57): a server's, on its own machine.
        if session.as_deref().is_some_and(|s| s.online())
            && let Some((at, battle)) = replay.called()
            && at <= clock.ms(now)
            && called.replace(battle) != Some(battle)
        {
            front::call(win, at, "the viewer is attacked", &mut *lines);
        }
        // The viewer's turn begun in a window without the focus, its end, the focus (E24 M8,
        // design-m8 §8.53).
        if let Some((at, own)) = replay.turned()
            && at <= clock.ms(now)
        {
            flash.pass(win, (at, own && runs), clock.ms(now), &mut *lines);
        }
        // The map's clock held at a change's millisecond while its held draws show.
        if let Some((_, t)) = hold {
            clock.seek(now, t);
        }
        // The viewer's battle's load done on its thread (E24 M5's follow-up, design §5.56): its
        // first frame to the painter, the next frame made again with it (a switch's fade in
        // made ahead while it loaded shows black).
        if (loading.as_ref()).is_some_and(|l| l.done() || options.watch.is_some())
            && let Some(load) = loading.take()
        {
            ahead = loaded(load, clock.ms(now), &mut painter, &mut *lines)?;
            renew = true;
        }
        let mut input: Vec<Action> = Vec::new();
        if !look.live && live_after.is_some_and(|t| clock.ms(now) > t) {
            look.live = true;
            renew = true;
            input.extend(mouse.map(Action::Pointer));
        }
        let due = match hold {
            Some((due, _)) => Some(due.saturating_sub(now)),
            None => next.as_ref().and_then(|f| clock.until(now, f.change.t)),
        };
        // A streamed walk's step's end (E24's last task, L7), where its next one is asked.
        let stride = replay.step_asked().and_then(|a| clock.until(now, a.at));
        let due = due.into_iter().chain(stride).min();
        // A question to a server's host open (E24 M8 T5a): the window wakes soon to ask again; a
        // popup asked as its press was shown is laid out at once (E24 L3).
        // A track being opened (E24 L11): the music begins at the pass after its first part came.
        let soon = std::mem::take(&mut polls) || replay.popup_asked().is_some();
        let opening = audio.as_ref().is_some_and(|(library, _)| library.opens());
        let timeout = wait_ms(due, after_battle)
            .min(if soon { POLL_MS } else { WAIT_MS })
            .min(if opening { OPENING_MS } else { WAIT_MS });
        let timeout = hurry.take().map_or(timeout, |ms| timeout.min(ms));

        let mut redraw = std::mem::take(&mut after_battle);
        // The pointer's last move not yet given (a batch's moves are one).
        let mut pointer: Option<[i32; 2]> = None;
        // The fade in's inputs first, at once (E27 M5 T2a).
        // The chat edit's typing (E24 M8 T5b2c4b): the window's text input while a line is typed.
        let chatting = replay.chatting();
        win.set_text_input(chatting);
        let (events, typed) = if backlog.is_empty() {
            // The keys a hosted dialog or a battle took since the last pass (R7-2).
            held.follow(win.held());
            let local = waits && session.as_deref().is_some_and(|s| !s.online());
            thinking.asks(win.ticks_ns(), local);
            if let Some(watcher) = &options.watch {
                watcher.pass(&mut watch::At {
                    assets: &assets,
                    painter: &mut painter,
                    replay: &mut replay,
                    session: session.as_deref_mut(),
                    ids: &ids,
                    lines: &*lines,
                    ms: clock.ms(win.ticks_ns()),
                    shown: shown.is_some(),
                });
                win.tell("the map");
            }
            let events = win.wait(timeout);
            thinking.woke(win.ticks_ns());
            (events, win.typed().to_vec())
        } else {
            (std::mem::take(&mut backlog), Vec::new())
        };
        let mut typed = typed.into_iter().peekable();
        // Escape on play's map ([`parting`]).
        let mut parts = false;
        for (i, event) in events.into_iter().enumerate() {
            // The characters typed before this event (the chat edit's: what the keyboard prints).
            while let Some((_, c)) = typed.next_if(|&(at, _)| at <= i) {
                input.extend(pointer.take().map(Action::Pointer));
                input.push(Action::Text(c));
            }
            let now = win.ticks_ns();
            let key = match event {
                Event::Quit => {
                    end = End::Quit;
                    break 'run;
                }
                Event::Redraw => {
                    redraw = true;
                    continue;
                }
                Event::Pointer(p) => {
                    // A point on the window but off the frame (fullscreen's or a large window's
                    // bars) is the frame's nearest: the original's screen is the display, the
                    // mouse held at its sides (M2 T6a, the reviewer's R2-8).
                    let at = p.map_or(OFF, |(x, y)| {
                        [clamp(x, look.frame[0]), clamp(y, look.frame[1])]
                    });
                    (mouse, pointer) = (Some(at), Some(at));
                    continue;
                }
                // (Nothing of the map's takes the mouse wheel.)
                Event::Wheel(_) => continue,
                Event::Click { down, at: (x, y) } => {
                    // The button's own move is the press's or the release's (E24 M3 T6b1: a
                    // panel's button held down until the release); off the frame its nearest, as
                    // a move's (F4-7).
                    let (x, y) = (clamp(x, look.frame[0]), clamp(y, look.frame[1]));
                    (mouse, pointer) = (Some([x, y]), None);
                    input.push(if down && held.ctrl.contains(&true) {
                        // With Ctrl a tile's path shows, never walked (E24 M8 T10, Show Route).
                        Action::PathPress([x, y])
                    } else if down {
                        Action::Press([x, y])
                    } else {
                        Action::Release([x, y])
                    });
                    continue;
                }
                // The right button, the mouse's on the map before any key table's binding (E24 M3
                // T7's review, F4-5): its down and up messages.
                Event::Key(Key::RightButton) | Event::KeyUp(Key::RightButton) => {
                    input.extend(pointer.take().map(Action::Pointer));
                    input.push(if matches!(event, Event::Key(_)) {
                        Action::RightPress
                    } else {
                        Action::RightRelease
                    });
                    continue;
                }
                Event::KeyUp(k) => {
                    // A panel's hotkey released clicks its button (E24 M3 T6b1).
                    if let Some(action) = held.up(k).and_then(Command::release) {
                        input.extend(pointer.take().map(Action::Pointer));
                        input.push(action);
                    }
                    continue;
                }
                Event::Key(k) => k,
            };
            // A message box's keys while one shows (E24 M4 T1a: Escape its Cancel, not quit);
            // since E24 M6 T6a a Shipyard's boat dialog's (Enter its Build, Escape its Cancel);
            // since E24 M6 T6b's side check Town Portal's town list's and a cast's target
            // dialog's (`Replay::box_keys`: Escape quit play there before).
            let boxed = replay.box_keys()
                || shown.as_ref().is_some_and(|f| {
                    f.change.drawn.message.is_some() || f.change.drawn.shipyard.is_some()
                });
            let ctrl = held.ctrl.contains(&true);
            let walks = replay.map().walks();
            let Some((repeat, command)) = held.down(&keys, key, Context::typing(boxed, chatting))
            else {
                // (A Control key ends the others' walks as any key does, below, and the viewer's own.)
                if again && !chatting && !ctrl || walks {
                    input.push(Action::Down);
                }
                continue;
            };
            // The viewer's own hero walks (L7's review, R-l7-1): any key stops him. One that types a
            // character into the chat's line is that character's message.
            let types = chatting && typed.peek().is_some_and(|&(at, _)| at == i + 1);
            if walks
                && !types
                && let Some(down) = in_a_walk(key, command)
            {
                input.extend(pointer.take().map(Action::Pointer));
                input.push(down);
                continue;
            }
            // The others' walks shown again before the viewer's turn (E24 M8 T11), or one that leads to
            // what opens on its screen: a key ends them and does nothing more, one held down since
            // before nothing.
            if again && !chatting && !window_s(command) {
                if !repeat {
                    input.extend(pointer.take().map(Action::Pointer));
                    input.push(Action::Down);
                }
                continue;
            }
            // The map's keys, repeats too (a direction key's as a repeat: MCL-Q25); the window's
            // own once a press.
            if let Some(action) = command.and_then(Command::action) {
                input.extend(pointer.take().map(Action::Pointer));
                input.push(match action {
                    Action::Step(d) if repeat => Action::Repeat(d),
                    action => action,
                });
                continue;
            }
            match command {
                _ if repeat => {}
                // In play the original's question, asked below.
                Some(Command::Window(Own::Quit))
                    if session.is_some() && (options.by_hand || !unattended) =>
                {
                    parts = true;
                }
                // Meant for the walks that ended by themselves right before it (E24 M8 T11), the
                // viewer's own too (L7's review).
                Some(Command::Window(Own::Quit))
                    if again_at.is_some_and(|t| clock.ms(now) < t.saturating_add(LATE_MS)) => {}
                Some(Command::Window(Own::Quit)) => break 'run,
                // Unattended, the window's other keys do nothing; in play those that run the
                // view's clock apart from the session's ([`clock_key`]).
                _ if unattended => {}
                Some(command) if session.is_some() && clock_key(command) => {}
                Some(Command::Window(Own::Pause)) => {
                    clock.toggle(now);
                    if let Some((_, player)) = &mut *audio {
                        player.pause(clock.paused());
                    }
                }
                Some(Command::Window(Own::Music)) => {
                    if let Some((_, player)) = &mut *audio {
                        player.toggle_music();
                    }
                }
                Some(Command::Window(Own::Effects)) => {
                    if let Some((_, player)) = &mut *audio {
                        player.toggle_effects();
                    }
                }
                Some(Command::Window(Own::Frame)) if clock.paused() => {
                    if let Some(f) = &next {
                        clock.seek(now, f.change.t);
                    }
                }
                Some(Command::Window(Own::Restart)) => {
                    replay = new_replay(&start)?;
                    handed = (0, 0);
                    said = 0;
                    if let Some((_, player)) = &mut *audio {
                        player.reset();
                    }
                    clock.seek(now, 0);
                    look.live = live_after.is_none();
                    (shown, renew) = (None, true);
                    log.clear();
                    pending.clear();
                    hold = None;
                    input.clear();
                    // A situation is live again at once: the mouse's point given anew (M2 T6a, the
                    // reviewer's R2-10).
                    pointer = if look.live { mouse } else { None };
                }
                Some(Command::Window(Own::Cursor)) => {
                    look.hardware = !look.hardware;
                    renew = true;
                    // Told (E24 M5 T12c: a view that ended drawn with no line said why).
                    lines.push(format!(
                        "{} ms: the cursor's kind (its key): {}",
                        clock.ms(now),
                        if look.hardware { "hardware" } else { "drawn" }
                    ));
                }
                Some(Command::Window(Own::Fullscreen)) => {
                    let on = !win.fullscreen();
                    win.set_fullscreen(on);
                }
                Some(Command::Window(Own::Vsync)) => {
                    let on = !win.vsync();
                    win.set_vsync(on);
                }
                // A record's playback (E24 M4 T4c, *provisional*): the clock 1 to 8 times as
                // fast, on to the next input's millisecond.
                Some(Command::Playback(Playback::Faster)) => {
                    clock.set_rate(now, (clock.rate() * 2).min(8));
                }
                Some(Command::Playback(Playback::Slower)) => {
                    clock.set_rate(now, clock.rate() / 2);
                }
                Some(Command::Playback(Playback::Next)) => {
                    let at = clock.ms(now);
                    if let Some(&t) = actions.range(at.saturating_add(1)..).next().map(|(t, _)| t) {
                        clock.seek(now, t);
                    }
                }
                // A frame on while running: nothing; the spell book's keys are its own context's
                // (play's book, E24 M6 T5c2).
                Some(
                    Command::Scroll(_)
                    | Command::Hero(_)
                    | Command::Panel(_)
                    | Command::Visit
                    | Command::World
                    | Command::Save
                    | Command::Shortcut(_)
                    | Command::NextTown
                    | Command::Open
                    | Command::Message(_)
                    | Command::Offer(_)
                    | Command::Book(_)
                    | Command::Chat(_)
                    | Command::Window(Own::Frame),
                )
                | None => {}
            }
        }
        // The original scrolls at the edges only while it is the active application (`app_active`
        // 0x6783D0, WM_ACTIVATEAPP; design §3.4): at the focus's loss the pointer is given off the
        // frame, the moves without it dropped, with it again the mouse's point (M2 T6a, the
        // reviewer's R2-7). The sound follows it (E24 M3 T6b3, design §4.15): held and faded out
        // without it. Each change of the batch in order, a loss and a regain both (E24 M3 T7's
        // review, F4-8).
        let mut regained = false;
        if let Some(told) = &mut cover_heard {
            let lengths = waited_for.map(|name| waited(audio.as_ref(), Some(name), options.sounds));
            if lengths != *told {
                let ms = clock.ms(win.ticks_ns());
                hosted(&mut start).covers.push((ms, lengths[0]));
                hosted(&mut start).leaps.push((ms, lengths[1]));
                replay.cover_heard(ms, lengths[0]);
                replay.leap_heard(ms, lengths[1]);
                *told = lengths;
            }
        }
        for &has_focus in win.focus_changes() {
            if has_focus == focused {
                continue;
            }
            if has_focus {
                regained = true;
            } else {
                input.push(Action::Pointer(OFF));
            }
            // A cast's wait ends with its spell's sound, which the focus's loss stops (E24 M6 T9).
            let ms = clock.ms(win.ticks_ns());
            hosted(&mut start).focus.push((ms, has_focus));
            replay.focus(ms, has_focus);
            if let Some((library, player)) = &mut *audio {
                player.focus(library, has_focus, &mut *lines);
                lines.push(format!(
                    "{} the focus: the sound {}",
                    if has_focus { "regained" } else { "lost" },
                    if has_focus { "resumed" } else { "held" }
                ));
            }
            focused = has_focus;
        }
        input.extend(typed.map(|(_, c)| Action::Text(c)));
        if !focused {
            pointer = None;
        } else if regained {
            pointer = pointer.or(mouse);
        }
        // After a battle (E24 M4 T6, R5-5): the mouse where the battle left it, off the frame
        // without the focus (the battle took the moves and the focus's changes).
        if std::mem::take(&mut mouse_again) {
            pointer = Some(if focused { mouse.unwrap_or(OFF) } else { OFF });
        }
        input.extend(pointer.map(Action::Pointer));
        let ms = clock.ms(win.ticks_ns());
        // The quit question asked ([`parting`]), after the change shown as an input.
        if parts {
            let t = ms.max(after(shown.as_ref(), &replay));
            let view = (&mut painter, &mut replay, &mut start);
            if parting.ask(view, t)? {
                lines.push(format!("{t} ms: Escape: the quit question"));
                renew = true;
            }
        }
        // The player's input, after the change shown.
        if look.live && !input.is_empty() {
            let t = ms.max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            given_at.insert(t);
            for action in input {
                given[match action {
                    Action::Scroll(_) => 0,
                    Action::Step(_) | Action::Repeat(_) => 1,
                    Action::Pointer(_) => 2,
                    Action::Click(_)
                    | Action::Press(_)
                    | Action::PathPress(_)
                    | Action::Release(_)
                    | Action::RightPress
                    | Action::RightRelease => 3,
                    Action::Key(_)
                    | Action::KeyUp(_)
                    | Action::BoxKey(_)
                    | Action::BoxKeyUp(_)
                    | Action::Offer(_)
                    | Action::Down
                    | Action::BattleClosed
                    | Action::Visit
                    | Action::World
                    | Action::Save
                    | Action::Shortcut(_)
                    | Action::NextTown
                    | Action::Up
                    | Action::Choose(_)
                    | Action::Walk(_)
                    | Action::Tab
                    | Action::Text(_)
                    | Action::Caret(_)
                    | Action::Whisper(_) => 4,
                }] += 1;
                replay.give(t, action);
            }
            renew = true;
        }
        // The start's bonus's combination answered (E24 M6, design-m6 §6.70): a yes assembled at
        // once, or once the game holds nothing open; the loop run again gives the same answers.
        if let Some(s) = session.as_deref_mut() {
            while let Some(&(t, yes)) = replay.start_answers().get(start_answers) {
                start_answers += 1;
                let Some(asked) = s.start_answered() else {
                    continue;
                };
                let answer = if yes { "yes" } else { "no" };
                let whole = asked.whole;
                lines.push(format!(
                    "{t} ms: the start's combination {whole} answered {answer}"
                ));
                if yes {
                    gains.start(asked.hero, whole);
                    gains.assemble(s, (host_ms(win), &mut *lines))?;
                    // The hero's status with the combination, whatever its start shows next.
                    if let Some(equipped) = equipped(s, asked.hero) {
                        let at = clock.ms(win.ticks_ns()).max(t);
                        hosted(&mut start).equipped.push((at, equipped));
                        replay.equipped(at, equipped);
                        renew = true;
                    }
                }
            }
        }
        // The chat (E24 M8 T5b2c4b, design-m8 §8.30): the lines typed since sent (over a server;
        // the loop run again gives them again: those past the ones sent), the lines from outside
        // given to the loop at the clock; a failure a line of the report.
        if let Some(s) = session.as_deref_mut() {
            let typed = replay.typed();
            for (_, line) in typed.iter().skip(said) {
                if let Err(why) = s.say(line) {
                    lines.push(format!("{ms} the chat's line not sent: {why}"));
                }
            }
            said = said.max(typed.len());
            for line in s.heard() {
                // Another player's told in the report (E24 M8 T9, R5-7: the runner's).
                if let Said::Player(said) = &line {
                    let how = if said.whisper { "whispered" } else { "said" };
                    lines.push(format!(
                        "{ms} ms: colour {} {how}: {}",
                        said.from, said.text
                    ));
                }
                replay.hear(ms.max(1), &line);
                // Kept for the headless check, as the host's other facts (E24 M8 T5c1).
                start.chat.heard.push((ms.max(1), line));
                renew = true;
            }
        }
        // The sound's cues up to the clock, then the streams kept going.
        if let Some((library, player)) = &mut *audio {
            let mut cues = std::mem::take(&mut first_cues);
            // Not past a walk's step's end whose next is asked: what it brings sounds there (L7).
            let upto = strides.known(&mut replay, ms)?;
            cues.extend(replay.take_cues(upto).map_err(unplayable)?);
            for (t, cue) in cues {
                player.cue(library, t, &cue, &mut *lines);
                if options.cues.is_some() {
                    cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                }
            }
            player.service(library, &mut *lines);
            // Told in the report too (E24 M8, design-m8 §8.53: a hand test's log says what played).
            if player.playing() != heard.as_deref() {
                heard = player.playing().map(str::to_owned);
                let track = heard.as_deref().unwrap_or("-");
                lines.push(format!("{ms} ms: the music {track}"));
                if options.cues.is_some() {
                    cue_lines.push(format!("{ms} heard {track}"));
                }
            }
        }
        // A hardware cursor SDL could not remake (a new scale) is drawn instead.
        if look.hardware() && hw.is_some_and(|(_, on)| on) && !win.hardware_cursor() {
            lines.push("hardware cursor lost; drawn instead".to_owned());
            look.hardware = false;
            renew = true;
        }
        // A prisoner freed noted for its walks (E24 L1).
        if let Some(seen) = (start.took.freed.iter().flat_map(|(_, a)| &a.came)).nth(freed)
            && let Some(s) = session.as_deref()
            && note_freed(&mut ids, &replay.heroes(), seen, || s.closing_view())
        {
            freed += 1;
        }
        // What the bar shows at rest after each treasury told, for the report (E24 L1).
        let map = replay.map();
        let rest = map.idle() && replay.asked_at().is_none();
        let bar = purse.rest(rest, replay.ran(), map.drawn().kingdom.resources);
        lines.extend(bar.map(|said| format!("{} ms: {said}", replay.ran())));
        // The treasury as the last reply left it (E24 L1): what the visits' ends show on the bar.
        if let Some(s) = session.as_deref_mut()
            && let Some((at, have)) = purse.follow(s.treasury(), clock.ms(win.ticks_ns()))
        {
            hosted(&mut start).treasury.push((at, have));
            replay.treasury(at, have);
            renew = true;
        }
        // Whether the quest log lists a quest as the last reply left it (E24 L9): the button's state.
        if let Some(s) = session.as_deref_mut()
            && let Some((at, lit)) = lights.follow(s.log_lit(), clock.ms(win.ticks_ns()))
        {
            hosted(&mut start).log_lit.push((at, lit));
            replay.log_lit(at, lit);
            renew = true;
        }
        renew |= looked.again(
            clock.ms(win.ticks_ns()),
            next.is_none() && pending.is_empty(),
        );
        if std::mem::take(&mut renew) {
            // The cursor as the look has it, the frame shown again if it changes, the next made
            // again.
            let current = shown.as_ref().map(|f| f.change.cursor);
            if !hardware(
                &mut *win,
                &mut painter,
                &mut hw,
                current.filter(|_| look.hardware()),
            )? {
                lines.push("hardware cursor: SDL could not make it; drawn instead".to_owned());
                look.hardware = false;
            }
            if let Some(f) = shown.take() {
                let again = if f.shows(&f.change, look) {
                    f
                } else {
                    let again =
                        Frame::of(&mut painter, f.change.clone(), look, (&*win, &mut maker))?;
                    maker.recycle(Some(f));
                    if let Some(back) = texture.show(&mut *win, &painter, &again, read)? {
                        compare(&back, &again, look.frame, &mut report);
                    }
                    again
                };
                shown = Some(again);
            }
            let change = match &shown {
                // The held draws still to show keep the next frame (E24 M4 T1b2).
                Some(_) if !pending.is_empty() => Ok(next.as_ref().map(|f| f.change.clone())),
                Some(f) => {
                    let now = clock.ms(win.ticks_ns());
                    replay.after(f.change.t, looked.past(f.change.t, now, near))
                }
                None => replay.at(0).map(Some),
            }
            .map_err(unplayable)?;
            next = match (next.take(), change) {
                (Some(n), Some(c)) if n.change == c && n.shows(&c, look) => Some(n),
                (old, c) => {
                    // A held draw made again keeps its place (E24 M4 T1b2).
                    let held = old.as_ref().and_then(|f| f.held);
                    maker.recycle(old);
                    let mut made = c
                        .map(|c| Frame::of(&mut painter, c, look, (&*win, &mut maker)))
                        .transpose()?;
                    if let Some(f) = &mut made {
                        f.held = held;
                    }
                    made
                }
            };
            if let Some(t) = returned.take() {
                clock.seek(win.ticks_ns(), t);
            }
        }
        purse.asks(replay.asked_at());
        lights.asks(replay.asked_at());
        // End Turn's change asked for the turns after it (E24 M5 T3b): the session plays the End
        // Turn; the viewer's next turn its next day in this view (its turns' starts from its
        // record, the change made again from before it), another's the view left; so is a turn
        // whose time ran out, the viewer's next too (E24 M5 T8, F1, R1-1: one expiry a view).
        // Not before the clock reaches it (E24 M5 T5 part five: the expiry's box closing itself
        // 15 s on, which the loop ran ahead to).
        // Over a server (E24 M8 T5a) the End Turn played waits while another player's turn runs:
        // the view stays, the host asked at each pass (`Session::waited`); since E24 M8 T5b1 the
        // turns told so far grafted on at once (the next player's start came with the End Turn's
        // events), then whatever the host tells since as it comes, the viewer's next turn too.
        if let Some(s) = session.as_deref_mut()
            && let Some(t) = replay.turns_asked()
            && t <= clock.ms(win.ticks_ns())
            && ended_turn.is_none()
            && !waits
        {
            let ended = s.end_turn(host_ms(win))?;
            let view = (&mut painter, &mut replay, &mut start);
            let warned = leaving::warned(s, view, t, &mut ending, &mut *lines)?;
            renew |= warned;
            if warned && ended == Ended::Left {
                // Asked again at the warning's close (E24 M8 T8b).
            } else if ended == Ended::Waits {
                lines.push(format!(
                    "{t} ms: End Turn, another player's turn runs: the view waits"
                ));
                waits = true;
                ended_turn = Some(Ended::Grew);
            } else {
                ended_turn = Some(ended);
            }
        }
        // A message the session kept while a box the viewer opened shows on another player's turn
        // (E24 M8 T5b2c3c, design-m8 §8.28; MCL-Q104 (b)): the box closed there with its cancel,
        // kept for the headless check as the host's other facts; the message then played as the
        // host tells it below (the others' walks first, step by step). Asked only while a box
        // shows that no kept message closed yet: a battle's message stays kept until it is played.
        // Since E24 M8 T9 (R4-5) also while the others' walks before the viewer's own turn, which
        // came already, still play. The expiry's box stands its 15 s whatever comes (MCL-Q167).
        let last_kept = start.host.as_ref().and_then(|h| h.kept.last().copied());
        // Never a box the host told (E24 M8 T8b: an elimination's, the end's; a hidden battle's).
        let boxed = !replay.box_told()
            && shown.as_ref().is_some_and(|f| {
                f.change.drawn.message.is_some() && last_kept.is_none_or(|k| k <= f.change.t)
            });
        let walks_play = (shown.as_ref()).is_some_and(|f| f.change.drawn.waiting);
        let kept = match session.as_deref_mut() {
            Some(s) if boxed && ended_turn.is_none() && waits => s.kept(host_ms(win))?,
            Some(_) if boxed && ended_turn.is_none() && walks_play => Some(KeptMessage::Turn),
            _ => None,
        };
        if let Some(kept) = kept {
            let t = clock
                .ms(win.ticks_ns())
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            lines.push(format!("{t} ms: {}: the box closes", kept.told()));
            hosted(&mut start).kept.push(t);
            replay.keep(t);
            renew = true;
        }
        // Waiting through the others' turns (E24 M8 T5b1): the host asked at each pass, what it
        // told since grafted on; the viewer's next turn the last of it.
        // (Nothing of the battle its view opened on is grafted on: `unseen`.)
        let closings = start.host.as_ref().map_or(0, |h| h.closed.len());
        let covered = core::mem::replace(&mut closed, closings) != closings;
        if waits
            && ended_turn.is_none()
            && unseen.is_none()
            && let Some(s) = session.as_deref_mut()
        {
            match s.waited(host_ms(win))? {
                Ended::Waits => {}
                // Another human's turn (E24 L2): the computers' turns told before it shown whole,
                // then the view is left as at an End Turn that passes on.
                Ended::Passed => {
                    let t = clock.ms(win.ticks_ns());
                    if !core::mem::replace(&mut passing, true) {
                        lines.push(format!("{t} ms: another human's turn came"));
                        ended_turn = Some(Ended::Grew);
                    } else if replay.settled(t).map_err(unplayable)? {
                        ended_turn = Some(Ended::Left);
                    }
                }
                Ended::Again => {
                    let t = clock.ms(win.ticks_ns());
                    lines.push(format!("{t} ms: the viewer's next turn came"));
                    waits = false;
                    ended_turn = Some(Ended::Grew);
                }
                Ended::Grew => grafts.told(),
                ended => ended_turn = Some(ended),
            }
            if ended_turn.is_none() && grafts.due(host_ms(win)) {
                ended_turn = Some(Ended::Grew);
            }
        }
        polls |= waits;
        // Those answered yes in a computer's turn, as the viewer's own begins (E24 L2, R-l2-6): in
        // this view, or in the next one of a hot seat's human attacked in another's.
        if !waits && let Some(s) = session.as_deref_mut() {
            let t = clock
                .ms(win.ticks_ns())
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            let view = (&mut start, &mut replay);
            renew |= spoiled(s, &mut gains, view, (t, host_ms(win)), &mut *lines)?;
        }
        if let Some(s) = session.as_deref_mut()
            && let Some(ended) = ended_turn.take()
        {
            let t = replay
                .turns_asked()
                .unwrap_or_else(|| clock.ms(win.ticks_ns()));
            // Refused by the engine (E24 M5 T8, F3, R3-1): a line in play's report, the view
            // goes on as it was, the End Turn asked no more.
            if let Ended::Refused(why) = ended {
                lines.push(format!("{t} ms: End Turn refused: {why}"));
                hosted(&mut start).ends.push(t);
                replay.refuse_turns(t);
                renew = true;
                continue;
            }
            // Over (E24 M8 T8b): the End Turn asked no more, the view goes on to its end.
            if ended == Ended::Over {
                lines.push(format!("{t} ms: End Turn, the game is over for the viewer"));
                hosted(&mut start).ends.push(t);
                replay.refuse_turns(t);
                renew = true;
                continue;
            }
            if ended == Ended::Left {
                // The chat as the view leaves it (E24 M5 T5 part five, MCL-Q70).
                s.keep_chat(replay.chat(), clock.ms(win.ticks_ns()), host_ms(win));
                s.leave();
                let why = if expired {
                    "its time ran out"
                } else {
                    "the turn passed on"
                };
                lines.push(format!("{t} ms: End Turn, {why}"));
                break 'run;
            }
            // The map's clock stands while what was told is laid out (E24 M8, the second look,
            // design-m8 §8.54): the work, longer with every turn of the record, else falls into what
            // the map shows, and a beaten hero's dissolve (520 ms) was over before a frame of it was.
            let standing = clock.ms(win.ticks_ns());
            let label = format!("play: colour {}'s view", s.colour());
            let (record, live) = s.record()?;
            // The battles the viewer defends laid on their attackers' walks (E24 M8 T6b1; E24 L2 in a
            // game on this machine too).
            let online = s.online() || ended == Ended::Grew;
            painter.start_asks(s.start_asks().map(|asked| asked.whole));
            let mut turns = paint::live_turns(
                &mut painter,
                (record, s.rules(), live),
                (&ids, online),
                label,
            )?;
            // The starts' boxes a level-up may follow (E24 L11), before the turns that open them.
            let known = &mut hosted(&mut start).learning;
            let mut laid = painter.learning();
            laid.retain(|message| !known.contains(message));
            known.extend_from_slice(&laid);
            replay.learning(&laid);
            learnt = painter.loose().len();
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            let laying = clock.ms(win.ticks_ns()).saturating_sub(standing);
            grafts.laid(host_ms(win), laying);
            clock.seek(win.ticks_ns(), standing);
            // The record's turns known (a hot seat's opening or replay's cover made covered is
            // none of them).
            let known = start
                .turns
                .iter()
                .filter(|n| !n.cover.as_ref().is_some_and(|c| c.opening || c.replay))
                .count();
            // Over a server (E24 M8 T5b1): the turns told since grafted on at the clock's
            // millisecond, another player's open one grown.
            if ended == Ended::Grew {
                if let Some(seated) = s.seated() {
                    // The open turn's own place too: the record no longer lists one that closed unseen.
                    let open = start.turns.last().is_some_and(|n| n.open);
                    let from = known.saturating_sub(vanished + usize::from(open));
                    let seated = (seated, paint::covered_first(&start.turns));
                    paint::seat_turns(&mut turns, from, seated);
                }
                if !s.online() {
                    attacks_told(&mut painter, &mut turns, s)?;
                }
                let g = clock
                    .ms(win.ticks_ns())
                    .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
                let added = grafted(&mut start, &turns, (known, &mut vanished))
                    .map_err(|why| format!("{g} ms: {why}"))?;
                lines.extend(told_since(&added, g));
                // A battle the viewer defends (E24 M8 T6b1, design-m8 §8.36): told with its
                // attacker's walk, its first frame loaded for the switch that fades it in at the
                // walk's end; one told while another waits for its own (E24 M8 T8a), once that one
                // returned.
                let free = loading.is_none() && ahead.is_none();
                let defended = unloaded(&start, &defends).filter(|_| free);
                if let (Some(n), Some(list)) = (defended, &live_battles) {
                    lines.push(format!(
                        "{g} ms: a battle against the viewer told (the record's events {n})"
                    ));
                    defends.push(n);
                    load_began = Some(report.late_us.len());
                    loading = first_live(s, (list, audio.as_mut()), n);
                }
                match (replay.turns_asked(), added.is_empty()) {
                    (_, true) => {}
                    (Some(t), false) => replay.add_turns(t, &added),
                    // Kept for the headless check (E24 M8 T5c's check, design-m8 §8.33): its
                    // start holds the turns grown, closed where they closed; their grafts hold
                    // them until they came, as here. What was told under a screen of the host's is
                    // laid at once (design-m8 §8.69).
                    (None, false) => {
                        if covered {
                            hosted(&mut start).overtaken = replay.overtake(g);
                        }
                        replay.grow_turns(g, &added);
                        hosted(&mut start).grafts = replay.grafts().clone();
                    }
                }
                // The viewer's first own turn in a view that began in another's (E24 L8b).
                if !waits && let Some(kept) = others_play::before(&assets, &*s, &mut start)? {
                    others = Some(kept);
                    replay.host_replays(start.turns.len());
                }
                renew = true;
                continue;
            }
            let mut added = turns.get(known..).unwrap_or_default().to_vec();
            if added.is_empty() {
                return Err(format!(
                    "{t} ms: End Turn: the session told no turn's start after it"
                ));
            }
            // A hot seat down to one human (E24 M5 T5, MCL-Q73: the original's, its begun
            // humans): its next turn covered too, a computer's before it told.
            if s.seated().is_some() {
                paint::cover_turns(&mut added);
            }
            let why = if expired { ", its time ran out" } else { "" };
            lines.push(format!(
                "{t} ms: End Turn{why}, the viewer's next turn in place"
            ));
            start.turns.extend_from_slice(&added);
            replay.add_turns(t, &added);
            renew = true;
            continue;
        }
        // What the record told of the map in the viewer's own turn that no walk, answer or cast
        // shows (E24 M8 T9, R3-1, design-m8 §8.51): the tiles of a town taken in a battle, of a
        // Lookout Tower, a beaten player's flags; the map's once it waits.
        if core::mem::take(&mut town_revealed)
            && let Some(s) = session.as_deref_mut()
        {
            let label = format!("play: colour {}'s view", s.colour());
            let (record, live) = s.record()?;
            paint::live_told(&mut painter, (record, s.rules(), live), label)?;
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
        }
        if painter.loose().len() > learnt {
            let t = clock
                .ms(win.ticks_ns())
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            let mut told = timeline::Sighted::default();
            for facts in &painter.loose()[learnt..] {
                told.add(facts.clone());
            }
            learnt = painter.loose().len();
            hosted(&mut start).learnt.push((t, told.clone()));
            replay.learn(t, &told);
            renew = true;
        }
        // What the game holds open that no box of the view asked, once the map stands idle (E24 M7's
        // review, item 3, the user 2026-12-23: a player's choice is always his; design-m7 §7.106):
        // its box over the map, never the engine's default. A town screen asked first (a hero's
        // entry's level-up is shown over it).
        if let Some(s) = session.as_deref_mut()
            && defending.is_none()
            && unseen.is_none()
            && replay.town_asked().is_none()
            && opened::holds(&*s, waits)
        {
            let t = clock
                .ms(win.ticks_ns())
                .max(shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1));
            if replay.settled(t).map_err(unplayable)? {
                let view = (&mut start, &mut replay, &ids[..]);
                let over = opened::over(&*s, &mut painter, view, &mut opened, (t, waits))?;
                if let Some((line, hero)) = over {
                    lines.push(line);
                    (visitor, fighter) = (hero.or(visitor), hero.or(fighter));
                    renew = true;
                    continue;
                }
            }
        }
        // The host's dialog asked (E27 M5 T1b, decision 79): the System Options button's or its
        // hotkey's command at the clock's millisecond. Hosted over the running map until it
        // closes (`crate::dialogs::host`), Save's screen after the system options' Save (E27
        // design §4.3); a dialog that does not open told and the map going on. Then the
        // timeline told it closed, the mouse's point given again, the frame whole; an end ends
        // play.
        // Hosted the same way, asked by no button: an ally's hero that met the viewer's on another
        // player's turn in a network game (E24 M6 T9, design-m6 §6.61: message 1064 at the map's
        // listener), once the map stands idle, what still shows of the walks before it over (E24 M8,
        // design-m8 §8.69, [`met`]).
        let host_t = clock.ms(win.ticks_ns());
        let asked = replay.dialog_asked().filter(|&t| t <= host_t);
        let traded_at =
            (shown.as_ref()).map_or(host_t, |f| f.change.t.saturating_add(1).max(host_t));
        let due = session.as_deref().is_some_and(|s| s.trade_due().is_some());
        if !due {
            met = None;
        }
        let told = !due
            || session
                .as_deref()
                .is_some_and(|s| met::told(s, met.as_ref()));
        let idle =
            due && asked.is_none() && (!told || replay.settled(host_t).map_err(unplayable)?);
        let mut view_before = None;
        if let Some(s) = session.as_deref_mut().filter(|_| idle) {
            let view = (&mut painter, &mut replay, &mut start);
            let at = (traded_at, mouse.unwrap_or(OFF), picks);
            match met::pass(s, view, at, &mut met, &mut *lines) {
                met::Pass::None => {}
                met::Pass::Said => {
                    // (No screen of the host's closed by it.)
                    closed = start.host.as_ref().map_or(0, |h| h.closed.len());
                    renew = true;
                    continue;
                }
                met::Pass::Opens(before) => {
                    replay.open_dialog(traded_at);
                    view_before = Some(before);
                }
            }
        }
        let trade = view_before.is_some();
        if let Some(s) = session.as_deref_mut()
            && let Some(t) = asked.or_else(|| trade.then_some(traded_at))
        {
            // The key S asks for Save's screen at once (`adventure_key_down` 0x4094A3).
            let mut save = !trade && replay.save_asked();
            let saveless = s.saveless();
            let mut chat = None;
            let run = loop {
                let opened = if trade {
                    s.trade_shown(true);
                    match &army_sources {
                        Some((battle_tables, manifest)) => {
                            let fixed = hero_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                catalogue: &tables.texts,
                                manifest,
                                visitors: &[],
                                sod: sod_map(&*s),
                                no_dismiss: true,
                                player: s.colour(),
                                bugs: options.bugs,
                                // Its portrait's hero screen shows, as on another player's turn.
                                waiting: true,
                                keys: &keys,
                            };
                            let library = audio.as_ref().map(|(library, _)| library);
                            let chat = talk::over_the_meeting(
                                &*s,
                                (&tables.texts, &tables.map.clock, library),
                                (&replay.chat(), clock.ms(win.ticks_ns())),
                                host_ms(win),
                            );
                            meeting_play::Hosted::open(&mut *s, fixed, Some(chat))
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        None => Err("no battle's tables".to_owned()),
                    }
                } else if save && let Some(key) = saveless {
                    ending.saveless(key);
                    break None;
                } else if save {
                    s.keep_goals(replay.goals());
                    s.save(host_ms(win))
                } else {
                    s.system_options(host_ms(win))
                };
                let mut dialog = match opened {
                    Ok(dialog) => dialog,
                    Err(why) => {
                        lines.push(format!("{t} ms: the host's dialog did not open: {why}"));
                        break None;
                    }
                };
                // The hardware cursor the dialog's from its first pass (E27 M5 T3a).
                let map = dialogs::Map {
                    painter: &mut painter,
                    replay: &mut replay,
                    clock: &clock,
                    frame: look.frame,
                    hardware: look.hardware().then_some(&mut hw),
                    bugs: options.bugs,
                };
                // The dialog's samples first (E27 M5 T2b2: a press's, as play's own buttons'), the
                // focus's changes followed as the main loop's (MCL-Q91 (b), *provisional*: the
                // sound faded and held without it).
                let mut serve = |replay: &mut Replay,
                                 ms: u32,
                                 first: Vec<sound::Cue>,
                                 focus: &[bool]|
                 -> Result<(), String> {
                    dialogs::follow_focus(focus, &mut focused, |on| {
                        if let Some((library, player)) = &mut *audio {
                            player.focus(library, on, &mut *lines);
                            lines.push(format!(
                                "{} the focus: the sound {}",
                                if on { "regained" } else { "lost" },
                                if on { "resumed" } else { "held" }
                            ));
                        }
                    });
                    let Some((library, player)) = &mut *audio else {
                        return Ok(());
                    };
                    for cue in first {
                        player.cue(library, ms, &cue, &mut *lines);
                    }
                    for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                        player.cue(library, t, &cue, &mut *lines);
                        if options.cues.is_some() {
                            cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                        }
                    }
                    player.service(library, &mut *lines);
                    Ok(())
                };
                let stop = stop_ns.map(|s| started.saturating_add(s));
                let run = dialogs::host(&mut *win, dialog.as_mut(), map, mouse, stop, &mut serve)?;
                // Its close by a message the session kept (E24 M8 T5b2c3c) told.
                let said = dialog.report().into_iter().chain(run.told.clone());
                lines.extend(said.map(|l| format!("{t} ms: {l}")));
                hosted(&mut start).enlisted.extend(run.enlisted.clone());
                chat = dialog.chat_left();
                drop(dialog);
                lines.push(format!(
                    "{t} ms: the host's {} hosted, {} frames shown, {}",
                    match (trade, save) {
                        (true, _) => "meeting",
                        (false, true) => "save",
                        (false, false) => "system options",
                    },
                    run.frames,
                    (run.closed.as_ref())
                        .map_or_else(|| "not closed".to_owned(), |c| format!("closed: {c:?}"))
                ));
                if run.closed == Some(Closed::Save) && !save {
                    if let Some(key) = saveless {
                        ending.saveless(key);
                        break Some(run);
                    }
                    save = true;
                    mouse = run.pointer.or(mouse);
                    continue;
                }
                break Some(run);
            };
            win.set_text_input(false);
            if let Some(r) = &run {
                mouse = r.pointer.or(mouse);
            }
            // The focus as it stands (MCL-Q91 (b)): the host told the sound each change but its
            // last wait's.
            let has_focus = win.focused();
            if has_focus != focused
                && let Some((library, player)) = &mut *audio
            {
                player.focus(library, has_focus, &mut *lines);
            }
            focused = has_focus;
            // The close at the map's millisecond now, the mouse where it is (E27 M5 T2b1,
            // CLT-Q182 (b)): the timeline draws the screen whole there, the arrow at the mouse;
            // a save's box over it (E27 M5 T7, decision 116, B2: Save's GENRLTXT 351, the map
            // still under it), laid out here (one that does not lay out told, none shown).
            let told = match run.as_ref().and_then(|r| r.closed.as_ref()) {
                Some(Closed::Saved(text)) => match painter.plain(text) {
                    Ok(laid) => Some(laid),
                    Err(why) => {
                        lines.push(format!("{t} ms: the save's box: {why}"));
                        None
                    }
                },
                _ => None,
            };
            // What the meeting changed of the viewer's heroes, as after its own (`others_changed`).
            let after = (view_before.as_deref().zip(s.closing_view()))
                .and_then(|(before, view)| met::changed((before, &view), &*s, &painter, picks));
            let closing = run.as_ref().map(|_| Closing {
                at: clock.ms(win.ticks_ns()),
                point: mouse.unwrap_or(OFF),
                told,
                select: None,
                after,
                music: None,
            });
            let host = hosted(&mut start);
            host.closed.push(t);
            host.closes.extend(closing.clone().map(|c| (t, c)));
            let closed_at = closing.as_ref().map(|c| c.at);
            if let (Some(at), Some(left)) = (closed_at, chat) {
                replay.chat_left(at, &left);
                start.chat.left.push((at, left));
            }
            replay.close_dialog(t, closing);
            let settings = s.settings();
            let end_of = match run.as_ref().and_then(|r| r.closed.clone()) {
                Some(closed) => s.dialog_closed(closed)?,
                None => None,
            };
            if s.settings() != settings {
                lines.push(format!(
                    "{t} ms: the host's settings changed: {:?}",
                    s.settings()
                ));
            }
            // What the map reads of them from the close on (E24 M8 T10, design-m8 §8.60).
            options::closed(
                (&mut start, &mut replay),
                closed_at.unwrap_or(t),
                s.settings(),
            );
            // What the bars set stays, or what a kept message closed goes (E24 M8, design-m8
            // §8.53).
            if let (Some((library, player)), Some(levels)) = (&mut *audio, s.volumes()) {
                player.set_volumes(library, levels, &mut *lines);
            }
            if run.as_ref().is_some_and(|r| r.quit) {
                end = End::Quit;
                break 'run;
            }
            if let Some(e) = end_of {
                // The close's whole redraw shown before play ends (E27 M5 T3b, decision 99,
                // `cross-lane`): the original draws the screen at the dialog's close, then its
                // window manager fades it out (0x602C50 (1, 4, 0), E27 design §5.3), which the
                // host does from the window's last frame (`h3_sdl::Window::shown`).
                if let Some(ms) = closed_at {
                    let change = replay.at(ms).map_err(unplayable)?;
                    let screen = (&mut texture, &mut maker);
                    last_frame(
                        &mut *win,
                        &mut painter,
                        change,
                        (&mut look, &mut hw),
                        screen,
                    )?;
                }
                // A restart's setup is the whole map's: named, not printed (E27 M5 T3b).
                let named = match &e {
                    End::Restart(_) => "Restart".to_owned(),
                    other => format!("{other:?}"),
                };
                lines.push(format!("{t} ms: the host's dialog ends play: {named}"));
                end = e;
                break 'run;
            }
            mouse_again = true;
            maker.recycle(next.take());
            texture.held = None;
            hw = None;
            (renew, after_battle) = (true, true);
            continue 'run;
        }
        // An ally's town clicked (E24 M8 T10, design-m8 §8.57): what the session's view tells of it.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.ally_asked()
        {
            let creatures = Creatures::new(s.rules());
            let view = s.view();
            let town = view.and_then(|view| {
                h3_map_view::engine::town_at(&view, asked.1, painter.art(), picks, &creatures)
            });
            lines.push(format!(
                "{} ms: an ally's town clicked, {}",
                asked.0,
                if town.is_some() {
                    "selected"
                } else {
                    "not in the view"
                }
            ));
            hosted(&mut start).allies.push((asked, town.clone()));
            replay.add_ally(asked, town.as_ref());
            renew = true;
            continue;
        }
        // The host's questions answered in the order of their milliseconds (E24 M5 T8, R2-5): a
        // run to the clock may ask several, each of the state before the first.
        // The town screen asked (E24 M7 T3a, design §7.20; `MCL-STUB-7` narrowed): the selected
        // town's slot or a town of the viewer's clicked on the map. Its `Open` through the session
        // (`TownCommand::Open`: the visit's buildings, the learning), then the screen hosted over
        // the map, still under it (`crate::town_play`, `crate::dialogs::host`), its facts the
        // engine's view's; then told closed (the map drawn whole there, the visitor chosen, the
        // town's track playing on: E24 M7 T8b) and the map faded in.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.town_asked()
            && asked.at <= clock.ms(win.ticks_ns())
            && let (Some(town_tables), Some((battle_tables, manifest))) =
                (&town_tables, &army_sources)
        {
            let t = asked.at;
            let colour = s.colour();
            let sources = town_play::Sources {
                layout: &layout,
                tables: &tables.map,
                texts: &tables.texts,
                town: town_tables,
                battle: battle_tables,
                map: painter.art(),
                rules: s.rules(),
                picks,
                bugs: options.bugs,
                screens: &[],
            };
            // The town of a list's slot by its entrance (E24 M8 T9, R4-6): the session's view is
            // ahead of the one shown on another player's turn. None opens once the viewer's own
            // turn came while the others' walks before it still play (R4-5): it would close at once.
            let came = asked.waiting && !waits;
            let opened = (s.view())
                .filter(|_| !came)
                .and_then(|v| town_play::asked_town(&v, &asked, &sources));
            let asked = TownAsked {
                opened: opened.unwrap_or(asked.opened),
                ..asked
            };
            let town = s
                .view()
                .filter(|_| opened.is_some())
                .and_then(|view| town_play::opened_town(&view, asked.opened, &sources));
            // An ally's town, from anywhere: its buildings are in the view of its owner's whole
            // team (TWN-VEW-004; MCL-Q195, design-m8 §8.57). No `Open` either (the owner's alone),
            // so no visit's boxes.
            let ally = replay.ally_selected();
            // A hero's entry sends no `Open` (E24 M7 T3a2): its walk's visit ran the buildings and
            // the learning; its walk's events are the visit's boxes', as an `Open`'s are. Nor does
            // a screen on another player's turn (E24 M8 T5b2c3b: a server refuses a command off
            // its player's turn; *provisional*, the original's opening there not read for a
            // visit): no visit's boxes then.
            let opened = match (town, asked.opened) {
                (Some(_), TownOpened::Entered(_)) => s.view().ok_or_else(|| "no view".to_owned()),
                (Some(_), _) if asked.waiting || ally => {
                    s.view().ok_or_else(|| "no view".to_owned())
                }
                (Some(town), _) => {
                    let command = TownCommand::Open { town };
                    match s.town(host_ms(win), command)? {
                        Some(why) => Err(format!("its opening refused: {why}")),
                        None => s.view().ok_or_else(|| "no view".to_owned()),
                    }
                }
                (None, _) if came => Err(KeptMessage::Turn.told().to_owned()),
                (None, _) if ally => Err("the ally's town is the team's no more".to_owned()),
                (None, _) => Err("no town of the viewer's opened".to_owned()),
            };
            let events = if asked.waiting || ally {
                Vec::new()
            } else {
                s.last_events()
            };
            // The town screen's facts of the town opened (E24 M7's T90 read-in, design-m7 §7.56;
            // `GameQuery::TownScreen`, a query, so on another player's turn too): a hot seat's at
            // once, given at the load; a server's not come yet asked again by the screen
            // (`town_play::Hosted::poll_screen`).
            let mut screens = Vec::new();
            if let Some(town) = town {
                match s.town_screen(town) {
                    Ok(Some(Some(answer))) => screens.push((town, answer)),
                    Ok(_) => {}
                    Err(why) => lines.push(format!("{t} ms: the town screen's facts: {why}")),
                }
            }
            let sources = town_play::Sources {
                layout: &layout,
                tables: &tables.map,
                texts: &tables.texts,
                town: town_tables,
                battle: battle_tables,
                map: painter.art(),
                rules: s.rules(),
                picks,
                bugs: options.bugs,
                screens: &screens,
            };
            // The view at the opening, for what the screen's moves change on the map at its
            // close (E24 M7 T3b2b, design-m7 §7.24). None on another player's turn (E24 M8
            // T5b2c3b): its changes disabled, the view's lists and status window the turn's.
            let before = opened.as_ref().ok().cloned().filter(|_| !asked.waiting);
            let facts =
                opened.and_then(|view| town_play::Facts::of(&view, asked.opened, &sources, colour));
            let outlines = s.settings().is_none_or(|g| g.town_outlines);
            let hosting = facts.and_then(|facts| {
                let mut kit = Kit::new(
                    town_tables.clone(),
                    (&layout, &tables.map, &tables.texts),
                    &archives,
                )?;
                // The hall's art of each faction of the list (E24 M7 T4d1).
                let halls = town_play::Halls::of(&facts, s.rules(), &mut kit)?;
                Ok((facts, kit, halls))
            });
            // From the Kingdom Overview over the black its close left (E24 L10); no screen opened, the
            // map faded in below as at the overview's own close.
            let black = std::mem::take(&mut town_from_black);
            let mut unopened = false;
            match hosting {
                Ok((facts, kit, halls)) => {
                    // E24 M7 T3b: the facts after each move kept beside the opening's, the map's
                    // art lent to them while the painter draws the map under the screen.
                    let chain = town_play::Chain::new(facts);
                    let art = painter.art().clone();
                    // The town's Tavern's clip (E24 M7 T6e2), as a map Tavern's.
                    let videos = crate::tavern::archives_of(&options.install);
                    let fixed = town_play::Fixed {
                        layout: &layout,
                        tables: &tables.map,
                        texts: &tables.texts,
                        town: town_tables,
                        battle: battle_tables,
                        map: &art,
                        manifest,
                        picks,
                        bugs: options.bugs,
                        colour,
                        halls: &halls,
                        waiting: asked.waiting,
                        keys: &keys,
                        videos: &videos,
                        build: waited(audio.as_ref(), Some(BUILD_SAMPLE), options.sounds),
                    };
                    let opened = town_play::Hosted::open(
                        &chain,
                        kit,
                        (&mut *s, fixed),
                        (host_ms(win), mouse.unwrap_or(OFF)),
                        (outlines, options.bugs),
                        &events,
                    );
                    let opened = opened.map(|dialog| match black {
                        true => dialog.over_black(),
                        false => dialog,
                    });
                    match opened {
                        Ok(mut dialog) => {
                            let map = dialogs::Map {
                                painter: &mut painter,
                                replay: &mut replay,
                                clock: &clock,
                                frame: look.frame,
                                hardware: look.hardware().then_some(&mut hw),
                                bugs: options.bugs,
                            };
                            let mut serve = |replay: &mut Replay,
                                             ms: u32,
                                             first: Vec<sound::Cue>,
                                             focus: &[bool]|
                             -> Result<(), String> {
                                dialogs::follow_focus(focus, &mut focused, |on| {
                                    if let Some((library, player)) = &mut *audio {
                                        player.focus(library, on, &mut *lines);
                                    }
                                });
                                let Some((library, player)) = &mut *audio else {
                                    return Ok(());
                                };
                                for cue in first {
                                    player.cue(library, ms, &cue, &mut *lines);
                                }
                                for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                                    player.cue(library, t, &cue, &mut *lines);
                                }
                                player.service(library, &mut *lines);
                                Ok(())
                            };
                            let stop = stop_ns.map(|s| started.saturating_add(s));
                            let run = dialogs::host(
                                &mut *win,
                                &mut dialog,
                                map,
                                mouse,
                                stop,
                                &mut serve,
                            )?;
                            let said = dialog.report().into_iter().chain(run.told.clone());
                            lines.extend(said.map(|l| format!("{t} ms: {l}")));
                            hosted(&mut start).enlisted.extend(run.enlisted.clone());
                            let visitor = dialog.visitor();
                            let unshown = dialog.sent_alone();
                            let track = dialog.track().map(str::to_owned);
                            let placed = dialog.placed().to_vec();
                            drop(dialog);
                            lines.push(format!(
                                "{t} ms: the town screen hosted, {} frames shown, {}",
                                run.frames,
                                if run.closed.is_some() {
                                    "closed"
                                } else {
                                    "not closed"
                                }
                            ));
                            mouse = run.pointer.or(mouse);
                            if run.quit {
                                end = End::Quit;
                                break 'run;
                            }
                            // No track asked at the close (E24 M7 T8b, the hand test of kit m7a:
                            // the map's track asked here cleared the music's queue, the town's
                            // track silent until the fade in's end, then fading out): the town's
                            // plays on over the map (`town_screen_done`, `manager_run` ask none)
                            // until the map asks for its own (`Closing::music`, the visitor's
                            // selection on another terrain, the walk's end's request).
                            // What the screen's moves changed on the map (E24 M7 T3b2b, design-m7
                            // §7.24): the engine's views at the opening and now, told at every
                            // close (the original's close updates the map whole after any town
                            // screen, `manager_run`'s `adventure_full_update`).
                            // The heroes come out of a garrison, by their ids and tiles: each a new
                            // map hero of the view's after the close (`Loop::see`), for its walks.
                            let came = before
                                .as_ref()
                                .zip(s.closing_view())
                                .map(|(before, view)| come_out(before, &view, &placed));
                            let after = before.as_ref().zip(s.closing_view());
                            let after = after.map(|(before, view)| {
                                let rules = s.rules();
                                let creatures = Creatures::new(rules);
                                let after = h3_map_view::engine::town_after(
                                    (before, &view, &placed),
                                    (painter.art(), &tables.map.towns),
                                    picks,
                                    (rules, &creatures),
                                );
                                Arc::new(TownAfter { unshown, ..after })
                            });
                            if let Some(after) = &after {
                                lines.push(format!(
                                    "{t} ms: the town screen's close: heroes gone {:?}, come {:?}, \
                                     listed {:?}, towns pictured {:?}",
                                    after.gone,
                                    after.came.iter().map(|c| c.id).collect::<Vec<_>>(),
                                    after.heroes.iter().map(|h| h.0).collect::<Vec<_>>(),
                                    after
                                        .pictures
                                        .iter()
                                        .map(|(o, d)| (*o, d.def.as_str()))
                                        .collect::<Vec<_>>()
                                ));
                            }
                            // On another player's turn no hero chosen at the close (E24 M8
                            // T5b2c3b: the selection's status window not asked then).
                            let closing = Closing {
                                at: clock.ms(win.ticks_ns()),
                                point: mouse.unwrap_or(OFF),
                                told: None,
                                select: visitor.filter(|_| !asked.waiting),
                                after,
                                music: track,
                            };
                            let host = hosted(&mut start);
                            host.closed.push(t);
                            host.closes.push((t, closing.clone()));
                            replay.close_town(t, Some(closing.clone()));
                            // The tiles its builds opened (E24 M8 T9, R3-1: a Lookout Tower's).
                            town_revealed = (before.as_ref().zip(s.view()))
                                .is_some_and(|(b, v)| b.adventure.explored != v.adventure.explored);
                            // (The visit's level-ups shown over the screen, E24 M7 T6d4 part b,
                            // design-m7 §7.55: an `Open`'s and a hero's entry's, since T7c2,
                            // §7.60, a build's, answered there; one no dialog of the screen asked
                            // is asked on the map, `opened::over`.)
                            // The map faded in (`manager_run` 0x4B0C70's `window_manager_state`
                            // 0, 4, 0: the screen left faded).
                            let back = replay.at(closing.at).map_err(unplayable)?;
                            note_come_out(&mut ids, &replay.heroes(), &came.unwrap_or_default());
                            let waited = fade_in(
                                win,
                                &mut painter,
                                &back,
                                look,
                                (&mut maker, &mut texture),
                            )?;
                            if waited.contains(&Event::Quit) {
                                end = End::Quit;
                                break 'run;
                            }
                            mouse_again = true;
                            maker.recycle(next.take());
                            texture.held = None;
                            hw = None;
                            after_battle = true;
                        }
                        Err(why) => {
                            unopened = true;
                            lines.push(format!("{t} ms: the town screen did not open: {why}"));
                            hosted(&mut start).closed.push(t);
                            replay.close_town(t, None);
                        }
                    }
                }
                Err(why) => {
                    unopened = true;
                    lines.push(format!("{t} ms: the town screen did not open: {why}"));
                    hosted(&mut start).closed.push(t);
                    replay.close_town(t, None);
                }
            }
            if black && unopened {
                let back = replay.at(clock.ms(win.ticks_ns())).map_err(unplayable)?;
                let waited = fade_in(win, &mut painter, &back, look, (&mut maker, &mut texture))?;
                if waited.contains(&Event::Quit) {
                    end = End::Quit;
                    break 'run;
                }
                mouse_again = true;
                maker.recycle(next.take());
                texture.held = None;
                hw = None;
                after_battle = true;
            }
            continue;
        }
        // The hero screen asked (E24 M6 T3c1b, design-m6 §6.11; `MCL-STUB-7` narrowed): the
        // selected hero's slot or the selected hero clicked on the map. The screen hosted over the
        // map, still under it (`crate::hero_play`, `crate::dialogs::host`), its facts the
        // engine's view's, its moves the session's; then told closed with what its moves changed
        // on the map (the armies' status windows, a dismissal: `Closing::after`), as the town
        // screen's close: the map's whole update (`hero_move_loop`'s `adventure_full_update`).
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.hero_asked()
            && asked.at <= clock.ms(win.ticks_ns())
            && let Some((battle_tables, manifest)) = &army_sources
        {
            let t = asked.at;
            let before = s.view();
            let hero = before.as_ref().and_then(|view| match asked.id {
                // By its type (E24 M8 T9, R4-6), as a town's slot by its entrance.
                Some(id) => h3_map_view::hero::of_type(view, id),
                None => h3_map_view::hero::listed(view, asked.place),
            });
            // The viewer's heroes on a town's entrance (their Dismiss off): the screen's moves
            // move none on the map.
            let visitors = (before.as_ref())
                .map_or_else(Vec::new, |view| hero_play::visitors(view, painter.art()));
            let fixed = hero_play::Fixed {
                layout: &layout,
                archives: &archives,
                tables: battle_tables,
                art: &tables.map,
                catalogue: &tables.texts,
                manifest,
                visitors: &visitors,
                sod: sod_map(&*s),
                no_dismiss: false,
                player: s.colour(),
                bugs: options.bugs,
                waiting: asked.waiting,
                keys: &keys,
            };
            // None opens once the viewer's own turn came (E24 M8 T9, R4-5), as a town's.
            let came = asked.waiting && !waits;
            let opened = hero
                .ok_or_else(|| format!("no hero of the viewer's at row {}", asked.place))
                .and_then(|hero| match came {
                    true => Err(KeptMessage::Turn.told().to_owned()),
                    false => Ok(hero),
                })
                .and_then(|hero| hero_play::Hosted::open(&mut *s, fixed, hero));
            match opened {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    let said = dialog.report().into_iter().chain(run.told.clone());
                    lines.extend(said.map(|l| format!("{t} ms: {l}")));
                    hosted(&mut start).enlisted.extend(run.enlisted.clone());
                    let dismissed = dialog.dismissed();
                    drop(dialog);
                    lines.push(format!(
                        "{t} ms: the hero screen hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    // What the screen's moves changed on the map, as a town screen's (the
                    // engine's views at the opening and now), with the dismissed hero by its
                    // record's index. None on another player's turn (E24 M8 T5b2c3a): its
                    // changes disabled, the view's lists and status window the turn's.
                    let before = before.filter(|_| !asked.waiting);
                    let after = before.as_ref().zip(s.closing_view()).map(|(before, view)| {
                        let rules = s.rules();
                        let creatures = Creatures::new(rules);
                        let mut after = h3_map_view::engine::town_after(
                            (before, &view, &[]),
                            (painter.art(), &tables.map.towns),
                            picks,
                            (rules, &creatures),
                        );
                        after.dismissed = dismissed.and_then(|id| {
                            let info = before.heroes.iter().find(|i| i.id == id)?;
                            u8::try_from(info.hero_type).ok()
                        });
                        Arc::new(after)
                    });
                    let closing = Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after,
                        music: None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_hero(t, Some(closing));
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                Err(why) => {
                    lines.push(format!("{t} ms: the hero screen did not open: {why}"));
                    hosted(&mut start).closed.push(t);
                    replay.close_hero(t, None);
                }
            }
            continue;
        }
        // The Kingdom Overview asked (E24 L10, design-last §9.105; `MCL-STUB-7` narrowed): the
        // panel's button 3 or K. Hosted over the map, still under it (`crate::overview_play`,
        // `crate::dialogs::host`), its facts the engine's, its commands the session's; then told
        // closed with what they changed on the map, as the town screen's close, and the map faded
        // in; closed for a town, its screen asked at the close (`Hosted::kingdom_opens`), over the black.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.kingdom_asked()
            && asked.at <= clock.ms(win.ticks_ns())
            && let (Some(town_tables), Some((battle_tables, manifest))) =
                (&town_tables, &army_sources)
        {
            let t = asked.at;
            let before = s.view().filter(|_| !asked.waiting);
            let map_art = painter.art().clone();
            // The heroes on a town's entrance, whose Dismiss a garrison hero's screen shows off too.
            let visitors =
                (before.as_ref()).map_or_else(Vec::new, |view| hero_play::visitors(view, &map_art));
            let fixed = overview_play::Fixed {
                visitors: &visitors,
                layout: &layout,
                town: town_tables,
                archives: &archives,
                tables: battle_tables,
                art: &tables.map,
                map: &map_art,
                catalogue: &tables.texts,
                manifest,
                picks,
                sod: sod_map(&*s),
                player: s.colour(),
                bugs: options.bugs,
                waiting: asked.waiting,
                keys: &keys,
            };
            // None opens once the viewer's own turn came (E24 M8 T9, R4-5), as a town's.
            let came = asked.waiting && !waits;
            let memory = s.overview_memory();
            let opened = match came {
                true => Err(KeptMessage::Turn.told().to_owned()),
                false => overview_play::Hosted::open(&mut *s, fixed, memory, host_ms(win)),
            };
            match opened {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    let said = dialog.report().into_iter().chain(run.told.clone());
                    lines.extend(said.map(|l| format!("{t} ms: {l}")));
                    hosted(&mut start).enlisted.extend(run.enlisted.clone());
                    let (left, memory, acted) = dialog.left();
                    drop(dialog);
                    s.keep_overview(memory);
                    lines.push(format!(
                        "{t} ms: the Kingdom Overview hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    // What was changed from it, as a town screen's (the engine's views at the
                    // opening and now); none on another player's turn, nor of a mere look.
                    let after = (before.as_ref().filter(|_| acted))
                        .zip(s.closing_view())
                        .map(|(before, view)| {
                            let rules = s.rules();
                            let creatures = Creatures::new(rules);
                            Arc::new(h3_map_view::engine::town_after(
                                (before, &view, &[]),
                                (painter.art(), &tables.map.towns),
                                picks,
                                (rules, &creatures),
                            ))
                        });
                    let closing = Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after,
                        music: None,
                    };
                    let town = match left {
                        Some(overview_play::Left::Town(town)) => Some(town),
                        _ => None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    host.kingdom_opens
                        .extend(town.map(|town| (closing.at, town)));
                    replay.close_kingdom(t, Some(closing.clone()), town);
                    let back = replay.at(closing.at).map_err(unplayable)?;
                    town_from_black = town.is_some();
                    if town.is_none() {
                        let waited =
                            fade_in(win, &mut painter, &back, look, (&mut maker, &mut texture))?;
                        if waited.contains(&Event::Quit) {
                            end = End::Quit;
                            break 'run;
                        }
                    }
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                Err(why) => {
                    lines.push(format!("{t} ms: the Kingdom Overview did not open: {why}"));
                    hosted(&mut start).closed.push(t);
                    replay.close_kingdom(t, None, None);
                }
            }
            continue;
        }
        // The cast button's spell book asked (E24 M6 T5c2, design-m6 §6.22; `MCL-STUB-7`
        // narrowed): the cast button or C with a hero selected, the hero lifted and the view shown
        // by the timeline. The book hosted over the map, still under it (`crate::book_play`,
        // `crate::dialogs::host`), its facts the engine's (`Session::book`), its memory the
        // session's; then told closed: the map's whole update, as after the hero screen.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.book_asked()
            && asked.at <= clock.ms(win.ticks_ns())
            && let Some((battle_tables, manifest)) = &army_sources
        {
            let t = asked.at;
            let hero = s
                .view()
                .as_ref()
                .and_then(|view| h3_map_view::hero::listed(view, asked.place));
            let fixed = hero_play::Fixed {
                layout: &layout,
                archives: &archives,
                tables: battle_tables,
                art: &tables.map,
                catalogue: &tables.texts,
                manifest,
                visitors: &[],
                sod: sod_map(&*s),
                no_dismiss: false,
                player: s.colour(),
                bugs: options.bugs,
                waiting: false,
                keys: &keys,
            };
            let opened = hero
                .ok_or_else(|| format!("no hero of the viewer's at row {}", asked.place))
                .and_then(|hero| book_play::Hosted::open(&mut *s, fixed, hero));
            match opened {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    let said = dialog.report().into_iter().chain(run.told.clone());
                    lines.extend(said.map(|l| format!("{t} ms: {l}")));
                    hosted(&mut start).enlisted.extend(run.enlisted.clone());
                    let chosen = dialog.chosen();
                    let targets = dialog.targets();
                    drop(dialog);
                    lines.push(format!(
                        "{t} ms: the spell book hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    let at = clock.ms(win.ticks_ns());
                    // What the close plays (E24 M6 T5f1, design-m6 §6.29, `crate::cast_play`):
                    // the spell cast through the session and given to the loop as a recording's
                    // cast, its box laid out; since E24 M6 T6g View Earth's and View Air's window
                    // before it; else the close with no spell.
                    let hero = hero.unwrap_or_default();
                    // Town Portal's list's towns (E24 M6 T5f2): the view's, by their entrances.
                    let towns = match s.view() {
                        Some(view) => {
                            h3_map_view::engine::portal_towns(&view, painter.art(), picks)
                        }
                        None => Vec::new(),
                    };
                    let chosen = (chosen, targets);
                    let mut played =
                        cast_play::closed(&mut *s, host_ms(win), (at, hero), chosen, &towns)?;
                    lines.extend(played.lines.iter().map(|l| format!("{at} ms: {l}")));
                    // View Earth's and View Air's view of the world (E24 M6 T6g, design-m6
                    // §6.47, `crate::world_play`): opened over the map with the spells' sound,
                    // the loop's cast given at its close (`adventure_spell` spends the cost after
                    // `view_world_run`).
                    let mut at = at;
                    if let Some(world) = played.world.take() {
                        let ms = clock.ms(win.ticks_ns());
                        let change = replay.at(ms).map_err(unplayable)?;
                        let hidden = Cursor {
                            shown: false,
                            ..change.cursor
                        };
                        let under = painter.screen(&change.drawn, change.buttons, hidden)?;
                        let kept = painter.kept();
                        let fixed = world_play::Fixed {
                            layout: &layout,
                            archives: &archives,
                            tables: &tables,
                            factions: factions(army_sources.as_ref()),
                            bugs: options.bugs,
                        };
                        let view = (change.drawn.view, &under);
                        let now = host_ms(win);
                        let opened =
                            world_play::Hosted::open(&mut *s, fixed, kept, Some(&world), view, now);
                        match opened {
                            Ok(mut dialog) => {
                                let map = dialogs::Map {
                                    painter: &mut painter,
                                    replay: &mut replay,
                                    clock: &clock,
                                    frame: look.frame,
                                    hardware: look.hardware().then_some(&mut hw),
                                    bugs: options.bugs,
                                };
                                // The map's cues and the focus as under the host's dialogs.
                                let mut serve =
                                    |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                                     -> Result<(), String> {
                                        dialogs::follow_focus(focus, &mut focused, |on| {
                                            if let Some((library, player)) = &mut *audio {
                                                player.focus(library, on, &mut *lines);
                                            }
                                        });
                                        let Some((library, player)) = &mut *audio else {
                                            return Ok(());
                                        };
                                        for cue in first {
                                            player.cue(library, ms, &cue, &mut *lines);
                                        }
                                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                                            player.cue(library, t, &cue, &mut *lines);
                                            if options.cues.is_some() {
                                                cue_lines
                                                    .push(format!("{ms} {}", sound::line(t, &cue)));
                                            }
                                        }
                                        player.service(library, &mut *lines);
                                        Ok(())
                                    };
                                let sound = &tables.map.cast.view_world;
                                if !sound.is_empty() {
                                    let cue = sound::Cue::effect(sound.as_str());
                                    serve(&mut *map.replay, ms, vec![cue], &[])?;
                                }
                                let stop = stop_ns.map(|s| started.saturating_add(s));
                                let run = dialogs::host(
                                    &mut *win,
                                    &mut dialog,
                                    map,
                                    mouse,
                                    stop,
                                    &mut serve,
                                )?;
                                let said = dialog.report().into_iter().chain(run.told.clone());
                                lines.extend(said.map(|l| format!("{at} ms: {l}")));
                                hosted(&mut start).enlisted.extend(run.enlisted.clone());
                                let over = &mut hosted(&mut start).screens.over_world;
                                over.extend(&run.puzzled);
                                drop(dialog);
                                lines.push(format!(
                                    "{at} ms: the view of the world hosted, {} frames shown, {}",
                                    run.frames,
                                    if run.closed.is_some() {
                                        "closed"
                                    } else {
                                        "not closed"
                                    }
                                ));
                                mouse = run.pointer.or(mouse);
                                if run.quit {
                                    end = End::Quit;
                                    break 'run;
                                }
                            }
                            Err(why) => lines.push(format!(
                                "{at} ms: the view of the world did not open: {why}"
                            )),
                        }
                        at = clock.ms(win.ticks_ns());
                        played.cast.at = at;
                    }
                    {
                        let cast = &mut played.cast;
                        // A cast with a target's dialog (E24 M6 T5f2): its cancel's 732 laid out.
                        let shown = match cast.targets {
                            Some(_) => Some(h3_map_view::casts::CastBox::Cancelled),
                            None => cast.told.and_then(h3_map_view::casts::CastBox::of_record),
                        };
                        let laid = match shown {
                            Some(shown) => {
                                let view = s.view().ok_or("the session gives no view")?;
                                let name = cast_play::hero_name(&view, hero, &tables.texts);
                                Some(painter.plain(&shown.text(&tables.texts, &name))?)
                            }
                            None => None,
                        };
                        // Town Portal's list (E24 M6 T5f2) laid out with its towns.
                        let gate = cast.gate.as_deref().map(|towns| painter.cast_gate(towns));
                        if cast.targets.is_some() || gate.is_some() {
                            cast_heroes.push((start.casts.len(), hero));
                        }
                        // Town Portal's landing's reveal (`crate::paint::live_told`): what the
                        // view was told since drawn, grafted on as after a walk; since E24 M6 T8
                        // (R4-3) with the boats and the objects told, the cast's own.
                        if !cast.revealed.is_empty() {
                            let label = format!("play: colour {}'s view", s.colour());
                            let (record, live) = s.record()?;
                            let session = (record, s.rules(), live);
                            cast.seen = paint::live_told(&mut painter, session, label)?;
                            if let Some(grown) = painter.grown()? {
                                start.tell(&grown);
                                replay.tell(&grown);
                            }
                        }
                        // The spell's sound the map waits for (E24 M6 T9, design-m6 §6.58).
                        let art = &tables.map.cast;
                        let name = h3_map_view::casts::sound(art, cast.spell);
                        cast.sample = waited(audio.as_ref(), name, options.sounds);
                        start.casts.push(cast.clone());
                        start.cast_boxes.push(laid.clone());
                        start.cast_gates.push(gate.clone());
                        replay.add_cast(cast, laid.as_ref(), gate.as_ref());
                    }
                    let closing = Closing {
                        at,
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after: None,
                        music: None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_book(t, Some(closing));
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                Err(why) => {
                    lines.push(format!("{t} ms: the spell book did not open: {why}"));
                    hosted(&mut start).closed.push(t);
                    replay.close_book(t, None);
                }
            }
            continue;
        }
        // The plain view of the world asked by V (E24 M6 T9, design-m6 §6.58, `crate::world_play`):
        // the viewer's own explored map over the adventure screen, still under it, no sound and
        // nothing cast; then told closed, its close the spells' view's (`Cast::world`).
        if let Some(s) = session.as_deref_mut()
            && let Some(t) = replay.world_asked()
            && t <= clock.ms(win.ticks_ns())
        {
            let ms = clock.ms(win.ticks_ns());
            let change = replay.at(ms).map_err(unplayable)?;
            let hidden = Cursor {
                shown: false,
                ..change.cursor
            };
            let under = painter.screen(&change.drawn, change.buttons, hidden)?;
            let fixed = world_play::Fixed {
                layout: &layout,
                archives: &archives,
                tables: &tables,
                factions: factions(army_sources.as_ref()),
                bugs: options.bugs,
            };
            let view = (change.drawn.view, &under);
            let kept = painter.kept();
            match world_play::Hosted::open(&mut *s, fixed, kept, None, view, host_ms(win)) {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    hosted_told(lines, hosted(&mut start), (t, dialog.report()), &run);
                    let over = &mut hosted(&mut start).screens.over_world;
                    over.extend(&run.puzzled);
                    drop(dialog);
                    lines.push(format!(
                        "{t} ms: the plain view of the world hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    let at = clock.ms(win.ticks_ns());
                    let cast = h3_map_view::live::Cast::world(at);
                    start.casts.push(cast.clone());
                    start.cast_boxes.push(None);
                    start.cast_gates.push(None);
                    replay.add_cast(&cast, None, None);
                    let closing = Closing {
                        at,
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after: None,
                        music: None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_world(t, Some(closing));
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                Err(why) => {
                    lines.push(format!("{t} ms: the view of the world did not open: {why}"));
                    hosted(&mut start).closed.push(t);
                    replay.close_world(t, None);
                }
            }
            continue;
        }
        // The quest log asked by its button or its key (E24 L9, `docs/epics/E24-design-last.md`
        // §9.93, `crate::quest_play`): the viewer's quests over the map, still under it; then told
        // closed. It changes nothing and sends nothing.
        if let Some(s) = session.as_deref_mut()
            && let Some(t) = replay.quests_asked()
            && t <= clock.ms(win.ticks_ns())
        {
            let fixed = quest_play::Fixed {
                layout: &layout,
                archives: &archives,
                catalogue: &tables.texts,
                bugs: options.bugs,
            };
            let mut closing = None;
            match quest_play::Hosted::open(&mut *s, fixed) {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    hosted_told(lines, hosted(&mut start), (t, dialog.report()), &run);
                    drop(dialog);
                    lines.push(format!(
                        "{t} ms: the quest log hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    closing = Some(Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after: None,
                        music: None,
                    });
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                Err(why) => lines.push(format!("{t} ms: the quest log did not open: {why}")),
            }
            let host = hosted(&mut start);
            host.closed.push(t);
            host.closes.extend(closing.clone().map(|c| (t, c)));
            replay.close_quests(t, closing);
            continue;
        }
        // A right press's popup asked (E24 M6 T9, design-m6 §6.58, `crate::popup_play`): laid out
        // from the engine's view, shown from now on while the button is held; a server's answer
        // still to come, asked again at the next pass.
        let popup_asked = replay.popup_asked();
        if let Some(s) = session.as_deref_mut() {
            looks.pass(s, popup_asked.as_ref());
        }
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = popup_asked
            && asked.at <= clock.ms(win.ticks_ns())
            && let Some((battle_tables, manifest)) = &army_sources
        {
            let fixed = popup_play::Fixed {
                layout: &layout,
                tables: battle_tables,
                art: &tables.map,
                catalogue: &tables.texts,
                manifest,
                picks,
            };
            let behind = replay.behind();
            let texts = (&mut painter, replay.hover());
            if let Some(laid) = popup_play::lay(&mut *s, fixed, texts, &asked, behind)? {
                lines.push(format!(
                    "{} ms: the popup of {:?}{} {}",
                    asked.at,
                    asked.of,
                    popup_play::place(&asked),
                    match &laid {
                        Ok(_) => "shown".to_owned(),
                        Err(why) => format!("not shown: {why}"),
                    }
                ));
                // Past the millisecond already shown, as an input is: a box laid out within the
                // press's own (a covered tile's asks the engine nothing) was a change the window
                // had passed, and stayed undrawn (E24 L3).
                let past = shown.as_ref().map_or(0, |f| f.change.t).saturating_add(1);
                let popup = Popup {
                    asked: asked.at,
                    at: clock.ms(win.ticks_ns()).max(asked.at).max(past),
                    laid: laid.ok().map(Arc::new),
                };
                start.popups.push(popup.clone());
                replay.give_popup(&popup);
                // The next frame made again: the one made ahead knew no popup, and with nothing
                // moving on the map the box was not shown before the button's release (E24 L3).
                renew = true;
                polls = true;
                continue;
            }
        }
        // Play's cast at a target chosen (E24 M6 T5f2, design-m6 §6.30, `crate::cast_play`): the
        // dialog's click on a tile it takes or Town Portal's list's OK cast through the session,
        // the engine's answer the loop's facts in the cast's place (kept in `start` too), its box
        // laid out (71, 338 with the caster's name), a landing's reveal grafted as after the
        // book's close; the loop runs again from the choice.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.target_asked()
            && asked.at <= clock.ms(win.ticks_ns())
        {
            let hero = cast_heroes.iter().find(|(i, _)| *i == asked.cast);
            let (Some(cast), Some(&(_, hero))) = (start.casts.get(asked.cast).cloned(), hero)
            else {
                return Err(format!("{} ms: a target asked of no cast given", asked.at));
            };
            let (mut cast, said) = cast_play::chosen(&mut *s, host_ms(win), (&asked, hero), &cast)?;
            lines.extend(said.iter().map(|l| format!("{} ms: {l}", asked.at)));
            let laid = match cast.told.and_then(h3_map_view::casts::CastBox::of_record) {
                Some(shown) => {
                    let view = s.view().ok_or("the session gives no view")?;
                    let name = cast_play::hero_name(&view, hero, &tables.texts);
                    Some(painter.plain(&shown.text(&tables.texts, &name))?)
                }
                None => None,
            };
            if !cast.revealed.is_empty() {
                let label = format!("play: colour {}'s view", s.colour());
                let (record, live) = s.record()?;
                cast.seen = paint::live_told(&mut painter, (record, s.rules(), live), label)?;
                if let Some(grown) = painter.grown()? {
                    start.tell(&grown);
                    replay.tell(&grown);
                }
            }
            // The spell's sound the map waits for (E24 M6 T9, design-m6 §6.58).
            let art = &tables.map.cast;
            let name = h3_map_view::casts::sound(art, cast.spell);
            cast.sample = waited(audio.as_ref(), name, options.sounds);
            if let (Some(kept), Some(boxed)) = (
                start.casts.get_mut(asked.cast),
                start.cast_boxes.get_mut(asked.cast),
            ) {
                kept.clone_from(&cast);
                boxed.clone_from(&laid);
            }
            replay.add_target(&asked, &cast, laid.as_ref());
            renew = true;
            continue;
        }
        // The adventure options, the puzzle map or the scenario information asked (E24 L8,
        // `crate::screens_play`): hosted over the map, still under it; a server's puzzle not
        // answered yet asked again at the next pass. Then told closed, what it said the loop's.
        'screens: {
            if let Some(s) = session.as_deref_mut()
                && let Some(asked) = replay.screen_asked()
                && asked.at <= clock.ms(win.ticks_ns())
            {
                let t = asked.at;
                let fixed = screens_play::Fixed {
                    layout: &layout,
                    archives: &archives,
                    tables: &tables,
                    factions: factions(army_sources.as_ref()),
                    bugs: options.bugs,
                };
                let opened = match asked.screen {
                    Screen::Options(enabled) => Some(fixed.options(&mut *s, enabled, hovered)),
                    Screen::Scenario => {
                        let Some(told) = s.scenario()? else {
                            polls = true;
                            break 'screens;
                        };
                        let informed = fixed.informed(&*s, told.as_ref());
                        let window = informed.and_then(|informed| s.information(informed));
                        Some(window.map(Opened::Scenario))
                    }
                    Screen::Replay => {
                        let ms = clock.ms(win.ticks_ns());
                        let map = replay.at(ms).map_err(unplayable)?;
                        Some(match &mut others {
                            Some(kept) => (kept.open(&mut *s, &rules, (&map, host_ms(win))))
                                .map(|shown| Opened::Others(Box::new(shown))),
                            None => Err("the host has none".to_owned()),
                        })
                    }
                    Screen::Puzzle => match s.puzzle()? {
                        None => None,
                        Some(None) => Some(Err("the session tells none".to_owned())),
                        Some(Some(puzzle)) => {
                            let ms = clock.ms(win.ticks_ns());
                            let change = replay.at(ms).map_err(unplayable)?;
                            let hidden = Cursor {
                                shown: false,
                                ..change.cursor
                            };
                            let under = painter.screen(&change.drawn, change.buttons, hidden)?;
                            let kept = painter.kept();
                            let fixed = fixed.puzzle(s.colour());
                            let at = (kept.live.moment, host_ms(win));
                            let over = (kept.batch, &under);
                            let window =
                                puzzle_play::Hosted::open(&mut *s, fixed, &puzzle, over, at);
                            Some(window.map(Opened::Puzzle))
                        }
                    },
                };
                let Some(opened) = opened else {
                    polls = true;
                    break 'screens;
                };
                // Not opened: told, and closed as its OK does.
                let shut = match opened {
                    Ok(mut opened) => {
                        let map = dialogs::Map {
                            painter: &mut painter,
                            replay: &mut replay,
                            clock: &clock,
                            frame: look.frame,
                            hardware: look.hardware().then_some(&mut hw),
                            bugs: options.bugs,
                        };
                        // The map's cues and the focus as under the host's dialogs.
                        let mut serve = |replay: &mut Replay,
                                         ms: u32,
                                         first: Vec<sound::Cue>,
                                         focus: &[bool]|
                         -> Result<(), String> {
                            dialogs::follow_focus(focus, &mut focused, |on| {
                                if let Some((library, player)) = &mut *audio {
                                    player.focus(library, on, &mut *lines);
                                }
                            });
                            let Some((library, player)) = &mut *audio else {
                                return Ok(());
                            };
                            for cue in first {
                                player.cue(library, ms, &cue, &mut *lines);
                            }
                            for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                                player.cue(library, t, &cue, &mut *lines);
                                if options.cues.is_some() {
                                    cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                                }
                            }
                            player.service(library, &mut *lines);
                            Ok(())
                        };
                        let stop = stop_ns.map(|s| started.saturating_add(s));
                        let dialog = opened.dialog();
                        let run = dialogs::host(&mut *win, dialog, map, mouse, stop, &mut serve)?;
                        let said = dialog.report().into_iter().chain(run.told.clone());
                        lines.extend(said.map(|l| format!("{t} ms: {l}")));
                        hosted(&mut start).enlisted.extend(run.enlisted.clone());
                        if let Opened::Options(dialog) = &opened {
                            hovered = dialog.hovered();
                        }
                        lines.push(format!(
                            "{t} ms: the {} hosted, {} frames shown, {}",
                            opened.name(),
                            run.frames,
                            if run.closed.is_some() {
                                "closed"
                            } else {
                                "not closed"
                            }
                        ));
                        mouse = run.pointer.or(mouse);
                        if run.quit {
                            end = End::Quit;
                            break 'run;
                        }
                        opened.shut()
                    }
                    Err(why) => {
                        lines.push(format!("{t} ms: {:?} did not open: {why}", asked.screen));
                        match asked.screen {
                            Screen::Options(_) => Shut::Options(None),
                            Screen::Puzzle => Shut::Puzzle,
                            Screen::Scenario => Shut::Scenario,
                            Screen::Replay => Shut::Replay,
                        }
                    }
                };
                let closing = Closing {
                    at: clock.ms(win.ticks_ns()).max(t.saturating_add(1)),
                    point: mouse.unwrap_or(OFF),
                    told: None,
                    select: None,
                    after: None,
                    music: None,
                };
                let host = hosted(&mut start);
                host.closed.push(t);
                host.closes.push((t, closing.clone()));
                host.screens.shut.push((t, shut));
                replay.close_screen(t, shut, Some(closing));
                mouse_again = true;
                maker.recycle(next.take());
                texture.held = None;
                hw = None;
                after_battle = true;
                continue 'run;
            }
        }
        // A Den of Thieves' window asked (E24 M7 T6b4, design-m7 §7.44; `MCL-STUB-7` narrowed): at
        // its box's close, the guild the visit told hosted over the map, still under it
        // (`crate::thieves_play`, `crate::dialogs::host`), its facts the engine's view's; then told
        // closed: the map's whole update (`visit_object`'s `adventure_full_update(1, 0)`) and the
        // visit's end.
        if let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.thieves_asked().cloned()
            && asked.at <= clock.ms(win.ticks_ns())
            && let (Some((_, town_layout)), Some((battle_tables, manifest))) =
                (&town_tables, &army_sources)
        {
            let t = asked.at;
            let fixed = thieves_play::Fixed {
                layout: &layout,
                town: town_layout,
                archives: &archives,
                tables: battle_tables,
                art: &tables.map,
                catalogue: &tables.texts,
                manifest,
                sod: sod_map(&*s),
                player: s.colour(),
                bugs: options.bugs,
            };
            match thieves_play::Hosted::open(&mut *s, fixed, &asked.guild) {
                Ok(mut dialog) => {
                    let map = dialogs::Map {
                        painter: &mut painter,
                        replay: &mut replay,
                        clock: &clock,
                        frame: look.frame,
                        hardware: look.hardware().then_some(&mut hw),
                        bugs: options.bugs,
                    };
                    // The map's cues and the focus as under the host's dialogs.
                    let mut serve = |replay: &mut Replay,
                                     ms: u32,
                                     first: Vec<sound::Cue>,
                                     focus: &[bool]|
                     -> Result<(), String> {
                        dialogs::follow_focus(focus, &mut focused, |on| {
                            if let Some((library, player)) = &mut *audio {
                                player.focus(library, on, &mut *lines);
                            }
                        });
                        let Some((library, player)) = &mut *audio else {
                            return Ok(());
                        };
                        for cue in first {
                            player.cue(library, ms, &cue, &mut *lines);
                        }
                        for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                            player.cue(library, t, &cue, &mut *lines);
                            if options.cues.is_some() {
                                cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                            }
                        }
                        player.service(library, &mut *lines);
                        Ok(())
                    };
                    let stop = stop_ns.map(|s| started.saturating_add(s));
                    let run = dialogs::host(&mut *win, &mut dialog, map, mouse, stop, &mut serve)?;
                    let said = dialog.report().into_iter().chain(run.told.clone());
                    lines.extend(said.map(|l| format!("{t} ms: {l}")));
                    hosted(&mut start).enlisted.extend(run.enlisted.clone());
                    drop(dialog);
                    lines.push(format!(
                        "{t} ms: the Thieves' Guild hosted, {} frames shown, {}",
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    let closing = Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after: None,
                        music: None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_thieves(t, Some(closing));
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
                // Not opened: told, the visit's end at once (its close's).
                Err(why) => {
                    lines.push(format!("{t} ms: the Thieves' Guild did not open: {why}"));
                    let closing = Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after: None,
                        music: None,
                    };
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_thieves(t, Some(closing));
                }
            }
            continue;
        }
        // The selected hero's ways (E24 M8, [`ways::Asking`]): given, the frames made again with them;
        // open, the window wakes soon and draws on (`way_out`).
        let mut way_out = shown.is_none();
        if let Some(s) = session.as_deref_mut() {
            let facts = (&ids[..], &tables.map.walk.arrows[..]);
            let now = clock.ms(win.ticks_ns());
            let ask = |hero| s.ways(hero);
            // Not before the first frame, which they do not change: asked at 0 they are known from 1
            // on, so they were asked again for ever and nothing shown.
            let wanted = replay.ways_asked().filter(|_| shown.is_some());
            match asking.pass(wanted, facts, now, ask)? {
                ways::Pass::Given(given) => {
                    replay.add_ways(given);
                    hosted(&mut start).ways = replay.ways().clone();
                    renew = true;
                    continue;
                }
                ways::Pass::Waits => (polls, way_out) = (true, true),
                ways::Pass::Quiet => {}
            }
        }
        // The game left for New Game's or Load Game's menu by N or L (E24 L11): the map as the
        // question's close shows it, which the host fades out as at a dialog's end.
        if let Some((t, leave)) = replay.left_for() {
            let change = replay.at(t).map_err(unplayable)?;
            let screen = (&mut texture, &mut maker);
            last_frame(
                &mut *win,
                &mut painter,
                change,
                (&mut look, &mut hw),
                screen,
            )?;
            end = match leave {
                Leave::New => End::NewGame,
                Leave::Load => End::Load,
            };
            lines.push(format!("{t} ms: the game left by its key: {end:?}"));
            break 'run;
        }
        // A box of the turn's start that tells experience closed (E24 L11, R-l11-3): the level-up the
        // game holds open opens over it, before the start's other boxes; none held, they go on.
        if let Some(t) = replay.learnt_asked()
            && let Some(s) = session.as_deref_mut()
        {
            let view = (&mut start, &mut replay, &ids[..]);
            let over = opened::over(&*s, &mut painter, view, &mut opened, (t, waits))?;
            let opens = over.is_some()
                && (start.finds.last()).is_some_and(|found| !found.levels.is_empty());
            if let Some((line, hero)) = over {
                lines.push(line);
                (visitor, fighter) = (hero.or(visitor), hero.or(fighter));
            }
            if !opens {
                hosted(&mut start).unlearnt.push(t);
                replay.none_learnt(t);
            }
            renew = true;
            continue;
        }
        let first = first_asked([
            (Asked::Reach, replay.reach_asked().map(|(t, _)| t)),
            (Asked::Walk, replay.walk_asked().map(|a| a.at)),
            (Asked::Answer, replay.answer_asked().map(|a| a.at)),
            (Asked::Level, replay.level_asked().map(|a| a.at)),
            (Asked::Revisit, replay.revisit_asked().map(|a| a.at)),
            (Asked::Shipyard, replay.shipyard_asked().map(|a| a.at)),
            (Asked::Dig, replay.dig_asked().map(|a| a.at)),
        ]);
        // A walk asked of the host (E24 M5 T4a, design §5.26): the session plays its `MoveHero`;
        // taken, its facts and its end's finds from the record (the walk's change made again from
        // before it), refused, nothing.
        let (mut walked, mut reply_at) = (None, 0);
        if first == Some(Asked::Walk)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.walk_asked().cloned()
        {
            let t = asked.at;
            let id = ids
                .iter()
                .find(|&&(_, i)| i == asked.stand.hero)
                .map(|&(id, _)| id);
            fighter = id;
            visitor = id;
            gains.begin(s, id, (host_ms(win), &mut *lines))?;
            let refused = match id {
                Some(id) => s.walk_off(host_ms(win), (id, asked.path()), replay.step_ms())?,
                None => Some("no hero of the view's there".to_owned()),
            };
            if let Some(why) = refused {
                let to = asked.tiles.last().map(|p| (p.x, p.y, p.z));
                lines.push(format!("{t} ms: a walk onto {to:?} refused: {why}"));
                hosted(&mut start)
                    .refused
                    .push((asked.stand, asked.tiles.clone()));
                replay.refuse_walk(&asked);
                renew = true;
                continue;
            }
            let known = start.moves.as_ref().map_or(0, Vec::len);
            walked = Some((t, known, true));
            tried = Some(asked);
            reply_at = clock.ms(win.ticks_ns());
        }
        // The streamed walk's next step, its stop, or its end (E24's last task, L7, [`strides`]).
        let mut held_at = None;
        if let Some(s) = session.as_deref_mut() {
            let now = clock.ms(win.ticks_ns());
            let map = (&mut painter, &mut start, &mut replay);
            match strides.pass(&mut *s, map, now)? {
                strides::Pass::Quiet => {}
                strides::Pass::Waits(at) => {
                    (polls, held_at) = (true, at);
                    hurry = at.map(|_| strides::SOON_MS);
                }
                strides::Pass::On => {
                    (renew, hurry) = (true, Some(0));
                    continue;
                }
                strides::Pass::Whole { walk, at } => walked = Some((at, walk, false)),
            }
        }
        // A walk taken, its first step where it is streamed, or its end told: laid out.
        if let Some((t, known, fresh)) = walked
            && let Some(s) = session.as_deref_mut()
        {
            let label = format!("play: colour {}'s view", s.colour());
            let read = s.last_told();
            // A question the walk's visit asks (E24 M5 T4b): the engine's decision open, its
            // facts the first question's (one walk a `MoveHero`: the visit's is the next walk).
            let asked_now = s.decision().filter(asks);
            opened.extend(asked_now.map(|decision| (known, decision)));
            // How long the reply's record takes to read and lay out in the loop (M5's
            // follow-up, design §5.56: the loads left in play's loop, measured).
            #[expect(
                clippy::disallowed_types,
                reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
            )]
            let laying = std::time::Instant::now();
            let (record, live) = s.record()?;
            let (moves, finds) = paint::live_walks(
                &mut painter,
                (record, s.rules(), live),
                (start.hover.as_deref(), &opened),
                label,
            )?;
            let mut added = moves.get(known..).unwrap_or_default().to_vec();
            if added.is_empty() {
                return Err(format!(
                    "{t} ms: the session told no walk after the one taken"
                ));
            }
            // A last step not paid that the record could not tell from a visit (MCL-Q189 (a)).
            let unpaid =
                (added.last_mut().zip(tried.as_ref())).is_some_and(|(m, asked)| asked.settle(m));
            // The walker's status after it as the engine's facts give it (E24 M6 T3a, MCL-Q65:
            // an artifact's skills, no client table), shown where the find's gain is.
            let status = status_of(s, visitor);
            let mut found: Vec<Found> = finds
                .into_iter()
                .filter(|f| {
                    let of = known..known + added.len();
                    !unpaid && f.walk.is_some_and(|w| of.contains(&w))
                })
                .map(|mut f| {
                    // (A battle's: its own, once it is over; Quick Combat's is by now.)
                    f.gain.shown = status.filter(|_| f.fight.is_none());
                    f
                })
                .collect();
            if let Some(last) = added.last() {
                let walk = (last, known + added.len() - 1);
                gains.walk(&mut painter, s, (walk, &mut found))?;
            }
            let (tiles, took, goes_on) = strides::taken(&added);
            let how = if goes_on { " so far" } else { "" };
            let stopped = added.iter().any(|m| m.halted().is_some());
            let how = if stopped { ", stopped" } else { how };
            let fared = if fresh {
                strides.begun(known, read, goes_on);
                String::new()
            } else {
                strides.whole(read, goes_on)
            };
            lines.push(format!(
                "{t} ms: a walk of {tiles} tiles, {took} steps taken{how}, its reply laid out in {} ms{fared}",
                laying.elapsed().as_millis()
            ));
            // A battle the walk began (E24 M5 T6a, design §5.33): its first frame, which its
            // switch fades in; the battle handed over where the map does (`replay.battle_asked`).
            // A hidden one shows none (E24 M8 T6c): nothing loaded.
            let hidden = |n: u32| {
                (found.iter()).any(|f| {
                    f.fight
                        .as_ref()
                        .is_some_and(|f| f.battle == n && f.hidden.is_some())
                })
            };
            let began = added.iter().find_map(|m| m.battle).filter(|&n| !hidden(n));
            if let (Some(n), Some(list)) = (began, &live_battles) {
                lines.push(format!("{t} ms: the walk began a battle"));
                load_began = Some(report.late_us.len());
                loading = first_live(s, (list, audio.as_mut()), n);
            }
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            start.finds.extend_from_slice(&found);
            if fresh {
                let moves = start.moves.get_or_insert_default();
                moves.extend_from_slice(&added);
                strides::answered(&mut moves[known], t, reply_at);
                replay.add_walks(t, &moves[known..], &found);
            } else {
                strides::instead(&mut start, known, &added);
                strides::tell(&start, &mut replay, t, &found);
            }
            (renew, hurry) = (true, Some(0));
            continue;
        }
        // A question's answer asked of the host (E24 M5 T4b, design §5.27): the session plays the
        // `Answer` its decision and button make; what it shows is the visit's find laid out again
        // from the record (its answer's events), with the levels the visit opens (the answer's
        // change made again from before it). An answer the engine refuses, or a button no answer
        // takes, shows nothing (the visit ends; the decision stays open).
        if first == Some(Asked::Answer)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.answer_asked()
        {
            let t = asked.at;
            let key = asked.asked;
            // A clicked Shipyard's boat dialog (E24 M6 T9, `crate::shipyard_play`): no decision of
            // the engine's; Build its command, then the boat and the price.
            if let Some(used) = shipyards.get(&key.find) {
                let shown = used.answer(&mut *s, key.pick, (host_ms(win), t, &mut *lines))?;
                hosted(&mut start).answers.push((key, shown.clone()));
                if let Some(grown) = painter.grown()? {
                    start.tell(&grown);
                    replay.tell(&grown);
                }
                replay.add_answer(asked, &shown, &[]);
                renew = true;
                continue;
            }
            // A gain's combination question (E24 M6 T6h, `crate::gain_play`): no decision of the
            // engine's; its assembly at a yes, then its visit's rest.
            let gained = gains.answer(s, (key.nth, key.pick), (host_ms(win), &mut *lines))?;
            if let Some(shown) = gained {
                let levels = start.finds.get(key.find).map(|f| f.levels.clone());
                hosted(&mut start).answers.push((key, shown.clone()));
                replay.add_answer(asked, &shown, &levels.unwrap_or_default());
                renew = true;
                continue;
            }
            gains.begin(s, visitor, (host_ms(win), &mut *lines))?;
            let walk = start.finds.get(key.find).and_then(|f| f.walk);
            let nth = usize::from(key.nth);
            let decision = walk.and_then(|w| opened.iter().filter(|(o, _)| *o == w).nth(nth));
            // The army dialog (E24 M6 T1c2, `crate::army_play`; `MCL-STUB-7` narrowed), since
            // E24 M6 T2b the recruit dialog (`crate::recruit_play`) and since E24 M6 T4b4 the
            // meeting (`crate::meeting_play`): asked at its opening in place of its notice
            // (`Question::window`), hosted over the map, still under it, until it closes, each
            // move or answer the session's; then told closed as a hosted dialog (the map drawn
            // whole there) and the army dialog's and the meeting's `Close` answered as the
            // notice's OK was (the recruit dialog's answers its own: the hire closed, nothing
            // more).
            let window = match decision {
                Some((_, Decision::ArmyDialog { hero, .. }))
                    if matches!(s.decision(), Some(Decision::ArmyDialog { .. })) =>
                {
                    Some(HostedWindow::Army(*hero))
                }
                // A garrison's exchange (E24 M6 T4a, design-m6 §6.15): the army dialog's.
                Some((_, Decision::Exchange { hero, .. }))
                    if matches!(s.decision(), Some(Decision::Exchange { .. })) =>
                {
                    Some(HostedWindow::Army(*hero))
                }
                Some((_, Decision::Hire { hire }))
                    if matches!(s.decision(), Some(Decision::Hire { .. })) =>
                {
                    match hire.target {
                        HireTarget::Hero { hero } => Some(HostedWindow::Recruit(hero)),
                        _ => None,
                    }
                }
                // The meeting (E24 M6 T4b4, design-m6 §6.20), with its visitor.
                Some((_, Decision::Meeting { heroes }))
                    if matches!(s.decision(), Some(Decision::Meeting { .. })) =>
                {
                    Some(HostedWindow::Meeting(heroes[0]))
                }
                // A University (E24 M6 T6b, design-m6 §6.32), with its student.
                Some((_, Decision::University { visit, .. }))
                    if matches!(s.decision(), Some(Decision::University { .. })) =>
                {
                    Some(HostedWindow::University(visit.hero))
                }
                // A map Tavern (E24 M6 T6c2a, design-m6 §6.35), with its visitor.
                Some((_, Decision::Tavern { hero, .. }))
                    if matches!(s.decision(), Some(Decision::Tavern { .. })) =>
                {
                    Some(HostedWindow::Tavern(*hero))
                }
                // A map market's window (E24 M6 T6d1, design-m6 §6.37; since T6d2 a Freelancer's
                // Guild's, since T6d3a a Black Market's), with its visitor.
                Some((_, Decision::Market { market }))
                    if matches!(s.decision(), Some(Decision::Market { .. }))
                        && h3_map_view::market::drawn(market) =>
                {
                    market.hero.map(HostedWindow::Market)
                }
                // A Hill Fort's window (E24 M6 T6e, design-m6 §6.41), with its visitor.
                Some((_, Decision::HillFort { fort }))
                    if matches!(s.decision(), Some(Decision::HillFort { .. })) =>
                {
                    Some(HostedWindow::HillFort(fort.hero))
                }
                // The Altar of Sacrifice's window (E24 M6 T6f, design-m6 §6.45), with its visitor.
                Some((_, Decision::Altar { altar }))
                    if matches!(s.decision(), Some(Decision::Altar { .. })) =>
                {
                    Some(HostedWindow::Altar(altar.hero))
                }
                _ => None,
            };
            // One that did not open (E24 M6 T8): its notice's answer now, asked at the box's OK.
            let unopened = |h: &Hosted| h.unopened.contains(&(key.find, key.nth));
            let window = window.filter(|_| !start.host.as_ref().is_some_and(unopened));
            let army_hero = window.map(HostedWindow::hero);
            let treasury_before = s.view().map(|v| v.treasury);
            // The view before the window: what it changed beyond its visitor told to the map at the
            // close (`Closing::after`, as a town screen's): a map Tavern's hired hero (E24 M6
            // T6c2a), since E24 M6 T8 (R7-3, design-m6 §6.51) a meeting's other hero.
            let view_before = window.and_then(|_| s.view());
            let (mut came, mut closed_at) = (Vec::new(), None);
            let mut answered = false;
            if let Some(window) = window
                && let Some((battle_tables, manifest)) = &army_sources
            {
                let hero_notice = start.host.as_ref().and_then(|h| {
                    (h.notices.iter())
                        .find(|(n, _)| *n == Notice::Hero)
                        .map(|(_, b)| Arc::clone(b))
                });
                let player = s.colour();
                let sod = sod_map(&*s);
                // The map's chat as the meeting leaves it (E24 M6 T9).
                let mut chat = None;
                // Hosted in a block of its own: the dialog's borrow of the session ends with it
                // (E24 M6 T6c2a: the tavern's close reads the view after it).
                let ran = {
                    let opened: Result<Box<dyn Attended + '_>, String> = match window {
                        HostedWindow::Army(_) => {
                            // The portrait's hero screen, without Dismiss (E24 M6 T3c1b).
                            let screen = hero_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                catalogue: &tables.texts,
                                manifest,
                                visitors: &[],
                                sod,
                                no_dismiss: true,
                                player,
                                bugs: options.bugs,
                                waiting: false,
                                keys: &keys,
                            };
                            let fixed = army_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                catalogue: &tables.texts,
                                portraits: &tables.map.status.portraits,
                                manifest,
                                hero: hero_notice.as_deref(),
                                player,
                                bugs: options.bugs,
                                screen: Some(screen),
                            };
                            army_play::Hosted::open(&mut *s, fixed)
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        HostedWindow::Recruit(_) => {
                            let fixed = recruit_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                catalogue: &tables.texts,
                                manifest,
                                player,
                                bugs: options.bugs,
                            };
                            recruit_play::Hosted::open(&mut *s, fixed, host_ms(win))
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // The meeting, its portraits' hero screens without Dismiss (E24 M6 T4b4).
                        HostedWindow::Meeting(_) => {
                            // The server's time stands while an asked ally has no screen yet (E24
                            // M8, design-m8 §8.68): the timer placed by it after the meeting.
                            level_held |= s.online();
                            let fixed = hero_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                catalogue: &tables.texts,
                                manifest,
                                visitors: &[],
                                sod,
                                no_dismiss: true,
                                player,
                                bugs: options.bugs,
                                waiting: false,
                                keys: &keys,
                            };
                            let library = audio.as_ref().map(|(library, _)| library);
                            let chat = talk::over_the_meeting(
                                &*s,
                                (&tables.texts, &tables.map.clock, library),
                                (&replay.chat(), clock.ms(win.ticks_ns())),
                                host_ms(win),
                            );
                            meeting_play::Hosted::open(&mut *s, fixed, Some(chat))
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // A University's dialog (E24 M6 T6b).
                        HostedWindow::University(_) => {
                            let fixed = university_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                catalogue: &tables.texts,
                                player,
                                bugs: options.bugs,
                            };
                            university_play::Hosted::open(&mut *s, fixed)
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // A Trading Post's market window (E24 M6 T6d1); since T6d2 a
                        // Freelancer's Guild's; since T6d3a a Black Market's.
                        HostedWindow::Market(_) => {
                            let fixed = market_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                manifest,
                                catalogue: &tables.texts,
                                player,
                                bugs: options.bugs,
                            };
                            market_play::Hosted::open(&mut *s, fixed)
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // A Hill Fort's window (E24 M6 T6e).
                        HostedWindow::HillFort(_) => {
                            let fixed = hill_fort_play::Fixed {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                portraits: &tables.map.status.portraits,
                                catalogue: &tables.texts,
                                manifest,
                                player,
                                bugs: options.bugs,
                            };
                            hill_fort_play::Hosted::open(&mut *s, fixed)
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // The Altar of Sacrifice's window (E24 M6 T6f).
                        HostedWindow::Altar(_) => {
                            let laying = altar::Laying {
                                layout: &layout,
                                archives: &archives,
                                tables: battle_tables,
                                art: &tables.map,
                                catalogue: &tables.texts,
                                manifest,
                                player,
                                bugs: options.bugs,
                            };
                            altar_play::Hosted::open(&mut *s, laying, (sod, &keys))
                                .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                        }
                        // A map Tavern's dialog (E24 M6 T6c2a), its clip from the installation's
                        // videos or the repository's stand-in; since E24 M6 T6c2b the Thieves'
                        // Guild's window over it (the town's layout, read with the session).
                        HostedWindow::Tavern(_) => match &town_tables {
                            Some((_, town)) => {
                                let fixed = tavern_play::Fixed {
                                    layout: &layout,
                                    town,
                                    archives: &archives,
                                    tables: battle_tables,
                                    art: &tables.map,
                                    catalogue: &tables.texts,
                                    manifest,
                                    videos: crate::tavern::archives_of(&options.install),
                                    sod,
                                    player,
                                    bugs: options.bugs,
                                    place: tavern_play::Place::Map,
                                };
                                tavern_play::Hosted::open(&mut *s, fixed, host_ms(win))
                                    .map(|d| Box::new(d) as Box<dyn Attended + '_>)
                            }
                            None => Err("no town tables for the tavern's Thieves' Guild".into()),
                        },
                    };
                    match opened {
                        Ok(mut dialog) => {
                            let map = dialogs::Map {
                                painter: &mut painter,
                                replay: &mut replay,
                                clock: &clock,
                                frame: look.frame,
                                hardware: look.hardware().then_some(&mut hw),
                                bugs: options.bugs,
                            };
                            // The map's cues and the focus as under the host's dialogs.
                            let mut serve = |replay: &mut Replay,
                                             ms: u32,
                                             first: Vec<sound::Cue>,
                                             focus: &[bool]|
                             -> Result<(), String> {
                                dialogs::follow_focus(focus, &mut focused, |on| {
                                    if let Some((library, player)) = &mut *audio {
                                        player.focus(library, on, &mut *lines);
                                    }
                                });
                                let Some((library, player)) = &mut *audio else {
                                    return Ok(());
                                };
                                for cue in first {
                                    player.cue(library, ms, &cue, &mut *lines);
                                }
                                for (t, cue) in replay.take_cues(ms).map_err(unplayable)? {
                                    player.cue(library, t, &cue, &mut *lines);
                                    if options.cues.is_some() {
                                        cue_lines.push(format!("{ms} {}", sound::line(t, &cue)));
                                    }
                                }
                                player.service(library, &mut *lines);
                                Ok(())
                            };
                            let stop = stop_ns.map(|s| started.saturating_add(s));
                            let run = dialogs::host(
                                &mut *win,
                                &mut *dialog,
                                map,
                                mouse,
                                stop,
                                &mut serve,
                            )?;
                            let said = dialog.report().into_iter().chain(run.told.clone());
                            lines.extend(said.map(|l| format!("{t} ms: {l}")));
                            hosted(&mut start).enlisted.extend(run.enlisted.clone());
                            chat = dialog.chat_left();
                            drop(dialog);
                            Some(run)
                        }
                        Err(why) => {
                            let line =
                                format!("{t} ms: the {} dialog did not open: {why}", window.name());
                            // Its notice's OK would lose the creatures unseen (E24 M7's review,
                            // item 3): play ends with it told, the game's decision as it stands.
                            if let Some((_, Decision::ArmyDialog { mine: None, .. })) = decision {
                                return Err(line);
                            }
                            lines.push(line);
                            None
                        }
                    }
                };
                // Not opened (E24 M6 T8, design-m6 §6.50): the question's box, its window's
                // notice, in its place; the decision closed at its OK.
                if ran.is_none() {
                    hosted(&mut start).unopened.push((key.find, key.nth));
                    replay.window_failed(asked);
                    renew = true;
                    continue;
                }
                if let Some(run) = ran {
                    answered = true;
                    lines.push(format!(
                        "{t} ms: the {} dialog hosted, {} frames shown, {}",
                        window.name(),
                        run.frames,
                        if run.closed.is_some() {
                            "closed"
                        } else {
                            "not closed"
                        }
                    ));
                    mouse = run.pointer.or(mouse);
                    if run.quit {
                        end = End::Quit;
                        break 'run;
                    }
                    // A map Tavern's hire (E24 M6 T6c2a, design-m6 §6.35): the hired hero on
                    // the Tavern's visitable tile, the hero list, the treasury, as a town
                    // screen's heroes come out (`map_tavern_hire`'s `hero_place`, then
                    // `visit_and_update`'s lists and bars).
                    let changed = view_before.as_ref().zip(s.closing_view());
                    let changed = changed.filter(|(before, view)| {
                        h3_map_view::engine::others_changed(before, view, window.hero())
                    });
                    came = (changed.as_ref())
                        .map(|(before, view)| come_out(before, view, &[]))
                        .unwrap_or_default();
                    let after = changed.as_ref().map(|(before, view)| {
                        let rules = s.rules();
                        let creatures = Creatures::new(rules);
                        Arc::new(h3_map_view::engine::town_after(
                            (before, view, &[]),
                            (painter.art(), &tables.map.towns),
                            picks,
                            (rules, &creatures),
                        ))
                    });
                    if let Some(after) = &after {
                        lines.push(format!(
                            "{t} ms: the {} dialog's heroes: come {:?}, listed {:?}",
                            window.name(),
                            after.came.iter().map(|c| c.id).collect::<Vec<_>>(),
                            after.heroes.iter().map(|h| h.0).collect::<Vec<_>>(),
                        ));
                    }
                    let closing = Closing {
                        at: clock.ms(win.ticks_ns()),
                        point: mouse.unwrap_or(OFF),
                        told: None,
                        select: None,
                        after,
                        music: None,
                    };
                    closed_at = Some(closing.at);
                    if let Some(left) = chat {
                        replay.chat_left(closing.at, &left);
                        start.chat.left.push((closing.at, left));
                    }
                    let host = hosted(&mut start);
                    host.closed.push(t);
                    host.closes.push((t, closing.clone()));
                    replay.close_dialog(t, Some(closing));
                    mouse_again = true;
                    maker.recycle(next.take());
                    texture.held = None;
                    hw = None;
                    after_battle = true;
                }
            }
            // A window that closed its decision itself (the recruit dialog's purchase or Cancel,
            // the University's, the map Tavern's and the market's OK), or whose turn's end did:
            // no closing answer after it; else (the army dialog's, the meeting's) the notice's.
            answered = answered && settled(decision.map(|(_, d)| d), s.decision().as_ref());
            // Shown as a notice (E24 M5 T8, F3, R3-1): asked where the visit's find is told.
            let at = start.finds.get(key.find).map(|f| f.at);
            let noticed = |d: &Decision| {
                let hover = start.hover.as_deref();
                let asked = hover
                    .zip(at)
                    .and_then(|(h, at)| paint::asked_at(d, (h, at)));
                matches!(asked, Some((_, Ask::Notice(_))))
            };
            let answer = decision.and_then(|(_, d)| wire_answer(d, key.pick, noticed(d)));
            // How long the answer's reply takes in the loop (M5's follow-up, design §5.56).
            #[expect(
                clippy::disallowed_types,
                reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
            )]
            let answering = std::time::Instant::now();
            let refused = match answer {
                _ if answered => None,
                Some(answer) => s.answer(host_ms(win), answer)?,
                None => Some("no answer of the decision takes the button".to_owned()),
            };
            let (mut shown, levels) = match refused {
                Some(why) => {
                    lines.push(format!("{t} ms: the answer {:?} refused: {why}", key.pick));
                    let levels = start.finds.get(key.find).map(|f| f.levels.clone());
                    (Answer::default(), levels.unwrap_or_default())
                }
                None => {
                    let label = format!("play: colour {}'s view", s.colour());
                    let (record, live) = s.record()?;
                    let (_, finds) = paint::live_walks(
                        &mut painter,
                        (record, s.rules(), live),
                        (start.hover.as_deref(), &opened),
                        label,
                    )?;
                    let found = finds
                        .into_iter()
                        .find(|f| f.walk.is_some() && f.walk == walk);
                    // The Altar's level-ups (E24 M6 T6f) shown over its window: none again here.
                    let over = answered && matches!(window, Some(HostedWindow::Altar(_)));
                    // After a battle (E24 L4: a reward's army dialog) the reward's alone.
                    let fought = |f: &Found| after::levels(f).len() > f.levels.len();
                    let levels = (found.as_ref().filter(|_| !over))
                        .map(|f| match fought(f) {
                            true => after::levels(f).split_off(f.levels.len()),
                            false => f.levels.clone(),
                        })
                        .unwrap_or_default();
                    let at = found.as_ref().map(|f| f.at);
                    // The first question's answer as the visit's find lays it out; a next one's
                    // from the record alone.
                    let mut shown = match (nth, &start.hover, walk) {
                        (0, ..) => found.and_then(|f| f.ask).and_then(|q| match key.pick {
                            Pick::Yes => q.yes,
                            Pick::Second => q.second,
                            Pick::No => q.no,
                        }),
                        (_, Some(hover), Some(w)) => {
                            let label = format!("play: colour {}'s view", s.colour());
                            let (record, live) = s.record()?;
                            paint::live_reply(
                                &mut painter,
                                (record, s.rules(), live),
                                (hover, w, nth),
                                label,
                            )?
                        }
                        _ => None,
                    }
                    .unwrap_or_default();
                    // A question the engine holds open after it (a monster's flight after its
                    // offer declined): the answer's next, its answers the host's too.
                    let hover = start.hover.as_deref();
                    let (of, view) = ((walk, &mut opened), (hover, at));
                    let then = after::next_question(&mut painter, &*s, view, of)?;
                    shown.then = then.or(shown.then.take());
                    lines.push(format!(
                        "{t} ms: the answer {:?} taken: {} boxes, {} level-ups, in {} ms",
                        key.pick,
                        shown.boxes.len(),
                        levels.len(),
                        answering.elapsed().as_millis()
                    ));
                    (shown, levels)
                }
            };
            // The army dialog's moves (E24 M6 T1c2; since E24 M6 T4b4 the meeting's, its visitor's):
            // its hero's army as the seat's view holds it after the close, every slot (the
            // record's moves are no visit's events).
            if let Some(stacks) = army_hero.and_then(|hero| s.army(hero)) {
                let creatures = Creatures::new(s.rules());
                let army = by_slot(&stacks, &creatures);
                shown.gain.army = army;
                shown.gain.slotted = true;
                shown.gain.emptied = (0..7_u8)
                    .filter(|&k| army[usize::from(k)].is_none())
                    .fold(0, |mask, k| mask | (1 << k));
            }
            // The recruit dialog's purchases (E24 M6 T2b): the treasury's change as the engine
            // projects it after the close (the purchases are no visit's events), the resource
            // bar's order the handles'.
            if matches!(window, Some(HostedWindow::Recruit(_)))
                && let (Some(before), Some(after)) =
                    (&treasury_before, s.closing_view().map(|v| v.treasury))
            {
                for (slot, (b, a)) in
                    (shown.gain.resources.iter_mut()).zip(before.iter().zip(&after))
                {
                    *slot = i32::try_from(i64::from(*a) - i64::from(*b)).unwrap_or(0);
                }
            }
            // A question asked over the map (`opened::over`): no visit of the record's lays its
            // answer out, so the treasury's change by the view.
            if walk == Some(OPENED)
                && window.is_none()
                && shown.gain.resources == [0; 7]
                && let (Some(before), Some(after)) =
                    (&treasury_before, s.view().map(|v| v.treasury))
            {
                for (slot, (b, a)) in
                    (shown.gain.resources.iter_mut()).zip(before.iter().zip(&after))
                {
                    *slot = i32::try_from(i64::from(*a) - i64::from(*b)).unwrap_or(0);
                }
            }
            // An assembly that waited for the answer (E24 M6 T6h).
            gains.assemble(s, (host_ms(win), &mut *lines))?;
            // The visitor's status after the answer as the engine's facts give it (E24 M6 T3a,
            // MCL-Q65), shown with the answer's gain; an answer that begins a battle's after the
            // battle's rest (`fought_after`'s).
            if shown.fight.is_none() {
                paint::shown_late(&mut shown, status_of(s, visitor), None);
            }
            // What the answer gave completes a combination (E24 M6 T6h); a hosted window's own
            // gains are its own (the market's purchases, the meeting's drops).
            if army_hero.is_none() {
                let granted = (start.finds.get(key.find)).is_some_and(|f| painter.grants(f));
                gains.pose(&mut painter, s, Shown::Answer(&mut shown, granted))?;
            }
            // A battle the answer began (E24 M5 T6a, design §5.33): its first frame, which its
            // switch at the box's close fades in.
            let fight = shown.fight.as_ref().filter(|f| f.hidden.is_none());
            if let (Some(fight), Some(list)) = (fight, &live_battles) {
                lines.push(format!("{t} ms: the answer began a battle"));
                load_began = Some(report.late_us.len());
                loading = first_live(s, (list, audio.as_mut()), fight.battle);
            }
            hosted(&mut start).answers.push((key, shown.clone()));
            if let Some(found) = start.finds.get_mut(key.find) {
                found.levels.clone_from(&levels);
            }
            // The visit that goes on after a guard's answered (E24 L4: a monster on an entrance that
            // joined, or was let go).
            let gone = after::gone_on(&mut painter, &*s, (&start, &mut opened), walk)?;
            let status = status_of(s, visitor);
            let gone = gains.told(&mut painter, s, (gone, status))?;
            start.finds.extend_from_slice(&gone);
            replay.add_finds(&gone);
            if let (Some(n), Some(list)) = (after::begins(&gone), &live_battles) {
                load_began = Some(report.late_us.len());
                loading = first_live(s, (list, audio.as_mut()), n);
            }
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            replay.add_answer(asked, &shown, &levels);
            // A map Tavern's hired hero noted for its walks (E24 M6 T6c2a), the loop run to the
            // dialog's close that puts it on the map.
            if let Some(at) = closed_at.filter(|_| !came.is_empty()) {
                replay.at(at).map_err(unplayable)?;
                note_come_out(&mut ids, &replay.heroes(), &came);
            }
            renew = true;
            continue;
        }
        // A level-up's offer asked of the host (E24 M5 T4b): the session plays it; the levels the
        // engine opens after it are those after its level in the visit's find laid out again.
        if first == Some(Asked::Level)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.level_asked()
        {
            let t = asked.at;
            let offer = match asked.offer {
                0 => SkillOffer::First,
                _ => SkillOffer::Second,
            };
            // Another human's (E24 M5 T9b, `MCL-STUB-19` lifted: a defending human's after a two
            // humans' battle), answered through its seat: its next the engine's next decision.
            let held = s.held_level().map(|(_, colour)| colour);
            // The server's default took it first at its time's run-out (E24 M8 T6b3): not sent.
            // (A defended battle's is the viewer's hero's; its key names the other's walker.)
            let id =
                opened::leveler(&start, &ids, &opened, asked.hero).filter(|_| defending.is_none());
            let late = s.online() && held.is_none() && !s.level_open(id, asked.level);
            let refused = if late {
                Some("its time ran out: the server's default took it".to_owned())
            } else {
                s.answer(host_ms(win), WireAnswer::LevelUp { offer })?
            };
            // An assembly that waited for it (E24 M6 T6h).
            gains.assemble(s, (host_ms(win), &mut *lines))?;
            let next = match (refused, held) {
                (Some(why), _) if !late => {
                    lines.push(format!("{t} ms: the level-up's offer refused: {why}"));
                    Vec::new()
                }
                (_, Some(colour)) => {
                    let next = held_boxes(&mut painter, s, Some(asked.level))?;
                    lines.push(format!(
                        "{t} ms: colour {colour}'s level-up to level {} taken, {} more",
                        asked.level,
                        next.len()
                    ));
                    // One after a battle defended on a computer's turn (E24 L2).
                    defending = defending.filter(|_| !next.is_empty());
                    next
                }
                // A defended battle's (E24 M8 T6b1): its end's level-ups laid out again, those
                // after the one answered; else the visit's find's.
                (_, None) => {
                    let of = (asked.hero, id, asked.level);
                    let (next, _) = laid_after(&mut painter, s, (&start, &opened, defending), of)?;
                    let whose = if defending.is_some() {
                        "the defender's "
                    } else {
                        "the "
                    };
                    if defending.is_some() && !levels_hold(next.iter().map(|l| l.hosted)) {
                        defending = None;
                    }
                    lines.push(format!(
                        "{t} ms: {whose}level-up to level {} taken, {} more{}",
                        asked.level,
                        next.len(),
                        if late {
                            " (the server's default at its time's run-out)"
                        } else {
                            ""
                        }
                    ));
                    next
                }
            };
            // The last hosted level-up of a guards' battle's winner answered (E24 M5 T6e2, design
            // §5.37; since E24 M5 T8, F5, R5-3, a level after it with no decision taken at once,
            // GAM-BAT-008): the battle's rest laid out again from the record, the engine's reward
            // given.
            let last = !levels_hold(next.iter().map(|l| l.hosted));
            let of_battle = resting.map(|(battle, _)| battle);
            let mut asks_next = false;
            let fought = resting.take_if(|_| last);
            if let Some((battle, answered)) = fought {
                let view = (&mut painter, &mut start, &mut replay);
                let rest = (battle, visitor);
                if answered && let Some(then) = rested(s, view, &mut opened, &mut gains, rest)? {
                    asks_next = then;
                    lines.push(format!(
                        "{t} ms: the battle's rest laid out after its level-ups"
                    ));
                }
            }
            // The visit that goes on after the guard's battle (E24 L4), or after the level-up the game
            // held open as the view opened (R-l4-6).
            let left = last && opened::levels(&start, (asked.hero, asked.level));
            let walk = match fought {
                Some((battle, _)) => after::fought_by(&start, battle),
                None => left.then_some(OPENED),
            };
            if walk.is_some() {
                let gone = after::gone_on(&mut painter, &*s, (&start, &mut opened), walk)?;
                asks_next |= after::asks_on(None, &gone);
                let status = status_of(s, visitor);
                let gone = gains.told(&mut painter, s, (gone, status))?;
                start.finds.extend_from_slice(&gone);
                replay.add_finds(&gone);
                if let (Some(n), Some(list)) = (after::begins(&gone), &live_battles) {
                    load_began = Some(report.late_us.len());
                    loading = first_live(s, (list, audio.as_mut()), n);
                }
            }
            // The hero's status after the answer as the engine's facts give it (E24 M6 T3a,
            // MCL-Q65: a Leadership's morale, a Luck's luck), shown at the last level-up's close.
            let hero = ids
                .iter()
                .find(|&&(_, i)| i == asked.hero)
                .map(|&(id, _)| id);
            let rest = of_battle.and_then(|battle| after::rest_of(&start, battle));
            let view = s.view();
            let details =
                (view.as_ref().zip(hero)).and_then(|(v, h)| h3_map_view::gained::details(v, h));
            let status = status_of(s, hero).map(|shown| after::before_prize(rest, details, shown));
            let host = hosted(&mut start);
            host.levels.push(((asked.hero, asked.level), next.clone()));
            host.shown
                .extend(status.map(|status| ((asked.hero, asked.level), status)));
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            replay.add_level(&asked, &next, status);
            // What the game opened after the last level that the battle's rest does not ask (a won
            // garrison's exchange, a reward's army dialog, another hero's level), or the level
            // still open where its answer was refused: due at its close (`opened::over`).
            if last && !asks_next {
                let view = (&mut start, &mut replay, &ids[..]);
                let over = opened::over(&*s, &mut painter, view, &mut opened, (t, waits))?;
                if let Some((line, hero)) = over {
                    lines.push(line);
                    (visitor, fighter) = (hero.or(visitor), hero.or(fighter));
                }
            }
            renew = true;
            continue;
        }
        // A click on a Shipyard of the player's team asked of the host (E24 M6 T9, design-m6 §6.65,
        // `crate::shipyard_play`): what its use shows by the session's view (the click's change made
        // again from before it).
        if first == Some(Asked::Shipyard)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.shipyard_asked()
        {
            let t = asked.at;
            let id = (ids.iter()).find(|&&(_, i)| Some(i) == asked.hero);
            let object = (start.hover.as_deref())
                .and_then(|h| h.base(asked.tile))
                .and_then(|tile| tile.object);
            let used = shipyard_play::used(
                (&mut painter, &tables.texts),
                &*s,
                (asked.tile, object),
                id.map(|h| h.0),
            )?;
            lines.push(match &used {
                Some((_, used)) => format!("{t} ms: the Shipyard clicked: {:?}", used.own.visit),
                None => format!("{t} ms: no Shipyard at {:?}", asked.tile),
            });
            let told = used.map(|(found, used)| {
                start.finds.push(found.clone());
                let find = start.finds.len() - 1;
                shipyards.insert(find, used);
                (find, found)
            });
            let place = told.as_ref().map(|(find, _)| *find);
            hosted(&mut start).shipyards.push((t, place));
            replay.add_shipyard(&asked, told.as_ref().map(|(_, found)| found));
            renew = true;
            continue;
        }
        // Space's revisit asked of the host (E24 M5 T4b, design §5.27): the session plays the
        // engine's `Revisit`; taken, the find its visit tells from the record (the key's change
        // made again from before it), refused or telling nothing, nothing.
        if first == Some(Asked::Revisit)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.revisit_asked()
        {
            let t = asked.at;
            let id = ids
                .iter()
                .find(|&&(_, i)| i == asked.stand.hero)
                .map(|&(id, _)| id);
            // How long the revisit's reply takes in the loop (M5's follow-up, design §5.56).
            #[expect(
                clippy::disallowed_types,
                reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
            )]
            let revisiting = std::time::Instant::now();
            visitor = id;
            gains.begin(s, id, (host_ms(win), &mut *lines))?;
            let refused = match id {
                Some(id) => s.revisit(host_ms(win), id)?,
                None => Some("no hero of the view's there".to_owned()),
            };
            let found = match refused {
                Some(why) => {
                    lines.push(format!("{t} ms: Space's visit refused: {why}"));
                    None
                }
                None => {
                    let key = REVISIT + revisits;
                    revisits += 1;
                    if let Some(decision) = s.decision().filter(asks) {
                        opened.push((key, decision));
                    }
                    let label = format!("play: colour {}'s view", s.colour());
                    let (record, live) = s.record()?;
                    let (_, finds) = paint::live_walks(
                        &mut painter,
                        (record, s.rules(), live),
                        (start.hover.as_deref(), &opened),
                        label,
                    )?;
                    // Its visit's find, by its own key, with the visitor's status after it (E24
                    // M6 T3a).
                    let status = status_of(s, visitor);
                    let mut found = finds
                        .into_iter()
                        .find(|f| f.walk == Some(key))
                        .map(|mut f| {
                            f.gain.shown = status.filter(|_| f.fight.is_none());
                            f
                        });
                    if let Some(found) = found.as_mut().filter(|f| f.ask.is_none()) {
                        gains.pose(&mut painter, s, Shown::Found(found))?;
                    }
                    lines.push(format!(
                        "{t} ms: Space's visit taken, {}, in {} ms",
                        if found.is_some() {
                            "its find told"
                        } else {
                            "nothing told"
                        },
                        revisiting.elapsed().as_millis()
                    ));
                    found
                }
            };
            let told = found.as_ref().map(|f| {
                start.finds.push(f.clone());
                start.finds.len() - 1
            });
            hosted(&mut start).revisits.push((asked.stand, told));
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            replay.add_revisit(&asked, found.as_ref());
            renew = true;
            continue;
        }
        // A dig asked of the host (E24 L8, `crate::screens_play::dig`): the session plays the
        // engine's `Dig`; what it tells, taken or refused, the loop's.
        if first == Some(Asked::Dig)
            && let Some(s) = session.as_deref_mut()
            && let Some(asked) = replay.dig_asked()
        {
            let t = asked.at;
            let id = (ids.iter().find(|&&(_, i)| i == asked.stand.hero)).map(|&(id, _)| id);
            let told = match id {
                Some(id) => s.dig(host_ms(win), id)?,
                None => Err(Undug::Other("no hero of the view's there".to_owned())),
            };
            lines.push(match &told {
                Ok(_) => format!("{t} ms: the hero dug"),
                Err(why) => format!("{t} ms: the dig refused: {why:?}"),
            });
            let mut seen = timeline::Sighted::default();
            let mut left = (0, false);
            if told.is_ok() {
                let label = format!("play: colour {}'s view", s.colour());
                let (record, live) = s.record()?;
                paint::live_told(&mut painter, (record, s.rules(), live), label)?;
                if let Some(grown) = painter.grown()? {
                    start.tell(&grown);
                    replay.tell(&grown);
                }
                for facts in &painter.loose()[learnt..] {
                    seen.add(facts.clone());
                }
                learnt = painter.loose().len();
                let view = s.view();
                let heroes = view.iter().flat_map(|v| &v.adventure.heroes);
                let own = heroes
                    .filter(|h| Some(h.id) == id)
                    .find_map(|h| h.own.as_ref());
                left = own.map_or(left, |own| {
                    (
                        i32::try_from(own.movement).unwrap_or(i32::MAX),
                        own.can_move,
                    )
                });
            }
            let name = Some(layout.dig.sound.as_str());
            let sample = waited(audio.as_ref(), name, options.sounds);
            let mut lay = |text: &str| painter.plain(text);
            let dig = screens_play::dig(&told, &tables.texts, &mut lay, (seen, sample, left))?;
            let dig = Arc::new(dig);
            hosted(&mut start).screens.dug.push((t, Arc::clone(&dig)));
            replay.add_dig(&asked, &dig);
            renew = true;
            continue;
        }
        // The selected hero's reach asked of the host where it stands (E24 M5 T4a): the session's
        // `Moves` answer, a click's paths and the cursor's costs (none: no tile reached).
        if first == Some(Asked::Reach)
            && let Some(s) = session.as_deref_mut()
            && let Some((t, stand)) = replay.reach_asked()
        {
            let id = ids
                .iter()
                .find(|&&(_, i)| i == stand.hero)
                .map(|&(id, _)| id);
            let moves = match id {
                Some(id) => s.moves(id)?,
                None => Some(None),
            };
            // Not answered yet (E24 M8 T5a: a server's): the window draws on and asks again at
            // its next pass, soon.
            if let Some(moves) = moves {
                let (mut reach, line) = reach_of(t, moves.as_ref(), &tables.map.walk.arrows)?;
                reach.cut = (id.zip(s.view()))
                    .is_some_and(|(id, view)| h3_map_view::engine::cut(&view, id, s.rules()));
                lines.push(line);
                let reach = Arc::new(reach);
                // What its hints read with the hero there (E24 L1, `MCL-STUB-23` lifted).
                let learnt = (id.zip(s.view()))
                    .and_then(|(id, view)| painter.learnt(&view, id, s.rules()))
                    .map(Arc::new);
                if let Some(learnt) = learnt {
                    hosted(&mut start).hints.push((stand, Arc::clone(&learnt)));
                    replay.add_hints(stand, &learnt);
                }
                hosted(&mut start).reaches.push((stand, Arc::clone(&reach)));
                // Asked as the view opened, the mouse over the map (E24 M8 T8a): the frame at 0, not
                // shown yet, made with it.
                if t == 0 {
                    (replay.start_again(rules.clone(), &start))
                        .map_err(|why| unplayable((0, why)))?;
                } else {
                    replay.add_reach(t, stand, &reach);
                }
                renew = true;
                continue;
            }
            polls = true;
        }
        // A redraw asked for (the window's contents may be lost): whatever this turn presents is
        // uploaded whole, and the frame shown is presented again when nothing new is (E24 M3 T7's
        // review, F2-5: a frame due in the same turn took the redraw's place, in part or not at
        // all).
        if redraw {
            texture.held = None;
        }
        let mut presented = false;
        // A hidden battle's spoils' question answered (E24 L4, [`Gains::spoiled`]): its assembly
        // played, the hero's status with it ([`spoiled`]).
        if let Some(s) = session.as_deref_mut()
            && let Some(answer) = replay.hidden_asked()
            && gains.spoil(s, &answer, &mut *lines)
        {
            replay.add_hidden_answer(&answer);
            start.add_hidden_answer(&answer);
            // In its player's own turn at once; another's yes waits for it.
            let (view, at) = ((&mut start, &mut replay), (answer.at, host_ms(win)));
            spoiled(s, &mut gains, view, at, &mut *lines)?;
            maker.recycle(next.take());
            continue;
        }
        // A hidden battle of the viewer's (E24 M8 T6c, design-m8 §8.39, *provisional*): no battle
        // hosted; at each pass the human's answer the map gave played and a question the host
        // asked laid out over the map (`hidden::pass`, the frames made ahead made again); once
        // over, its return as a shown battle's below, its result window over the map in place of
        // the switch.
        let hidden_over = match (session.as_deref_mut(), replay.battle_asked(), &hidden_texts) {
            (Some(s), Some(asked), Some(texts))
                if asked.hidden && asked.at <= ms && pending.is_empty() =>
            {
                // Its first pass (E24 M8 T9, R6-4): a hot seat's turn's timer held through it, the
                // time it had at the hand-over kept for its return.
                if hidden_since.is_none_or(|(n, _)| n != asked.battle) {
                    let left = (s.hidden_battle(host_ms(win), asked.battle))
                        .then(|| replay.timer_rest(asked.at))
                        .flatten();
                    hidden_since = Some((asked.battle, left));
                    if left.is_some()
                        && let Some(turn) = start.clock.as_mut()
                    {
                        turn.holds.push((asked.at, None));
                        replay.timer_hold(asked.at);
                    }
                }
                let before = (
                    replay.hidden_asked(),
                    start.host.as_ref().map(|h| h.hidden.len()),
                );
                let over = crate::hidden::pass(
                    s,
                    (&mut painter, texts),
                    (&mut start, &mut replay),
                    asked,
                    ms,
                    &mut *lines,
                )?;
                let after = (
                    replay.hidden_asked(),
                    start.host.as_ref().map(|h| h.hidden.len()),
                );
                if before != after {
                    maker.recycle(next.take());
                }
                over
            }
            _ => false,
        };
        // A battle of the viewer's in play the map hands over (E24 M5 T6a, design §5.33,
        // *provisional*): where the record player hands a record's over (a walk's end's plain cut,
        // a switch's battle whole), before the map's frame at that millisecond, the session's seat
        // hosted live in the window through the battle client (`battles::host_game`: the
        // session's host pass before each of its passes), its sound on the host's as a record's,
        // to its result window's OK; then the session's clock released (MCL-Q75 (b)), the record
        // read again and the battle's result laid out from it (`fought_after`), kept with the
        // host's facts and given to the replay (the walk's or the answer's rest laid out again,
        // the loop run again from before the hand-over), a switch's battle closed in that
        // millisecond (`Action::BattleClosed`, as the record player closes a record's); the map's
        // clock on from there as if the battle took none.
        if let (Some(s), Some(list)) = (session.as_deref_mut(), &mut live_battles)
            && let Some(asked) = replay.battle_asked()
            && asked.at <= ms
            && pending.is_empty()
            && next.as_ref().is_none_or(|f| f.change.t >= asked.at)
            && (!asked.hidden || hidden_over)
        {
            let t = asked.at;
            let paused = clock.paused();
            // The map's chat goes on over the battlefield (E24 M8, design-m8 §8.55), with the
            // viewer's side's chess clock's warnings and run-out in it (T6b2, §8.37).
            let mut talk: Option<Talk<'_>> = None;
            // A hidden battle (E24 M8 T6c): nothing hosted, its end come.
            let (sound, shown) = if asked.hidden {
                let shown = battles::Shown {
                    outcome: Some("hidden".to_owned()),
                    ..battles::Shown::default()
                };
                (None, shown)
            } else {
                let Some(seat) = s.battle(host_ms(win), asked.battle) else {
                    // Its record told anew since this pass's start (E24 M8 T8a): left at the next.
                    if s.reopens() {
                        continue 'run;
                    }
                    return Err(format!(
                        "{t} ms: the map handed over a battle the session does not hold (the record's \
                     events {})",
                        asked.battle
                    ));
                };
                let sound = audio.as_mut().and_then(|(library, player)| {
                    if paused {
                        player.pause(false);
                    }
                    player.lend(library, &mut *lines)
                });
                list.book = (s.book_memory()).unwrap_or_else(|| BookMemory::new(options.bugs));
                let run = battles::Run {
                    unattended,
                    by_hand: options.by_hand,
                    drawn_cursor: !look.hardware,
                    stop_ns: stop_ns.map(|s| started.saturating_add(s)),
                };
                let art = &tables.map.clock;
                let samples = (audio.as_ref())
                    .map_or_else(battles::Samples::new, |(library, _)| {
                        talk::samples(art, |name| library.sample(name).cloned())
                    });
                let viewing = viewing(s, asked.battle);
                let chat = talk.insert(Talk::new(
                    s,
                    (&tables.texts, art, &samples),
                    (&replay.chat(), t),
                    host_ms(win),
                ));
                let mut serve =
                    |seat: &mut GameSeat, now: u64, typed| chat.pass(s, (seat, now), typed);
                // The frames shown since its load began, and the latest of them (M5's follow-up,
                // design §5.56: no freeze for loading content).
                if let Some(from) = load_began.take() {
                    let since = report.late_us.get(from..).unwrap_or_default();
                    lines.push(format!(
                    "{t} ms: since the battle's load began {} frames shown, the latest {} µs late",
                    since.len(),
                    since.iter().max().copied().unwrap_or(0)
                ));
                }
                // What its first frame loaded (E24 M5 T12b), if it is this battle's; a load not done
                // yet waited for (M5's follow-up, design §5.56).
                if let Some(load) = loading.take() {
                    ahead = loaded(load, t, &mut painter, &mut *lines)?;
                }
                let loaded = ahead
                    .take()
                    .filter(|(n, _)| *n == asked.battle)
                    .map(|(_, a)| a);
                // The spell book's one memory (0x684B40): the map's book as the battle's finds it,
                // and the battle's as the map's finds it after.
                let hosted = battles::host_game(
                    &mut *win,
                    list,
                    (asked.battle, seat, loaded, viewing),
                    &mut serve,
                    (sound, run),
                    &samples,
                    &mut *lines,
                )?;
                s.keep_book(list.book);
                hosted
            };
            // A plain cut's return (a battle no find tells) plays the loops and the map's track
            // again (E24 M5 T6a, design §5.24, §5.33); a switch's the map's return does.
            if let (Some((library, player)), Some(sound)) = (&mut *audio, sound) {
                if asked.switch {
                    player.take_back(sound);
                } else {
                    for cue in player.take_back_cut(sound, library, &mut *lines) {
                        if options.cues.is_some() {
                            cue_lines.push(format!("{t} {}", sound::line(t, &cue)));
                        }
                    }
                }
                if paused {
                    player.pause(true);
                }
            }
            // With the mouse it hands back (E24 M5 T11a: the map's cursor after a battle, none
            // outside the window).
            if asked.hidden {
                lines.push(format!(
                    "{t} ms: the hidden battle's end came at {ms} ms, nothing hosted"
                ));
            } else {
                lines.push(format!(
                    "{t} ms: the battle hosted, {} frames shown, {}, the mouse at {}",
                    shown.frames,
                    shown
                        .outcome
                        .as_ref()
                        .map_or_else(|| "not closed".to_owned(), |o| format!("closed: {o}")),
                    shown
                        .pointer
                        .map_or_else(|| "none".to_owned(), |(x, y)| format!("{x}, {y}"))
                ));
                // The system's cursor as the battle left it (E24 M5 T12c: the map's cursor unseen
                // after a battle on Windows, not reproduced): the first map frame after it tells the
                // map's again.
                lines.push(format!(
                    "{t} ms: the battle left the hardware cursor {}, {}",
                    if win.hardware_cursor() {
                        "made"
                    } else {
                        "none"
                    },
                    if win.cursor_visible() {
                        "shown"
                    } else {
                        "hidden"
                    }
                ));
            }
            cursor_after = look.hardware();
            // The window quit, or an unattended run's end, during it: the engine's battle stays
            // open, play ends.
            if shown.quit {
                end = End::Quit;
                break 'run;
            }
            if shown.outcome.is_none() && !shown.left {
                break 'run;
            }
            // The chat as the battle leaves it, the map's from its hand-over on.
            if let Some(talk) = &talk {
                let left = talk.left(host_ms(win));
                replay.chat_left(t, &left);
                start.chat.left.push((t, left));
            }
            let runs = !shown.left && s.returned(host_ms(win))?;
            thinking.fought(win.ticks_ns());
            // The view opened again (E24 M8 T8a): the battle, still open, is fought before it.
            if let Some(line) = left_anew(s, &replay, t, host_ms(win)) {
                lines.push(line);
                break 'run;
            }
            // A hidden battle's result window over the map (E24 M8 T6c, design-m8 §8.39): laid out
            // from its first and last snapshot in the record, shown from now.
            let words = hidden_texts.as_ref().zip(result_videos.as_ref());
            let mut hidden = match (&army_sources, &result_layout, words, asked.hidden) {
                (Some((battle_tables, _)), Some(layout), Some((texts, videos)), true) => {
                    let sources = (battle_tables, layout, texts, videos);
                    crate::hidden::fought(s, &mut painter, sources, asked.battle, ms)?
                }
                _ => None,
            };
            // The combinations a beaten hero's artifacts complete, asked before it (E24 L4).
            if let Some(hidden) = &mut hidden
                && let Some((hero, taken)) = crate::hidden::spoils(s, asked.battle)?
            {
                let host = start.host.iter().flat_map(|h| &h.hidden);
                let told = host.filter(|(b, _)| *b == asked.battle).count();
                let of = (asked.battle, told, ms);
                hidden.asks = gains.spoiled(&mut painter, s, (hero, &taken), of)?;
            }
            // The turn's time the battle took on a server's clock (E24 M8 T6a, design-m8 §8.35:
            // it runs on through a battle against monsters, SRV-Q31): the view's timer moved on
            // by it at the hand-over, kept for the headless check as the host's other facts. A
            // battle against another player's side stopped it (E24 M8 T6b2, SRV-Q32): resumed at
            // its end with what it had left once the map is back (`level_pass`; the original's,
            // §8.68).
            let ran = s.battle_ran(host_ms(win));
            let stopped = talk.as_ref().is_some_and(Talk::against_a_player);
            let left = stopped.then(|| s.turn_left(host_ms(win))).flatten();
            if let Some(left) = left {
                lines.push(format!(
                    "{t} ms: the turn's timer stopped through the battle against another player's \
                     side: {left} ms left at the return, {} ms of it run since the battle's end",
                    ran.unwrap_or(0)
                ));
            }
            if let Some(ran) = ran.filter(|&ms| ms > 0) {
                if left.is_none() {
                    lines.push(format!(
                        "{t} ms: the battle took {ran} ms of the turn's time"
                    ));
                }
                replay.timer_ran(asked.battle, ran);
                if let Some(turn) = start.clock.as_mut() {
                    turn.ran.push((asked.battle, ran));
                }
            }
            // A hot seat's turn's timer held through its hidden battle runs again (E24 M8 T9,
            // R6-4), with what it had at the hand-over.
            if let Some((_, Some(left))) = hidden_since.take_if(|(n, _)| *n == asked.battle)
                && let Some(turn) = start.clock.as_mut()
            {
                turn.holds.push((ms, Some(left)));
                replay.timer_resume(ms, left);
            }
            // A battle the viewer defended (E24 M8 T6b1, design-m8 §8.36): its end laid out from
            // the record and given before the battle's result (the attack under way takes it),
            // kept for the headless check; its level-ups the view's to ask, on their own time (E24
            // M8 T6b3: their warnings and run-out by the window's pass, `level_pass`).
            let defended = start
                .turns
                .iter()
                .flat_map(|n| &n.walks)
                .any(|w| w.defends.iter().any(|d| d.battle == asked.battle));
            if defended {
                let label = format!("play: colour {}'s view", s.colour());
                let (record, live) = s.record()?;
                let mut end = paint::live_defended(
                    &mut painter,
                    (record, s.rules(), live),
                    asked.battle,
                    label,
                )?
                .ok_or_else(|| {
                    format!(
                        "{t} ms: the battle the viewer defended (the record's events {}) \
                                 is not over in its record",
                        asked.battle
                    )
                })?;
                lines.push(format!(
                    "{t} ms: the defended battle's end laid out: won by {}, {} level-ups, {} heroes \
                     off the map, {} flags",
                    end.winner,
                    end.levels.len(),
                    end.lost.len(),
                    end.flags.len()
                ));
                // Another human's here (E24 L2): its record tells its level-up, not the view's.
                if end.levels.is_empty() {
                    end.levels = held_boxes(&mut painter, s, None)?;
                }
                // A hidden one's result window over the waiting view (E24 M8 T6c).
                crate::hidden::end(&mut end.hidden, hidden.as_ref(), ms);
                if levels_hold(end.levels.iter().map(|l| l.hosted)) {
                    lines.push(format!(
                        "{t} ms: the defender's level-up to level {} asked in the view",
                        end.levels.first().map_or(0, |l| l.level)
                    ));
                    defending = Some(asked.battle);
                }
                start.add_defended(&end);
                replay.add_defended(&end);
            }
            let mut fought = if defended {
                None
            } else {
                fought_after(&mut painter, s, (&start, &mut opened), asked.battle)?
            };
            // A hidden one's result window over the map (E24 M8 T6c).
            if let Some(fought) = &mut fought {
                crate::hidden::end(&mut fought.fight.hidden, hidden.as_ref(), ms);
            }
            // A defending human's level-up it left holding the game (E24 M5 T9b, design §5.42,
            // `MCL-STUB-19` lifted): asked at the map's return before the loser's leave, its box
            // the find's fight's; with no find of the battle, asked over the map (`opened::over`).
            if let Some(fought) = &mut fought {
                fought.fight.defender_levels = held_boxes(&mut painter, s, None)?;
                if let Some((leveled, colour)) = s.held_level() {
                    lines.push(format!(
                        "{t} ms: colour {colour}'s level-up to level {} asked in the view",
                        leveled.up.level
                    ));
                }
                // A network game's wait for the defending human's level-up (E24 M8 T6b3,
                // design-m8 §8.38: `adventure_battle` 0x4AE3DA): its box at the return, before
                // the loser's leave, over a creature drawn as the original draws it (MCL-Q109),
                // until the server's clock no longer says the game waits.
                if s.level_wait()
                    && let Some((battle_tables, _)) = &army_sources
                    && let Some(def) = wait_creature(battle_tables, win.ticks_ns())
                {
                    fought.fight.defender_wait = Some(painter.wait_box(&def)?);
                    lines.push(format!(
                        "{t} ms: the wait for another player's level-up shown (its creature's \
                         {def})"
                    ));
                }
            }
            // A battle's rest waits for the winner's hosted level-ups (E24 M5 T6e2; since E24 M5
            // T8, F5, R5-3, only where one is hosted): a guards' laid out again once the last is
            // answered.
            let mut follows = Vec::new();
            resting = fought
                .as_ref()
                .filter(|f| levels_hold(f.levels.iter().map(|l| l.hosted)))
                .map(|f| (asked.battle, after::rest(f).is_some()));
            if resting.is_none() {
                // The visit that goes on after the guard's battle (E24 L4).
                let walk = after::fought_by(&start, asked.battle);
                follows = after::gone_on(&mut painter, &*s, (&start, &mut opened), walk)?;
                if let Some(n) = after::begins(&follows) {
                    load_began = Some(report.late_us.len());
                    loading = first_live(s, (&*list, audio.as_mut()), n);
                }
            }
            // Its army as the seat's frames told it (since E24 M8 T3d its `GameArmies`), a find's
            // fight's and since E24 M5 T8 (F5, R5-2) a plain cut's.
            let creatures = Creatures::new(s.rules());
            let army = fighter
                .and_then(|hero| s.army(hero))
                .map(|stacks| by_slot(&stacks, &creatures));
            if let Some(fought) = &mut fought {
                fought.fight.army = army.or(fought.fight.army);
                let view = s.view();
                let own = (view.as_ref().zip(fighter))
                    .and_then(|(v, hero)| v.heroes.iter().find(|h| h.id == hero));
                fought.fight.mana = own
                    .and_then(|h| h.details.as_ref())
                    .map(|d| i32::from(d.mana));
                // The visitor's status after the battle's rest (E24 M6 T3a: a guarded artifact's
                // skills), shown with the rest's gain.
                let own = fought.fight.wake.rest.as_deref_mut();
                if let Some(answer) = fought.answer.as_mut().or(own) {
                    let after = fought.fight.after;
                    paint::shown_late(answer, status_of(s, visitor), Some(after));
                    // What the guards' reward completes (E24 M6 T6h).
                    let granted = gain_play::of_battle(&start, asked.battle, &painter);
                    gains.pose(&mut painter, s, Shown::Answer(answer, granted))?;
                } else {
                    // Without one (another player's hero beaten) what the battle gave alone.
                    fought.fight.wake.gain.shown = status_of(s, visitor);
                }
            }
            let status = status_of(s, visitor);
            let follows = gains.told(&mut painter, s, (follows, status))?;
            start.finds.extend_from_slice(&follows);
            replay.add_finds(&follows);
            let stacks: Vec<_> = army.iter().flatten().flatten().collect();
            lines.push(format!(
                "{t} ms: the battle's result laid out: {}",
                fought.as_ref().map_or_else(
                    || format!("no find of it, the map as folded, the army {stacks:?}"),
                    |f| format!(
                        "won by {}, {:?}, the army {stacks:?}",
                        f.fight.winner, f.fight.after
                    )
                )
            ));
            start.add_battle(asked.battle, fought.as_ref(), army);
            // What play's view was told since (E24 M8 T2b3b2), grafted on from 0.
            if let Some(grown) = painter.grown()? {
                start.tell(&grown);
                replay.tell(&grown);
            }
            // The volumes as the battle's combat options left them (E24 M8, design-m8 §8.53), before
            // the map's return looks for its surroundings.
            if let (Some((library, player)), Some(levels)) = (&mut *audio, s.volumes()) {
                player.set_volumes(library, levels, &mut *lines);
            }
            options::closed((&mut start, &mut replay), t, s.settings());
            replay.add_battle(asked, fought.as_ref(), army);
            // What the battle left open that no box of the view asks (a plain cut's levels, a won
            // garrison's exchange, a reward's army dialog): due once the map is back
            // (`opened::over`; E24 M7's review, item 3).
            let asks = after::asks_on(fought.as_ref().and_then(after::rest), &follows)
                || (fought.as_ref()).is_some_and(|f| !f.fight.defender_levels.is_empty());
            if resting.is_none() && !asks && !defended {
                let view = (&mut start, &mut replay, &ids[..]);
                let over = opened::over(&*s, &mut painter, view, &mut opened, (t, waits))?;
                if let Some((line, hero)) = over {
                    lines.push(line);
                    (visitor, fighter) = (hero.or(visitor), hero.or(fighter));
                }
            }
            if asked.switch && !asked.hidden {
                // Its last frame, which the switch's fade out fades.
                if let Some(last) = &shown.last {
                    painter.battle_frame(asked.battle, true, last.clone());
                }
                replay.give(t, Action::BattleClosed);
            }
            // The assemblies answered yes over the battle's screen (E24 design-m6 §6.48).
            let view = (&mut start, &mut replay);
            spoiled(s, &mut gains, view, (t, host_ms(win)), &mut *lines)?;
            maker.recycle(next.take());
            let has_focus = win.focused();
            if has_focus != focused
                && let Some((library, player)) = &mut *audio
            {
                player.focus(library, has_focus, &mut *lines);
            }
            focused = has_focus;
            // A hidden battle's mouse the map's still (E24 M8 T6c).
            if !asked.hidden {
                mouse = Some(mouse_after(shown.pointer, look.frame));
                mouse_again = true;
            }
            // The battle's end passed the turn on (a player left with no hero and no town). Over
            // a server (E24 M8 T6a, design-m8 §8.35) the view lives on: a turn whose time ran out
            // in the battle (the server's computer played it out) shows the expiry's box at the
            // next pass, its close an End Turn that waits.
            if !runs && !s.online() && !s.waits() {
                s.leave();
                lines.push(format!("{t} ms: the battle's end passed the turn on"));
                break 'run;
            }
            // A battle defended in another player's turn (E24 M8 T6b1): the view waits on
            // through that turn, the level-up it asks aside.
            if !runs && waits {
                lines.push(format!(
                    "{t} ms: the defended battle returned: the view waits on"
                ));
            } else if !runs {
                lines.push(format!(
                    "{t} ms: the battle's end passed the turn on: the view waits"
                ));
            }
            // The next battle against the viewer told meanwhile (E24 M8 T8a: a server's computer
            // attacks again before the first returned), its first frame loaded now.
            if defended && let Some(n) = unloaded(&start, &defends) {
                lines.push(format!(
                    "{t} ms: a battle against the viewer told (the record's events {n})"
                ));
                defends.push(n);
                load_began = Some(report.late_us.len());
                loading = first_live(s, (list, audio.as_mut()), n);
            }
            // A hidden battle's boxes stood on the map's clock (E24 M8 T9, R6-4): it goes on from
            // now, its result window due at once.
            if !asked.hidden {
                clock.seek(win.ticks_ns(), t);
                returned = Some(t);
            }
            hw = None;
            (renew, after_battle) = (true, true);
            continue 'run;
        }
        // A battle the map handed over (E24 M4 T5b1, design §5.20, *provisional*): a walk's end's
        // and a plain answer's as a cut, a switch's where it shows the battle whole (T5b2, design
        // §5.21: the map's fades). Hosted before the map's frame at its millisecond, its sound on
        // the host's (the device running for it while the map is paused: E24 M4 T6, R5-13); then
        // the map's clock on from that millisecond, as if the battle took none (the harness's
        // battle step's way, design §5.19), the cursor and the whole frame set again, the next
        // frame made again (R5-7: a switch's change at that millisecond, closed there by the
        // record player, is its fade out's first, the battle's last frame), the focus and the
        // mouse as the battle left them (R5-5).
        // The next of a walk's (one the viewer defends on its attacker's too, E24 L12) and an
        // answer's, the walk's first in the same millisecond.
        let walk = replay.battles().get(handed.0).copied();
        let answer = answered.get(handed.1).copied();
        let due_battle = match (walk, answer) {
            (Some(w), Some(a)) if a.0 < w.0 => Some((a, false)),
            (Some(w), _) => Some((w, true)),
            (None, a) => a.map(|a| (a, false)),
        };
        if let Some(list) = &mut battles
            && let Some(((t, n), walked)) = due_battle
            && t <= ms
            && pending.is_empty()
            && next.as_ref().is_none_or(|f| f.change.t >= t)
        {
            if walked {
                handed.0 += 1;
            } else {
                handed.1 += 1;
            }
            hosting.due += 1;
            let Some(k) = list.began(n) else {
                lines.push(format!(
                    "battle at {t} ms (the record's events {n}): none of the record's {} opens after \
                     it; not shown",
                    list.len()
                ));
                continue 'run;
            };
            let paused = clock.paused();
            let sound = audio.as_mut().and_then(|(library, player)| {
                if paused {
                    player.pause(false);
                }
                player.lend(library, &mut *lines)
            });
            let run = battles::Run {
                unattended,
                by_hand: false,
                drawn_cursor: !look.hardware,
                stop_ns: stop_ns.map(|s| started.saturating_add(s)),
            };
            let viewing = start.viewing(n);
            let (sound, shown) =
                battles::host(&mut *win, list, (k, viewing), sound, run, &mut *lines)?;
            // A plain cut's return (an answer's battle, a walk's no switch handed over) plays the
            // loops and the map's track again (E24 M5 T6a, design §5.24, §5.33); a switch's the
            // map's return does.
            if let (Some((library, player)), Some(sound)) = (&mut *audio, sound) {
                if walked && replay.switched(n) {
                    player.take_back(sound);
                } else {
                    for cue in player.take_back_cut(sound, library, &mut *lines) {
                        if options.cues.is_some() {
                            cue_lines.push(format!("{t} {}", sound::line(t, &cue)));
                        }
                    }
                }
                if paused {
                    player.pause(true);
                }
            }
            hosting.closed += usize::from(shown.outcome.is_some());
            // A switch's battle (E24 M4 T5b2, design §5.21): its last frame faded out (the
            // record player closed it at this millisecond, R5-3), the frame made before it
            // made again.
            if let Some(last) = &shown.last {
                painter.battle_frame(n, true, last.clone());
            }
            maker.recycle(next.take());
            // The focus as it stands: the battle told its host's sound each change; the map's
            // own lanes told the last (none plays: lent, they stopped).
            let has_focus = win.focused();
            if has_focus != focused
                && let Some((library, player)) = &mut *audio
            {
                player.focus(library, has_focus, &mut *lines);
            }
            focused = has_focus;
            mouse = Some(mouse_after(shown.pointer, look.frame));
            mouse_again = true;
            lines.push(format!(
                "battle {} at {t} ms: {} frames shown, {}",
                k + 1,
                shown.frames,
                shown
                    .outcome
                    .map_or_else(|| "not closed".to_owned(), |o| format!("closed: {o}"))
            ));
            if shown.quit {
                end = End::Quit;
                break 'run;
            }
            clock.seek(win.ticks_ns(), t);
            returned = Some(t);
            hw = None;
            (renew, after_battle) = (true, true);
            continue 'run;
        }
        // A later change may be due already: the latest is shown instead; if it shows what shows,
        // nothing new is presented (a redraw still is).
        let held_due = hold.is_none_or(|(due, _)| win.ticks_ns() >= due);
        // Nothing past the end of a walk's step whose next is a moment late (L7).
        let ms = held_at.map_or(ms, |at: u32| ms.min(at.saturating_sub(1)));
        // A question the loop's run to the clock asks the host (E24 M5 T4a: a walk, a reach;
        // since E24 M6 T5f2 a cast's target) is answered before a change at or after it is shown.
        if session.is_some() && next.as_ref().is_some_and(|f| f.change.t <= ms) {
            replay.at(ms).map_err(unplayable)?;
            if replay.walk_asked().is_some()
                || replay.reach_asked().is_some()
                || replay.answer_asked().is_some()
                || replay.level_asked().is_some()
                || replay.revisit_asked().is_some()
                || replay.learnt_asked().is_some()
                || replay.shipyard_asked().is_some()
                || replay.dig_asked().is_some()
                || replay.target_asked().is_some()
                // A way past today's reach where the host answers at once (E24 L7: a late window showed
                // the cursor without it for a frame).
                || !way_out && replay.ways_asked().is_some()
            {
                renew = true;
                continue;
            }
        }
        if let Some(mut d) = next.take_if(|f| f.change.t <= ms && held_due) {
            // A change holding draws (E24 M4 T1b2): each shown first, the map's clock held at its
            // millisecond, the change itself last.
            if d.held.is_none() && !d.change.held.is_empty() {
                let mut own = d.change.clone();
                pending = std::mem::take(&mut own.held)
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| (c, Some(i)))
                    .collect();
                pending.push_back((own, None));
                hold = Some((0, d.change.t));
                clock.seek(win.ticks_ns(), d.change.t);
                if let Some((first, i)) = pending.pop_front() {
                    maker.recycle(Some(d));
                    d = Frame::of(&mut painter, first, look, (&*win, &mut maker))?;
                    d.held = i;
                }
            }
            let ms = hold.map_or(ms, |(_, t)| t);
            let mut latest = replay.at(ms).map_err(unplayable)?;
            // No step of a dissolve left out by a late window: the map's clock goes on from it
            // (E24 M8, the second look, design-m8 §8.54); not in a record played faster.
            let mut slips = false;
            if clock.rate() == 1
                && let Some(step) = replay.dissolving(d.change.t, ms).map_err(unplayable)?
            {
                slips = step.t < latest.t && !clock.paused();
                latest = step;
            }
            // Live, no change at or past a battle's hand-over shown before the host hosted it
            // (E24 M5 T6e2, design §5.37): a late window's latest skipped past it, showing the
            // switch's battle whole open where the headless loop, given the host's close in that
            // millisecond, has it closed (T6e1's one change not as the headless loop's).
            let handed = replay.battle_asked().is_some_and(|a| latest.t >= a.at);
            let change = if latest.t <= d.change.t || handed {
                d.change.clone()
            } else {
                report.skipped += 1;
                latest
            };
            if look.hardware() && !hardware(&mut *win, &mut painter, &mut hw, Some(change.cursor))?
            {
                lines.push("hardware cursor: SDL could not make it; drawn instead".to_owned());
                look.hardware = false;
            }
            if read {
                log.push((change.clone(), d.held));
            }
            match &mut shown {
                Some(s) if s.shows(&change, look) => {
                    s.change = change;
                    maker.recycle(Some(d));
                }
                _ => {
                    let due = if d.change == change && d.shows(&change, look) {
                        d
                    } else {
                        maker.recycle(Some(d));
                        Frame::of(&mut painter, change, look, (&*win, &mut maker))?
                    };
                    let back = texture.show(&mut *win, &painter, &due, read)?;
                    presented = true;
                    report.held += usize::from(due.held.is_some());
                    let late = clock.late(win.ticks_ns(), due.change.t) / 1000;
                    report.late_us.push(late);
                    if given_at.contains(&due.change.t) {
                        report.input_late_us.push(late);
                    }
                    if let Some(back) = back {
                        compare(&back, &due, look.frame, &mut report);
                    }
                    let step = due.change.drawn.dissolve.as_ref().map(|d| d.step);
                    let (steps, last) = dissolved;
                    if step.is_none() && steps > 0 {
                        lines.push(format!(
                            "{} ms: a dissolve shown in {steps} steps",
                            due.change.t
                        ));
                    }
                    dissolved = match step {
                        Some(_) => (steps + usize::from(step != last), step),
                        None => (0, None),
                    };
                    if slips {
                        clock.seek(win.ticks_ns(), due.change.t);
                    }
                    let old = shown.replace(due);
                    maker.recycle(old);
                    // The map's first frame after a hosted battle (E24 M5 T12c, *provisional*):
                    // its hardware cursor set again now that it shows, and told.
                    if std::mem::take(&mut cursor_after)
                        && let Some(f) = &shown
                    {
                        hw = None;
                        let cursor = Some(f.change.cursor);
                        let made = hardware(&mut *win, &mut painter, &mut hw, cursor)?;
                        lines.push(format!(
                            "{} ms: the map's first frame after the battle: its hardware cursor {}, \
                             {}",
                            f.change.t,
                            if made { "set again" } else { "not made" },
                            if win.cursor_visible() { "shown" } else { "hidden" }
                        ));
                    }
                }
            }
            let t = shown.as_ref().map_or(0, |f| f.change.t);
            next = match pending.pop_front() {
                // The next held draw due after the hold on the window's clock; the change's own
                // ends the hold, the map's clock running on from its millisecond.
                Some((c, i)) => {
                    hold = Some((win.ticks_ns().saturating_add(HOLD_MS * 1_000_000), t));
                    let mut f = Frame::of(&mut painter, c, look, (&*win, &mut maker))?;
                    f.held = i;
                    Some(f)
                }
                None => {
                    hold = None;
                    let now = clock.ms(win.ticks_ns());
                    replay
                        .after(t, looked.past(t, now, near))
                        .map_err(unplayable)?
                        .map(|c| Frame::of(&mut painter, c, look, (&*win, &mut maker)))
                        .transpose()?
                }
            };
        }
        if redraw
            && !presented
            && let Some(f) = &shown
        {
            texture.show(&mut *win, &painter, f, false)?;
        }
    }
    flash.stop(win);
    let seconds = win.ticks_ns().saturating_sub(started) / 1_000_000;
    let waited_through = thinking.told(win.ticks_ns());
    lines.push(win.describe());
    if let Some((library, player)) = &*audio {
        lines.push(format!(
            "{}; {}; {} cues played",
            library.describe(),
            player.describe(),
            player.played
        ));
    }
    audio.close();
    if let Some(path) = &options.cues {
        let mut text = cue_lines.join("\n");
        text.push('\n');
        writes::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    drop(own_window);
    if let Some(s) = session {
        s.keep_goals(replay.goals());
    }
    let [scrolls, steps, moves, clicks, hotkeys] = given;
    let view = shown
        .as_ref()
        .map(|f| f.change.drawn.view)
        .unwrap_or(start.view);
    lines.push(format!(
        "{what}, keys: {keys_from}; {} frames shown in {seconds} ms ({} of them held draws), {} times a later one shown instead, the map run \
         to {} ms; given: {scrolls} scrolls, {steps} steps, {moves} moves, {clicks} presses and \
         releases, {hotkeys} hotkeys; the view at ({}, {}, {})",
        report.late_us.len(),
        report.held,
        report.skipped,
        replay.ran(),
        view.x,
        view.y,
        view.z
    ));
    lines.push(format!(
        "frame after its time (ms): {}; at an input's time: {}; a frame made in: {}; {}",
        summary(&mut report.late_us),
        summary(&mut report.input_late_us),
        summary(&mut maker.made_us),
        texture.describe()
    ));
    lines.extend(waited_through);
    let mut ok = report.difference.is_none();
    if let Some(list) = &battles {
        lines.push(format!(
            "battles: {} of the record's {} came due, {} of them closed",
            hosting.due,
            list.len(),
            hosting.closed
        ));
    }
    if read {
        // Every battle due shown and closed (E24 M4 T6, R5-9).
        ok &= hosting.all_closed();
        lines.push(format!(
            "read back: {} of {} frames exact ({}){}",
            report.exact,
            report.read,
            report.geometry.unwrap_or_default(),
            report
                .difference
                .map(|d| format!("; the first difference: {d}"))
                .unwrap_or_default()
        ));
        let [checked, same] = maker.afresh;
        ok &= checked == same;
        lines.push(format!(
            "afresh: {same} of {checked} frames made as the same frame composed afresh and \
             widened pixel by pixel"
        ));
        let (same, first) = headless(&rules, &start, replay.actions(), &log)?;
        ok &= first.is_none();
        lines.push(format!(
            "headless: {same} of {} changes shown as the headless loop's{}",
            log.len(),
            first
                .map(|d| format!("; the first difference: {d}"))
                .unwrap_or_default()
        ));
    }
    Ok((ok, end))
}

/// The map's mouse after a hosted battle (E24 M4 T6, the reviewer's R5-5): where the battle's
/// element last saw it over its frame (`pointer`), the frame's nearest point as a move's; off the
/// frame where it saw none (outside the window).
fn mouse_after(pointer: Option<(i32, i32)>, frame: [u32; 2]) -> [i32; 2] {
    pointer.map_or(OFF, |(x, y)| [clamp(x, frame[0]), clamp(y, frame[1])])
}

/// The viewer's hero `hero`'s status as the engine's facts give it now (E24 M6 T3a, MCL-Q65,
/// *provisional*: read after each reply the host gives, `Session::facts`; since E24 M8 T3c the
/// seat's `GameFacts`): what the status window shows once the reply's gains and level-ups are
/// shown (`Gain::shown`); none without a hero or its facts.
pub(crate) fn status_of(s: &dyn Session, hero: Option<u16>) -> Option<HeroShown> {
    hero.and_then(|hero| s.facts(hero))
        .map(|facts| HeroShown::of(&facts))
}

/// The viewer's hero `hero`'s type with its status as the engine's facts give it now
/// ([`status_of`]): what an assembly made of it.
pub(crate) fn equipped(s: &dyn Session, hero: u16) -> Option<(u8, HeroShown)> {
    let kind = h3_map_view::gained::details(&s.view()?, hero)?.hero_type;
    Some((u8::try_from(kind).ok()?, status_of(s, Some(hero))?))
}

/// `stacks` by slot (E24 M5 T6a), each creature by the original's number (`creatures`: a wire
/// creature is a content handle, the lane's TRAPS).
pub(crate) fn by_slot(stacks: &[ArmyStack], creatures: &Creatures) -> [Option<Stack>; 7] {
    let mut army = [None; 7];
    for stack in stacks {
        if let Some(slot) = army.get_mut(usize::from(stack.slot)) {
            *slot = Some(Stack {
                creature: creatures.number(stack.creature),
                count: i32::try_from(stack.count).unwrap_or(i32::MAX),
            });
        }
    }
    army
}

/// The first frame of the viewer's battle numbered `n` the session `s` holds (E24 M5 T6a, design
/// §5.33), which its switch fades in, drawn by `list`'s element (none drawn where the session
/// holds none or it does not load: noted in the report). Since E24 M5 T11c the tracks the battle
/// will ask of the host's music decoded ahead on `audio`'s threads (the hand-over's freeze,
/// design §5.51); since T12b the battle loaded for its first frame kept for its play, its sound
/// decoded but those tracks; since M5's follow-up (design §5.56: no freeze for loading content)
/// all of it on a thread of its own ([`battles::Loading`]), its frame given to the painter once
/// done ([`loaded`]).
fn first_live(
    s: &mut dyn Session,
    (list, audio): (&Battles, Option<&mut (Library, Player)>),
    n: u32,
) -> Option<battles::Loading> {
    let tracks = list.tracks(n);
    let sound = audio.is_some();
    if let Some((library, player)) = audio {
        player.ahead(library, &tracks);
    }
    let seat = s.opening(n)?;
    Some(battles::Loading::start(
        list,
        n,
        seat,
        sound.then_some(tracks),
    ))
}

/// The battle `loading` loads taken at `t` (E24 M5's follow-up, design §5.56), waited for when it
/// is not done (the hand-over's): its first frame given to `painter`, what it loaded kept for its
/// play, how long it was waited for in the report.
fn loaded(
    loading: battles::Loading,
    t: u32,
    painter: &mut Painter<'_>,
    lines: &mut Vec<String>,
) -> Result<Option<(u32, battles::Ahead)>, String> {
    let n = loading.battle;
    #[expect(
        clippy::disallowed_types,
        reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
    )]
    let waited = (!loading.done()).then(std::time::Instant::now);
    let (screen, ahead) = loading.take(lines)?;
    match waited {
        Some(since) => lines.push(format!(
            "{t} ms: the battle's load waited for {} ms",
            since.elapsed().as_millis()
        )),
        None => lines.push(format!("{t} ms: the battle loaded off the loop")),
    }
    if let Some(screen) = screen {
        painter.battle_frame(n, false, screen);
    }
    Ok(ahead.map(|a| (n, a)))
}

/// The result of the viewer's battle `battle` as its record tells it once the session hosted it
/// (E24 M5 T6a, design §5.33, *provisional*): the record since read again and its visits laid
/// out (`paint::live_walks`, `start`'s mouse-over, the decisions `opened`): the find whose fight
/// it is (a walk's: a monster attacked, its zone entered), else the hosted answer whose fight it
/// is with its reply laid out again as the answer's was, its fight apart (a monster's offer
/// declined, its pursuit); none where neither is. Since E24 M5 T6e2 (design §5.37; `MCL-STUB-9`
/// lifted: an event's guards are a find's fight) the reply's rest after an object's guards (its
/// boxes, its flag, its object taken) and the question the engine holds open after it (a
/// dwelling's hire, an army dialog: its notice, `opened` given it), its answers the host's; called
/// again once the winner's level-ups are answered (the engine's reward after them, GAM-DEC-007).
fn fought_after(
    painter: &mut Painter<'_>,
    s: &mut dyn Session,
    (start, opened): (&Start, &mut Vec<(usize, Decision)>),
    battle: u32,
) -> Result<Option<Fought>, String> {
    let label = format!("play: colour {}'s view", s.colour());
    let (record, live) = s.record()?;
    let (_, finds) = paint::live_walks(
        painter,
        (record, s.rules(), live),
        (start.hover.as_deref(), opened),
        label.clone(),
    )?;
    let of = |f: Option<&Fight>| f.is_some_and(|f| f.battle == battle);
    if let Some(found) = finds.iter().find(|f| of(f.fight.as_ref())) {
        let Some(mut fight) = found.fight.clone() else {
            return Ok(None);
        };
        // A walk's fight's own rest (E24 L4), the question the engine holds open after it (a
        // garrison's exchange, an event's reward's army dialog).
        if let Some(rest) = &mut fight.wake.rest {
            let view = (start.hover.as_deref(), Some(found.at));
            rest.then = after::next_question(painter, &*s, view, (found.walk, opened))?;
        }
        return Ok(Some(Fought {
            fight,
            answer: None,
            levels: found.levels.clone(),
        }));
    }
    let key = start
        .host
        .as_ref()
        .and_then(|h| h.answers.iter().find(|(_, a)| of(a.fight.as_ref())))
        .map(|&(key, _)| key);
    let Some(key) = key else {
        return Ok(None);
    };
    let walk = start.finds.get(key.find).and_then(|f| f.walk);
    let found = finds
        .into_iter()
        .find(|f| f.walk.is_some() && f.walk == walk);
    let levels = found.as_ref().map(|f| f.levels.clone()).unwrap_or_default();
    let at = found.as_ref().map(|f| f.at);
    let mut reply = match (key.nth, &start.hover, walk) {
        (0, ..) => found.and_then(|f| f.ask).and_then(|q| match key.pick {
            Pick::Yes => q.yes,
            Pick::Second => q.second,
            Pick::No => q.no,
        }),
        (nth, Some(hover), Some(w)) => {
            let (record, live) = s.record()?;
            paint::live_reply(
                painter,
                (record, s.rules(), live),
                (hover, w, usize::from(nth)),
                label,
            )?
        }
        _ => None,
    };
    // A question the engine holds open after the battle's rest (E24 M5 T6e2): the reply's next.
    if let Some(answer) = &mut reply {
        let view = (start.hover.as_deref(), at);
        answer.then = after::next_question(painter, &*s, view, (walk, opened))?;
    }
    Ok(reply.and_then(|mut answer| {
        let fight = answer.fight.take()?;
        Some(Fought {
            fight,
            answer: Some(answer),
            levels,
        })
    }))
}

/// The battles a record's window hosted (E24 M4 T6, the reviewer's R5-9): how many came due and
/// how many of them closed at their result (one not in the record, not loaded or not started, or
/// left open at an unattended run's end, did not).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Hosting {
    due: usize,
    closed: usize,
}

impl Hosting {
    /// Whether every battle that came due closed (a check's verdict).
    fn all_closed(self) -> bool {
        self.closed == self.due
    }
}

/// What the window's texture holds (E24 M3 T2b2, *provisional*): the frame last uploaded, so
/// that the next uploads only what differs from it; the frames uploaded, those uploaded whole, and
/// the pixels uploaded.
#[derive(Debug, Default)]
struct Texture {
    size: [u32; 2],
    held: Option<Held>,
    rects: Vec<[i32; 4]>,
    uploads: [u64; 3],
    /// Where each frame shown is written ([`Options::frames`]).
    kept: Option<PathBuf>,
}

impl Texture {
    /// Presents `frame`, uploading only what differs from the frame the texture holds when the
    /// painter knows it (the whole frame otherwise); reads it back first if `read`.
    fn show(
        &mut self,
        win: &mut Window,
        painter: &Painter<'_>,
        frame: &Frame,
        read: bool,
    ) -> Result<Option<ReadBack>, String> {
        self.rects.clear();
        let size = self.size;
        let part = match (self.held, frame.widened.held) {
            (Some(a), Some(b)) if painter.changed(a, b, &mut self.rects) => {
                tidy(&mut self.rects, size, MOST_RECTS);
                Some(
                    self.rects
                        .iter()
                        .map(|r| r.map(|v| u32::try_from(v).unwrap_or(0)))
                        .collect::<Vec<_>>(),
                )
            }
            _ => None,
        };
        let pixels = part
            .as_ref()
            .map_or(u64::from(size[0]) * u64::from(size[1]), |rects| {
                rects
                    .iter()
                    .map(|r| u64::from(r[2] - r[0]) * u64::from(r[3] - r[1]))
                    .sum()
            });
        self.uploads[0] += 1;
        self.uploads[1] += u64::from(part.is_none());
        self.uploads[2] += pixels;
        let xrgb = &frame.widened.xrgb;
        if let (Some(dir), None) = (&self.kept, frame.held) {
            let path = dir.join(format!("t{:07}.xrgb", frame.change.t));
            let bytes: Vec<u8> = xrgb.iter().flat_map(|p| p.to_le_bytes()).collect();
            writes::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let back = if read {
            win.present_read_part(xrgb, part.as_deref()).map(Some)
        } else {
            win.present_part(xrgb, part.as_deref()).map(|()| None)
        };
        // A frame not shown leaves the texture unknown.
        self.held = frame.widened.held.filter(|_| back.is_ok());
        back
    }

    /// What was uploaded, for the report.
    fn describe(&self) -> String {
        let [frames, whole, pixels] = self.uploads;
        let size = self.size;
        let all = frames * u64::from(size[0]) * u64::from(size[1]);
        let tenths = (pixels * 1000).checked_div(all).unwrap_or(0);
        format!(
            "uploaded: {frames} frames, {whole} whole; {}.{} % of their pixels",
            tenths / 10,
            tenths % 10
        )
    }
}

/// Past this many rectangles a frame's upload is the smallest rectangle holding them.
const MOST_RECTS: usize = 64;

/// Compares what the window read back with `frame` (of `size`) at its scale, the black around it
/// included.
fn compare(back: &ReadBack, frame: &Frame, size: [u32; 2], report: &mut Report) {
    report.read += 1;
    report.geometry = Some(format!(
        "output {} × {}, the frame at ({}, {}), scale {}",
        back.width, back.height, back.left, back.top, back.scale
    ));
    let [fw, fh] = size;
    let s = back.scale.max(1);
    let inside = |x: u32, y: u32| {
        let (dx, dy) = (x.checked_sub(back.left)? / s, y.checked_sub(back.top)? / s);
        (dx < fw && dy < fh).then(|| (dy * fw + dx) as usize)
    };
    for y in 0..back.height {
        for x in 0..back.width {
            let got = back.pixels[(y * back.width + x) as usize] & 0x00FF_FFFF;
            let want = inside(x, y).map_or(0, |i| frame.widened.xrgb[i]);
            if got != want {
                report.difference.get_or_insert_with(|| {
                    format!(
                        "{} ms, output ({x}, {y}) of {} × {}, the frame at ({}, {}) at scale \
                         {s}: {got:06X}, not {want:06X}",
                        frame.change.t, back.width, back.height, back.left, back.top
                    )
                });
                return;
            }
        }
    }
    report.exact += 1;
}

/// Median, 95th percentile and largest of microseconds, in milliseconds.
fn summary(us: &mut [u64]) -> String {
    if us.is_empty() {
        return "none".into();
    }
    us.sort_unstable();
    let at = |q: usize| us[(us.len() - 1) * q / 100];
    let ms = |v: u64| format!("{}.{}", v / 1000, v % 1000 / 100);
    format!(
        "median {}, p95 {}, max {} ({} frames)",
        ms(at(50)),
        ms(at(95)),
        ms(at(100)),
        us.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use h3_map_view::finds::Gain;
    use h3_map_view::timeline::Direction;
    use h3_protocol::wire::game::{
        Amount, Choice, HireAnswer, LevelUp, ObjectRef, Offer, OfferKind, PrimarySkill,
        UniversityAnswer, UniversitySeen, UniversityVisit,
    };
    use h3_ui::keys::Chord;

    #[test]
    fn keys_named_need_no_folder_of_the_player_s() {
        // A process's variables are its own: this test starts itself again with a folder that
        // cannot be made.
        const FILE: &str = "H3_TEST_KEYS";
        let exe = std::env::current_exe().unwrap();
        if let Some(file) = std::env::var_os(FILE) {
            assert!(folder::own().is_err());
            load_keys(Some(Path::new(&file))).unwrap();
            assert!(load_keys(None).is_err());
            return;
        }
        let file = std::env::temp_dir().join(format!("h3-map-keys-{}", std::process::id()));
        fs::write(&file, "").unwrap();
        let out = std::process::Command::new(&exe)
            .args([
                "--exact",
                "window::tests::keys_named_need_no_folder_of_the_player_s",
            ])
            .env(FILE, &file)
            .env(folder::FOLDER_VAR, exe.join("none"))
            .output()
            .unwrap();
        fs::remove_file(&file).unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && said.contains("1 passed"), "{said}");
    }

    #[test]
    fn what_was_told_over_a_hosted_dialog_stays_in_the_report_and_the_start() {
        // R-l9-7: an ally's gift arriving over the quest log or the view of the world.
        let mut host = Hosted::default();
        let mut lines = vec!["1 ms: before".to_owned()];
        let gain = Gain {
            mana: 3,
            ..Gain::default()
        };
        let run = dialogs::Run {
            closed: Some(Closed::Return),
            quit: false,
            pointer: None,
            frames: 2,
            told: vec!["a gift".to_owned()],
            enlisted: vec![(9, gain)],
            puzzled: Vec::new(),
        };
        hosted_told(&mut lines, &mut host, (7, vec!["closed".to_owned()]), &run);
        assert_eq!(lines, ["1 ms: before", "7 ms: closed", "7 ms: a gift"]);
        assert_eq!(host.enlisted, [(9, gain)]);
    }

    #[test]
    fn the_host_s_questions_are_answered_in_their_order() {
        // E24 M5 T8 (R2-5): the earliest first, whatever its kind; in one millisecond the reach
        // (of the state before the walk) before the walk; none asked, none.
        let asked = |reach, walk, revisit| {
            first_asked([
                (Asked::Reach, reach),
                (Asked::Walk, walk),
                (Asked::Answer, None),
                (Asked::Level, None),
                (Asked::Revisit, revisit),
                (Asked::Shipyard, None),
                (Asked::Dig, None),
            ])
        };
        assert_eq!(asked(Some(9), Some(4), None), Some(Asked::Walk));
        assert_eq!(asked(Some(4), Some(9), Some(6)), Some(Asked::Reach));
        assert_eq!(asked(Some(4), Some(4), None), Some(Asked::Reach));
        assert_eq!(asked(None, Some(7), Some(3)), Some(Asked::Revisit));
        assert_eq!(asked(None, None, None), None);
    }

    #[test]
    fn the_engine_s_no_reach_is_told_from_a_reach_of_no_tile() {
        // E24 M5 T8 (R2-7): the engine's none an empty reach with its own line, a tree reaching
        // nothing a reach of 0 tiles, a tree that does not read an error.
        let table: Vec<u8> = (0..64).collect();
        let origin = WirePos {
            x: 5,
            y: 5,
            level: 0,
        };
        let (reach, line) = reach_of(3, None, &table).unwrap();
        assert_eq!(reach, Reach::default());
        assert_eq!(
            line,
            "3 ms: the selected hero's reach: none (the engine answered none)"
        );
        let mut moves = Moves {
            origin,
            points: 0,
            steps: Vec::new(),
            left: Vec::new(),
            guarded: Vec::new(),
            defended: Vec::new(),
        };
        let (reach, line) = reach_of(3, Some(&moves), &table).unwrap();
        assert_eq!(reach, Reach::default());
        assert_eq!(line, "3 ms: the selected hero's reach: 0 tiles");
        // One step east, 100 points left of 200.
        (moves.points, moves.steps, moves.left) = (200, vec![2], vec![101]);
        let (reach, line) = reach_of(3, Some(&moves), &table).unwrap();
        assert_eq!((reach.paths.len(), reach.costs[&(6, 5)]), (1, 100));
        assert_eq!(line, "3 ms: the selected hero's reach: 1 tiles");
        // Malformed: `left` shorter than `steps`.
        moves.left.clear();
        let error = reach_of(3, Some(&moves), &table).unwrap_err();
        assert!(error.contains("does not read"), "{error}");
    }

    #[test]
    fn a_decision_s_answer_by_its_button() {
        // E24 M5 T4b, T4c (design §5.27, §5.28): an asked offer's OK its consent, any other button
        // its refusal; a choice's pictures; a notice's every button its closing answer; a level-up
        // not asked here. Since T6e1 (design §5.37) a guards' question's OK its fight.
        let anchor = WirePos {
            x: 5,
            y: 4,
            level: 0,
        };
        let offer = |kind| Decision::Offer {
            offer: Offer {
                hero: 0,
                object_type: 1,
                anchor,
                kind,
            },
        };
        let choice = |kind| Decision::Choice {
            choice: Choice {
                hero: 0,
                object_type: 1,
                anchor,
                kind,
            },
        };
        let gold = Amount {
            resource: 6,
            amount: 1000,
        };
        let primary = |leave| {
            choice(ChoiceKind::Primary {
                skills: [PrimarySkill::Attack, PrimarySkill::Defense],
                amount: 2,
                price: Vec::new(),
                leave,
            })
        };
        let accept = WireAnswer::Offer {
            consent: Consent::Accept,
        };
        let decline = WireAnswer::Offer {
            consent: Consent::Decline,
        };
        let university = Decision::University {
            visit: UniversityVisit {
                hero: 0,
                place: UniversitySeen::Object {
                    object: ObjectRef {
                        object_type: 1,
                        anchor,
                    },
                },
                skills: Vec::new(),
                price: vec![gold],
            },
            slots: Vec::new(),
        };
        let leave = WireAnswer::University {
            answer: UniversityAnswer::Leave {},
        };
        let chest = |choice| WireAnswer::Chest { choice };
        let arena = |choice| WireAnswer::Arena { choice };
        let school = |choice| WireAnswer::School { choice };
        let cases = [
            (offer(OfferKind::Join {}), [accept, decline, decline]),
            // The guards' questions (E24 M5 T6e1): the OK fights.
            (
                offer(OfferKind::Fight {
                    text: None,
                    guards: None,
                }),
                [accept, decline, decline],
            ),
            (offer(OfferKind::Search {}), [accept, decline, decline]),
            (
                offer(OfferKind::Guarded {
                    creature: 0,
                    count_word: 2,
                }),
                [accept, decline, decline],
            ),
            (
                offer(OfferKind::Hire { creatures: vec![0] }),
                [accept, decline, decline],
            ),
            (
                choice(ChoiceKind::Chest {
                    gold,
                    experience: 500,
                }),
                [
                    chest(ChestChoice::Gold),
                    chest(ChestChoice::Experience),
                    chest(ChestChoice::Gold),
                ],
            ),
            (
                primary(false),
                [
                    arena(ArenaChoice::Attack),
                    arena(ArenaChoice::Defense),
                    arena(ArenaChoice::Attack),
                ],
            ),
            (
                primary(true),
                [
                    school(SchoolChoice::First),
                    school(SchoolChoice::Second),
                    school(SchoolChoice::Leave),
                ],
            ),
            (
                Decision::Meeting { heroes: [0, 1] },
                [WireAnswer::Close {}; 3],
            ),
            (university, [leave; 3]),
            (
                Decision::Hire {
                    hire: h3_protocol::wire::game::Hire {
                        target: HireTarget::Hero { hero: 0 },
                        source: h3_protocol::wire::game::HireSeen::Object {
                            object_type: 1,
                            anchor,
                        },
                        creatures: Vec::new(),
                    },
                },
                [WireAnswer::Hire {
                    answer: HireAnswer::Close {},
                }; 3],
            ),
        ];
        for (decision, answers) in cases {
            assert!(asks(&decision), "{decision:?}");
            // A visit's notice (E24 M5 T8, F3, R3-1): every button the engine's default, the
            // Cancel's own.
            let default = notice::closing(&decision);
            assert_eq!(default, Some(answers[2]), "{decision:?}");
            for (pick, answer) in [Pick::Yes, Pick::Second, Pick::No].into_iter().zip(answers) {
                assert_eq!(
                    wire_answer(&decision, pick, false),
                    Some(answer),
                    "{decision:?}"
                );
                assert_eq!(wire_answer(&decision, pick, true), default, "{decision:?}");
            }
        }
        let level = Decision::LevelUp {
            level_up: LevelUp {
                hero: 0,
                level: 2,
                primary: PrimarySkill::Attack,
                offers: [0, 1],
                levels: [1, 1],
            },
        };
        assert!(!asks(&level));
        assert_eq!(wire_answer(&level, Pick::Yes, false), None);
        assert_eq!(wire_answer(&level, Pick::Yes, true), None);
    }

    #[test]
    fn a_battle_s_rest_waits_for_a_hosted_level_up_alone() {
        // E24 M5 T8 (F5, R5-3, GAM-BAT-008): a level with two offers is a decision the host asks,
        // one with one offer or none is taken at once; the rest waits while one is hosted.
        assert!(levels_hold([true, false]));
        assert!(levels_hold([false, true]));
        assert!(!levels_hold([false]));
        assert!(!levels_hold([]));
    }

    #[test]
    fn in_play_the_window_s_clock_keys_do_nothing() {
        // E24 M5 T8 (F4, R4-5, *provisional*): Pause, Frame, Restart and the playback's run the
        // view's clock apart from the session's; the sound's, the cursor's, the window's and Quit
        // do not.
        let clock: Vec<Command> = [Own::Pause, Own::Frame, Own::Restart]
            .map(Command::Window)
            .into_iter()
            .chain(Playback::ALL.map(Command::Playback))
            .collect();
        assert!(clock.into_iter().all(clock_key));
        let others = [Own::Music, Own::Effects, Own::Vsync, Own::Cursor];
        let others = others.into_iter().chain([Own::Fullscreen, Own::Quit]);
        assert!(!others.map(Command::Window).any(clock_key));
        assert!(!clock_key(Command::Visit));
    }

    #[test]
    fn each_timer_start_is_told_once() {
        // E24 M5 T5 part five, since E24 M5 T8 (F4, R4-1): the view's timer's start told to the
        // host once the map's clock reaches it, how long ago; again for a turn added in place
        // (its own start after its cover), not for the same start run again.
        let mut told = None;
        assert_eq!(timer_told(&mut told, None, 100), None);
        assert_eq!(timer_told(&mut told, Some(200), 100), None);
        assert_eq!(timer_told(&mut told, Some(200), 260), Some(60));
        assert_eq!(timer_told(&mut told, Some(200), 300), None);
        assert_eq!(timer_told(&mut told, None, 400), None);
        assert_eq!(timer_told(&mut told, Some(5_000), 5_000), Some(0));
        // Nor for a turn's before it, which a loop run again from 0 meets again (E24's soak).
        assert_eq!(timer_told(&mut told, Some(200), 5_100), None);
        assert_eq!(timer_told(&mut told, Some(5_000), 5_200), None);
        assert_eq!(told, Some(5_000));
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn options_are_parsed() {
        let o = Options::parse(&args(&[
            "walk-1",
            "--keys",
            "mine.toml",
            "--scale",
            "0",
            "--vsync",
            "--fullscreen",
            "--drawn-cursor",
            "--mute",
            "--cues",
            "c.txt",
            "--bugs",
            "original",
            "--map",
            "m",
            "--install",
            "i",
            "--check",
            "20",
        ]))
        .unwrap();
        assert_eq!(o.id, "walk-1");
        assert_eq!(o.keys, Some(PathBuf::from("mine.toml")));
        assert!(o.vsync && o.fullscreen && o.drawn_cursor && o.mute);
        assert_eq!(o.cues, Some(PathBuf::from("c.txt")));
        assert_eq!(
            (o.scale, o.bugs, o.run),
            (Some(1), Bugs::Original, Some((20, true)))
        );
        assert_eq!((o.map, o.install), (PathBuf::from("m"), PathBuf::from("i")));
        let m = Options::parse(&args(&["boats", "--measure", "5"])).unwrap();
        assert!(!m.drawn_cursor && !m.mute && m.cues.is_none());
        assert_eq!(
            (m.scale, m.bugs, m.run),
            (None, Bugs::Fixed, Some((5, false)))
        );
        for bad in [
            &[][..],
            &["a", "--scale", "x"],
            &["a", "--bogus"],
            &["a", "b"],
            &["a", "--check"],
            &["a", "--bugs", "some"],
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_keys_bound_are_the_adapters() {
        let known: Vec<&str> = Key::ALL.iter().map(|k| k.name()).collect();
        assert_eq!(Keys::original().check(&known), Ok(()));
        let keys = Keys::with_file("[map]\npause = [\"Space\"]\nvisit = []\nquit = [\"Ctrl+F12\"]")
            .unwrap();
        assert_eq!(keys.check(&known), Ok(()));
        assert_eq!(
            keys.command(Context::Map, true, "F12"),
            Some(Command::Window(Own::Quit))
        );
        let unknown = Keys::with_file("[map]\nrestart = [\"Backspace\"]").unwrap();
        let message = unknown.check(&known).unwrap_err();
        assert!(
            message.starts_with("`restart`: Backspace: no such key; the keys: Escape, Space,"),
            "{message}"
        );
        assert!(!message.contains("LeftCtrl"), "{message}");
        assert_eq!(
            Chord::parse("Ctrl+Up").map(|c| Keys::original().command(Context::Map, c.ctrl, &c.key)),
            Ok(Some(Command::Scroll(Direction::North)))
        );
    }

    #[test]
    fn the_cursor_in_the_frame_by_the_look() {
        let cursor = Cursor {
            kind: CURSOR_TYPE,
            frame: 33,
            at: [10, 20],
            shown: true,
        };
        // Drawn nowhere: one hidden cursor, whatever its point and frame (R2-9).
        let hidden = Cursor {
            kind: CURSOR_TYPE,
            shown: false,
            at: OFF,
            frame: 0,
        };
        let mut look = Look {
            live: false,
            hardware: true,
            frame: [800, 600],
        };
        // The recording's, as it is.
        assert_eq!(look.cursor(cursor), cursor);
        assert!(look.cursor(Cursor { at: OFF, ..cursor }).shown);
        assert!(!look.hardware());
        // Live: the hardware one, none in the frame; or drawn while its point is on the frame.
        look.live = true;
        assert!(look.hardware());
        assert_eq!(look.cursor(cursor), hidden);
        look.hardware = false;
        assert_eq!(look.cursor(cursor), cursor);
        for at in [OFF, [800, 5], [5, 600], [-1, 5]] {
            assert!(!look.cursor(Cursor { at, ..cursor }).shown, "{at:?}");
        }
        assert_eq!(look.cursor(hidden), hidden);
        assert_eq!(
            look.cursor(Cursor {
                shown: false,
                ..cursor
            }),
            hidden
        );
        look.hardware = true;
        assert_eq!(
            look.cursor(Cursor {
                at: [99, 99],
                ..cursor
            }),
            hidden
        );
    }

    #[test]
    fn a_key_ends_the_walks_shown_again_but_the_window_s_own() {
        // E24 M8 T11: quit's key too, which leaves play a moment later.
        assert!(!window_s(None) && !window_s(Some(Command::Visit)));
        assert!(!window_s(Some(Command::Window(Own::Quit))));
        assert!(window_s(Some(Command::Window(Own::Fullscreen))));
        // The report's lines, one as they begin, one as they are over.
        assert_eq!(again_told(false, false, 5), None);
        assert_eq!(again_told(true, true, 5), None);
        assert_eq!(
            again_told(true, false, 5).unwrap(),
            "5 ms: the others' walks show again before the viewer's turn"
        );
        assert_eq!(
            again_told(false, true, 9).unwrap(),
            "9 ms: the others' walks are shown"
        );
    }

    #[test]
    fn any_key_stops_a_walk_and_escape_does_not_leave_play_in_one() {
        // L7's review, R-l7-1: through the window's table, as the loop reads a key down.
        let table = Keys::original();
        let read = |key: Key| {
            let mut held = HeldKeys::default();
            let given = held.down(&table, key, Context::Map).unwrap();
            in_a_walk(key, given.1).or(given.1.and_then(Command::action))
        };
        assert_eq!(read(Key::Escape), Some(Action::Down));
        for unbound in [Key::B, Key::LeftShift, Key::Digit7, Key::Other] {
            assert_eq!(read(unbound), Some(Action::Down), "{unbound:?}");
        }
        // One of the map's gives its own, which stops the walk as well.
        let bounds = [
            Key::H,
            Key::Space,
            Key::Return,
            Key::T,
            Key::Up,
            Key::Tab,
            Key::Digit1,
        ];
        for bound in bounds {
            assert!(read(bound).unwrap().ends_walk(), "{bound:?}");
        }
        assert!(Action::Down.ends_walk());
        // The window's own keys stay its own; Alt is no key message.
        for own in Own::ALL.iter().filter(|w| **w != Own::Quit) {
            assert_eq!(in_a_walk(Key::F4, Some(Command::Window(*own))), None);
        }
        assert_eq!(in_a_walk(Key::Alt, None), None);
    }

    #[test]
    fn a_keys_up_releases_the_command_its_down_gave() {
        // H down (next hero), Ctrl down, H up: next hero's release, not Ctrl+H's nothing (E24
        // M3 T7's review, F4-1); Ctrl alone and an up never seen down give nothing.
        let table = Keys::original();
        let mut held = HeldKeys::default();
        let h = Key::from_name("H").unwrap();
        let next = Some(Command::Panel(timeline::Hotkey::NextHero));
        assert_eq!(held.down(&table, h, Context::Map), Some((false, next)));
        assert_eq!(held.down(&table, Key::LeftCtrl, Context::Map), None);
        // Its repeat with Ctrl held gives nothing and keeps next hero's.
        assert_eq!(held.down(&table, h, Context::Map), Some((true, None)));
        assert_eq!(held.up(h), next);
        assert_eq!(held.up(Key::LeftCtrl), None);
        assert_eq!(held.up(h), None);
        // Ctrl+H down, Ctrl up, H's repeat: next hero's, released at H's up.
        held.down(&table, Key::RightCtrl, Context::Map);
        assert_eq!(held.down(&table, h, Context::Map), Some((false, None)));
        held.up(Key::RightCtrl);
        assert_eq!(held.down(&table, h, Context::Map), Some((true, next)));
        assert_eq!(held.up(h), next);
    }

    #[test]
    fn a_key_a_window_took_is_held_on_the_map_after_it() {
        // R7-2 (E24 M6 T8): Escape down in the spell book, which closes on it: its repeats after
        // the close are repeats on the map (a first press there quits play); its up gives nothing,
        // and the next press is one. Ctrl let go in a window is let go on the map.
        let table = Keys::original();
        let quit = Some(Command::Window(Own::Quit));
        let mut held = HeldKeys::default();
        held.follow(&BTreeSet::from([Key::Escape]));
        assert_eq!(
            held.down(&table, Key::Escape, Context::Map),
            Some((true, quit))
        );
        assert_eq!(held.up(Key::Escape), quit);
        assert_eq!(
            held.down(&table, Key::Escape, Context::Map),
            Some((false, quit))
        );
        held.follow(&BTreeSet::new());
        assert_eq!(held.up(Key::Escape), None);
        held.down(&table, Key::LeftCtrl, Context::Map);
        held.follow(&BTreeSet::new());
        let hero = held.down(&table, Key::H, Context::Map);
        assert!(matches!(hero, Some((false, Some(_)))), "{hero:?}");
        // One a window took and holds is Ctrl on the map too; a key held as before keeps its
        // command.
        held.follow(&BTreeSet::from([Key::H, Key::RightCtrl]));
        assert_eq!(held.down(&table, Key::H, Context::Map), Some((true, None)));
        assert_eq!(held.up(Key::H), hero.and_then(|(_, command)| command));
    }

    #[test]
    fn a_point_off_the_frame_is_its_nearest() {
        assert_eq!(
            [
                clamp(-240, 800),
                clamp(5, 800),
                clamp(900, 800),
                clamp(700, 600)
            ],
            [0, 5, 799, 599]
        );
        assert_eq!(clamp(3, 0), 0);
    }

    #[test]
    fn the_wait_for_input_ends_at_the_next_draw_and_not_before_a_whole_one() {
        // E24 M5 T11d (the third hand test: the options' Return closed late): up to the next
        // due draw, at most `WAIT_MS`; none due, `WAIT_MS`; a whole redraw due (a hosted
        // dialog's or battle's end, which drops the next frame) none, so the map shows at once.
        assert_eq!(wait_ms(Some(40_500_000), false), 40);
        assert_eq!(wait_ms(Some(0), false), 0);
        assert_eq!(wait_ms(Some(900_000_000), false), WAIT_MS);
        assert_eq!(wait_ms(Some(u64::MAX), false), WAIT_MS);
        assert_eq!(wait_ms(None, false), WAIT_MS);
        assert_eq!(wait_ms(None, true), 0);
        assert_eq!(wait_ms(Some(40_500_000), true), 0);
    }

    #[test]
    fn delays_are_summarised() {
        assert_eq!(summary(&mut []), "none");
        let mut us: Vec<u64> = (1..=100).map(|v| v * 100).collect();
        assert_eq!(
            summary(&mut us),
            "median 5.0, p95 9.5, max 10.0 (100 frames)"
        );
    }

    #[test]
    fn after_a_battle_the_mouse_where_it_left_it() {
        // E24 M4 T6 (R5-5): the battle's last point, the frame's nearest; none off the frame.
        assert_eq!(mouse_after(Some((120, 40)), [800, 600]), [120, 40]);
        assert_eq!(mouse_after(Some((900, -5)), [800, 600]), [799, 0]);
        assert_eq!(mouse_after(None, [800, 600]), OFF);
    }

    #[test]
    fn a_check_needs_every_battle_due_closed() {
        // E24 M4 T6 (R5-9): one not shown, not started or left open fails the check.
        assert!(Hosting::default().all_closed());
        assert!(!Hosting { due: 2, closed: 1 }.all_closed());
        assert!(Hosting { due: 2, closed: 2 }.all_closed());
    }
}
