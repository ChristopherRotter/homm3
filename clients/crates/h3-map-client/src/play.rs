//! Play's entry for the shell (E24 M5 T2b; the user's decision at M5 T0, "the shell on top", the
//! API agreed for the client lane at T2b): the game the shell began ([`Game`]: its map file, the
//! engine's validated setup, the hot seat's names, the turn's duration and the game's seed) played
//! in the shell's window with the shell's sound lent ([`play`]), and how play ended handed back
//! ([`End`]: the main menu, the load menu, the scenario again or the program's end, as E27 M5's
//! system menu will give them).
//!
//! - **What play shows** (*provisional*; the user at T2b and T3a): the game hosted in-process
//!   with a seat per player (`crate::hot_seat`, E24 M5 T3a: `GameSession::start`, the turn's
//!   duration its clock, the computers' turns on a thread beside the window, E24 L2), each human's view in turn set up from
//!   its record since it was last left as the record player sets up a record's file (T3b, the
//!   hand-over between the humans' views T5's), its input played through the session (T4a, T4b:
//!   the walks, the answers, End Turn; the battles hosted live, T6) in the window
//!   (`crate::window`): every fact the engine's (the user at M5 T0: no rules table or map text
//!   read in play), the pictures the map file's.
//! - **Its ends:** the window's quit key (and an unattended run's end) [`End::MainMenu`], the
//!   window closed [`End::Quit`], the game over [`End::Over`] with its result (E27 M5 T1a,
//!   decision 80: the boxes at a scenario's end the map client's, the screens after it the
//!   host's); since E27 M5 T1b the host's system options' ends (below), the restart's setup made
//!   by [`HotSeat::restarted`]: the first game's with each player's Random town and drawn
//!   starting hero fixed ([`restarted`], CLT-Q97 (a), CLT-Q178 (a)).
//! - **The host's dialogs** (E27 M5 T1b, decision 79): a host that lends its [`Dialogs`] has the
//!   System Options button and its hotkey open its system options over the running map
//!   (`crate::dialogs`: the map's tick runs on under it, the map still but with the graphics
//!   option [`Graphics`] since E27 M5 T7, the dialog takes the input), then Save's
//!   screen when it closed with [`Closed::Save`] (the game so far handed over, [`HotSeat::saved`]);
//!   its Load, Main Menu, Restart and Quit end play ([`End::Load`], [`End::MainMenu`],
//!   [`End::Restart`] with [`HotSeat::restarted`]'s setup, [`End::Quit`]). The host's
//!   [`Settings`] read at play's start and after each dialog (their effects in play the map
//!   client's). None lent (`h3-map-view play`): the button is not built, as before.
//! - **A loaded game** (E27 M5 T1a, decision 82): a [`Game`] whose [`Game::played`] holds a
//!   save's commands is restored by re-running them (`HotSeat::start`: `GameSession::restore`),
//!   its humans as its setup has them (the save's), and played on from there.
//! - **The window lent** (800 × 600, the map's frame, at the host's scale): play sets the cursor
//!   and the key repeats it needs and turns text input off; the host sets its own again once play
//!   returned. Since E27 M5 T2a (decisions 89, 90) a single human's game fades its map in after
//!   the host's black (two 50-ms steps, the map's clock from the fade's end, 100 ms after the
//!   black: `window::fade_in`), and each view's cursor starts where the window last saw the mouse
//!   (`h3_sdl::Window::pointer`: Begin's click), not at the harness's park. **The sound lent:** the map's streams added on the host's sound and removed before
//!   play returns, an error's return too; none lent, play is silent.
//!
//! `h3-map-view play` ([`Options`], [`run`]) begins a game on a map file as the shell's Begin
//! would (the import's humans, or those `--humans` names; the turn's duration `--duration`'s) and
//! plays it in a window and on a sound of its own, until the shell calls [`play`] (the client
//! lane's move, its inbox); or, with `--turns`, headless: that many End Turns of the humans in turn
//! through the hosted session (E24 M5 T3a), a line for each; or, with `--script`, headless: a
//! script's lines played in turn (E24 M5 T7a, `crate::script`). `--by-hand` (E24 M5 T7b) lets an
//! unattended run's battles take the window's mouse and keys (a game played by hand under
//! `--check`), not the unattended presses. `--records` writes each human's
//! record at the end (`<map's stem>.player-<k>.jsonl`, as `h3-server record` names a game's on its
//! replay's stem, every player's there), for the record player (`h3-map-view record`); `--replay`
//! the game's adventure replay ([`HotSeat::replay`]); both also when play stops with an error
//! (E24 M5 T8, F1, R1-4: the game so far).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use h3_battle_client::audio::HostSound;
use h3_battle_client::battle::Remote as _;
use h3_battle_client::folder;
use h3_battle_client::game_seat::GameSeat;
use h3_content::{FactionId, HeroTypeId};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{
    Actor, BonusChoice, FactionChoice, GameCommand as EngineCommand, GameRuleset, GameSetup,
    GameState,
};
use h3_map::model::Pos;
use h3_map_view::engine::{self, GameRecord, Leveled, Live, viewer_towns};
use h3_map_view::hero::Held;
use h3_protocol::wire::game::{
    AdventureCommand, Amount, Answer, ArmyStack, ArtifactPlace, BegunScreen, BookSpell, Decision,
    GameAnswer, GameCommand, GameEvent, GameObservation, GameQuery, GameReject, HeldStep,
    HeroFacts, MonsterGlance, MovedArtifact, Moves, Pos as WirePos, Puzzle, Rumour, Scenario,
    ThievesGuild, TileGlance, TownCommand, TownOffer, TownScreen, TradeHeld, Ways,
};
use h3_render::Bugs;
use h3_sdl::{Config, Window};
use h3_ui::book::Memory as BookMemory;
use h3_view::shell::scenario::Informed;

use crate::computers::Computers;
use crate::dialogs::{Attended, Telling};
use crate::files;
use crate::held::Read;
use crate::host::{Host as GameHost, Threads};
use crate::hot_seat::{self, HotSeat, Left, Seats};
use crate::leaving;
use crate::page_turn::PageTurns;
use crate::paint::{Painter, Seated};
use crate::saved::{NotSaved, SaveTold};
use crate::screens_play::Undug;
use crate::start_gain::{self, Completed};
use crate::window::before::Before;
use crate::window::{self, Ended, Host, KeptMessage, Refusal, Source, Traded};
use h3_battle_client::version::program;
use h3_battle_client::writes;
use h3_map_view::clock::{ChatLine, Line, Said};
use h3_map_view::timeline::Typed;

mod leave;
mod link;
mod walks;
use link::Refused;
pub use walks::Strode;

/// The game's result and why it ended, as [`End::Over`] carries them (E27 M5 T1a: the host's
/// screens after play read them).
pub use h3_protocol::wire::game::{EndReason, GameResult, Score};

/// The host's dialogs over the map (E27 M5 T1b, decision 79): `crate::dialogs`' API.
pub use crate::dialogs::{
    Closed, Dialog, Dialogs, Graphics, Input, Settings, Sounds, Standing, Written,
};

/// A game the shell began (its `begin::Game`, by the client lane's own type): what play needs of
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// The map file the game was begun on (its pictures; its bytes' hash the game's manifest
    /// names).
    pub map: PathBuf,
    /// The engine's setup, validated (`GameSetup::validate`) under the rules play is given.
    pub setup: GameSetup,
    /// Each colour's human's name, red first (the hot seat's: T3's seats, T5's hand-over).
    pub names: [Option<String>; 8],
    /// The turn's duration (`turndur.txt`'s record, 0 to 10, 10 unlimited: the session's clock,
    /// [`hot_seat::clock`]).
    pub duration: u8,
    /// The game's seed: the same setup and seed begin the same game.
    pub seed: u64,
    /// The commands the game played already, each with its actor, in order (E27 M5 T1a, decision
    /// 82): none for a game begun; a loaded game's, its save's replay's, which play re-runs over
    /// the setup and the seed before it goes on (`GameSession::restore`; the setup's humans the
    /// save's).
    pub played: Vec<(Actor, EngineCommand)>,
    /// The humans' heroes' destinations (E24 M8, MCL-Q88 (a)): none for a game begun, a loaded
    /// one's as its save has them.
    pub goals: Vec<Goal>,
    /// Who plays the colours no human holds (E24 L2): the choice of the game's begin, a loaded
    /// one's its save's with its computers' memories.
    pub computers: Computers,
    /// Loaded from a save, whatever it played before it (E24 M6, design-m6 §6.70: its start's
    /// questions are not asked again).
    pub loaded: bool,
}

/// A human's hero's destination, which play keeps from view to view and with a save (the hero
/// record's +0x35 to +0x3D, `hero_read` 0x4D7C76; E24 M8, design-m8 §8.62): the path to it is made
/// again whenever the hero is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    /// The human's colour.
    pub colour: u8,
    /// The hero, by its type.
    pub hero: u8,
    /// The tile: its column, row and level.
    pub to: [u8; 3],
}

/// Where play reads its files and how it draws: the installation copy (its archives, sounds and
/// music), the map client's folder (`clients/map`: its tables and layouts, the string catalogue
/// beside it), the user's key file (its `[map]` table over the defaults; none: the player's
/// `keys.toml` when there is one, `h3_battle_client::folder`), the original's drawing bugs or the
/// client's, and since E27 M5 T7 (decision 116) the graphics options (the settings file's
/// `[graphics]`, the host's to read: [`Graphics::read`]) and since E24 M6 T9 the sound options (its
/// `[sound]`: [`Sounds::read`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    pub install: PathBuf,
    pub map: PathBuf,
    pub keys: Option<PathBuf>,
    pub bugs: Bugs,
    pub graphics: Graphics,
    pub sounds: Sounds,
}

impl Folders {
    /// The installation copy `install`, the map client's folder beside this package (the build's
    /// path: a Windows build passes its own, the lane's TRAPS), no key file, the client's drawing,
    /// the default graphics options (the original's look: a replay's).
    #[must_use]
    pub fn new(install: PathBuf) -> Self {
        Self {
            install,
            map: files::default_map(),
            keys: None,
            bugs: Bugs::Fixed,
            graphics: Graphics::default(),
            sounds: Sounds::default(),
        }
    }
}

/// How play ended: back to the main menu, to the new game's or the load menu, the scenario begun again, the
/// program's end, or the game over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    MainMenu,
    /// To New Game's menu (E24 L11, `cross-lane`: the map's key N).
    NewGame,
    Load,
    /// The scenario begun again (CLT-Q97 (a), CLT-Q178 (a); E27 M5 T1a): the setup to begin it
    /// from, the game's with each player's Random town and drawn starting hero fixed as the engine
    /// drew them ([`HotSeat::restarted`]); the host draws a new seed.
    Restart(Box<GameSetup>),
    Quit,
    /// The game over (E27 M5 T1a, decision 80; GAM-END-007): its result as the engine told every
    /// player, the day and the screen's score ([`Over`]). The boxes at a scenario's end are the
    /// map client's (since E24 M8 T8b, `crate::leaving`), the screens after it the host's.
    Over(Over),
    /// The seat's player out of a server's game that goes on (E24 M8 T8b, MCL-Q151 (a),
    /// *provisional*: the original's machine closes its network then): told so on `day`, the view
    /// left. The host's lost screen follows, its seat's connection closed
    /// ([`crate::leaving::closing`]).
    Eliminated {
        /// The day.
        day: u32,
    },
}

/// The game over as play ends with it (E27 M5 T1a; the day and the score since E27 M5 T6b,
/// decision 112, `cross-lane`): what the host's screens after play show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Over {
    /// The result as the engine told every player.
    pub result: GameResult,
    /// Whether the window's players won (E24 M8 T8b): a human of the window is of the winning team
    /// (a server's seat's own player, a hot seat's any).
    pub won: bool,
    /// The day it ended on (`GameObservation::day`, public).
    pub day: u32,
    /// The screen's player's colour and score (GAM-SCO-001, -002; E10 T10c): the last view's
    /// human's when the engine scored it, else the first human's in player order the engine
    /// scored (*provisional*: the original's `game_screen_player`, a single human's); none when
    /// no human of the window won.
    pub score: Option<(u8, Score)>,
}

/// A player's start as the game drew it (E27 M5 T1a; E27 M4 T6's `h3_client::save::drawn`, moved
/// here for the restart): its faction (`GameState::player_tavern`'s, a Random choice's draw,
/// TWN-SET-001) and the type of the hero its hero choice gave (its first random hero,
/// TWN-SET-008, else its main town's generated one, TWN-SET-009: a pick's or the draw's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawnStart {
    /// The player's colour.
    pub colour: u8,
    /// Its faction, if it has one.
    pub town: Option<FactionId>,
    /// Its first hero's type, if its hero choice gave one.
    pub hero: Option<HeroTypeId>,
}

/// Each player's start as the game `state` begun from `setup` drew it, in player order
/// ([`DrawnStart`]): the generated heroes' ids follow the setup's heroes, in player order.
#[must_use]
pub fn drawn(setup: &GameSetup, state: &GameState) -> Vec<DrawnStart> {
    let mut generated = setup.heroes.len();
    let mut drawn = Vec::with_capacity(setup.players.len());
    for (player, id) in setup.players.iter().zip((0..=u8::MAX).map(PlayerId::new)) {
        let generates = player.start.main_town.is_some_and(|t| t.generates_hero);
        let first = setup
            .heroes
            .iter()
            .position(|h| h.owner == id && h.hero_type.is_none())
            .or_else(|| generates.then_some(generated));
        generated += usize::from(generates);
        let hero = first
            .and_then(|k| u16::try_from(k).ok())
            .and_then(|k| state.hero(HeroId::new(k)))
            .map(|h| h.hero_type);
        let town = state.player_tavern(id).and_then(|t| t.faction);
        drawn.push(DrawnStart {
            colour: player.colour,
            town,
            hero,
        });
    }
    drawn
}

/// `setup` made to begin its scenario again (E27 M5 T1a; CLT-Q97 (a), CLT-Q178 (a), design §4.6:
/// the original's restart copies each colour's faction and first hero back): each player's
/// Random town fixed to the faction `drawn` gives its colour, then its starting hero's draw fixed
/// to the hero type `drawn` gives where the engine's offer for it holds that type and no earlier
/// player picked it (TWN-SET-006; else the draw stays, *provisional*). Everything else as it was:
/// the map's own draws are new with the new seed.
#[must_use]
pub fn restarted(setup: &GameSetup, drawn: &[DrawnStart], rules: &GameRuleset) -> GameSetup {
    let mut again = setup.clone();
    let of = |colour: u8| drawn.iter().find(|d| d.colour == colour);
    for player in &mut again.players {
        if let (Some(FactionChoice::Random), Some(town)) =
            (player.start.choice, of(player.colour).and_then(|d| d.town))
        {
            player.start.choice = Some(FactionChoice::Fixed(town));
        }
    }
    for index in 0..again.players.len() {
        let player = &again.players[index];
        let colour = player.colour;
        let hero = of(colour).and_then(|d| d.hero);
        let Some(hero) = hero.filter(|_| player.start.pick.is_none()) else {
            continue;
        };
        let id = PlayerId::new(u8::try_from(index).unwrap_or(u8::MAX));
        let taken = again.players[..index]
            .iter()
            .any(|earlier| earlier.start.pick == Some(hero));
        if !taken && again.offer(rules, id).contains(&hero) {
            again.players[index].start.pick = Some(hero);
        } else {
            // The original copies the first hero back without condition (design §4.6); the
            // engine refuses a pick outside the offer, so the draw stays: told (E27 M5 T7, the
            // first review's item 3).
            eprintln!(
                "{} play: restart: colour {colour}'s drawn hero {hero:?} is not in its offer (or \
                 taken): drawn again",
                program()
            );
        }
    }
    again
}

/// Plays `game` (its setup validated under `rules`) in the host's `window` (opened at the map's
/// frame, 800 × 600) with the host's `sound` lent (taken and given back before the return, the
/// map's streams removed; none: silent), its files from `folders`, the host's `dialogs` lent
/// (E27 M5 T1b: the system options and Save's screen over the map; none: the System Options
/// button not built); how play ended. What play writes on its way (the window's report) goes to
/// standard error.
///
/// # Errors
/// The game does not start, or its map or the client's files do not load: nothing shown then, the
/// sound given back.
pub fn play(
    game: &Game,
    rules: &GameRuleset,
    window: &mut Window,
    sound: &mut Option<HostSound>,
    folders: &Folders,
    dialogs: Option<&mut dyn Dialogs>,
) -> Result<End, String> {
    let mut options = window::Options::for_play(&game.map, folders, None, false);
    // After the host's loading screen's black, a single game's map faded in (E27 M5 T2a, decision
    // 89; `played`'s first view).
    options.fade_in = true;
    // The computers' turns on threads of play's (E24 L2), which end with it; none where a script's
    // clock drives the window, so that no game's milliseconds hang on a thread. (The one such caller, the
    // shell's replay of a recipe, gives the computers to nobody, `Computers::nobody`: their turns end at
    // once, with or without.)
    let scripted = window.is_headless();
    let (lines, _, end) = std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        let quick = dialogs.as_deref().map(|d| d.settings().quick_combat);
        let threads = (!scripted).then_some(threads);
        let mut hot = HotSeat::start_on(game, rules, (threads, quick))?;
        let host = (window, sound, dialogs);
        played(game, rules, &mut hot, host, &options)
    })?;
    for line in lines {
        eprintln!("{} play: {line}", program());
    }
    Ok(end)
}

/// `game` played as [`play`] plays it, hosted by `hot`, in the host's window and on its sound
/// with the window's `options` (E24 M5 T3b), the host's dialogs lent (E27 M5 T1b): each human's
/// view in turn, set up from its record since it was last left, until play ends in one of them;
/// the views' reports (each headed by its colour), whether every view's check held, and how play
/// ended.
pub(crate) fn played(
    game: &Game,
    rules: &GameRuleset,
    hot: &mut HotSeat<'_>,
    (window, sound, mut dialogs): Lent<'_, '_>,
    options: &window::Options,
) -> Result<(Vec<String>, bool, End), String> {
    let (mut lines, mut ok) = (Vec::new(), true);
    // Where each human's view was left, by player.
    // Where each human's view of a loaded game begins (E24 L8).
    let mut left: BTreeMap<usize, Left> = match game.played.is_empty() {
        true => BTreeMap::new(),
        false => hot.loaded(),
    };
    // A hot seat begun with more than one human (E24 M5 T5, design §5.31): each human's turn
    // covered, its box naming it; the human whose view came last.
    let humans: Vec<(u8, Option<String>)> = hot
        .seats()
        .iter()
        .filter(|s| s.human)
        .map(|s| (s.colour, s.name.clone()))
        .collect();
    let mut last: Option<PlayerId> = None;
    // An unattended run's seconds count for the whole of play, not for each view.
    let started = window.ticks_ns();
    // A timed game's clock across the views (E24 M5 T5 part five, design §5.32): the turn's
    // limit, the session's (E24 M5 T8, F1, R1-9); a hot seat's held from the game's start until
    // the first cover's start.
    let limit = hot_seat::clock(game.duration)?
        .turn_ms
        .map(|ms| u32::try_from(ms).unwrap_or(u32::MAX));
    let mut kept = Kept {
        settings: dialogs.as_deref().map(Dialogs::settings),
        goals: game.goals.clone(),
        ..Kept::default()
    };
    // The machine's Quick Combat for every human at the start or a load (E24 M8 T6c, design-m8
    // §8.39: a hot seat's battles hidden by the machine's setting, as the original's). [`play`] gave
    // it before a computer moved ([`HotSeat::start_on`]): nothing is left to send then.
    if let Some(settings) = kept.settings {
        hot.quick_combat(settings.quick_combat)?;
    }
    if humans.len() > 1 {
        kept.hold(started / 1_000_000);
    }
    // What a loaded game's players were told before (E24 M8 T8b).
    for seat in hot.seats().iter().filter(|s| s.human) {
        (kept.standing).begin(seat.player.raw(), seat.told(), seat.view.as_ref());
    }
    // What a new game's artifact bonuses completed, asked in each human's first turn (E24 M6,
    // design-m6 §6.70).
    kept.asks = start_gain::of_play(game, rules, hot);
    let mut views = 0_usize;
    loop {
        // A computer's turn with no human's view waiting through it (E24 L2): the game's start
        // where a computer plays first; the view of the human it attacks, or the first one's.
        let waits = hot.turn().is_none() && hot.result().is_none() && hot.computer_acts();
        let next = hot.viewer().or_else(|| waits.then(|| hot.waiting(last))?);
        let Some(player) = next else {
            let (line, end) = without_turn(hot, last);
            lines.push(line);
            return Ok((lines, ok, end));
        };
        if waits {
            kept.hold(window.ticks_ns() / 1_000_000);
        }
        let mut options = options.clone();
        // Each view's cues a file of its own (E24 M5 T6a).
        options.cues = options
            .cues
            .map(|p| PathBuf::from(format!("{}.{views}", p.display())));
        // The map faded in at the first view of a single human's game (E27 M5 T2a, decision 89:
        // a hot seat's shows its first cover at the black, `adv-hotseat-begin`).
        options.fade_in &= views == 0 && humans.len() <= 1;
        views += 1;
        if let Some((seconds, read)) = options.run {
            let spent = window.ticks_ns().saturating_sub(started) / 1_000_000_000;
            let rest = u64::from(seconds).saturating_sub(spent);
            if rest == 0 {
                lines.push("the unattended run's time is spent: play ends".into());
                return Ok((lines, ok, End::MainMenu));
            }
            options.run = Some((u32::try_from(rest).unwrap_or(seconds), read));
        }
        let colour = hot.seat(player).map_or(0, |s| s.colour);
        let seated = (humans.len() > 1).then(|| Seated {
            names: humans.clone(),
            timed: limit.is_some(),
            computers: computers_between(hot.seats(), last, player),
            framed: last.and_then(|p| hot.seat(p)).map(|s| s.colour),
        });
        last = Some(player);
        // From where it was left: another human's moves since are played after its cover (MCL-Q97
        // (b), the user 2026-12-05; design §5.50: T11b's start from where it was last seen undone).
        let from = left.remove(&player.index());
        kept.handed = None;
        let mut viewed = Viewed {
            from,
            shown: hot.seat(player).map_or(0, hot_seat::Seat::turns),
            told: hot.seat(player).map_or(0, hot_seat::Seat::told),
            humans: humans_of(hot, player),
            ran_out: None,
            hot: &mut *hot,
            game: Some(game),
            dialogs: lent(&mut dialogs),
            map: &game.map,
            rules,
            player,
            colour,
            left: None,
            read: false,
            seated,
            limit,
            kept: &mut kept,
            waits,
        };
        let host = Host::Lent {
            window: &mut *window,
            sound: &mut *sound,
        };
        let (view, view_ok, end) = window::window(&options, Source::Session(&mut viewed), host)?;
        lines.push(format!("colour {colour}'s view:"));
        lines.extend(view.into_iter().map(|line| format!("  {line}")));
        ok &= view_ok;
        match viewed.left.take() {
            Some(at) => {
                left.insert(player.index(), at);
            }
            None => return Ok((lines, ok, end)),
        }
    }
}

/// What a host lends play: its window, its sound, its dialogs (E27 M5 T1b).
type Lent<'h, 'd> = (
    &'h mut Window,
    &'h mut Option<HostSound>,
    Option<&'h mut (dyn Dialogs + 'd)>,
);

/// The host's dialogs lent again to a view (E27 M5 T1b).
fn lent<'d>(dialogs: &'d mut Option<&mut (dyn Dialogs + '_)>) -> Option<&'d mut dyn Dialogs> {
    match dialogs {
        Some(d) => Some(&mut **d),
        None => None,
    }
}

/// How play ends where no human's turn runs in `hot` (E27 M5 T1a): the game over, with its result
/// as the engine told it ([`HotSeat::result`]), the day and the screen's score ([`Over`]: the
/// human `last` viewed first); else (a level-up of another player's holding the game) the main
/// menu, as before. A line for it.
pub(crate) fn without_turn<H: GameHost>(hot: &Seats<H>, last: Option<PlayerId>) -> (String, End) {
    let Some(result) = hot.result() else {
        return ("no human's turn runs: play ends".into(), End::MainMenu);
    };
    let views = hot.seats().iter().filter(|s| s.human).filter_map(|s| {
        let first = last == Some(s.player);
        s.view.as_ref().map(|v| (!first, s.colour, v))
    });
    let mut views: Vec<_> = views.collect();
    views.sort_by_key(|&(later, colour, _)| (later, colour));
    let day = views.first().map_or(0, |(_, _, v)| v.day);
    // A human here of the winning team (E24 M8 T8b).
    let humans = hot.seats().iter().filter(|s| s.human);
    let won = humans
        .filter_map(|s| Some((s.player, s.view.as_ref()?)))
        .any(|(p, v)| {
            let team = v.players.get(p.index()).map(|p| p.team);
            team.is_some() && result.winner == team
        });
    let score = views
        .iter()
        .find_map(|&(_, colour, v)| v.score.map(|s| (colour, s)));
    (
        format!("the game is over ({result:?}): play ends"),
        End::Over(Over {
            result,
            won,
            day,
            score,
        }),
    )
}

/// A human's view in the window hosted by the session (E24 M5 T3b, the window's
/// [`window::Session`]): the seat, where its view was set up from (where it was last left; none:
/// its whole record) and, once the turn passed from it, where it was left.
struct Viewed<'h, H> {
    hot: &'h mut Seats<H>,
    /// The game played (E27 M5 T1b: a save's and a restart's); none for a server's (E24 M8 T5a).
    game: Option<&'h Game>,
    /// The host's dialogs (E27 M5 T1b); none lent, the System Options button not built.
    dialogs: Option<&'h mut dyn Dialogs>,
    map: &'h Path,
    rules: &'h GameRuleset,
    player: PlayerId,
    colour: u8,
    from: Option<Left>,
    left: Option<Left>,
    /// The turn the view shows, as its seat counts its turns' starts (E24 M5 T8, F1, R1-1,
    /// `hot_seat::Seat::turns`): set at the view's start and at each next day in place.
    shown: u32,
    /// Where the view stood just before the clock's reading that ended its turn with the
    /// viewer's next running (E24 M5 T8, F1, R1-1): where it is left, so that the next view
    /// lays out that turn's start.
    ran_out: Option<Left>,
    /// Whether the view read the clock yet.
    read: bool,
    /// The hot seat's hand-over (E24 M5 T5): none with one human.
    seated: Option<Seated>,
    /// A timed game's turn's limit, ms (E24 M5 T5 part five): none unlimited.
    limit: Option<u32>,
    /// What play keeps across the views (the host's clock held, the chat).
    kept: &'h mut Kept,
    /// Over a server (E24 M8 T5a): the viewer's End Turn played and its next turn not come yet.
    waits: bool,
    /// The number of the seat's last message as the view's turns were last read from its record
    /// while it waits (E24 M8 T5b1): a later one tells more of the others' turns.
    told: u32,
    /// Which players were human in the viewer's view as it last waited (E24 M8 T5b2c3c, design-m8
    /// §8.28): the player in turn no more human since was handed over, the drop a screen open
    /// then closes for ([`window::KeptMessage::Drop`]).
    humans: Vec<bool>,
}

/// What play's view asks of its game beyond the seats' side (E24 M8 T5a, *provisional*): whether
/// it is a server's (whose other players' turns the view waits through), and the hot seat's own
/// reads (Save's game, Restart's setup), which a server's
/// game answers as it can.
pub(crate) trait Hosting {
    /// Whether the game is a server's: the other players' turns run there, the view waits.
    fn online(&self) -> bool;

    /// The game so far as Save writes it, `game` the one play was given.
    ///
    /// # Errors
    /// No save here.
    fn save_of(&self, game: Option<&Game>) -> Result<Game, String>;

    /// The setup Restart begins again from; none: no Restart here.
    fn restart_of(&self, game: Option<&Game>) -> Option<GameSetup>;

    /// The game `game` (this one so far) as its host holds it, for Save (E24 L2); none for a server's.
    ///
    /// # Errors
    /// [`HotSeat::standing`]'s.
    fn standing_of(&self, _game: &Game) -> Result<Option<Standing>, String> {
        Ok(None)
    }

    /// The game here for a read of it no frame tells (E24 L2, [`HotSeat::here`]: the computers'
    /// thread gives it back); a server's always is.
    ///
    /// # Errors
    /// The computers' run's.
    fn at_rest(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// What the engine's state shows `player` now (E24, the soak): none for a server's, or while
    /// the computers' thread has the game.
    fn truth(&self, _player: PlayerId, _rules: &GameRuleset) -> Option<GameObservation> {
        None
    }

    /// A chat line said to every other player or whispered `to` one (E24 M8 T5b2c4b, design-m8
    /// §8.30): over a server sent ([`crate::remote::Remote::say`]); a hot seat's lines are shown
    /// only (the original's outside a network game).
    ///
    /// # Errors
    /// The connection dropped.
    fn say(&mut self, _to: Option<PlayerId>, _text: &str) -> Result<(), String> {
        Ok(())
    }

    /// The chat's ping sent (MCL-Q106 (b): the server's round trip); a hot seat's sends nothing.
    ///
    /// # Errors
    /// The connection dropped.
    fn ping(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// The viewer's screen begins its turn of `day` (E24 M8 T10, design-m8 §8.56: a server's turn's
    /// time waits for that word, [`crate::remote::Remote::begin_turn`]); a hot seat's session is
    /// held until then ([`window::Session::started`]).
    ///
    /// # Errors
    /// The connection dropped.
    fn begin_turn(&mut self, _day: u32) -> Result<(), String> {
        Ok(())
    }

    /// Each side's time at a battle's start against another player's side, ms, as the game's
    /// clock was listed (E24 M8 T6b2: the allowance's base, SRV-Q32); none in a hot seat, without a
    /// limit (the default since E24 M8) or not listed.
    fn battle_base(&self) -> Option<u32> {
        None
    }

    /// A level-up's time while it holds the game, ms, as the game's clock was listed (E24 M8
    /// T6b3, design-m8 §8.38: `OfferClock::level_up_ms`); none in a hot seat, untimed, or not
    /// listed.
    fn level_base(&self) -> Option<u32> {
        None
    }

    /// The other players' chat lines come and the pings answered since the last call (E24 M8
    /// T5b2c4b): none in a hot seat.
    fn heard(&mut self) -> (Vec<crate::remote::Heard>, Vec<u32>) {
        (Vec::new(), Vec::new())
    }

    /// The viewer holds the artifact at `place` of its trade's hero on the cursor, or nothing (E24
    /// M6 T9: [`crate::remote::Remote::hold`]); nobody to tell in a hot seat.
    ///
    /// # Errors
    /// The connection dropped.
    fn hold(&mut self, _place: Option<ArtifactPlace>) -> Result<(), String> {
        Ok(())
    }

    /// The hero of its trade's other player without the artifact on that player's cursor (E24 M6
    /// T9: [`crate::remote::Remote::other_holds`]); none in a hot seat.
    fn other_holds(&self) -> Option<TradeHeld> {
        None
    }

    /// What the server told of the others' seats since the last call (E24 M8 T8b:
    /// [`crate::remote::Remote::presence`]); nothing in a hot seat.
    fn presence(&mut self) -> Vec<crate::remote::Presence> {
        Vec::new()
    }

    /// What happened to the connection since the last call (E24 M8 T8a, design-m8 §8.50:
    /// [`crate::remote::Remote::news`]); nothing in a hot seat.
    fn news(&mut self) -> Vec<crate::remote::News> {
        Vec::new()
    }

    /// The viewer's seat resigned from a server's game (E24 M8 T8b: [`crate::remote::Remote::
    /// resign`]): the game's refusal, the seat kept; a hot seat's is no seat to give up.
    ///
    /// # Errors
    /// The connection dropped.
    fn resign(&mut self) -> Result<Option<GameReject>, String> {
        Ok(None)
    }

    /// How many humans began a server's game, where it may be saved (E24 M8, design-m8 §8.63); none
    /// in a hot seat, or under rules without saves.
    fn savers(&self) -> Option<usize> {
        None
    }

    /// The game saved by its server as `name` ([`crate::remote::Remote::save`]); nothing in a hot
    /// seat, whose Save's screen writes it itself.
    fn save_as(&mut self, _name: &str) {}

    /// What the server told of the seat's saves since the last call
    /// ([`crate::remote::Remote::saves`]); nothing in a hot seat.
    fn saves(&mut self) -> Vec<SaveTold> {
        Vec::new()
    }

    /// A save dropped on the server ([`crate::remote::Remote::drop_save`]).
    fn drop_save(&mut self, _save: (&str, &str)) {}

    /// Whether the seat is dialed no more ([`crate::remote::Remote::gone`]); never in a hot seat.
    fn gone(&self) -> bool {
        false
    }

    /// Why the view must open again ([`crate::remote::Remote::anew`]); never in a hot seat.
    fn anew(&mut self) -> Option<crate::remote::Anew> {
        None
    }

    /// The connection dropped and the seat re-taken once the drop planned is due (E24 M8 T5c2,
    /// design-m8 §8.32: [`crate::remote::Online::dropped`]): whether it did, what happened to
    /// `lines`; a hot seat's never drops.
    ///
    /// # Errors
    /// The dial, the welcome, the re-join's record.
    fn dropped(&mut self, _lines: &mut Vec<String>) -> Result<bool, String> {
        Ok(false)
    }
}

impl Hosting for HotSeat<'_> {
    fn online(&self) -> bool {
        false
    }

    fn save_of(&self, game: Option<&Game>) -> Result<Game, String> {
        self.saved(game.ok_or("no game to save")?)
    }

    fn restart_of(&self, game: Option<&Game>) -> Option<GameSetup> {
        game.map(|game| self.restarted(game))
    }

    fn standing_of(&self, game: &Game) -> Result<Option<Standing>, String> {
        self.standing(game).map(Some)
    }

    fn at_rest(&mut self) -> Result<(), String> {
        self.here()
    }

    fn truth(&self, player: PlayerId, rules: &GameRuleset) -> Option<GameObservation> {
        self.observed(player, rules)
    }
}

impl Hosting for crate::remote::Online {
    fn online(&self) -> bool {
        true
    }

    fn say(&mut self, to: Option<PlayerId>, text: &str) -> Result<(), String> {
        self.host().say(to, text)
    }

    fn ping(&mut self) -> Result<(), String> {
        self.host().ping()
    }

    fn heard(&mut self) -> (Vec<crate::remote::Heard>, Vec<u32>) {
        (self.host().heard(), self.host().pinged())
    }

    fn hold(&mut self, place: Option<ArtifactPlace>) -> Result<(), String> {
        self.host().hold(place)
    }

    fn other_holds(&self) -> Option<TradeHeld> {
        self.host().other_holds()
    }

    fn begin_turn(&mut self, day: u32) -> Result<(), String> {
        self.host().begin_turn(day)
    }

    fn presence(&mut self) -> Vec<crate::remote::Presence> {
        self.host().presence()
    }

    fn battle_base(&self) -> Option<u32> {
        self.host().clock().and_then(|c| c.battle_ms)
    }

    fn level_base(&self) -> Option<u32> {
        self.host().clock().and_then(|c| c.level_up_ms)
    }

    fn news(&mut self) -> Vec<crate::remote::News> {
        self.host().news()
    }

    fn resign(&mut self) -> Result<Option<GameReject>, String> {
        self.host().resign()
    }

    fn savers(&self) -> Option<usize> {
        let host = self.host();
        let named = host.names().iter().filter(|name| !name.is_empty()).count();
        // (No name known: those still playing in the seat's view.)
        let view = self.seat(host.player()).and_then(|s| s.view.as_ref());
        let playing = view.map_or(0, |v| v.players.iter().filter(|p| p.human).count());
        host.keeps_saves()
            .then_some(if named > 0 { named } else { playing })
    }

    fn save_as(&mut self, name: &str) {
        self.host().save(name);
    }

    fn saves(&mut self) -> Vec<SaveTold> {
        self.host().saves()
    }

    fn drop_save(&mut self, save: (&str, &str)) {
        self.host().drop_save(save);
    }

    fn gone(&self) -> bool {
        crate::remote::Online::gone(self).is_some()
    }

    fn anew(&mut self) -> Option<crate::remote::Anew> {
        self.host().anew()
    }

    fn dropped(&mut self, lines: &mut Vec<String>) -> Result<bool, String> {
        crate::remote::Online::dropped(self, lines)
    }

    /// A server's game is saved by the server (ADR-0018 point 12; E24 M8: [`Hosting::save_as`]).
    fn save_of(&self, _game: Option<&Game>) -> Result<Game, String> {
        Err("a network game is saved by its server".to_owned())
    }

    /// No Restart over the wire (E24 M8 T7, T8).
    fn restart_of(&self, _game: Option<&Game>) -> Option<GameSetup> {
        None
    }
}

/// What play keeps from one human's view for the next (E24 M5 T5 part five, design §5.32,
/// *provisional*): the host's clock held while no human's turn runs on the screen (from the turn's
/// passing, by End Turn or by its time, to the next start of a turn's timer after its cover, the
/// next view's or, since E24 M5 T8 (F4, R4-1), a lone human's next day's in place:
/// the original starts the turn's timer there, `turn_timer_start` 0x4C78F0, while the session's
/// starts at the turn's passing: MCL-Q76) and while a human's battle runs (E24 M5 T6a, design
/// §5.33, MCL-Q75 (b): from its hand-over, `window::Session::battle`, to its return; the
/// session's clock times a battle against a monster on the turn's timer, the original's pauses
/// it for every battle and gives the time back), and the screen chat's lines as a view left
/// them, each by the host's time of its first draw (MCL-Q70).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Kept {
    /// The host's time a hold began, while it holds.
    since: Option<u64>,
    /// The host's time held so far.
    held: u64,
    /// The hold under way is a level-up's ([`Reader::levels`]).
    levels: bool,
    /// The chat's lines, oldest first.
    chat: Vec<(Said, Option<u64>)>,
    /// The warning's sound's length once read (E24 M5 T8, F4, R4-7:
    /// [`window::Session::warning_sample`]).
    warning: Option<Option<u32>>,
    /// The chat's sounds' lengths once read (E24 M8 T5b2c4b, [`window::Session::chat_samples`]).
    chat_samples: Option<[Option<u32>; 3]>,
    /// The players' own names by their colours (E24 M8 T7e, MCL-Q107 (c): a network game's, its
    /// setup's slots'); none, the colours'.
    names: BTreeMap<u8, String>,
    /// The other human players acting as the chat last looked, by colour (E24 M8 T5b2c4b: another
    /// human's turn's line as it begins, `network_message`'s 1016); none before it looked.
    acting: Option<Vec<u8>>,
    /// The host's settings as last read (E27 M5 T1b: at play's start and after each dialog);
    /// none without the host's dialogs.
    settings: Option<Settings>,
    /// The humans' heroes' destinations as each one's last view left them (E24 M8).
    goals: Vec<Goal>,
    /// The spell book's memory as the last book on the map left it (E24 M6 T5c2, design-m6
    /// §6.22: one per play session, every view's and player's, as the original's one global);
    /// none before the first book.
    book: Option<BookMemory>,
    /// The Kingdom Overview's page and rows as the last one left them (E24 L10): one per play
    /// session as [`Self::book`].
    overview: h3_map_view::overview::Memory,
    /// The colours of the last town's quick view (E24 L3, [`window::Session::quick_colours`]).
    quick_colours: Option<u8>,
    /// The spell book's page turns' clips once read (E24 M6 T9, `crate::page_turn`).
    turns: Option<Arc<PageTurns>>,
    /// The number of the message that last told the viewer's seat its clock and the session's
    /// clock when play first read it (E24 M8 T5c1, design-m8 §8.31: a server's time left counts
    /// down from its receipt).
    clocked: (u32, u64),
    /// The day of the last battle in the viewer's own turn, and the number of the message that told the clock a
    /// screen's word was said for (E24 M8, design-m8 §8.68: [`window::Session::begun`]).
    fought: Option<u32>,
    worded: u32,
    /// The human whose battle the map handed over last, until its return: another's here a computer
    /// attacked, the viewer's own next turn come or not since (E24's soak).
    handed: Option<PlayerId>,
    /// A server's turn's time left when the viewer's battle was handed over (E24 M8 T6a,
    /// design-m8 §8.35: [`window::Session::battle_ran`]), until its return was told.
    battle_left: Option<u32>,
    /// The viewer's battle since its hand-over (E24 M8 T6b2, design-m8 §8.37): whether its chess
    /// clocks were told (a battle against another player's side), and whether the server's
    /// computer played the viewer's side (an action told while its turn waited, no command sent:
    /// its clock ran out, SRV-Q32; the battle's end may come in the same read, its clocks then
    /// told none, [`window::Session::side_clock`]).
    duel: (bool, bool),
    /// How many of the trades told the viewer's seat were shown (E24 M6 T9, design-m6 §6.61:
    /// [`window::Session::trade_due`]).
    trades: u32,
    /// The report's lines of the connection's and of a setting not taken (E24 M8 T8a, `play/
    /// link.rs`), told with [`window::Session::dropped`]'s.
    notes: Vec<String>,
    /// The seat re-joined since those lines were told: the turn's time left goes with them.
    back: bool,
    /// What the player is to be told of the connection, in the chat.
    link: Vec<h3_map_view::clock::Linked>,
    /// What this machine's players were told of the eliminations, and what an End Turn left to tell
    /// the next view (E24 M8 T8b, `play/leave.rs`).
    standing: h3_map_view::ending::Standing,
    facts: Vec<h3_map_view::ending::Fact>,
    /// Which players were human as the chat last looked (E24 M8 T8b: a player handed over since
    /// left the game); none before it looked.
    human: Option<Vec<bool>>,
    /// The combinations each human's starting bonus completed, not answered yet (E24 M6,
    /// [`window::Session::start_asks`]).
    asks: BTreeMap<PlayerId, Completed>,
    /// What the viewer's battle's spoils complete ([`crate::gain_play::Spoils`]).
    spoils: crate::gain_play::Spoils,
    /// Why the view must open again (E24 M8 T8a step 4, [`window::Session::anew`]), until it is left.
    anew: Option<&'static str>,
    /// When the view opened, on the session's clock (E24 M8 T8a: a server's time left told before
    /// ran on until then, [`window::Session::clock`]).
    opened: u64,
}

impl Kept {
    /// A server's game's as it starts (E24 M8 T7e): `shown`'s names, and the lines the chat opens
    /// with, none drawn yet (the wait's at Begin, MCL-Q117 (a)).
    fn of_setup(shown: &crate::connect::Shown) -> Self {
        let line = |(from, text): &(u8, String)| {
            let line = Line {
                from: *from,
                to: None,
                whisper: false,
                text: text.clone(),
            };
            (Said::Player(line), None)
        };
        let names = (0_u8..).zip(&shown.names);
        Self {
            chat: shown.said.iter().map(line).collect(),
            names: (names.filter_map(|(colour, name)| Some((colour, name.clone()?)))).collect(),
            ..Self::default()
        }
    }

    /// The names `online`'s server tells of its players (E24 M8, v168), for those its setup did not:
    /// a seat taken again by another run of the program has none (§8.58's gap).
    fn told_names(&mut self, online: &crate::remote::Online) {
        let host = online.host();
        let view = online.seat(host.player()).and_then(|s| s.view.as_ref());
        let players = view.map_or(&[][..], |v| v.players.as_slice());
        let named = host.names().iter().zip(players);
        for (name, player) in named.filter(|(name, _)| !name.is_empty()) {
            let own = self.names.entry(player.colour);
            own.or_insert_with(|| name.clone());
        }
    }

    /// The session's clock at the host's `now` (ms): the host's less the time held.
    fn clock(&self, now: u64) -> u64 {
        let holding = self.since.map_or(0, |since| now.saturating_sub(since));
        now.saturating_sub(self.held).saturating_sub(holding)
    }

    /// The session's clock held from the host's `now` (a hold under way kept).
    fn hold(&mut self, now: u64) {
        self.since.get_or_insert(now);
    }

    /// The session's clock running again from the host's `now`.
    fn release(&mut self, now: u64) {
        self.levels = false;
        if let Some(since) = self.since.take() {
            self.held = self.held.saturating_add(now.saturating_sub(since));
        }
    }
}

/// Whether a computer's seat plays between the human `last` (none: the game's start) and
/// `player` in the seats' order (E24 M5 T5, design §5.31: its turn leaves the cover's four
/// buttons disabled); one defeated as `player`'s view has it
/// plays no turn (E24 M5 T8, F1, R1-9).
fn computers_between(seats: &[hot_seat::Seat], last: Option<PlayerId>, player: PlayerId) -> bool {
    let to = player.index();
    let between = |i: usize| match last.map(PlayerId::index) {
        None => i < to,
        Some(from) if from < to => from < i && i < to,
        Some(from) => i > from || i < to,
    };
    let view = seats.get(to).and_then(|s| s.view.as_ref());
    let out = |i: usize| {
        view.and_then(|v| v.players.get(i))
            .is_some_and(|p| p.defeated.is_some())
    };
    seats
        .iter()
        .enumerate()
        .any(|(i, s)| !s.human && between(i) && !out(i))
}

impl<H: GameHost> window::Session for Viewed<'_, H>
where
    Seats<H>: Hosting,
{
    fn map(&self) -> &Path {
        self.map
    }

    fn start_asks(&self) -> Option<Completed> {
        let asked = *self.kept.asks.get(&self.player)?;
        let view = self.hot.seat(self.player)?.view.as_ref()?;
        start_gain::still(view, self.rules.core(), asked).then_some(asked)
    }

    fn start_answered(&mut self) -> Option<Completed> {
        self.kept.asks.remove(&self.player)
    }

    fn rules(&self) -> &GameRuleset {
        self.rules
    }

    fn colour(&self) -> u8 {
        self.colour
    }

    fn record(&self) -> Result<(GameRecord, Live), String> {
        self.hot.since(self.player, self.from.as_ref())
    }

    fn fought(&self, battle: u32) -> Result<(GameRecord, u32), String> {
        match self.hot.fought_as(self.player, battle) {
            (player, _) if player == self.player => Ok((self.record()?.0, battle)),
            (player, n) => Ok((self.hot.since(player, None)?.0, n)),
        }
    }

    fn asked_in(&self, battle: u32) -> Result<(GameRecord, u32), String> {
        let asks = self.hot.hidden_asks(self.fighter());
        let other = asks.filter(|&player| player != self.player);
        match other.and_then(|player| Some((player, self.hot.began(player)?))) {
            Some((player, n)) => Ok((self.hot.since(player, None)?.0, n)),
            None => self.fought(battle),
        }
    }

    fn truth(&self) -> Option<GameObservation> {
        self.hot.truth(self.player, self.rules)
    }

    fn end_turn(&mut self, now: u64) -> Result<Ended, String> {
        // The clock read first (the session's rule): a turn whose time ran out is not ended twice
        // (E24 M5 T8, F1, R1-1). With the viewer's next turn running then (one human against
        // computers) that is its next day in this view, as after its own End Turn (since E24 M6 T8,
        // design-m6 §6.52: the view was left, and the next one, set up from before the day, stood on
        // the old day's map to its end, no cover there to begin the new one); a hot seat down to
        // one human's too, covered there (E24's soak: its next view took a start in which its player
        // still acts for a game's first day, and stood on the old one's map). One the game rejects (E24 M5 T8, F3,
        // R3-1: a decision of the viewer's open) changes nothing.
        self.elapse(self.kept.clock(now))?;
        // Over, or the viewer out of a server's game (E24 M8 T8b): the view goes on to its end. Out
        // of a hot seat's it leaves the map by its End Turn (`ADV-QUIRK-62`).
        if self.hot.result().is_some() || (self.out() && self.hot.online()) {
            return Ok(Ended::Over);
        }
        if let Some(why) = self.held_refusal().filter(|_| !self.out()) {
            return Ok(Ended::Refused(why));
        }
        if self.shows() {
            if let Some(why) = self.given(GameCommand::EndTurn {})? {
                return Ok(Ended::Refused(why.text()));
            }
            self.shown = self.turns();
        } else if !self.hot.online() && self.hot.viewer() == Some(self.player) {
            self.shown = self.turns();
            self.ran_out = None;
        }
        if !self.runs(now) {
            if self.hot.result().is_some() {
                return Ok(Ended::Over);
            }
            // A server's game (E24 M8 T5a): the view waits through the other players' turns; since
            // E24 L2 a game's of this machine through its computers', until the next human's.
            if self.hot.online() || self.hot.computer_acts() {
                self.waits = true;
                self.told = self.told_now();
                self.humans = humans_of(self.hot, self.player);
                return Ok(Ended::Waits);
            }
            return Ok(Ended::Left);
        }
        // A hot seat down to one human (MCL-Q73): its next day in place is covered too, the
        // session's clock held from the turn's passing to its timer's start after the cover
        // (MCL-Q76; E24 M5 T8, F4, R4-1); a lone human's timed one to its start after the
        // computers' turns (E24 M6 T8).
        if self.seated.is_some() || self.limit.is_some() {
            self.kept.hold(now);
        }
        Ok(Ended::Again)
    }

    fn waits(&self) -> bool {
        self.waits
    }

    fn kept(&mut self, now: u64) -> Result<Option<KeptMessage>, String> {
        self.split().1.kept_message(now)
    }

    fn towns(&self) -> Option<Vec<u16>> {
        let view = self.hot.seat(self.player)?.view.as_ref()?;
        let own = viewer_towns(view);
        Some(own.into_iter().map(|t| t.town).collect())
    }

    fn tells(&self, town: u16) -> bool {
        (self.hot.seat(self.player))
            .and_then(|seat| seat.view.as_ref())
            .is_some_and(|v| (v.towns.iter()).any(|t| t.town == town && t.buildings.is_some()))
    }

    fn trade(&self) -> Option<Traded> {
        let view = self.hot.seat(self.player)?.view.as_ref()?;
        let trade = view.trade?;
        let heroes = (trade.heroes.iter())
            .filter_map(|&hero| {
                let on = view.adventure.heroes.iter().find(|h| h.id == hero)?;
                let info = view.heroes.iter().find(|h| h.id == hero);
                Some((on.clone(), info.cloned()))
            })
            .collect();
        // Of the open trade's other hero alone.
        let held = (self.hot.other_holds()).filter(|held| trade.heroes.contains(&held.hero));
        Some(Traded {
            trade,
            heroes,
            held,
        })
    }

    fn hold(&mut self, place: Option<ArtifactPlace>) -> Result<(), String> {
        self.hot.hold(place)
    }

    fn trade_due(&self) -> Option<(u32, bool)> {
        let seat = self.hot.seat(self.player).filter(|_| self.waits)?;
        let open = trade_due(self.hot, self.player, self.kept.trades);
        (seat.trades() > self.kept.trades).then_some((seat.trades(), open))
    }

    fn traded(&self) -> Option<&[GameObservation; 2]> {
        self.hot.seat(self.player)?.traded()
    }

    fn trade_shown(&mut self, shown: bool) {
        let told = self.hot.seat(self.player).map_or(0, hot_seat::Seat::trades);
        self.kept.trades = told.saturating_sub(u32::from(!shown));
        // The player in turn waits for this screen once it asks (E24 M8, design-m8 §8.68).
        let view = self.hot.seat(self.player).and_then(|s| s.view.as_ref());
        if let Some(trade) = view.and_then(|v| v.trade).filter(|_| shown) {
            let heroes = trade.heroes;
            self.hot.host_mut().begin(BegunScreen::Meeting { heroes });
        }
    }

    fn dropped(&mut self, now: u64) -> Result<Vec<String>, String> {
        // What happened to a connection lost by itself since the last pass, whose re-join any read
        // may bring (E24 M8 T8a, design-m8 §8.50), then a drop planned.
        self.linked();
        let mut lines = Vec::new();
        if self.hot.dropped(&mut lines)? {
            // What the seat missed folded at once (E24 M8 T5c2, design-m8 §8.32): the seat's clock
            // told anew (its re-join's `GameClock`, stamped now as play reads it), the others' turns
            // grafted at the next wait. A running turn's timer is not placed again: the server's
            // clock runs on through the drop, as the view's does (the time left told for the
            // record).
            self.elapse(self.kept.clock(now))?;
            self.kept.back = true;
        }
        self.linked();
        self.kept.notes.append(&mut lines);
        let mut lines = std::mem::take(&mut self.kept.notes);
        if std::mem::take(&mut self.kept.back)
            && self.shows()
            && let Some(left) = self.turn_left(now)
        {
            lines.push(format!("the turn's time left after the re-join: {left} ms"));
        }
        Ok(lines)
    }

    fn tick(&mut self, now: u64) -> Result<bool, String> {
        // At the game's end, or the viewer's, the view goes on to its own (E24 M8 T8b); what is
        // hosted over it closes ([`window::Session::passed`]).
        let runs = self.split().1.tick(now)?;
        Ok(runs || self.ends())
    }

    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.split().1.passed(now)
    }

    fn waited(&mut self, now: u64) -> Result<Ended, String> {
        self.elapse(self.kept.clock(now))?;
        // A battle begun against the waiting viewer (E24 M8 T6b1, design-m8 §8.36): held once its
        // `Snapshot` came, before its attacker's walk is grafted on (the view hands it over at the
        // walk's end).
        self.hot.await_opening(self.player)?;
        // The view opens again (E24 M8 T8a): nothing of the record told anew is grafted on.
        if !self.follows() {
            return Ok(Ended::Waits);
        }
        // The humans as the view waits now (E24 M8 T5b2c3c): a hand-over after it is kept.
        self.humans = humans_of(self.hot, self.player);
        // More of the others' turns told since (E24 M8 T5b1): their walks grafted on as they come.
        let told = self.told_now();
        let grew = core::mem::replace(&mut self.told, told) != told;
        if self.hot.viewer() == Some(self.player) && self.turns() > self.shown {
            self.waits = false;
            self.shown = self.turns();
            return Ok(Ended::Again);
        }
        // Another human's of a hot seat (E24 L2): this view is left once it showed the computers'
        // turns before it.
        if self.passed_on() {
            return Ok(Ended::Passed);
        }
        // The game over (E24 M8 T8b): the view waits on to its end ([`Self::leaving`]).
        Ok(if grew { Ended::Grew } else { Ended::Waits })
    }

    fn leave(&mut self) {
        let ran_out = self.ran_out.take();
        self.left = ran_out.or_else(|| self.hot.leave(self.player));
    }

    fn moves(&mut self, hero: u16) -> Result<Option<Option<Moves>>, String> {
        let asked = self.hot.ask(self.player, GameQuery::Moves { hero })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Moves { moves, .. }) => moves,
            _ => None,
        }))
    }

    fn ways(&mut self, hero: u16) -> Result<Option<Option<Ways>>, String> {
        let asked = self.hot.ask(self.player, GameQuery::Ways { hero })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Ways { ways, .. }) => ways,
            _ => None,
        }))
    }

    fn goals(&self) -> Vec<(u8, Pos)> {
        let own = |hero: u8| {
            let view = self.hot.seat(self.player).and_then(|s| s.view.as_ref());
            view.is_none_or(|v| {
                (v.heroes.iter().filter_map(|h| h.details.as_ref()))
                    .any(|d| d.hero_type == u16::from(hero))
            })
        };
        // stub: MCL-STUB-89 (a network game's after the client's restart: none kept)
        (self.kept.goals.iter())
            .filter(|g| g.colour == self.colour && own(g.hero))
            .map(|g| {
                let [x, y, z] = g.to;
                (g.hero, Pos { x, y, z })
            })
            .collect()
    }

    fn keep_goals(&mut self, goals: &[(u8, Pos)]) {
        let colour = self.colour;
        self.kept.goals.retain(|g| g.colour != colour);
        self.kept.goals.extend(goals.iter().map(|&(hero, to)| Goal {
            colour,
            hero,
            to: [to.x, to.y, to.z],
        }));
    }

    fn walk(&mut self, now: u64, hero: u16, path: Vec<WirePos>) -> Result<Option<String>, String> {
        let command = AdventureCommand::MoveHero { hero, path };
        self.command(now, GameCommand::Adventure { command })
    }

    fn walk_off(
        &mut self,
        now: u64,
        (hero, path): (u16, Vec<WirePos>),
        step_ms: u32,
    ) -> Result<Option<String>, String> {
        self.command(now, walks::command(hero, path, step_ms))
    }

    fn stride(&mut self, after: u32, ask: Option<bool>) -> Result<Strode, String> {
        self.strode(after, ask)
    }

    fn last_told(&self) -> u32 {
        self.told_now()
    }

    fn decision(&self) -> Option<Decision> {
        self.hot.decision(self.player)
    }

    fn answer(&mut self, now: u64, answer: Answer) -> Result<Option<String>, String> {
        // Another human's level-up held in the viewer's turn (E24 M5 T9b, `MCL-STUB-19` lifted):
        // asked in the view, answered through its owner's seat (the clock read first, as a
        // command's; the session stops the turn's timer while it holds).
        let refused = if let Some(other) = self.held_other() {
            self.elapse(self.kept.clock(now))?;
            let refused = self.hot.play(other, GameCommand::Answer { answer })?;
            refused.map(|why| format!("{why:?}"))
        } else {
            self.command(now, GameCommand::Answer { answer })?
        };
        self.split().1.levels(now);
        Ok(refused)
    }

    fn revisit(&mut self, now: u64, hero: u16) -> Result<Option<String>, String> {
        let command = AdventureCommand::Revisit { hero };
        self.command(now, GameCommand::Adventure { command })
    }

    fn seated(&self) -> Option<&Seated> {
        self.seated.as_ref()
    }

    // A game begun or restarted (no command played: a save made before any reads the same),
    // its view's first, uncovered.
    // A server's game (E24 M8 T5a) on its first day (a seat re-taken then too).
    fn first_day(&self) -> bool {
        let first = || {
            let seat = self.hot.seat(self.player);
            seat.and_then(|s| s.view.as_ref())
                .is_some_and(|v| v.day == 1)
        };
        let begun = self.game.map_or_else(first, |game| game.played.is_empty());
        self.from.is_none() && self.seated.is_none() && begun
    }

    fn clock(&self) -> Option<(u32, Option<u32>)> {
        // A server's view that opens waiting (E24 M8 T5c1) times its next turn from that turn's
        // start, the host's time left told then ([`Self::turn_left`]). One opened a while after
        // its time left was told (E24 M8 T8a: after a battle fought first) has what is left then.
        let since = self.kept.opened.saturating_sub(self.kept.clocked.1);
        let ran = u32::try_from(since).unwrap_or(u32::MAX);
        let left = self
            .hot
            .seat(self.player)
            .and_then(|s| s.clock)
            .and_then(|c| c.turn)
            .map(|t| t.left_ms.saturating_sub(if t.running { ran } else { 0 }))
            .filter(|_| !self.waits);
        self.limit.map(|limit| (limit, left))
    }

    fn turn_left(&mut self, now: u64) -> Option<u32> {
        // A server runs the turn's clock on its own (E24 M8 T5c1, design-m8 §8.31): its time left
        // as told, less what ran since play first read it; the hot seat's session is held until
        // the view's timer starts, so the view's own is the session's.
        if !self.hot.online() {
            return None;
        }
        let limit = self.limit?;
        let timer = self.hot.seat(self.player)?.clock?.turn?;
        let since = self.kept.clock(now).saturating_sub(self.kept.clocked.1);
        let since = u32::try_from(since).unwrap_or(u32::MAX);
        let ran = if timer.running { since } else { 0 };
        Some(timer.left_ms.saturating_sub(ran).min(limit))
    }

    fn warning_sample(&mut self, read: &mut dyn FnMut() -> Option<u32>) -> Option<u32> {
        *self.kept.warning.get_or_insert_with(read)
    }

    fn chat(&mut self, now: u64) -> Vec<ChatLine> {
        let base = i64::try_from(now).unwrap_or(i64::MAX);
        std::mem::take(&mut self.kept.chat)
            .into_iter()
            .map(|(said, drawn)| ChatLine {
                said,
                drawn: drawn.map(|d| i64::try_from(d).unwrap_or(i64::MAX).saturating_sub(base)),
            })
            .collect()
    }

    fn keep_chat(&mut self, lines: Vec<ChatLine>, ms: u32, now: u64) {
        let base = i64::try_from(now).unwrap_or(i64::MAX) - i64::from(ms);
        self.kept.chat = lines
            .into_iter()
            .map(|l| {
                let drawn = l.drawn.map(|d| u64::try_from(base + d).unwrap_or(0));
                (l.said, drawn)
            })
            .collect();
    }

    fn chat_samples(&mut self, read: &mut dyn FnMut() -> [Option<u32>; 3]) -> [Option<u32>; 3] {
        *self.kept.chat_samples.get_or_insert_with(read)
    }

    fn names(&self) -> BTreeMap<u8, String> {
        let seats = self.hot.seats().iter();
        let typed = seats.filter_map(|s| Some((s.colour, s.name.clone()?)));
        typed.chain(self.kept.names.clone()).collect()
    }

    fn humans(&self) -> Vec<u8> {
        let players = self.players();
        players
            .iter()
            .filter(|p| p.human)
            .map(|p| p.colour)
            .collect::<Vec<u8>>()
            .into_iter()
            .chain(players.is_empty().then_some(self.colour))
            .collect()
    }

    fn say(&mut self, typed: &Typed) -> Result<(), String> {
        match typed {
            Typed::Ping(_) => self.hot.ping(),
            Typed::Line { to: None, text } => self.hot.say(None, text),
            // A whisper to a colour of a player of the game but the viewer's own (the server's
            // rule, `GameSession::say`: the original sends to a colour without a seat nothing).
            Typed::Line {
                to: Some(colour),
                text,
            } => match self.player_of(*colour) {
                Some(to) if to != self.player => self.hot.say(Some(to), text),
                _ => Ok(()),
            },
        }
    }

    fn heard(&mut self) -> Vec<Said> {
        self.linked();
        self.leavings();
        let (lines, pings) = self.hot.heard();
        let mut said: Vec<Said> = lines
            .into_iter()
            .filter_map(|h| {
                let from = self.colour_of(h.from)?;
                Some(Said::Player(Line {
                    from,
                    to: None,
                    whisper: h.whisper,
                    text: h.text,
                }))
            })
            .collect();
        said.extend(pings.into_iter().map(Said::Ping));
        said.extend(self.kept.link.drain(..).map(Said::Link));
        // Another human's turn begun (`network_message`'s 1016: GENRLTXT 352), over a server.
        if self.hot.online() {
            let acting: Vec<u8> = self
                .players()
                .iter()
                .filter(|p| p.human && p.acting && p.colour != self.colour)
                .map(|p| p.colour)
                .collect();
            if let Some(before) = self.kept.acting.replace(acting.clone()) {
                said.extend(
                    acting
                        .into_iter()
                        .filter(|c| !before.contains(c))
                        .map(Said::Turn),
                );
            }
        }
        said
    }

    fn started(&mut self, now: u64) {
        self.kept.release(now);
        // The view's turn's timer starts (E24 M8 T10, design-m8 §8.56): what came before it was
        // shown (the others' walks, a battle's result, the last turn's expiry's box). A server's
        // turn's time waits for the word; one that passed on already has none to begin.
        if let Some(day) = self.day().filter(|_| self.shows()) {
            // A connection lost meanwhile: said again at the re-join, or the seat gone.
            let _ = self.hot.begin_turn(day);
        }
    }

    fn begun(&mut self, what: window::Begun) {
        let Some(seat) = self.hot.seat(self.player).filter(|_| self.hot.online()) else {
            return;
        };
        // Said once for each clock told that waits for it.
        let told = seat.clocked();
        let Some(clock) = seat.clock.filter(|_| self.kept.worded != told) else {
            return;
        };
        let day = self.day();
        match what {
            window::Begun::Battle if clock.battle.is_some_and(|duel| duel.begins) => {
                self.hot.begin_battle();
            }
            window::Begun::LevelUp if clock.level_up.is_some_and(|timer| !timer.running) => {
                let Some(Decision::LevelUp { level_up }) = self.hot.decision(self.player) else {
                    return;
                };
                let (hero, level) = (level_up.hero, level_up.level);
                let screen = BegunScreen::LevelUp { hero, level };
                self.hot.host_mut().begin(screen);
            }
            window::Begun::Map if clock.begins && self.kept.fought == day && self.shows() => {
                // As the turn's start's ([`window::Session::started`]).
                let _ = day.map(|day| self.hot.begin_turn(day));
            }
            _ => return,
        }
        self.kept.worded = told;
    }

    fn battle(&mut self, now: u64, battle: u32) -> Option<GameSeat> {
        // Another human's here, attacked by a computer while this view waits (E24 L2).
        let (player, battle) = self.hot.fought_as(self.player, battle);
        if self.hot.fighting() != Some(player) {
            return None;
        }
        let seat = self.hot.battle_at(player, battle)?;
        self.kept.handed = Some(player);
        self.kept.fought = self.day().filter(|_| !self.waits);
        if self.hot.online() {
            // A server's turn's timer runs on through the viewer's battle (E24 M8 T6a, design-m8
            // §8.35; SRV-Q31: against monsters, its end the computer's): the session's clock not
            // held, the time left at the hand-over kept for the return (against another player's
            // side stopped, E24 M8 T6b2: its time left as told). The battle's run-out sides told
            // from here ([`window::Session::side_clock`]).
            self.kept.battle_left = self.turn_left(now);
            self.kept.duel = (false, false);
        } else {
            // MCL-Q75 (b): the battle pauses the turn's timer (E24 M5 T6a, design §5.33).
            self.kept.hold(now);
        }
        Some(seat)
    }

    fn hidden_battle(&mut self, now: u64, battle: u32) -> bool {
        let (player, battle) = self.hot.fought_as(self.player, battle);
        self.hot.to_front(player, battle);
        self.kept.handed = Some(player);
        self.kept.fought = self.day().filter(|_| !self.waits);
        // MCL-Q75 (b), as a shown one's ([`window::Session::battle`]).
        let holds = !self.hot.online();
        if holds {
            self.kept.hold(now);
        }
        holds
    }

    fn battle_ran(&mut self, now: u64) -> Option<u32> {
        // E24 M8 T6a: the server's time left at the hand-over less its time left now. A battle
        // against another player's side stopped it (E24 M8 T6b2, SRV-Q32): only the time since
        // the server resumed it at the battle's end (stamped as read, `side_clock`, or now if the
        // return read it).
        self.stamp(self.kept.clock(now));
        let before = self.kept.battle_left.take()?;
        // The turn passed on in the battle (its time ran out there): the battle took all it had
        // left, whatever later turn's clock came by the return (E24 M8 T6b2: T6a's runner found
        // its day 3's).
        if !self.shows() {
            return Some(before);
        }
        let after = self.turn_left(now)?;
        Some(before.saturating_sub(after))
    }

    fn level_clock(&mut self, now: u64) -> Option<window::SideClock> {
        // Its time left as told, less what ran since play first read it (E24 M8 T6b3, design-m8
        // §8.38; restarted by the server at each answer, a new telling).
        let at = self.kept.clock(now);
        self.stamp(at);
        let timer = self.hot.seat(self.player)?.clock?.level_up?;
        let since = at.saturating_sub(self.kept.clocked.1);
        let ran = if timer.running {
            u32::try_from(since).unwrap_or(u32::MAX)
        } else {
            0
        };
        Some(window::SideClock {
            base: self.hot.level_base().unwrap_or(timer.left_ms),
            left: timer.left_ms.saturating_sub(ran),
            running: timer.running,
        })
    }

    fn turn_held(&mut self) -> bool {
        // The server stops the turn's timer while a level-up holds the game (E24 M8 T6b3), the
        // viewer's own or another's whose wait the view shows; since E24 M8 T9 (R6-4) through a
        // battle against another player's side too, which a hidden one plays under the map (with a
        // limit of its own or, by default, without: no clock of it told then).
        let clock = self.hot.seat(self.player).and_then(|s| s.clock);
        let fights = self.hot.fighting() == Some(self.player);
        let fought = self.kept.fought.is_some() && self.day() == self.kept.fought;
        let held = clock.is_some_and(|c| {
            // A timer that waits for the view's own word at the turn's start is no hold (E24 M8
            // T10); one that waits for the map after a battle is (§8.68).
            let back = c.begins && fought;
            let stopped = c.turn.is_some_and(|t| !t.running) && (back || !c.begins);
            stopped && (c.level_up.is_some() || c.waits || fights || back)
        });
        held && self.hot.online() && self.shows()
    }

    fn level_wait(&self) -> bool {
        self.level_waits()
    }

    fn level_open(&self, hero: Option<u16>, level: u8) -> bool {
        matches!(
            self.hot.decision(self.player),
            Some(Decision::LevelUp { level_up })
                if level_up.level == level && hero.is_none_or(|h| h == level_up.hero)
        )
    }

    fn side_clock(&mut self, now: u64, attacker: bool) -> Option<window::SideClock> {
        if !self.hot.online() {
            return None;
        }
        // A clock told during the battle stamped as read now (E24 M8 T6b2): each duel's after a
        // command, the turn's resumed at its end, whose time left counts from here.
        let at = self.kept.clock(now);
        self.stamp(at);
        let base = self.hot.battle_base();
        let duel = self.hot.seat(self.player)?.clock.and_then(|c| c.battle);
        let (told, played) = &mut self.kept.duel;
        *told |= duel.is_some();
        // The server's computer played the side: its clock ran out, whatever was told after it
        // (the battle's end, in the same read: no duel told then).
        if *told && *played {
            return Some(window::SideClock {
                base: base.unwrap_or(0),
                left: 0,
                running: false,
            });
        }
        let duel = duel?;
        let timer = if attacker {
            duel.attacker
        } else {
            duel.defender
        };
        let since = at.saturating_sub(self.kept.clocked.1);
        let ran = if timer.running {
            u32::try_from(since).unwrap_or(u32::MAX)
        } else {
            0
        };
        Some(window::SideClock {
            base: base.unwrap_or(timer.left_ms),
            left: timer.left_ms.saturating_sub(ran),
            running: timer.running,
        })
    }

    fn army(&self, hero: u16) -> Option<Vec<ArmyStack>> {
        // The seat's view (E24 M8 T3d: its `GameArmies`, SRV-STUB-9 lifted).
        self.hot.army(self.player, hero)
    }

    fn facts(&self, hero: u16) -> Option<HeroFacts> {
        // The seat's view (E24 M8 T3c: its `GameFacts`, MCL-STUB-100 lifted).
        self.hot.facts(self.player, hero)
    }

    fn artifact_moves(&self) -> bool {
        // A query of the host's (E24 M6 T9: a server's answers it too, MCL-STUB-106 lifted).
        true
    }

    fn artifact_held(&self, heroes: (u16, u16), held: &Held, steps: &[HeldStep]) -> Option<Read> {
        self.hot.artifact_held(self.player, heroes, (held, steps))
    }

    fn combinations(&self) -> BTreeSet<u32> {
        self.hot
            .seat(self.player)
            .map(|seat| seat.combinations.clone())
            .unwrap_or_default()
    }

    fn remember(&mut self, combinations: BTreeSet<u32>) {
        self.hot.remember(self.player, combinations);
    }

    fn view(&self) -> Option<GameObservation> {
        self.hot.seat(self.player)?.view.clone()
    }

    fn view_before(&self, n: u32) -> Option<GameObservation> {
        self.hot.view_before(self.player, n)
    }

    fn closing_view(&self) -> Option<GameObservation> {
        let left = self.ran_out.as_ref().map(|left| left.view.clone());
        left.or_else(|| self.view())
    }

    fn treasury(&self) -> Option<[i32; 7]> {
        let left = self.ran_out.as_ref().map(|left| &left.view);
        let view = left.or_else(|| self.hot.seat(self.player)?.view.as_ref())?;
        Some(crate::purse::amounts(&view.treasury))
    }

    fn log_lit(&self) -> Option<bool> {
        let left = self.ran_out.as_ref().map(|left| &left.view);
        let view = left.or_else(|| self.hot.seat(self.player)?.view.as_ref())?;
        Some(h3_map_view::quest_log::lists(&view.quests))
    }

    fn manage(&mut self, now: u64, command: GameCommand) -> Result<Option<String>, String> {
        self.command(now, command)
    }

    fn town(&mut self, now: u64, command: TownCommand) -> Result<Option<String>, String> {
        self.command(now, GameCommand::Town { command })
    }

    fn offer(&mut self, town: u16) -> Result<Option<Option<TownOffer>>, String> {
        // E24 M7 T4d1: the hall's offer, the engine's; since E24 M8 T5a asked without waiting.
        let asked = self.hot.ask(self.player, GameQuery::TownOffer { town })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::TownOffer { offer, .. }) => offer,
            _ => None,
        }))
    }

    fn town_screen(&mut self, town: u16) -> Result<Option<Option<TownScreen>>, String> {
        // E24 M7's T90 read-in: the town screen's facts, the engine's (`h3_game::town_screen`);
        // asked without waiting as the hall's offer.
        let asked = self.hot.ask(self.player, GameQuery::TownScreen { town })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::TownScreen { screen, .. }) => screen,
            _ => None,
        }))
    }

    fn book(
        &mut self,
        hero: u16,
        moved: &[MovedArtifact],
    ) -> Result<Option<Option<Vec<BookSpell>>>, String> {
        // E24 M6 T5c2: the hero's book, the engine's; asked without waiting as the hall's offer.
        let moved = moved.to_vec();
        let asked = (self.hot).ask(self.player, GameQuery::Book { hero, moved })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Book { spells, .. }) => spells,
            _ => None,
        }))
    }

    fn cast(
        &mut self,
        now: u64,
        hero: u16,
        spell: u16,
        target: Option<WirePos>,
    ) -> Result<window::Cast, String> {
        // E24 M6 T5f1: a cast, the engine's; its refusal kept as the engine's. Since E24 M6 T5f2
        // with the target chosen in its dialog or list.
        self.elapse(self.kept.clock(now))?;
        if let Some(why) = self.held_refusal() {
            return Ok(Err(Refusal::Other(why)));
        }
        if !self.shows() {
            return Ok(Err(Refusal::Other("the turn's time ran out".into())));
        }
        let command = GameCommand::Cast {
            hero,
            spell,
            target,
        };
        Ok(match self.given(command)? {
            None => Ok(self.hot.last_events(self.player)),
            Some(Refused::Game(GameReject::Cast { error })) => Err(Refusal::Cast(error)),
            Some(other) => Err(Refusal::Other(other.text())),
        })
    }

    fn cast_targets(&mut self, hero: u16, spell: u16) -> Result<Option<window::Targets>, String> {
        // E24 M6 T5f2: the engine's targets and its refusal before them; asked without waiting as
        // the book.
        if let Some(why) = self.held_refusal() {
            return Ok(Some(Err(Refusal::Other(why))));
        }
        if !self.shows() {
            return Ok(Some(Err(Refusal::Other("the turn's time ran out".into()))));
        }
        let asked = self
            .hot
            .ask(self.player, GameQuery::CastTargets { hero, spell })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::CastTargets {
                refused: Some(reject),
                ..
            }) => Err(Refusal::Cast(reject)),
            Some(GameAnswer::CastTargets { targets, .. }) => Ok(targets),
            other => Err(Refusal::Other(format!("no targets answered: {other:?}"))),
        }))
    }

    fn glance(&mut self, hero: u16, at: WirePos) -> Result<Option<Option<MonsterGlance>>, String> {
        // E24 M6 T9: a look, whatever holds the turn; asked without waiting as the book.
        let asked = self.hot.ask(self.player, GameQuery::Monster { hero, at })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Monster { glance, .. }) => glance,
            _ => None,
        }))
    }

    fn biography(&mut self, hero: u16) -> Result<Option<Option<String>>, String> {
        // E24 L5: a look, whatever holds the turn; asked without waiting as the book.
        let asked = self.hot.ask(self.player, GameQuery::Biography { hero })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Biography { text, .. }) => text,
            _ => None,
        }))
    }

    fn quick_colours(&self) -> Option<u8> {
        self.kept.quick_colours
    }

    fn keep_quick_colours(&mut self, colours: u8) {
        self.kept.quick_colours = Some(colours);
    }

    fn tile_glance(&mut self, at: WirePos) -> Result<Option<Option<TileGlance>>, String> {
        // E24 L3: a look, whatever holds the turn; asked without waiting as the book.
        let asked = self.hot.ask(self.player, GameQuery::Tile { at })?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Tile { glance, .. }) => glance,
            _ => None,
        }))
    }

    fn forget_looks(&mut self) {
        self.hot.forget_looks(self.player);
    }

    fn rumour(&mut self) -> Result<Option<Option<Rumour>>, String> {
        // E24 M6 T6c2a: the tavern's rumour, the engine's (`h3_game::rumour`); asked without
        // waiting as the book.
        let asked = self.hot.ask(self.player, GameQuery::Rumour)?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Rumour { rumour }) => rumour,
            _ => None,
        }))
    }

    fn income(&mut self) -> Result<Option<Option<Vec<Amount>>>, String> {
        // E24 L10: the day's income, the engine's; asked without waiting as the rumour.
        let asked = self.hot.ask(self.player, GameQuery::Income)?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Income { income }) => income,
            _ => None,
        }))
    }

    fn thieves_guild(&mut self) -> Result<Option<Option<ThievesGuild>>, String> {
        // E24 M6 T6c2b: the Thieves' Guild from a map Tavern's dialog, the engine's
        // (`h3_game::thieves_guild`: level 0 while the decision is a map Tavern's and the viewer
        // owns no Tavern, TWN-TAV-007); asked without waiting as the rumour.
        let asked = self.hot.ask(self.player, GameQuery::ThievesGuild)?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::ThievesGuild { guild }) => guild,
            _ => None,
        }))
    }

    fn others(&self) -> Option<(GameRecord, Live)> {
        self.hot.others(self.player, self.from.as_ref())
    }

    fn informs(&self) -> bool {
        self.dialogs.as_deref().is_some_and(Dialogs::informs)
    }

    fn scenario(&mut self) -> Result<Option<Option<Scenario>>, String> {
        // E24 L8b: the same for every player, on any turn; asked without waiting as the puzzle.
        let asked = self.hot.ask(self.player, GameQuery::Scenario)?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Scenario { scenario }) => scenario.map(|told| *told),
            _ => None,
        }))
    }

    fn duration(&self) -> u8 {
        let minutes = self.limit.map_or(0, |ms| ms / 60_000);
        let records = (0..).zip(crate::host::TURN_MINUTES);
        let mut found = records.filter(|(_, m)| u32::from(*m) == minutes);
        found
            .next()
            .map_or(hot_seat::UNLIMITED, |(record, _)| record)
    }

    fn information(&mut self, informed: Informed) -> Result<Box<dyn Attended + '_>, String> {
        let (dialogs, read) = self.split();
        let dialog = dialogs
            .ok_or("no dialogs are lent")?
            .information(informed)?;
        Ok(Box::new(Watched::new(dialog, read)))
    }

    fn puzzle(&mut self) -> Result<Option<Option<Puzzle>>, String> {
        // E24 L8: the viewer's puzzle map, the engine's (`h3_game::puzzle`), on any turn; asked
        // without waiting as the rumour.
        let asked = self.hot.ask(self.player, GameQuery::Puzzle)?;
        Ok(asked.map(|answer| match answer {
            Some(GameAnswer::Puzzle { puzzle }) => puzzle,
            _ => None,
        }))
    }

    fn dig(&mut self, now: u64, hero: u16) -> Result<Result<Vec<GameEvent>, Undug>, String> {
        // E24 L8: a dig, the engine's; its refusal kept as the engine's, as a cast's.
        self.elapse(self.kept.clock(now))?;
        if let Some(why) = self.held_refusal() {
            return Ok(Err(Undug::Other(why)));
        }
        if !self.shows() {
            return Ok(Err(Undug::Other("the turn's time ran out".into())));
        }
        let command = AdventureCommand::Dig { hero };
        Ok(match self.given(GameCommand::Adventure { command })? {
            None => Ok(self.hot.last_events(self.player)),
            Some(Refused::Game(GameReject::Adventure { error })) => Err(Undug::Game(error)),
            Some(other) => Err(Undug::Other(other.text())),
        })
    }

    fn book_memory(&self) -> Option<BookMemory> {
        self.kept.book
    }

    fn keep_book(&mut self, memory: BookMemory) {
        self.kept.book = Some(memory);
    }

    fn overview_memory(&self) -> h3_map_view::overview::Memory {
        self.kept.overview
    }

    fn keep_overview(&mut self, memory: h3_map_view::overview::Memory) {
        self.kept.overview = memory;
    }

    fn page_turns(&self) -> Option<Arc<PageTurns>> {
        let on = self.kept.settings.is_none_or(|s| s.spell_book);
        self.kept.turns.clone().filter(|_| on)
    }

    fn read_page_turns(&mut self, read: &dyn Fn() -> PageTurns) -> Vec<String> {
        if self.kept.turns.is_some() {
            return Vec::new();
        }
        let turns = self.kept.turns.insert(Arc::new(read()));
        turns.missing.clone()
    }

    fn last_events(&self) -> Vec<GameEvent> {
        self.hot.last_events(self.player)
    }

    fn lent(&self, hero: u16) -> Option<window::Lent> {
        // A server's seat holds its own frames alone: nothing to lend (`docs/06-security.md`).
        if self.hot.online() {
            return None;
        }
        let mut others = (self.hot.seats().iter()).filter(|s| s.human && s.player != self.player);
        let (seat, view) = others.find_map(|seat| {
            let view = seat.view.as_ref()?;
            let on_map = (view.adventure.heroes.iter()).any(|h| h.id == hero && h.own.is_some());
            let held = view.adventure.garrison_heroes.iter().any(|g| g.id == hero);
            (on_map || held).then_some((seat, view))
        })?;
        Some(window::Lent {
            colour: seat.colour,
            view: view.clone(),
            events: self.hot.since_command(seat.player),
        })
    }

    fn opening(&mut self, battle: u32) -> Option<GameSeat> {
        let (player, battle) = self.hot.fought_as(self.player, battle);
        (self.hot.fighting() == Some(player))
            .then(|| self.hot.battle_ahead(player, battle))
            .flatten()
    }

    fn serve(&mut self, seat: &mut GameSeat) -> Result<Vec<String>, String> {
        // The viewer's side's turn waiting with no command sent (E24 M8 T6b2): an action told
        // meanwhile is the server's computer's for the side (its chess clock ran out).
        let waiting = self.hot.online() && seat.turn().is_some();
        let actions = |seat: &GameSeat| seat.record().map_or(0, |r| r.commands().count());
        let before = actions(seat);
        // A drop planned inside a battle (E24 M8 T8a, `connect --drop-battle`), then the pass.
        let mut lines = Vec::new();
        let dropped = self.hot.battle_dropped(&mut lines);
        self.kept.notes.append(&mut lines);
        dropped?;
        let refused = self.hot.serve(seat)?;
        // What a beaten hero's artifacts complete, asked over the battle (E24 design-m6 §6.48).
        let told = (self.fighter(), self.rules.core());
        (self.kept.spoils).pass(&mut *self.hot, seat, told, &mut self.kept.notes);
        self.follows();
        self.kept.duel.1 |= waiting && actions(seat) > before;
        Ok(refused.iter().map(|why| format!("{why:?}")).collect())
    }

    // stub: MCL-STUB-157 (in a computer's turn: the engine takes it in its player's own)
    fn spoils(&mut self) -> Vec<(u16, u32)> {
        if self.waits || !self.shows() {
            return Vec::new();
        }
        self.kept.spoils.take(self.player)
    }

    fn winner(&self, hero: u16) -> Option<(h3_protocol::wire::game::HeroDetails, BTreeSet<u32>)> {
        let player = self.owner_here(hero).filter(|_| self.sod())?;
        let seat = self.hot.seat(player)?;
        let details = h3_map_view::gained::details(seat.view.as_ref()?, hero)?;
        Some((details.clone(), seat.combinations.clone()))
    }

    fn winner_asked(&mut self, hero: u16, combinations: BTreeSet<u32>) {
        if let Some(player) = self.owner_here(hero) {
            self.hot.remember(player, combinations);
        }
    }

    fn winner_assembles(&mut self, hero: u16, whole: u32) {
        if let Some(player) = self.owner_here(hero) {
            self.kept.spoils.add(player, hero, whole);
        }
    }

    fn notes(&mut self) -> Vec<String> {
        self.linked();
        std::mem::take(&mut self.kept.notes)
    }

    fn reopens(&self) -> bool {
        self.kept.anew.is_some()
    }

    fn anew(&mut self) -> Option<String> {
        self.kept.anew.take().map(str::to_owned)
    }

    fn open_battle(&self) -> Option<(u32, bool)> {
        let open = self.hot.fights_on(self.player);
        let began = self.hot.began(self.player).filter(|_| open)?;
        Some((began, self.hot.unseen(self.player)))
    }

    // Its owner's open decision; those the engine takes at once: `held_levels`.
    fn held_level(&self) -> Option<(Leveled, u8)> {
        let other = self.held_other()?;
        let Some(Decision::LevelUp { level_up }) = self.hot.decision(other) else {
            return None;
        };
        let seat = self.hot.seat(other)?;
        let leveled = engine::leveled(seat.view.as_ref()?, self.rules, &level_up)?;
        Some((leveled, seat.colour))
    }

    // From the events its owner was told since the last command (the battle's last, or the answer to
    // the level before), the `LevelGained` that takes the answered one left out.
    fn held_levels(&self, answered: Option<u8>) -> Vec<(Leveled, u8)> {
        let others = (self.hot.seats().iter()).filter(|s| s.player != self.player);
        let mut levels = Vec::new();
        for seat in others {
            let Some(view) = seat.view.as_ref() else {
                continue;
            };
            let events = self.hot.since_command(seat.player);
            let taken = |e: &&GameEvent| !matches!(e, GameEvent::LevelGained { level, .. } if Some(*level) == answered);
            levels.extend(
                (events.iter().filter(taken))
                    .filter_map(|e| engine::told_level(view, self.rules, e))
                    .map(|leveled| (leveled, seat.colour)),
            );
        }
        levels
    }

    // Another human's level-up the battle left holding the game (E24 M5 T8, F1, R1-2: a two
    // humans' battle's defender that won, GAM-BAT-008) is asked in the view since E24 M5 T9b
    // (`MCL-STUB-19` lifted, `held_level`): the viewer's turn runs on meanwhile.
    //
    // The levels it ended in lie inside the battle's pause (R-last-2; 0x4AD4AC to 0x4AE942): the clock
    // held until the last is answered.
    fn returned(&mut self, now: u64) -> Result<bool, String> {
        if !self.hot.online() && self.hot.held().is_some() {
            self.kept.levels = true;
        } else {
            self.kept.release(now);
        }
        // Over the wire the map's events that end the battle come after the battle seat saw its
        // end (E24 M8 T6b1: a defender's level-ups among them, which the view lays out next).
        self.hot.await_end()?;
        self.hot.returned();
        self.kept.handed = None;
        // Over the wire its `GameTurn` comes after the battle's last events (E24 M8 T6a): the
        // turn runs on once it came; a waiting defender's level-up's too (E24 M8 T6b1).
        self.hot.await_turn(self.player)?;
        self.follows();
        let runs = self.runs(now);
        Ok(runs || self.ends())
    }

    fn dialogs(&self) -> bool {
        self.dialogs.is_some()
    }

    fn online(&self) -> bool {
        self.hot.online()
    }

    // The session read on under it (E24 M8 T5b2c3c, [`Watched`]; since E24 M6 T8 on the viewer's
    // own turn too).
    fn attacked(&self, battle: u32) -> Option<window::Attack> {
        // One human's game shows no box (`covered_view_new_week` 0x4CA843: `begin_humans` 1).
        let seated = self.seated.as_ref()?;
        let (player, kind) = self.hot.attacked(self.player, battle)?;
        let colour = self.hot.seat(player)?.colour;
        let name = seated.names.iter().find(|(c, _)| *c == colour);
        Some(window::Attack {
            colour,
            name: name.and_then(|(_, name)| name.clone()),
            kind,
        })
    }

    fn system_options(&mut self, now: u64) -> Result<Box<dyn Attended + '_>, String> {
        // Its Restart reads the game (E24 L2).
        self.hot.at_rest()?;
        let (colour, online) = (self.colour, self.hot.online());
        let (dialogs, read) = self.split();
        let dialog = dialogs
            .ok_or("no dialogs are lent")?
            .system_options(colour, now, online)?;
        Ok(Box::new(Watched::new(dialog, read)))
    }

    fn save(&mut self, now: u64) -> Result<Box<dyn Attended + '_>, String> {
        let online = self.hot.online().then(|| self.hot.savers());
        let game = match online {
            Some(_) => None,
            None => {
                self.hot.at_rest()?;
                Some(Game {
                    goals: self.kept.goals.clone(),
                    ..self.hot.save_of(self.game)?
                })
            }
        };
        let standing = match &game {
            Some(game) => self.hot.standing_of(game)?,
            None => None,
        };
        let colour = self.colour;
        let (dialogs, read) = self.split();
        let dialogs = dialogs.ok_or("no dialogs are lent")?;
        let dialog = match (game, online.flatten()) {
            (Some(game), _) => match standing {
                Some(standing) => dialogs.save_standing(&game, standing, colour, now)?,
                None => dialogs.save(&game, colour, now)?,
            },
            (None, Some(humans)) => dialogs.save_online(humans, colour, now)?,
            (None, None) => return Err("the game's rules keep no saves".to_owned()),
        };
        Ok(Box::new(Watched::new(dialog, read)))
    }

    fn saveless(&self) -> Option<&'static str> {
        let off = self.hot.online() && self.hot.savers().is_none();
        off.then(|| NotSaved::Refused(h3_protocol::wire::Refusal::SavesOff).key())
    }

    fn saved(&mut self) -> Option<Result<String, &'static str>> {
        self.saves_told()
    }

    fn whole_record(&self) -> Result<GameRecord, String> {
        self.hot.since(self.player, None).map(|(record, _)| record)
    }

    fn hidden_question(&self) -> Option<h3_battle_client::live::Question> {
        self.hot.hidden_question(self.fighter())
    }

    fn answer_hidden(&mut self, ok: bool) -> Result<(), String> {
        self.hot.answer_hidden(self.fighter(), ok)
    }

    fn fight_over(&self) -> bool {
        self.hot.fight_over(self.fighter())
    }

    fn dialog_closed(&mut self, closed: Closed) -> Result<Option<End>, String> {
        if let Some(dialogs) = self.dialogs.as_deref() {
            let settings = dialogs.settings();
            self.kept.settings = Some(settings);
            // A changed Quick Combat sent (E24 M8 T6c, design-m8 §8.39: `system_options_run`
            // 0x5B30B0 sends a network game's at its change), where the views hold another.
            self.quick_combat(settings.quick_combat)?;
        }
        // The save's name confirmed over a server's game (E24 M8): the server makes it.
        if let Closed::Saving(name) = &closed {
            self.hot.save_as(name);
        }
        let end = ended(closed, || self.hot.restart_of(self.game));
        // A server's game is left first (E24 M8 T8b).
        if end.is_some() && self.hot.online() {
            self.gives_up()?;
        }
        Ok(end)
    }

    fn settings(&self) -> Option<Settings> {
        self.kept.settings
    }

    fn volumes(&mut self) -> Option<(u8, u8)> {
        if let Some(dialogs) = self.dialogs.as_deref_mut() {
            dialogs.read_again();
            self.kept.settings = Some(dialogs.settings());
        }
        self.kept.settings.map(|s| (s.music, s.effects))
    }

    fn player(&self) -> PlayerId {
        self.player
    }

    fn told(&mut self, ended: bool) -> Vec<h3_map_view::ending::Fact> {
        self.told_facts(ended)
    }

    fn told_over(&mut self) -> Option<h3_map_view::ending::Fact> {
        leave::told_over(self.hot, self.kept, self.player)
    }

    fn leaving(&self) -> Option<leaving::Leaving> {
        self.leaves()
    }
}

/// Play's end after a hosted dialog closed as `closed` (E27 M5 T1b; E27 design §4.3): none to go
/// on (Return; Save, whose screen follows; the game saved, its box over the map: E27 M5 T7), else
/// Load Game's menu, the main menu, the scenario begun again from `restarted`'s setup (since E24
/// M8 T5a none over the wire: the main menu), or the program's end.
fn ended(closed: Closed, restarted: impl FnOnce() -> Option<GameSetup>) -> Option<End> {
    match closed {
        Closed::Return | Closed::Save | Closed::Saved(_) | Closed::Saving(_) => None,
        Closed::Load => Some(End::Load),
        Closed::MainMenu => Some(End::MainMenu),
        Closed::Restart => Some(restarted().map_or(End::MainMenu, |s| End::Restart(Box::new(s)))),
        Closed::Quit => Some(End::Quit),
    }
}

/// Which players are human in `player`'s view in `hot`, by their places (E24 M8 T5b2c3c); none
/// without its view.
fn humans_of<H: GameHost>(hot: &Seats<H>, player: PlayerId) -> Vec<bool> {
    hot.seat(player)
        .and_then(|s| s.view.as_ref())
        .map_or_else(Vec::new, |v| v.players.iter().map(|p| p.human).collect())
}

/// The message `player`'s view in `hot` keeps while it waits through another player's turn (E24
/// M8 T5b2c3c, design-m8 §8.28; MCL-Q104 (b)), `shown` the turns it showed and `humans` the
/// players human as it last waited ([`kept_of`]).
fn kept_in<H: GameHost>(
    hot: &Seats<H>,
    player: PlayerId,
    shown: u32,
    humans: &[bool],
) -> Option<KeptMessage> {
    let turn = hot.viewer();
    kept_of(
        player,
        (
            hot.result().is_some(),
            hot.fighters().contains(&Some(player)),
        ),
        (
            turn,
            hot.seat(player).map_or(0, hot_seat::Seat::turns) > shown,
        ),
        (humans, &humans_of(hot, player)),
    )
}

/// Whether a trade is open with `player`'s seat in `hot` past the first `shown` told it (E24 M6 T9,
/// design-m6 §6.61).
fn trade_due<H: GameHost>(hot: &Seats<H>, player: PlayerId, shown: u32) -> bool {
    hot.seat(player).is_some_and(|seat| {
        let open = seat.view.as_ref().is_some_and(|v| v.trade.is_some());
        open && seat.trades() > shown
    })
}

/// The message the view of `player` keeps (E24 M8 T5b2c3c): the game `over`; a battle it
/// `fights`; its next turn (the player in `turn` and its seat's turns' starts past those it
/// showed, as [`window::Session::waited`] finds it); the player in turn human `before` and not
/// `now` (handed over: the drop of the player in turn); in that order; none.
fn kept_of(
    player: PlayerId,
    (over, fights): (bool, bool),
    (turn, next): (Option<PlayerId>, bool),
    (before, now): (&[bool], &[bool]),
) -> Option<KeptMessage> {
    if over {
        return Some(KeptMessage::End);
    }
    if fights {
        return Some(KeptMessage::Battle);
    }
    if turn == Some(player) && next {
        return Some(KeptMessage::Turn);
    }
    let dropped = turn
        .map(PlayerId::index)
        .is_some_and(|i| before.get(i) == Some(&true) && now.get(i) == Some(&false));
    dropped.then_some(KeptMessage::Drop)
}

/// What a view reads its session by, apart from the host's dialogs lent to it (E24 M8 T5b2c3c; since
/// E24 M6 T8, design-m6 §6.50, on the viewer's own turn too: [`Viewed::split`]): the seats, play's
/// clock, and the view's player, turns shown, humans as it last waited, and what a reading leaves
/// for the view.
struct Reader<'d, H> {
    rules: &'d GameRuleset,
    hot: &'d mut Seats<H>,
    clock: &'d mut Kept,
    ran_out: &'d mut Option<Left>,
    read: &'d mut bool,
    player: PlayerId,
    shown: u32,
    waits: bool,
    humans: &'d [bool],
}

impl<H: GameHost> Reader<'_, H>
where
    Seats<H>: Hosting,
{
    /// The session's clock read at `at` (its ms); where the view stood kept when the reading
    /// ended the turn it shows with the viewer's next running (E24 M5 T8, F1, R1-1).
    ///
    /// # Errors
    /// The session's.
    fn elapse(&mut self, at: u64) -> Result<(), String> {
        let (player, shown) = (self.player, self.shown);
        let shows = |hot: &Seats<H>| shows(hot, player, shown);
        let due = self.hot.deadline().is_some_and(|d| d <= at) && shows(self.hot);
        let before = due.then(|| self.hot.leave(self.player)).flatten();
        self.hot.elapse(at)?;
        stamp(self.hot, self.clock, self.player, at);
        // A re-join any read may bring (E24 M8 T8a), before anything reads the seat's record.
        self.follows();
        if !shows(self.hot) && self.hot.viewer() == Some(self.player) {
            *self.ran_out = self.ran_out.take().or(before);
        }
        Ok(())
    }

    /// [`window::Session::kept`]: on another player's turn the frames read at the host's `now`,
    /// and the message kept since ([`kept_in`]); on any turn the view's opening again (E24 M8 T8a),
    /// before which what is open over it closes.
    ///
    /// # Errors
    /// The session's.
    fn kept_message(&mut self, now: u64) -> Result<Option<KeptMessage>, String> {
        if self.waits && self.clock.anew.is_none() {
            self.elapse(self.clock.clock(now))?;
        }
        if self.clock.anew.is_some() {
            return Ok(Some(KeptMessage::Anew));
        }
        if !self.waits {
            return Ok(None);
        }
        let trade = trade_due(self.hot, self.player, self.clock.trades);
        Ok(kept_in(self.hot, self.player, self.shown, self.humans)
            .or_else(|| trade.then_some(KeptMessage::Trade)))
    }

    /// [`window::Session::tick`]: whether the turn the view shows runs at the host's `now`.
    ///
    /// # Errors
    /// The session's.
    fn tick(&mut self, now: u64) -> Result<bool, String> {
        self.levels(now);
        let at = self.clock.clock(now);
        // A server's frames read at each pass (E24 M8 T5a): its clock and the others' moves.
        if !*self.read || self.hot.online() || self.hot.deadline().is_some_and(|d| d <= at) {
            *self.read = true;
            self.elapse(at)?;
        }
        // Waiting through the others' turns (E24 M8 T5a) the view's turn passed by design.
        Ok(self.waits || self.runs(now))
    }

    /// On this machine play's clock stands at the host's `now` while a level-up holds the game (R-last-2):
    /// its time is no turn's (the session's own hold, MCL-Q75 (b)), and what ran before it is counted by
    /// the first reading after its answer.
    fn levels(&mut self, now: u64) {
        if self.hot.online() {
            return;
        }
        if self.hot.held().is_some() {
            // (One held already, a waiting view's or one before its timer's start, stays theirs.)
            if self.clock.since.is_none() {
                self.clock.hold(now);
                self.clock.levels = true;
            }
        } else if self.clock.levels {
            self.clock.release(now);
            self.runs(now);
        }
    }

    /// [`window::Session::passed`]: the turn the view shows over closes what is hosted over it, the
    /// game's end or the viewer's too (E24 M8 T8b: the view itself goes on to its own end then,
    /// `Viewed::tick`).
    ///
    /// # Errors
    /// The session's.
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        if let Some(kept) = self.kept_message(now)? {
            return Ok(Some(kept.told()));
        }
        Ok((!self.tick(now)?).then_some(window::TURN_OVER))
    }

    /// Whether the turn the view shows still runs at the host's `now` ([`shows`]); once it passed
    /// (End Turn or its time, to another human of a hot seat or to the viewer's next turn), the
    /// session's clock held until the next turn's timer starts on a view (E24 M5 T5 part five; a
    /// lone human's since E24 M6 T8: the expiry's box ran in its next day's minute); a server's
    /// runs on.
    fn runs(&mut self, now: u64) -> bool {
        let runs = shows(self.hot, self.player, self.shown);
        if !runs && !self.hot.online() {
            self.clock.hold(now);
        }
        runs
    }
}

/// The host's dialog (the system options, Save's screen) as play hosts it (E24 M8 T5b2c3c,
/// design-m8 §8.28; since E24 M6 T8, design-m6 §6.50, through the hosts' shared pass,
/// [`Attended`]): on another player's turn over a server a message kept closes it with its cancel
/// (`Closed::Return`; its own close wins when both come in a pass), as the original's dialogs close
/// on a held message, and on the viewer's own turn its end does (`system_options_proc` 0x5B314F
/// and Save's `scenario_dialog_proc` 0x587D93 call `dialog_proc_base`, which ends them once the
/// turn's time expired); a session's error closes it too (play then ends on it).
struct Watched<'d, H> {
    dialog: Box<dyn Dialog + 'd>,
    read: Reader<'d, H>,
    /// Closed by what the session told.
    shut: bool,
    lines: Vec<String>,
}

impl<'d, H> Watched<'d, H> {
    const fn new(dialog: Box<dyn Dialog + 'd>, read: Reader<'d, H>) -> Self {
        Self {
            dialog,
            read,
            shut: false,
            lines: Vec::new(),
        }
    }
}

impl<H: GameHost> Attended for Watched<'_, H>
where
    Seats<H>: Hosting,
{
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.read.passed(now)
    }

    /// The system options run `dialog_proc_base` as every dialog.
    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        let read = &mut self.read;
        let player = read.player;
        let fact = leave::told_over(read.hot, read.clock, player)?;
        let view = read.hot.seat(player)?.view.as_ref()?;
        let viewer = (view, read.rules, player);
        // (Over a server every such box closes by itself, its turns timed or not.)
        let notice = leaving::words_of(viewer, (true, false), painter, |w| w.fact(&fact));
        Some((fact, notice))
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.lines.push(format!("the host's dialog closed: {why}"));
        self.shut = true;
    }
}

impl<H: GameHost> Dialog for Watched<'_, H>
where
    Seats<H>: Hosting,
{
    fn input(&mut self, input: &Input, now: u64) {
        self.dialog.input(input, now);
    }

    fn tick(&mut self, now: u64) {
        self.dialog.tick(now);
    }

    fn waits(&self) -> bool {
        self.dialog.waits()
    }

    fn name(&self) -> &'static str {
        self.dialog.name()
    }

    fn changed(&self) -> bool {
        self.dialog.changed()
    }

    fn report(&mut self) -> Vec<String> {
        let mut lines = self.dialog.report();
        lines.append(&mut self.lines);
        lines
    }

    fn draw(&mut self, screen: &mut h3_render::screen::Screen) -> Result<(), String> {
        self.dialog.draw(screen)
    }

    fn types(&self) -> bool {
        self.dialog.types()
    }

    fn boxed(&self) -> bool {
        self.dialog.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.dialog.hides_cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.dialog.sounds()
    }

    fn busy(&self) -> bool {
        self.dialog.busy()
    }

    fn artifact(&self) -> Option<u32> {
        self.dialog.artifact()
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.dialog.cursor_frame()
    }

    fn enlisted(&mut self) -> Option<h3_map_view::finds::Gain> {
        self.dialog.enlisted()
    }

    fn music(&mut self) -> Option<String> {
        self.dialog.music()
    }

    fn volumes(&self) -> Option<(u8, u8)> {
        self.dialog.volumes()
    }

    fn closed(&self) -> Option<Closed> {
        self.dialog
            .closed()
            .or_else(|| self.shut.then_some(Closed::Return))
    }
}

/// Whether the turn a view of `player` that showed `shown` of its turns' starts shows is the one
/// running in `hot`: the viewer the human in turn (or, since E24 M5 T9b, its turn held by another
/// human's level-up the view asks, `MCL-STUB-19` lifted), its seat's turns' starts as many as the
/// view showed (E24 M5 T8, F1, R1-1).
fn shows<H: GameHost>(hot: &Seats<H>, player: PlayerId, shown: u32) -> bool
where
    Seats<H>: Hosting,
{
    // Since E24 M8 T6b3 (design-m8 §8.38) a server's game waiting for another's level-up, and
    // the turn told after a command of the server's own in the viewer's turn (the system's
    // default answer of its level-up) not come yet.
    let held = hot.held_over(player).is_some() || level_waits(hot, player);
    let runs = hot.viewer() == Some(player) || hot.owes(player);
    (held || runs) && hot.seat(player).map_or(0, hot_seat::Seat::turns) == shown
}

/// Whether a server's game `hot` waits for another player's level-up while `player` acts (E24 M8
/// T6b3, design-m8 §8.38: its clock's `waits`; the server tells the seat no turn and takes no
/// command of its meanwhile): its turn held, not passed.
fn level_waits<H: GameHost>(hot: &Seats<H>, player: PlayerId) -> bool
where
    Seats<H>: Hosting,
{
    let Some(seat) = hot.seat(player) else {
        return false;
    };
    let waits = seat.clock.is_some_and(|c| c.waits);
    let acting = (seat.view.as_ref())
        .and_then(|v| v.players.get(player.index()))
        .is_some_and(|p| p.acting);
    // A hot seat asks another human's level-up in the view instead (E24 M5 T9b).
    waits && acting && hot.online()
}

/// `player`'s seat's clock told anew since play last stamped it in `kept`, stamped at the session's
/// `at` (E24 M8 T5c1: its time left counts down from when play first read it).
fn stamp<H: GameHost>(hot: &Seats<H>, kept: &mut Kept, player: PlayerId, at: u64) {
    let clocked = hot.seat(player).map_or(0, hot_seat::Seat::clocked);
    if clocked != kept.clocked.0 {
        kept.clocked = (clocked, at);
    }
}

impl<'h, H: GameHost> Viewed<'h, H>
where
    Seats<H>: Hosting,
{
    /// The host's dialogs lent (none without them) and what reads the session, apart (E24 M6 T8):
    /// a dialog opened from the first is hosted over the second ([`Watched`]).
    fn split(&mut self) -> (Option<&mut (dyn Dialogs + 'h)>, Reader<'_, H>) {
        let read = Reader {
            rules: self.rules,
            hot: &mut *self.hot,
            clock: &mut *self.kept,
            ran_out: &mut self.ran_out,
            read: &mut self.read,
            player: self.player,
            shown: self.shown,
            waits: self.waits,
            humans: &self.humans,
        };
        (self.dialogs.as_deref_mut(), read)
    }

    /// Whether the turn the view shows still runs at the host's `now` ([`Reader::runs`]).
    fn runs(&mut self, now: u64) -> bool {
        self.split().1.runs(now)
    }

    /// Whether the turn the view shows is the one running ([`shows`]).
    fn shows(&self) -> bool {
        shows(self.hot, self.player, self.shown)
    }

    /// Whether a server's game waits for another player's level-up ([`level_waits`]).
    fn level_waits(&self) -> bool {
        level_waits(self.hot, self.player)
    }

    /// Why the viewer's own command is refused while another human's level-up holds the game in
    /// its turn (E24 M5 T9b: the game's rule, GAM-DEC-002; the view's dialog is modal, so none is
    /// expected); since E24 M8 T6b3 while a server's game waits for another player's level-up
    /// (the commands held: none sent, the wait's box modal); none else.
    fn held_refusal(&self) -> Option<String> {
        // Since E24 M8 T8b once the game is over or the viewer out of it.
        if let Some(why) = self.ended_refusal() {
            return Some(why);
        }
        // Since E24 M8 T8a while the connection is lost: no command goes until the seat is back;
        // nor on a view that opens again.
        if self.hot.down() {
            return Some(link::AWAY.to_owned());
        }
        if self.kept.anew.is_some() {
            return Some(link::ANEW.to_owned());
        }
        if self.level_waits() {
            return Some("the game waits for another player's level-up".to_owned());
        }
        let other = self.hot.held_over(self.player)?;
        let colour = self.hot.seat(other).map_or(other.raw(), |s| s.colour);
        Some(format!("colour {colour}'s level-up holds the game"))
    }

    /// Another human here whose level-up holds the game: in the viewer's turn
    /// ([`Seats::held_over`]), or on a computer's turn it waits through, after the battle that
    /// computer began (E24 L2).
    fn held_other(&self) -> Option<PlayerId> {
        let waits = self.waits && !self.hot.online();
        let held = || {
            let held = self.hot.held()?;
            let human = self.hot.seat(held).is_some_and(|s| s.human);
            (waits && human && held != self.player).then_some(held)
        };
        self.hot.held_over(self.player).or_else(held)
    }

    /// The human whose battle is shown over the view: its own, or another's here on a computer's
    /// turn (E24 L2); one handed over its own though the viewer's next turn came before the map
    /// reached the attack (E24's soak: the last other human beaten by it, his battle never ended).
    fn fighter(&self) -> PlayerId {
        if let Some(handed) = self.kept.handed {
            return handed;
        }
        let shown = self
            .hot
            .fighting()
            .filter(|_| self.waits && !self.hot.online());
        shown.unwrap_or(self.player)
    }

    /// The human of this machine whose view tells the details of the hero `hero`: its own.
    fn owner_here(&self, hero: u16) -> Option<PlayerId> {
        let every = (0..=u8::MAX).map(PlayerId::new);
        every
            .map_while(|player| Some((player, self.hot.seat(player)?)))
            .find(|(_, seat)| {
                let view = seat.view.as_ref();
                view.is_some_and(|v| h3_map_view::gained::details(v, hero).is_some())
            })
            .map(|(player, _)| player)
    }

    /// Whether another human's turn of this machine's game runs (E24 L2): its view's, whose cover
    /// follows this one's end.
    fn passed_on(&self) -> bool {
        let acts = |player: PlayerId| {
            let view = self.hot.seat(player).and_then(|s| s.view.as_ref());
            (view.and_then(|v| v.players.get(player.index()))).is_some_and(|p| p.acting)
        };
        !self.hot.online()
            && (self.hot.viewer()).is_some_and(|player| player != self.player && acts(player))
    }

    /// The number of the last message the viewer's seat was told (E24 M8 T5b1).
    fn told_now(&self) -> u32 {
        self.hot.seat(self.player).map_or(0, hot_seat::Seat::told)
    }

    /// The viewer's seat's count of its turns' starts.
    fn turns(&self) -> u32 {
        self.hot.seat(self.player).map_or(0, hot_seat::Seat::turns)
    }

    /// The players as the viewer's view tells them (by their index), none without its view (E24
    /// M8 T5b2c4b: the chat's names and whispers).
    fn players(&self) -> &[h3_protocol::wire::game::Player] {
        self.hot
            .seat(self.player)
            .and_then(|s| s.view.as_ref())
            .map_or(&[][..], |v| v.players.as_slice())
    }

    /// The colour of the player `player` (its index's in the view).
    fn colour_of(&self, player: PlayerId) -> Option<u8> {
        self.players().get(player.index()).map(|p| p.colour)
    }

    /// The player of the colour `colour` in the view.
    fn player_of(&self, colour: u8) -> Option<PlayerId> {
        let at = self.players().iter().position(|p| p.colour == colour)?;
        u8::try_from(at).ok().map(PlayerId::new)
    }

    /// The session's clock read at `at` ([`Reader::elapse`]).
    ///
    /// # Errors
    /// The session's.
    fn elapse(&mut self, at: u64) -> Result<(), String> {
        self.split().1.elapse(at)
    }

    /// The day the viewer's seat's view shows.
    fn day(&self) -> Option<u32> {
        let view = self.hot.seat(self.player)?.view.as_ref();
        view.map(|view| view.day)
    }

    /// The seat's clock told anew stamped at the session's `at` ([`stamp`]).
    fn stamp(&mut self, at: u64) {
        stamp(self.hot, self.kept, self.player, at);
    }

    /// The viewer's `command` at the host's `now` (E24 M5 T8, F1, R2-6): the session's clock read
    /// first, as End Turn's; played as the viewer's while the turn the view shows runs, or in its
    /// trade, else refused here (its time ran out: the view shows the expiry's box at its next tick). Why it
    /// was refused, none when the game took it.
    ///
    /// # Errors
    /// The session's.
    fn command(&mut self, now: u64, command: GameCommand) -> Result<Option<String>, String> {
        self.elapse(self.kept.clock(now))?;
        if let Some(why) = self.held_refusal() {
            return Ok(Some(why));
        }
        // In a trade the visited hero's player's too, on the other's turn (E24 M6 T9, GAM-TEM-005).
        let trades = matches!(command, GameCommand::Manage { .. })
            && self.waits
            && window::Session::trade(self).is_some();
        if !self.shows() && !trades {
            return Ok(Some("the turn's time ran out".into()));
        }
        Ok(self.given(command)?.map(Refused::text))
    }
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    map: PathBuf,
    seed: u64,
    humans: Option<Vec<u8>>,
    /// The turn's duration (`turndur.txt`'s record).
    duration: u8,
    /// The humans' starting bonus (E24 M6 T9); none, none given.
    bonus: Option<BonusChoice>,
    scale: Option<u32>,
    mute: bool,
    folders: Folders,
    /// Unattended for this many seconds; whether each frame is read back.
    run: Option<(u32, bool)>,
    /// An unattended run's battles played by hand (E24 M5 T7b, *provisional*): their humans take
    /// the window's mouse and keys, not the unattended presses.
    by_hand: bool,
    /// The cursor drawn into the frames in place of the hardware cursor (E24 M6 T3c2b2, the
    /// window's `--drawn-cursor`: an unattended run's frames read back hold it).
    drawn_cursor: bool,
    /// An unattended run's map frames written here as they show (E24 M6 T9, `h3play.py against`:
    /// compared with a recording of the original).
    frames: Option<PathBuf>,
    /// Headless: this many End Turns of the humans in turn, no window.
    turns: Option<u32>,
    /// Headless: the script's file (E24 M5 T7a, `crate::script`), no window.
    script: Option<PathBuf>,
    /// Where the game's adventure replay is written at the end (E24 M5 T7a).
    replay: Option<PathBuf>,
    /// Where each human's record is written at the end.
    records: Option<PathBuf>,
    /// Where each view's cues are written (E24 M5 T6a: the window's `--cues`, the view's number
    /// in play appended, `<file>.0`, `<file>.1`, …).
    cues: Option<PathBuf>,
    /// The machine's Quick Combat on from the start (E24 M8 T6c, `--quick-combat`,
    /// *provisional*: play lends no system options; the hot seat's battles hidden).
    quick_combat: bool,
    /// The waits for sounds in place of the settings file's (E24 M6 T9, `--wait-for-sounds`).
    waits: Option<bool>,
    /// Who plays the colours no human holds (E24 L2, `--computers`).
    computers: Computers,
}

impl Options {
    /// Parses `<map.h3m> [--seed <n>] [--humans <c>,...] [--duration <record>] [--bonus
    /// artifact|gold|resource|random] [--keys <file>]
    /// [--scale <n>] [--mute] [--bugs fixed|original] [--install <dir>] [--map <dir>] [--check <s>
    /// | --measure <s> | --turns <n> | --script <file>] [--by-hand] [--drawn-cursor] [--records
    /// <dir>] [--replay <file>] [--cues <file>] [--quick-combat] [--wait-for-sounds on|off]
    /// [--computers fair|faithful|idle]`.
    ///
    /// # Errors
    /// An unknown option, a bad value, no map file.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut map, mut seed, mut humans, mut scale, mut mute) = (None, 0, None, None, false);
        let (mut keys, mut bugs, mut install, mut folder, mut run) =
            (None, Bugs::Fixed, None, None, None);
        let (mut duration, mut turns, mut records) = (hot_seat::UNLIMITED, None, None);
        let (mut cues, mut script, mut replay, mut by_hand) = (None, None, None, false);
        let (mut drawn_cursor, mut quick_combat) = (false, false);
        let mut frames = None;
        let (mut waits, mut bonus) = (None, None);
        let mut computers = Computers::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            let mut value = || {
                rest.next()
                    .cloned()
                    .ok_or_else(|| format!("play: `{arg}` needs a value"))
            };
            let number = |v: &str| {
                v.parse::<u64>()
                    .map_err(|_| format!("play: bad number `{v}` for `{arg}`"))
            };
            let small = |v: &str| {
                v.parse::<u32>()
                    .map_err(|_| format!("play: bad number `{v}` for `{arg}`"))
            };
            match arg.as_str() {
                "--seed" => seed = number(&value()?)?,
                "--humans" => humans = Some(colours(&value()?)?),
                "--duration" => {
                    let v = value()?;
                    duration = v
                        .parse::<u8>()
                        .ok()
                        .filter(|&d| d <= hot_seat::UNLIMITED)
                        .ok_or_else(|| format!("play: bad duration `{v}` (0 to 10)"))?;
                }
                "--bonus" => {
                    bonus = Some(match value()?.as_str() {
                        "artifact" => BonusChoice::Artifact,
                        "gold" => BonusChoice::Gold,
                        "resource" => BonusChoice::Resource,
                        "random" => BonusChoice::Random,
                        other => return Err(format!("play: no bonus `{other}`")),
                    });
                }
                "--turns" => turns = Some(small(&value()?)?),
                "--records" => records = Some(writes::settled(PathBuf::from(value()?))?),
                "--script" => script = Some(PathBuf::from(value()?)),
                "--replay" => replay = Some(writes::settled(PathBuf::from(value()?))?),
                "--cues" => cues = Some(PathBuf::from(value()?)),
                "--keys" => keys = Some(PathBuf::from(value()?)),
                "--scale" => scale = Some(small(&value()?)?.clamp(1, 16)),
                "--mute" => mute = true,
                "--by-hand" => by_hand = true,
                "--drawn-cursor" => drawn_cursor = true,
                "--frames" => frames = Some(PathBuf::from(value()?)),
                "--quick-combat" => quick_combat = true,
                "--computers" => {
                    computers = Computers::told(&value()?).map_err(|e| format!("play: {e}"))?;
                }
                "--wait-for-sounds" => {
                    waits = Some(Sounds::word(&value()?).map_err(|e| format!("play: {e}"))?);
                }
                "--bugs" => {
                    bugs = match value()?.as_str() {
                        "fixed" => Bugs::Fixed,
                        "original" => Bugs::Original,
                        _ => return Err("play: --bugs takes fixed or original".into()),
                    };
                }
                "--install" => install = Some(PathBuf::from(value()?)),
                "--map" => folder = Some(PathBuf::from(value()?)),
                "--check" => run = Some((small(&value()?)?, true)),
                "--measure" => run = Some((small(&value()?)?, false)),
                flag if flag.starts_with("--") => {
                    return Err(format!("play: unknown option `{flag}`"));
                }
                file if map.is_none() => map = Some(PathBuf::from(file)),
                extra => return Err(format!("play: unexpected `{extra}`")),
            }
        }
        if turns.is_some() && run.is_some() {
            return Err("play: --turns runs no window (no --check or --measure)".into());
        }
        if script.is_some() && (run.is_some() || turns.is_some()) {
            return Err("play: --script runs no window and no --turns".into());
        }
        if by_hand && run.is_none() {
            return Err("play: --by-hand is for an unattended run (--check or --measure)".into());
        }
        if frames.is_some() && run.is_none() {
            return Err("play: --frames is for an unattended run (--check or --measure)".into());
        }
        Ok(Self {
            map: map.ok_or("play: needs a map file")?,
            seed,
            humans,
            duration,
            bonus,
            scale,
            mute,
            folders: Folders {
                install: install.unwrap_or_else(files::default_install),
                map: folder.unwrap_or_else(files::default_map),
                keys,
                bugs,
                // Read from the settings file as the window opens (`in_window`).
                graphics: Graphics::default(),
                sounds: Sounds::default(),
            },
            run,
            by_hand,
            drawn_cursor,
            frames,
            turns,
            script,
            replay,
            records,
            cues,
            quick_combat,
            waits,
            computers,
        })
    }
}

/// The colours of `--humans`: 0 (red) to 7, comma-separated.
fn colours(list: &str) -> Result<Vec<u8>, String> {
    list.split(',')
        .map(|c| {
            c.trim()
                .parse::<u8>()
                .ok()
                .filter(|&c| c < 8)
                .ok_or_else(|| format!("play: bad colour `{c}` for `--humans` (0 to 7)"))
        })
        .collect()
}

/// The game a map file begins under `rules`, as the shell's Begin makes it
/// (`h3_client::begin`): the map read and imported, its humans the import's or, given, only
/// those of `humans` (a colour the map gives the computer alone refused), validated by the engine;
/// no names, the turn's duration `duration` (`turndur.txt`'s record), nobody at the other colours
/// ([`Game::computers`]: the caller's).
///
/// # Errors
/// The map does not read or import; a colour of `humans` the map gives the computer alone, or none
/// it holds; the engine's refusal of the setup.
pub fn begin(
    map: &Path,
    humans: Option<&[u8]>,
    (seed, duration): (u64, u8),
    rules: &GameRuleset,
) -> Result<Game, String> {
    let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", map.display());
    let (_, raw) = crate::paint::read_map(map)?;
    let mut setup = h3_map::import(&raw, rules).map_err(|e| failed(&e))?;
    if let Some(humans) = humans {
        for &colour in humans {
            let player = setup.players.iter().find(|p| p.colour == colour);
            if !player.is_some_and(|p| p.human) {
                return Err(failed(&format_args!(
                    "colour {colour}: no player a human may play"
                )));
            }
        }
        for player in &mut setup.players {
            player.human &= humans.contains(&player.colour);
        }
    }
    setup.validate(rules).map_err(|e| failed(&e))?;
    Ok(Game {
        map: map.to_path_buf(),
        setup,
        names: Default::default(),
        duration,
        seed,
        played: Vec::new(),
        goals: Vec::new(),
        computers: Computers::nobody(),
        loaded: false,
    })
}

/// Runs the command.
pub fn run(options: &Options) -> ExitCode {
    match play_command(options) {
        Ok((lines, ok, end)) => {
            for line in lines {
                println!("{line}");
            }
            println!("play ended: {end:?}");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            eprintln!("play: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The command: the game begun and hosted; played headless (`--turns`, `--script`) or in a window
/// and on a sound of its own lent to play as the shell lends its own; each human's record written
/// where `--records` says, the game's replay where `--replay` does, also when play stopped with an
/// error (E24 M5 T8, F1, R1-4: the game so far; their lines then follow the error's).
fn play_command(options: &Options) -> Result<(Vec<String>, bool, End), String> {
    let rules = h3_battle_client::maps::rules()?;
    let mut game = begin(
        &options.map,
        options.humans.as_deref(),
        (options.seed, options.duration),
        &rules,
    )?;
    game.computers = options.computers.clone();
    if options.bonus.is_some() {
        let humans = game.setup.players.iter_mut().filter(|p| p.human);
        humans.for_each(|p| p.bonus = options.bonus);
    }
    // The computers' turns on threads of play's in a window (E24 L2), in the call else.
    let window = options.turns.is_none() && options.script.is_none();
    std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        // The machine's Quick Combat for every human from the start (E24 M8 T6c), as a lent dialog's.
        let quick = options.quick_combat.then_some(true);
        let hot = HotSeat::start_on(&game, &rules, (window.then_some(threads), quick))?;
        begun(options, &game, &rules, hot)
    })
}

/// The command's game `game` begun, hosted by `hot`: played, then written ([`play_command`]).
fn begun(
    options: &Options,
    game: &Game,
    rules: &GameRuleset,
    mut hot: HotSeat<'_>,
) -> Result<(Vec<String>, bool, End), String> {
    let played = match (options.turns, &options.script) {
        (Some(turns), _) => headless(&mut hot, turns).map(|lines| (lines, true, End::MainMenu)),
        (None, Some(file)) => fs::read_to_string(file)
            .map_err(|e| format!("{}: {e}", file.display()))
            .and_then(|text| {
                crate::script::parse(&text).map_err(|e| format!("{}: {e}", file.display()))
            })
            .and_then(|lines| crate::script::play(&mut hot, &lines))
            .map(|played| (played.lines, true, End::MainMenu)),
        (None, None) => in_window(options, game, rules, &mut hot),
    };
    // The game back from the computers' thread (a window closed in their turn).
    let played = hot.here().and(played);
    let mut written = Vec::new();
    let mut failed = Vec::new();
    if let Some(dir) = &options.records {
        match write_records(&hot, &options.map, dir) {
            Ok(lines) => written.extend(lines),
            Err(e) => failed.push(e),
        }
    }
    if let Some(file) = &options.replay {
        match write_replay(&hot, game, file) {
            Ok(line) => written.push(line),
            Err(e) => failed.push(e),
        }
    }
    match played {
        Ok((mut lines, ok, end)) if failed.is_empty() => {
            lines.extend(written);
            Ok((lines, ok, end))
        }
        Ok(_) => Err(failed.join("; ")),
        Err(e) => Err(core::iter::once(e)
            .chain(written)
            .chain(failed)
            .collect::<Vec<_>>()
            .join("\n")),
    }
}

/// `game`, hosted by `hot`, played in a window and on a sound of the command's own.
fn in_window(
    options: &Options,
    game: &Game,
    rules: &GameRuleset,
    hot: &mut HotSeat<'_>,
) -> Result<(Vec<String>, bool, End), String> {
    let title = format!("h3-map-view play — {}", options.map.display());
    let (mut win, mut sound, folders) =
        open_window(title, &options.folders, options.scale, options.mute)?;
    let folders = Folders {
        sounds: folders.sounds.waiting(options.waits),
        ..folders
    };
    let mut window_options =
        window::Options::for_play(&game.map, &folders, options.run, options.mute);
    window_options.cues.clone_from(&options.cues);
    window_options.by_hand = options.by_hand;
    window_options.drawn_cursor = options.drawn_cursor;
    if let Some(dir) = &options.frames {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        window_options.frames = Some(dir.clone());
    }
    let host = (&mut win, &mut sound, None);
    let (mut lines, ok, end) = played(game, rules, hot, host, &window_options)?;
    // The sound handed back (the shell's to use again), as play promises.
    lines.push(format!(
        "the sound handed back: {}",
        sound.as_ref().map_or("none", |_| "yes")
    ));
    Ok((lines, ok, end))
}

/// The window titled `title` (at `scale`), the host's sound (none `mute`) and `folders` with the
/// graphics and the sound options of the player's settings file (E27 M5 T7, decision 116: the
/// battles' `settings.toml`, `h3_battle_client::folder`, each note told) that a command's play opens (E24 M8
/// T5a: `play`'s and `connect --window`'s).
///
/// # Errors
/// The layout does not read; the window does not open; no place for the settings file.
pub(crate) fn open_window(
    title: String,
    folders: &Folders,
    scale: Option<u32>,
    mute: bool,
) -> Result<(Window, Option<HostSound>, Folders), String> {
    let [width, height] = files::load_layout(&folders.map)?.frame;
    let win = Window::open(&Config {
        title,
        width,
        height,
        scale,
        vsync: false,
        fullscreen: false,
    })?;
    let sound = if mute {
        None
    } else {
        HostSound::open(folders.bugs)
            .map_err(|e| eprintln!("play: no sound ({e})"))
            .ok()
    };
    let settings = folder::file(folder::SETTINGS)?;
    let (graphics, mut notes) = Graphics::read_file(&settings);
    let (sounds, more) = Sounds::read_file(&settings);
    // A file that does not read is told once.
    notes.extend(more);
    notes.dedup();
    for note in notes {
        eprintln!("play: settings: {note}");
    }
    let folders = Folders {
        graphics,
        sounds,
        ..folders.clone()
    };
    Ok((win, sound, folders))
}

/// The window's options of a seat of a server's game played by hand (E24 M8 T5a, `h3-map-view
/// connect --window`, *provisional*): `play`'s window flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Windowed {
    /// Where the window reads its files and how it draws.
    pub folders: Folders,
    /// The window's scale.
    pub scale: Option<u32>,
    /// No sound.
    pub mute: bool,
    /// Unattended for this many seconds; whether each frame is read back.
    pub run: Option<(u32, bool)>,
    /// The cursor drawn into the frames (the window's `--drawn-cursor`).
    pub drawn_cursor: bool,
    /// An unattended run's battles pressed by the battle client's presser, not by hand (E24 M8
    /// T6a, `--pressed`: the runner's battles; play's default, whose `--by-hand` is the reverse).
    pub pressed: bool,
    /// Where each view's cues are written (E24 M8, design-m8 §8.53: the window's `--cues`).
    pub cues: Option<PathBuf>,
    /// The map faded in after the host's black (E24 M8 T7e; `adventure_manager_start` 0x4076C7
    /// fades every game's but a hot seat's): the shell's; a window of its own opens on the map.
    pub fade_in: bool,
}

impl Windowed {
    /// The window's options for the game `map` names.
    pub(crate) fn options(&self, map: &Path) -> window::Options {
        let mut options = window::Options::for_play(map, &self.folders, self.run, self.mute);
        options.drawn_cursor = self.drawn_cursor;
        options.cues.clone_from(&self.cues);
        // An unattended run's battles by hand too: the seat is played by hand; pressed (E24 M8
        // T6a: the runner's battles) where asked.
        options.by_hand = self.run.is_some() && !self.pressed;
        options.fade_in = self.fade_in;
        options
    }
}

/// The seat of a server's game `online` played in the host's window and on its sound with the
/// window's `options` (E24 M8 T5a, design-m8 §8.19), the host's dialogs lent: its frames waited
/// for headless until the seat's first observation (E24 M8 T5b2a, design-m8 §8.23: before, until
/// its turn), then its view set up from its whole record and kept through the other players' turns
/// (a seat joined in another player's turn waits through it from the view's start, its record
/// starting in it; End Turn waits for the viewer's next, the others' turns then played as a
/// computer's), until the game ends or the window closes; the view's report (headed by its
/// colour), whether its check held and how play ended.
///
/// # Errors
/// The connection dropped or went silent; a frame does not fold; the window's.
pub(crate) fn online_viewed(
    online: &mut crate::remote::Online,
    rules: &GameRuleset,
    shown: &crate::connect::Shown,
    (window, sound, mut dialogs): Lent<'_, '_>,
    options: &window::Options,
) -> Result<(Vec<String>, bool, End), String> {
    let player = online.host().player();
    let mut lines = Vec::new();
    let mut ok = true;
    if let Some((line, end)) = view_due(online, player)? {
        lines.push(line);
        return Ok((lines, ok, end));
    }
    let colour = online.seat(player).map_or(player.raw(), |s| s.colour);
    // The game's turns as the lobby listed them (E24 M8 T5c1, design-m8 §8.31): the server's
    // clock in the view, its warnings, its expiry's box. Since E24 M8 T6b3 (design-m8 §8.38,
    // `MCL-STUB-37` lifted) a level-up's own time (its warnings in the chat, its run-out the
    // server's default) and the wait for another's (its box), the turn's timer held through both.
    let limit = online.host().turn_ms();
    // The seat's clock as read before the view (E24 M8 T5c1): its time left counted from now, the
    // window's clock (the view's setup counts).
    let clocked = |online: &crate::remote::Online, window: &Window| {
        let clocked = online.seat(player).map_or(0, hot_seat::Seat::clocked);
        (clocked, window.ticks_ns() / 1_000_000)
    };
    let mut kept = Kept {
        settings: dialogs.as_deref().map(Dialogs::settings),
        clocked: clocked(online, window),
        ..Kept::of_setup(shown)
    };
    kept.told_names(online);
    // What was told before the first view is its past (E24 M8 T8b); what is told while a view opens
    // again is the next's.
    let told = online.seat(player).map_or(0, hot_seat::Seat::told);
    (kept.standing).begin(
        player.raw(),
        told,
        online.seat(player).and_then(|s| s.view.as_ref()),
    );
    // Whether the view begins where the seat stands: every view but the first of a seat in its
    // game's opening, which its whole record sets up (E24 M8 T7e). Read before a command of the
    // seat's own.
    // A game loaded from a save goes on where it stood too (E24 L8b: its record holds the round
    // before the save).
    let mut stands = shown.loaded || !online.opening(player);
    // What its artifact bonus completed, asked in its first turn (E24 M6, design-m6 §6.70).
    kept.asks = start_gain::of_seat(online, rules, shown.loaded);
    // The machine's Quick Combat for the seat's player at its view's first snapshot (E24 M8 T6c,
    // design-m8 §8.39: `game_main` 0x4EFE03 sends it at a network game's start), where it differs.
    if let Some(settings) = kept.settings {
        online.quick_combat(settings.quick_combat)?;
    }
    // One view for the whole of play, but where the seat re-joined and its messages do not go on
    // from those the view laid out (E24 M8 T8a, design-m8 §8.50 step 4): the next is set up from the
    // seat's as it was left, an unattended run's seconds counted over them all.
    let started = window.ticks_ns();
    let mut views = 0_usize;
    loop {
        // From where the seat stands now, a battle begun last held or not its own.
        let from = if stands {
            if let Err(why) = online.await_opening(player) {
                let end = gone_told(online, window, (options, colour), why, &mut lines)?;
                return Ok((lines, ok, end));
            }
            online.leave(player)
        } else {
            None
        };
        // Over since the last.
        if online.result().is_some() {
            let (line, end) = without_turn(online, Some(player));
            lines.push(line);
            return Ok((lines, ok, end));
        }
        let mut options = options.clone();
        if let Some((seconds, read)) = options.run {
            let spent = window.ticks_ns().saturating_sub(started) / 1_000_000_000;
            let rest = u64::from(seconds).saturating_sub(spent);
            if rest == 0 {
                lines.push("the unattended run's time is spent: play ends".into());
                return Ok((lines, ok, End::MainMenu));
            }
            options.run = Some((u32::try_from(rest).unwrap_or(seconds), read));
        }
        view_begins(online, player);
        // A clock told since play last read it (a battle fought first, a level-up answered).
        let told = clocked(online, window);
        if told.0 != kept.clocked.0 {
            kept.clocked = told;
        }
        kept.opened = kept.clock(window.ticks_ns() / 1_000_000);
        let mut viewed = Viewed {
            shown: online.seat(player).map_or(0, hot_seat::Seat::turns),
            // Joined in another player's turn (E24 M8 T5b2a): the view waits through it from its
            // start.
            waits: online.turn() != Some(player) && !online.owes(player),
            told: online.seat(player).map_or(0, hot_seat::Seat::told),
            humans: humans_of(online, player),
            hot: &mut *online,
            game: None,
            dialogs: lent(&mut dialogs),
            map: &shown.title,
            rules,
            player,
            colour,
            from,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            limit,
            kept: &mut kept,
        };
        // What the game holds open of the viewer's first (step 3).
        let stop = (options.run).map(|(s, _)| window.ticks_ns() + u64::from(s) * 1_000_000_000);
        let mut told = Vec::new();
        let host = (&mut *window, &mut *sound);
        let before = window::before::before(&options, &mut viewed, host, stop, &mut told);
        if !told.is_empty() {
            lines.push(format!("before colour {colour}'s view:"));
            lines.extend(told.into_iter().map(|line| format!("  {line}")));
        }
        let before = match before {
            Ok(before) => before,
            Err(why) => {
                let end = gone_told(online, window, (&options, colour), why, &mut lines)?;
                return Ok((lines, ok, end));
            }
        };
        match before {
            Before::Nothing => {}
            // From where the game stands, none of the battle's walk in the view.
            Before::Asks if !stands => {
                stands = true;
                continue;
            }
            Before::Asks => {}
            Before::Went => {
                if kept.anew.take().is_some() {
                    kept.clocked = clocked(online, window);
                }
                stands = true;
                continue;
            }
            Before::Ended(end) => return Ok((lines, ok, end)),
        }
        // A view after the first: its cues a file of its own, no fade in.
        if views > 0 {
            let name = |p: PathBuf| PathBuf::from(format!("{}.{views}", p.display()));
            (options.cues, options.fade_in) = (options.cues.map(name), false);
        }
        views += 1;
        let host = Host::Lent {
            window: &mut *window,
            sound: &mut *sound,
        };
        // The seat's own battle in its turn is hosted as the hot seat's (E24 M8 T6a, design-m8
        // §8.35): its targets asked without waiting, the turn's timer the server's (it runs on
        // through a battle against monsters); Auto Combat over the wire since E24 M8 T6c (design-m8
        // §8.39, `MCL-STUB-31` lifted). Since E24 M8 T6b1 (design-m8 §8.36) the server's computer's
        // attack on the waiting seat too (no box, no cover: a network game's; the defender's
        // level-up asked in the waiting view); since E24 M8 T6b2 (design-m8 §8.37) two humans'
        // battle in both windows: the attacker's turn's timer stopped through it and resumed after
        // with its time left (SRV-Q32), each side's chess clock's warnings and run-out in its own
        // chat over the battlefield where the server limits the battle (`window::SideClock`); since E24 M8 T6b3 (design-m8 §8.38) a level-up's own
        // time and the attacker's wait for the defender's (the wait's box).
        let mut view = Vec::new();
        let played = window::reported(&options, Source::Session(&mut viewed), host, &mut view);
        let left = viewed.left.is_some();
        lines.push(format!("colour {colour}'s view:"));
        lines.extend(view.into_iter().map(|line| format!("  {line}")));
        let (view_ok, end) = match played {
            Ok(played) => played,
            Err(why) => {
                let end = gone_told(online, window, (&options, colour), why, &mut lines)?;
                return Ok((lines, ok, end));
            }
        };
        ok &= view_ok;
        if !left {
            return Ok((lines, ok, end));
        }
        // Left at the game's end (`Session::waited`), its result told; else opened again, its
        // clock as told at the re-join.
        kept.clocked = clocked(online, window);
        stands = true;
    }
}

/// How play ends when the session failed with `why`: a seat gone for good (E24 M8 T8b) is told so in
/// a box over play's last frame, whatever it showed, framed in `colour`'s colours, then the main
/// menu; what happened to `lines`.
///
/// # Errors
/// `why`, of a seat not gone.
fn gone_told(
    online: &crate::remote::Online,
    window: &mut Window,
    (options, colour): (&window::Options, u8),
    why: String,
    lines: &mut Vec<String>,
) -> Result<End, String> {
    let Some(gone) = online.gone() else {
        return Err(why);
    };
    lines.push(format!("the seat is gone: {gone:?} ({why})"));
    let told = leaving::gone::told(window, options, gone, colour);
    Ok(told.unwrap_or_else(|e| {
        lines.push(format!("the box of it: {e}"));
        End::MainMenu
    }))
}

/// A view of `online`'s seat `player` about to be set up from where it stands (E24 M8 T8a): its
/// battles over are the past's, and so is a re-join its messages did not go on from.
fn view_begins(online: &mut crate::remote::Online, player: PlayerId) {
    online.past(player);
    online.host().anew();
}

/// The frames of `online` waited for headless until its seat `player` can open its view (E24 M8
/// T5b2a, design-m8 §8.23: [`view_opens`]); the game's end before that its result's line and how
/// play ended.
///
/// # Errors
/// The connection dropped or went silent; a frame does not fold.
fn view_due(
    online: &mut crate::remote::Online,
    player: PlayerId,
) -> Result<Option<(String, End)>, String> {
    loop {
        online.listen()?;
        if online.result().is_some() {
            return Ok(Some(without_turn(online, Some(player))));
        }
        let view = online.seat(player).and_then(|s| s.view.as_ref());
        if view_opens(view, online.turn() == Some(player), player) {
            return Ok(None);
        }
        online.host().wait(crate::remote::SILENCE)?;
    }
}

/// What came of `online` read without waiting (E24 M8 T7e): whether its seat's view can open
/// ([`view_opens`]), or its game is over already.
///
/// # Errors
/// The connection dropped; a frame does not fold.
pub(crate) fn view_ready(online: &mut crate::remote::Online) -> Result<bool, String> {
    let player = online.host().player();
    online.listen()?;
    let view = online.seat(player).and_then(|s| s.view.as_ref());
    let opens = view_opens(view, online.turn() == Some(player), player);
    Ok(opens || online.result().is_some())
}

/// Whether a server's seat `player` with its observation `view` opens its view (E24 M8 T5b2a,
/// design-m8 §8.23): once the game runs (a player acting in it), in another player's turn at once
/// (the view waits through it), in its own once its turn came (`in_turn`: its `GameTurn` told,
/// as T5a waited for), never before the game started (a creator's seat before the others joined).
/// A walk of the seat's under way as it is taken again is walked out first (E24 L7: the server's
/// to finish, a moment's; the view begins with the hero standing).
fn view_opens(view: Option<&GameObservation>, in_turn: bool, player: PlayerId) -> bool {
    let acting = view.and_then(|v| v.players.iter().position(|p| p.acting));
    let walks = view.is_some_and(|v| matches!(v.decision, Some(Decision::Walk { .. })));
    match acting {
        _ if walks => false,
        Some(p) if p == player.index() => in_turn,
        Some(_) => true,
        None => false,
    }
}

/// `turns` End Turns of the humans in turn through `hot`, headless (E24 M5 T3a): a line for the
/// start and one for each; stopped once no human's turn runs (E24 M5 T8, F1, R1-9: the game over).
///
/// # Errors
/// [`HotSeat::end_turn`]'s.
pub fn headless(hot: &mut HotSeat<'_>, turns: u32) -> Result<Vec<String>, String> {
    let mut lines = vec![format!("start: {}", in_turn(hot))];
    for k in 1..=turns {
        let Some(colour) = hot.turn().and_then(|p| hot.seat(p)).map(|s| s.colour) else {
            lines.push(format!(
                "End Turn {k}: no human's turn runs: the turns stop"
            ));
            break;
        };
        hot.end_turn()?;
        let fought = hot.fought_out()?;
        let defended = if fought > 0 {
            format!("{fought} battles defended; ")
        } else {
            String::new()
        };
        lines.push(format!(
            "End Turn {k}: colour {colour} ended its turn; {defended}{}",
            in_turn(hot)
        ));
    }
    Ok(lines)
}

/// Whose turn runs in `hot`, and its day, as its seat's view has it; a level-up that holds the
/// game named as its (E24 M5 T8, F6, R6-2: a battle's defender that won, in the attacker's turn).
pub(crate) fn in_turn<H: GameHost>(hot: &Seats<H>) -> String {
    let Some(seat) = hot.turn().and_then(|p| hot.seat(p)) else {
        return "no human's turn runs".into();
    };
    let day = seat.view.as_ref().map_or(0, |v| v.day);
    let name = seat
        .name
        .as_deref()
        .map_or_else(String::new, |n| format!(" ({n})"));
    let what = if hot.held() == Some(seat.player) {
        "level-up"
    } else {
        "turn"
    };
    format!("colour {}{name}'s {what}, day {day}", seat.colour)
}

/// The game `hot` hosts so far written to `file` as an adventure replay (E24 M5 T7a,
/// [`HotSeat::replay`]; its map named by its file's name, so `h3 adventure verify --root` names the
/// map's folder); a line for it.
///
/// # Errors
/// [`HotSeat::replay`]'s; the replay does not write.
pub fn write_replay(hot: &HotSeat<'_>, game: &Game, file: &Path) -> Result<String, String> {
    let replay = hot.replay(game)?;
    let text = h3_files::adventure::replay_to_toml(&replay).map_err(|e| e.to_string())?;
    writes::write(file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(format!(
        "replay: {} ({} commands, day {}, final hash {:#018x})",
        file.display(),
        replay.commands.len(),
        replay.final_day,
        replay.final_hash
    ))
}

/// Each human's record so far in `hot` written into `dir` as `<stem>.player-<k>.jsonl`, the stem
/// the map file `map`'s (`h3-server record` names a game's so on its replay's stem and writes every
/// player's; a timed game's records hold its `GameClock` frames, which `h3-server record`'s
/// unlimited turns never tell: E24 M5 T8, F1, R1-6): a line for each.
///
/// # Errors
/// The folder or a file cannot be written.
pub fn write_records(hot: &HotSeat<'_>, map: &Path, dir: &Path) -> Result<Vec<String>, String> {
    writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stem = map
        .file_stem()
        .map_or_else(|| "game".into(), |s| s.to_string_lossy().into_owned());
    let mut lines = Vec::new();
    for seat in hot.seats().iter().filter(|s| s.human) {
        let k = seat.player.index();
        let text = hot
            .record(seat.player)
            .ok_or_else(|| format!("no record of player {k}"))?;
        let file = dir.join(format!("{stem}.player-{k}.jsonl"));
        writes::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
        lines.push(format!(
            "the record of colour {}: {}",
            seat.colour,
            file.display()
        ));
    }
    Ok(lines)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    mod afar;
    mod attacks;
    mod computers;
    mod duel;
    mod end;
    mod facts;
    mod fights;
    mod gain;
    mod grace;
    mod graft;
    mod hosted;
    mod level;
    mod loser;
    mod met;
    mod missed;
    mod opened;
    mod over;
    mod overview;
    mod parting;
    mod popups;
    mod quest_log;
    mod rejoin;
    mod saves;
    mod screens;
    mod specialist;
    mod spoils;
    pub(crate) mod start;
    mod town;
    mod trade;
    mod walks;
    mod ways;
    mod word;

    use h3_map_view::clock::Linked;
    use h3_map_view::engine::parse;
    use h3_map_view::situation::Situation;
    use h3_protocol::wire::ServerMessage;

    use super::*;
    use crate::host::Local;

    /// What `viewed` heard of the connection and the others' seats since, the rest left out.
    fn links(viewed: &mut dyn window::Session) -> Vec<Linked> {
        (viewed.heard().into_iter())
            .filter_map(|said| match said {
                Said::Link(linked) => Some(linked),
                _ => None,
            })
            .collect()
    }

    /// A writer's map of the situation `text` in a file of its own (`name`), removed when dropped.
    pub(crate) struct MapFile(pub(crate) PathBuf);

    /// `f` on a thread with the stack a program's main one has: the window's whole loop, built for
    /// tests, needs more than a test's.
    pub(crate) fn deep<T: Send>(f: impl FnOnce() -> T + Send) -> T {
        std::thread::scope(|scope| {
            let thread = std::thread::Builder::new().stack_size(32 << 20);
            thread.spawn_scoped(scope, f).unwrap().join().unwrap()
        })
    }

    impl MapFile {
        pub(crate) fn new(name: &str, text: &str) -> Self {
            Self::with(name, text, &[])
        }

        /// The map of the situation `text` whose given objects' templates are among
        /// `templates` (`Objects.txt`'s lines: [`template`]).
        pub(crate) fn with(name: &str, text: &str, templates: &[&str]) -> Self {
            let templates: Vec<_> = templates.iter().map(|line| template(line)).collect();
            Self::of(name, text, &templates)
        }

        /// [`Self::with`]'s with the templates read (the installation's, E24 M8 T9).
        pub(crate) fn of(
            name: &str,
            text: &str,
            templates: &[h3_map::writer::ObjectTemplate],
        ) -> Self {
            let situation = Situation::parse(text).unwrap();
            let (map, extras) = situation.build(&BTreeMap::new(), templates).unwrap();
            // Its quests' rewards too (E24 L9b).
            let layout = situation.layout(&extras);
            let written =
                h3_map::writer::write_laid_out(&map, &extras, &layout, h3_map::writer::Format::Sod);
            // Compressed, as the game keeps its maps (the record player reads them so).
            let bytes = h3_map::writer::gzip(&written.unwrap());
            let dir =
                std::env::temp_dir().join(format!("h3-map-client-play-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join(format!("{name}.h3m"));
            fs::write(&path, bytes).unwrap();
            Self(path)
        }
    }

    impl Drop for MapFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    /// An object's template from its line of `Objects.txt` (written here: no installation read).
    pub(crate) fn template(line: &str) -> h3_map::writer::ObjectTemplate {
        h3_map::writer::ObjectTemplate::from_objects_txt(line).unwrap()
    }

    /// Red's hero and Blue's on a small map.
    pub(crate) const TWO: &str = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [3, 3] }, { at = [30, 30], owner = 1 }]\nview = [0, 0, 0]\n";

    /// Red's hero with a thousand Peasants beside Blue's with twenty Archangels, each with a
    /// second hero far off (the loser keeps one; E24 M5 T8, F1).
    pub(crate) const AMBUSH: &str = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [3, 3], map_army = [[139, 1000]] }, { at = [30, 5] }, \
        { at = [4, 3], owner = 1, map_army = [[13, 20]] }, { at = [32, 32], owner = 1 }]\n\
        view = [0, 0, 0]\n";

    /// A wandering Peasants' template (class 54, creature 139): its anchor's tile blocked and
    /// visited, as `Objects.txt`'s monsters (`h3_map`'s tests' Gnolls).
    pub(crate) const PEASANTS: &str = "AVWpeas.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 54 139 2 0";

    /// E24 M5 T6a's battle (as `clients/map/situations/seq-battle-won.toml`): Red's hero on
    /// (5, 5) with the map's `army` ([creature, count] by slot), a second hero of Red's far off
    /// (Red keeps one when the first is lost), `count` savage Peasants that never flee on (5, 4)
    /// (a step north), Blue's hero far off.
    pub(crate) fn peasants(army: &str, count: u16) -> String {
        format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2, map_army = {army} }}, \
             {{ at = [30, 5], class = 5 }}, {{ at = [32, 32], owner = 1 }}]\n\
             view = [0, 0, 0]\n\
             objects = [{{ def = \"AVWpeas.def\", at = [5, 4], \
             monster = {{ count = {count}, disposition = 4, never_flees = true }} }}]\n"
        )
    }

    #[test]
    fn a_map_begins_with_the_import_s_humans_or_those_named() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("humans", TWO);
        let humans = |game: &Game| -> Vec<u8> {
            game.setup
                .players
                .iter()
                .filter(|p| p.human)
                .map(|p| p.colour)
                .collect()
        };
        let unlimited = (5, hot_seat::UNLIMITED);
        let game = begin(&file.0, None, unlimited, &rules).unwrap();
        assert_eq!(humans(&game), [0, 1]);
        assert_eq!((game.seed, game.duration), unlimited);
        assert_eq!(game.names, <[Option<String>; 8]>::default());
        let game = begin(&file.0, Some(&[1]), (5, 3), &rules).unwrap();
        assert_eq!((humans(&game), game.duration), (vec![1], 3));
        let e = begin(&file.0, Some(&[2]), unlimited, &rules).unwrap_err();
        assert!(e.ends_with("colour 2: no player a human may play"), "{e}");
        let e = begin(&file.0.with_extension("none"), None, unlimited, &rules).unwrap_err();
        assert!(e.contains("none"), "{e}");
    }

    #[test]
    fn play_starts_with_the_record_of_the_human_in_turn() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("start", TWO);
        let bytes = fs::read(&file.0).unwrap();
        for (humans, id) in [(None, 0), (Some(&[1][..]), 1)] {
            let game = begin(&file.0, humans, (9, hot_seat::UNLIMITED), &rules).unwrap();
            let hot = HotSeat::start(&game, &rules).unwrap();
            let player = hot.turn().unwrap();
            assert_eq!(hot.seat(player).unwrap().colour, id);
            // Its whole record, as the record player reads it (its map the file's by its hash),
            // its start the human's view.
            let (record, live) = hot.since(player, None).unwrap();
            // Its facts: the client's picks seeded (E24 M5 T4b).
            assert!(live.picks.is_some());
            assert_eq!(
                Some(&record),
                parse(&hot.record(player).unwrap()).ok().as_ref()
            );
            let loaded = engine::live_on_file(record.clone(), &bytes, &rules, live).unwrap();
            assert_eq!(loaded.first().unwrap().viewer, id);
            // The same setup and seed begin the same game.
            let again = HotSeat::start(&game, &rules).unwrap();
            assert_eq!(again.since(player, None).unwrap().0, record);
        }
    }

    #[test]
    fn headless_turns_pass_between_the_humans_and_their_records_are_written() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("headless", TWO);
        let mut game = begin(&file.0, None, (3, hot_seat::UNLIMITED), &rules).unwrap();
        game.names[1] = Some("Blue's".into());
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let lines = headless(&mut hot, 3).unwrap();
        assert_eq!(
            lines,
            [
                "start: colour 0's turn, day 1",
                "End Turn 1: colour 0 ended its turn; colour 1 (Blue's)'s turn, day 1",
                "End Turn 2: colour 1 ended its turn; colour 0's turn, day 2",
                "End Turn 3: colour 0 ended its turn; colour 1 (Blue's)'s turn, day 2",
            ]
        );
        let dir = file.0.with_extension("records");
        let written = write_records(&hot, &file.0, &dir).unwrap();
        assert_eq!(written.len(), 2);
        let bytes = fs::read(&file.0).unwrap();
        for k in 0..2_u8 {
            let path = dir.join(format!("headless.player-{k}.jsonl"));
            let text = fs::read_to_string(&path).unwrap();
            assert_eq!(Some(text.clone()), hot.record(PlayerId::new(k)));
            let loaded = engine::load(&text, &bytes, &rules).unwrap();
            assert_eq!(loaded.first().unwrap().viewer, k);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|&a| a.to_owned()).collect()
    }

    #[test]
    fn the_command_takes_a_map_and_its_options() {
        let o = Options::parse(&args(&[
            "m.h3m",
            "--seed",
            "7",
            "--humans",
            "0, 1",
            "--duration",
            "4",
            "--scale",
            "2",
            "--mute",
            "--bugs",
            "original",
            "--install",
            "i",
            "--map",
            "d",
            "--keys",
            "k.toml",
            "--check",
            "5",
        ]))
        .unwrap();
        assert_eq!(o.map, PathBuf::from("m.h3m"));
        assert_eq!(
            (o.seed, o.humans.as_deref(), o.duration, o.scale),
            (7, Some(&[0, 1][..]), 4, Some(2))
        );
        assert!(o.mute);
        assert_eq!(o.run, Some((5, true)));
        assert_eq!(
            o.folders,
            Folders {
                install: PathBuf::from("i"),
                map: PathBuf::from("d"),
                keys: Some(PathBuf::from("k.toml")),
                bugs: Bugs::Original,
                graphics: Graphics::default(),
                sounds: Sounds::default(),
            }
        );
        assert_eq!((o.turns, o.records), (None, None));
        let o = Options::parse(&args(&["m.h3m", "--measure", "3"])).unwrap();
        assert_eq!((o.seed, o.humans, o.run), (0, None, Some((3, false))));
        assert_eq!(o.duration, hot_seat::UNLIMITED);
        let o = Options::parse(&args(&["m.h3m", "--turns", "6", "--records", "r"])).unwrap();
        assert_eq!((o.turns, o.records), (Some(6), Some(PathBuf::from("r"))));
        let o = Options::parse(&args(&["m.h3m", "--cues", "c.txt"])).unwrap();
        assert_eq!(o.cues, Some(PathBuf::from("c.txt")));
        // The settings file's waits for sounds but where the command names them (E24 M6 T9).
        assert_eq!(o.waits, None);
        let o = Options::parse(&args(&["m.h3m", "--wait-for-sounds", "off"])).unwrap();
        assert_eq!(o.waits, Some(false));
        assert!(Options::parse(&args(&["m.h3m", "--wait-for-sounds", "no"])).is_err());
        assert_eq!((o.script, o.replay), (None, None));
        let o =
            Options::parse(&args(&["m.h3m", "--script", "s.txt", "--replay", "g.toml"])).unwrap();
        assert_eq!(
            (o.script, o.replay),
            (Some(PathBuf::from("s.txt")), Some(PathBuf::from("g.toml")))
        );
        assert!(!o.by_hand);
        // E24 M5 T7b: an unattended run's battles by hand.
        let o = Options::parse(&args(&["m.h3m", "--check", "60", "--by-hand"])).unwrap();
        assert_eq!((o.run, o.by_hand), (Some((60, true)), true));
        // E24 M6 T3c2b2: the cursor drawn into the frames read back.
        assert!(!o.drawn_cursor);
        let o = Options::parse(&args(&["m.h3m", "--check", "60", "--drawn-cursor"])).unwrap();
        assert!(o.drawn_cursor);
        // E24 M8 T6c: the machine's Quick Combat on from the start.
        assert!(!o.quick_combat);
        let o = Options::parse(&args(&["m.h3m", "--check", "60", "--frames", "f"])).unwrap();
        assert_eq!(o.frames, Some(PathBuf::from("f")));
        assert_eq!(
            Options::parse(&args(&["m.h3m", "--frames", "f"])),
            Err("play: --frames is for an unattended run (--check or --measure)".into())
        );
        let o = Options::parse(&args(&["m.h3m", "--check", "60", "--quick-combat"])).unwrap();
        assert!(o.quick_combat);
        assert_eq!(
            Options::parse(&args(&["m.h3m", "--by-hand"])),
            Err("play: --by-hand is for an unattended run (--check or --measure)".into())
        );
    }

    #[test]
    fn a_script_plays_headless_and_writes_the_records_and_the_replay() {
        // E24 M5 T7a: `play <map> --script <file> --records <dir> --replay <file>`.
        let file = MapFile::new("command-script", TWO);
        let script = file.0.with_extension("txt");
        fs::write(&script, "# both humans pass\n0 end-turn\n1 end-turn\n").unwrap();
        let (dir, replay) = (file.0.with_extension("rec"), file.0.with_extension("toml"));
        let mut options = Options::parse(&args(&["m"])).unwrap();
        options.map.clone_from(&file.0);
        options.script = Some(script.clone());
        options.records = Some(dir.clone());
        options.replay = Some(replay.clone());
        let (lines, ok, end) = play_command(&options).unwrap();
        assert!(ok);
        assert_eq!(end, End::MainMenu);
        assert_eq!(
            lines[..4],
            [
                "start: colour 0's turn, day 1".to_owned(),
                "line 2 (colour 0): End Turn; colour 1's turn, day 1".into(),
                "line 3 (colour 1): End Turn; colour 0's turn, day 2".into(),
                "2 lines: 2 commands accepted, 0 refused, 0 battles; day 2".into(),
            ]
        );
        assert!(lines[6].starts_with("replay: ") && lines[6].contains("(2 commands, day 2"));
        let text = fs::read_to_string(&replay).unwrap();
        let read = h3_files::adventure::parse_replay(&text).unwrap();
        assert_eq!((read.commands.len(), read.final_day), (2, 2));
        assert_eq!(read.map.path, "command-script.h3m");
        for k in 0..2 {
            assert!(
                dir.join(format!("command-script.player-{k}.jsonl"))
                    .exists()
            );
        }
        // A script that does not read, or stops, is the command's error.
        fs::write(&script, "0 fly\n").unwrap();
        assert!(
            play_command(&options)
                .unwrap_err()
                .contains("line 1 `0 fly`")
        );
        // E24 M5 T8 (F1, R1-4): a script that stops still writes the game so far, its lines
        // after the error's.
        fs::remove_dir_all(&dir).unwrap();
        fs::remove_file(&replay).unwrap();
        fs::write(&script, "1 end-turn\n").unwrap();
        let e = play_command(&options).unwrap_err();
        assert!(e.starts_with("line 1 (colour 1): not its turn"), "{e}");
        assert!(
            e.contains("\nreplay: ") && e.contains("(0 commands, day 1"),
            "{e}"
        );
        assert!(dir.join("command-script.player-0.jsonl").exists());
        options.script = Some(file.0.with_extension("none"));
        assert!(play_command(&options).is_err());
        // A replay that does not write is the command's error, after a game played too.
        options.script = Some(script.clone());
        fs::write(&script, "0 end-turn\n").unwrap();
        options.replay = Some(dir.clone());
        let e = play_command(&options).unwrap_err();
        assert!(e.starts_with(&dir.display().to_string()), "{e}");
        options.replay = Some(replay.clone());
        fs::remove_dir_all(&dir).unwrap();
        for path in [script, replay] {
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn a_computer_s_seat_between_two_humans() {
        // E24 M5 T5 (design §5.31): a computer's seat between the human before and this one in
        // the seats' order, round from the last; before the first human at the game's start.
        let seat =
            |index: u8, human: bool| hot_seat::Seat::new(PlayerId::new(index), index, human, None);
        let seats = [seat(0, true), seat(1, true), seat(2, false)];
        let p = PlayerId::new;
        assert!(!computers_between(&seats, Some(p(0)), p(1)));
        assert!(computers_between(&seats, Some(p(1)), p(0)));
        assert!(!computers_between(&seats, None, p(0)));
        let first = [seat(0, false), seat(1, true)];
        assert!(computers_between(&first, None, p(1)));
        // A lone human's next turn after the computer's.
        assert!(computers_between(&first, Some(p(1)), p(1)));
        // A computer defeated as the next human's view has it plays no turn between (E24 M5 T8,
        // F1, R1-9).
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("between", TWO);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let mut view = hot.seat(p(0)).unwrap().view.clone().unwrap();
        let mut out = view.players[1];
        out.defeated = Some(h3_protocol::wire::game::Defeat {
            day: 3,
            why: h3_protocol::wire::game::DefeatReason::DaysOut,
        });
        view.players.push(out);
        let mut seats = seats;
        seats[0].view = Some(view);
        assert!(!computers_between(&seats, Some(p(1)), p(0)));
    }

    /// A host's dialogs for the tests (E27 M5 T1b): what each opening was given, the settings
    /// it holds (a dialog's close sets them anew).
    struct Host {
        opened: Vec<(&'static str, u8, u64, usize)>,
        settings: Settings,
        /// The destinations Save was given (E24 M8).
        goals: Vec<Goal>,
    }

    /// A dialog closed at once.
    struct Shut(Closed);

    impl Dialog for Shut {
        fn input(&mut self, _input: &Input, _now: u64) {}
        fn changed(&self) -> bool {
            false
        }
        fn sounds(&mut self) -> Vec<String> {
            Vec::new()
        }
        fn draw(&mut self, _screen: &mut h3_render::screen::Screen) -> Result<(), String> {
            Ok(())
        }
        fn closed(&self) -> Option<Closed> {
            Some(self.0.clone())
        }
    }

    impl Dialogs for Host {
        fn settings(&self) -> Settings {
            self.settings
        }
        fn read_again(&mut self) {
            self.settings.music = 0;
        }
        fn system_options(
            &mut self,
            colour: u8,
            now: u64,
            _online: bool,
        ) -> Result<Box<dyn Dialog + '_>, String> {
            self.opened.push(("system options", colour, now, 0));
            self.settings.walk_speed = 4;
            // E24 M8 T6c: Quick Combat on, sent for the humans at the close.
            self.settings.quick_combat = true;
            Ok(Box::new(Shut(Closed::Save)))
        }
        fn save(
            &mut self,
            game: &Game,
            colour: u8,
            now: u64,
        ) -> Result<Box<dyn Dialog + '_>, String> {
            self.opened.push(("save", colour, now, game.played.len()));
            self.goals.clone_from(&game.goals);
            Ok(Box::new(Shut(Closed::Return)))
        }
    }

    #[test]
    fn a_view_opens_the_host_s_dialogs_and_ends_play_as_they_close() {
        // E27 M5 T1b (decision 79): a view with the host's dialogs opens its system options for
        // the viewer's colour and its Save screen with the game so far; each close reads the
        // settings again; Return and Save go on, Load, Main Menu and Quit end play, Restart with
        // the restart's setup. Without them, nothing opens.
        use crate::hot_seat::tests::{hero, walk};
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("dialogs", TWO);
        let game = begin(&file.0, None, (5, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        assert_eq!(
            hot.play(red, walk(ours, vec![WirePos { x: at.x + 1, ..at }]))
                .unwrap(),
            None
        );
        let mut host = Host {
            opened: Vec::new(),
            settings: Settings::default(),
            goals: Vec::new(),
        };
        let restarted = hot.restarted(&game);
        let mut kept = Kept {
            settings: Some(host.settings),
            ..Kept::default()
        };
        let mut viewed = Viewed {
            hot: &mut hot,
            game: Some(&game),
            dialogs: Some(&mut host),
            map: &game.map,
            rules: &rules,
            player: red,
            colour: 3,
            from: None,
            left: None,
            shown: 0,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept: &mut kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        };
        assert!(viewed.dialogs());
        assert_eq!(viewed.settings(), Some(Settings::default()));
        let closed = viewed.system_options(1_000).unwrap().closed().unwrap();
        assert_eq!(closed, Closed::Save);
        assert_eq!(viewed.dialog_closed(closed), Ok(None));
        assert_eq!(viewed.settings().map(|s| s.walk_speed), Some(4));
        // The volumes read again where the host keeps them (E24 M8, design-m8 §8.53): a battle's
        // combat options wrote theirs (the test's host's: the music 0).
        assert_eq!(viewed.volumes(), Some((0, 5)));
        assert_eq!(viewed.settings().map(|s| s.music), Some(0));
        // The setting changed in the system options sent where the views hold another (E24 M8
        // T6c, design-m8 §8.39): every human's of the hot seat.
        let humans = viewed.hot.seats().iter().filter(|s| s.human);
        assert!(humans.clone().count() > 0);
        assert!(
            humans
                .clone()
                .all(|s| s.view.as_ref().is_some_and(|v| v.quick_combat))
        );
        let sent = humans.count();
        // The heroes' destinations go with the game saved (E24 M8, MCL-Q88 (a)).
        viewed.keep_goals(&[(9, Pos { x: 7, y: 8, z: 1 })]);
        let closed = viewed.save(2_000).unwrap().closed().unwrap();
        assert_eq!(viewed.dialog_closed(closed), Ok(None));
        // The game saved (E27 M5 T7, B2): back to the map, its box play's.
        assert_eq!(
            viewed.dialog_closed(Closed::Saved("saved".into())),
            Ok(None)
        );
        for (closed, end) in [
            (Closed::Load, End::Load),
            (Closed::MainMenu, End::MainMenu),
            (Closed::Quit, End::Quit),
            (Closed::Restart, End::Restart(Box::new(restarted))),
        ] {
            assert_eq!(viewed.dialog_closed(closed), Ok(Some(end)));
        }
        drop(viewed);
        assert_eq!(
            host.opened,
            [
                ("system options", 3, 1_000, 0),
                ("save", 3, 2_000, 1 + sent)
            ]
        );
        let goal = Goal {
            colour: 3,
            hero: 9,
            to: [7, 8, 1],
        };
        assert_eq!(host.goals, [goal]);
        // Without the host's dialogs: none to open, the settings none.
        let mut kept = Kept::default();
        let mut bare = Viewed {
            hot: &mut hot,
            game: Some(&game),
            dialogs: None,
            map: &game.map,
            rules: &rules,
            player: red,
            colour: 0,
            from: None,
            left: None,
            shown: 0,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept: &mut kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        };
        assert!(!bare.dialogs());
        assert!(bare.system_options(0).is_err() && bare.save(0).is_err());
        assert_eq!(bare.dialog_closed(Closed::Return), Ok(None));
        assert_eq!((bare.settings(), bare.volumes()), (None, None));
    }

    #[test]
    fn a_battle_pauses_the_turn_s_timer_and_gives_its_time_back() {
        // E24 M5 T6a (MCL-Q75 (b), design §5.33): a minute's turn, read first at the host's 1 s;
        // Red's walk onto the Peasants at 10 s begins a battle, handed over then and played
        // through the view's session (the clock read meanwhile) until its return at 50 s: the
        // 40 s are given back, Red's turn ends at the host's 101 s (the session's 61 s), not 61 s.
        use crate::hot_seat::tests::{fight, hero, strike};
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("timed", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, None, (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let mut viewed = Viewed {
            shown: hot.seat(red).unwrap().turns(),
            ran_out: None,
            hot: &mut hot,
            game: Some(&game),
            dialogs: None,
            map: &game.map,
            rules: &rules,
            player: red,
            colour: 0,
            from: None,
            left: None,
            read: false,
            seated: None,
            limit: Some(60_000),
            kept: &mut kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        };
        assert!(viewed.tick(1_000).unwrap());
        // The hot seat's session held until the view's timer starts: no host's time left told
        // (E24 M8 T5c1).
        assert_eq!(viewed.turn_left(1_000), None);
        assert!(viewed.shown_battle(5_000).is_none());
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(viewed.walk(10_000, ours, vec![north]).unwrap(), None);
        let mut seat = viewed.shown_battle(10_000).unwrap();
        let mut now = 10_000;
        fight(
            &mut seat,
            |s| {
                now += 20;
                assert!(viewed.tick(now).unwrap());
                let refused = viewed.serve(s).unwrap();
                assert!(refused.is_empty(), "{refused:?}");
                Vec::new()
            },
            strike,
        );
        assert!(now < 50_000, "{now}");
        assert!(viewed.returned(50_000).unwrap());
        assert_eq!(viewed.kept.clock(50_000), 10_000);
        assert!(viewed.tick(61_000).unwrap());
        assert!(viewed.tick(100_990).unwrap());
        assert!(!viewed.tick(101_000).unwrap());
        assert_eq!(viewed.hot.turn(), Some(PlayerId::new(1)));
        // Without a battle held, there is none to serve or to hand over.
        assert!(viewed.shown_battle(101_000).is_none());
        assert!(viewed.serve(&mut seat).is_err());
    }

    #[test]
    fn a_view_runs_on_through_its_two_humans_battle_whose_defender_acts_first() {
        // E24 M5 T11b (the third hand test's 8, design §5.50): Red's timed view, its hero's attack
        // on Blue's at 10 s opening a battle whose defender acts first: the view's turn runs on
        // (before, the next tick took it as passed, "the turn's time ran out", and play ended),
        // the battle handed over and served to its end, the turn's timer held through it.
        use crate::hot_seat::tests::{DUEL_SWIFT, fight, hero, strike};
        use crate::window::Session as _;
        use h3_battle_client::battle::Remote as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("duel-swift", DUEL_SWIFT);
        let game = begin(&file.0, None, (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let mut viewed = viewed(&mut hot, (&game, &rules), red, Some(60_000), &mut kept);
        assert!(viewed.tick(1_000).unwrap());
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(viewed.walk(10_000, ours, vec![east]).unwrap(), None);
        assert!(viewed.hot.seat(red).unwrap().legal.is_none());
        assert!(viewed.hot.seat(blue).unwrap().legal.is_some());
        assert!(viewed.tick(10_200).unwrap());
        assert!(viewed.opening(viewed.hot.began(red).unwrap()).is_some());
        let mut seat = viewed.shown_battle(10_400).unwrap();
        let mut now = 10_400;
        fight(
            &mut seat,
            |s| {
                now += 20;
                assert!(viewed.tick(now).unwrap());
                viewed.serve(s).unwrap();
                Vec::new()
            },
            strike,
        );
        assert!(seat.over());
        // The battle's end decides what runs on (here the loser left with nothing: the game
        // over, or Red's turn on); the timer held through the battle either way.
        let runs = viewed.returned(now).unwrap();
        // (Over, the view goes on to its end: E24 M8 T8b.)
        assert_eq!(runs, viewed.hot.turn() == Some(red) || viewed.ends());
        assert_eq!(viewed.kept.clock(now), 10_400);
    }

    /// `hot`'s view of `player` as play sets it up (E24 M5 T3b): no hand-over cover, a timed
    /// game's `limit`.
    fn viewed<'h, 'r>(
        hot: &'h mut HotSeat<'r>,
        (game, rules): (&'h Game, &'h GameRuleset),
        player: PlayerId,
        limit: Option<u32>,
        kept: &'h mut Kept,
    ) -> Viewed<'h, Local<'r>> {
        Viewed {
            shown: hot.seat(player).unwrap().turns(),
            ran_out: None,
            colour: hot.seat(player).unwrap().colour,
            hot,
            game: Some(game),
            dialogs: None,
            map: &game.map,
            rules,
            player,
            from: None,
            left: None,
            read: false,
            seated: None,
            limit,
            kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        }
    }

    #[test]
    fn a_server_s_timed_view_places_its_timer_by_the_host_s_time_left() {
        // E24 M8 T5c1 (design-m8 §8.31): the game's minute as the lobby listed it, Red's turn's
        // timer told at its start, counted down from when play first read it.
        use crate::remote::tests::{rules as host_rules, timed_pair};
        use crate::window::Session as _;
        let (mut online, _blue) = timed_pair("timed-view", Some(60_000));
        let rules = host_rules();
        let red = PlayerId::new(0);
        let map = PathBuf::from("game 1");
        let clocked = online.seat(red).unwrap().clocked();
        assert!(clocked > 0);
        let mut kept = Kept {
            clocked: (clocked, 1_000),
            ..Kept::default()
        };
        let mut viewed = Viewed {
            shown: online.seat(red).unwrap().turns(),
            limit: online.host().turn_ms(),
            hot: &mut online,
            game: None,
            dialogs: None,
            map: &map,
            rules: &rules,
            player: red,
            colour: 0,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            kept: &mut kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        };
        assert_eq!(viewed.clock(), Some((60_000, Some(60_000))));
        assert_eq!(viewed.turn_left(1_250), Some(59_750));
        // A start before play read it: the time told.
        assert_eq!(viewed.turn_left(500), Some(60_000));
        // A view that opens waiting times its next turn from that turn's start.
        viewed.waits = true;
        assert_eq!(viewed.clock(), Some((60_000, None)));
        viewed.waits = false;
        // End Turn: the timer stopped, told anew (after the command's acceptance: read at a later
        // pass, a few at most) and stamped at the pass that read it.
        assert_eq!(viewed.end_turn(2_000).unwrap(), Ended::Waits);
        let mut now = 2_000;
        for _ in 0..500 {
            now += 10;
            assert!(viewed.tick(now).unwrap());
            if viewed.kept.clocked.0 != clocked {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let seat = viewed.hot.seat(red).unwrap();
        let (n, at) = viewed.kept.clocked;
        assert_eq!(n, seat.clocked());
        assert!(n > clocked && at >= 2_000, "{n} {at}");
        assert_eq!(seat.clock.and_then(|c| c.turn), None);
        assert_eq!(viewed.turn_left(3_000), None);
    }

    /// The view of `online`'s seat `player` (colour `colour`) as `online_viewed` sets it up, its
    /// memory `kept` (E24 M8 T5c2's tests).
    fn online_view<'h>(
        online: &'h mut crate::remote::Online,
        (map, rules): (&'h Path, &'h GameRuleset),
        (player, colour): (PlayerId, u8),
        kept: &'h mut Kept,
    ) -> Viewed<'h, crate::remote::Remote> {
        Viewed {
            shown: online.seat(player).unwrap().turns(),
            limit: online.host().turn_ms(),
            waits: online.turn() != Some(player),
            told: online.seat(player).unwrap().told(),
            humans: humans_of(online, player),
            hot: online,
            game: None,
            dialogs: None,
            map,
            rules,
            player,
            colour,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            kept,
        }
    }

    /// E24 M8 T7e: a network game's view knows its players by their setup's names, and its chat
    /// opens with the lines of the wait at Begin (MCL-Q117 (a)), none of them drawn yet.
    #[test]
    fn a_server_s_view_opens_with_the_setup_s_names_and_the_wait_s_lines() {
        let names = std::array::from_fn(|k| (k == 1).then(|| "Ann".to_owned()));
        let shown = crate::connect::Shown {
            names,
            said: vec![(1, "soon".to_owned()), (0, "ready".to_owned())],
            ..crate::connect::Shown::default()
        };
        let kept = Kept::of_setup(&shown);
        assert_eq!(kept.names, BTreeMap::from([(1, "Ann".to_owned())]));
        let said = |from, text: &str| {
            let line = Line {
                from,
                to: None,
                whisper: false,
                text: text.to_owned(),
            };
            (Said::Player(line), None)
        };
        assert_eq!(kept.chat, [said(1, "soon"), said(0, "ready")]);
    }

    impl<H: GameHost> Viewed<'_, H>
    where
        Seats<H>: Hosting,
    {
        /// The battle shown handed over at the host's `now`, as the map names it (E24 M8 T8a).
        fn shown_battle(&mut self, now: u64) -> Option<GameSeat> {
            use crate::window::Session as _;
            let battle = self.hot.began(self.player).unwrap_or(0);
            self.battle(now, battle)
        }
    }

    /// The count of `GameSnapshot`s in `online`'s record of `player`.
    fn snapshots(online: &crate::remote::Online, player: PlayerId) -> usize {
        online
            .record(player)
            .unwrap()
            .matches("\"GameSnapshot\"")
            .count()
    }

    /// A battle `seat` of `viewed`'s played to its end as the window plays it over a server (E24
    /// M8 T6a): the view's pass at `now` and the session's pass between the seat's, each a few
    /// milliseconds apart (the server's answers and the other side's turns come meanwhile), the
    /// seat's turns played by `strike`.
    fn fought_online(
        viewed: &mut Viewed<'_, crate::remote::Remote>,
        seat: &mut GameSeat,
        now: u64,
    ) {
        use crate::hot_seat::tests::{fight, strike};
        use crate::window::Session as _;
        fight(
            seat,
            |s| {
                assert!(viewed.tick(now).unwrap());
                let refused = viewed.serve(s).unwrap();
                assert!(refused.is_empty(), "{refused:?}");
                std::thread::sleep(std::time::Duration::from_millis(5));
                Vec::new()
            },
            strike,
        );
    }

    /// The viewer's level-ups open answered as its player answers them, each its second offer.
    pub(super) fn leveled(viewed: &mut dyn window::Session, now: u64) {
        while let Some(Decision::LevelUp { .. }) = viewed.decision() {
            let offer = h3_protocol::wire::game::SkillOffer::Second;
            assert_eq!(viewed.answer(now, Answer::LevelUp { offer }), Ok(None));
        }
    }

    #[test]
    fn a_server_s_view_fights_its_battle_against_monsters_over_the_wire() {
        // E24 M8 T6a (design-m8 §8.35): Red's timed view (a minute's turn, read first at the
        // host's 1 s) walks its twenty Archangels onto a thousand Peasants at 10 s: the battle
        // opened from the seat's frames, its targets asked without waiting, the Peasants' turns
        // the server's, fought to its end through the view's session. The turn's timer runs on
        // through it (the server's, SRV-Q31): the 40 s to the return at 50 s are not given back,
        // the battle's time told at the return. The level-up it opened is the seat's decision,
        // the player's to answer; End Turn waits for Blue. The seat's record is the server's.
        use crate::hot_seat::tests::hero;
        use crate::remote::tests::{rules as host_rules, uploaded_pair};
        use crate::window::Session as _;
        use h3_battle_client::battle::Remote as _;
        let file = MapFile::with("online-battle", &peasants("[[13, 20]]", 1_000), &[PEASANTS]);
        let (mut online, _blue, host) = uploaded_pair("online-battle", &file.0, Some(60_000));
        // The host's clock read first as the view's at 1 s, a second behind it from then.
        host.elapse(1, 0);
        let rules = host_rules();
        let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
        let (ours, at) = hero(&online, red);
        let mut kept = Kept {
            clocked: (online.seat(red).unwrap().clocked(), 1_000),
            ..Kept::default()
        };
        let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        assert!(viewed.tick(1_000).unwrap());
        assert!(viewed.shown_battle(5_000).is_none());
        let north = WirePos { y: at.y - 1, ..at };
        host.elapse(1, 9_000);
        assert_eq!(viewed.walk(10_000, ours, vec![north]).unwrap(), None);
        let mut seat = viewed.shown_battle(10_000).unwrap();
        // The battle fought at the host's 49 s.
        host.elapse(1, 49_000);
        fought_online(&mut viewed, &mut seat, 50_000);
        assert!(seat.over());
        assert!(viewed.returned(50_000).unwrap());
        assert_eq!(viewed.battle_ran(50_000), Some(40_000));
        assert_eq!(viewed.battle_ran(50_000), None);
        // The level-up holds the game: the turn's timer stopped with 11 s left.
        assert_eq!(viewed.turn_left(55_000), Some(11_000));
        assert!(matches!(viewed.decision(), Some(Decision::LevelUp { .. })));
        leveled(&mut viewed, 50_000);
        assert_eq!(viewed.end_turn(51_000).unwrap(), Ended::Waits);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }

    #[test]
    fn a_server_s_turn_run_out_in_its_battle_has_the_server_play_it_out() {
        // E24 M8 T6a (design-m8 §8.35; SRV-Q31): Red's minute runs out in its battle against the
        // Peasants, its human idle: the server's computer plays Red's side to the end, answers the
        // level-up by its default and ends Red's turn. The view hosts the battle to its end with
        // nothing of its own sent; its return passes the turn on with no time of the turn's to
        // tell, and the view, which shows the expiry then, waits for Blue's turn. The seat's
        // record is the server's.
        use crate::hot_seat::tests::hero;
        use crate::remote::tests::{rules as host_rules, uploaded_pair};
        use crate::window::Session as _;
        use h3_battle_client::battle::Remote as _;
        let file = MapFile::with(
            "online-run-out",
            &peasants("[[13, 20]]", 1_000),
            &[PEASANTS],
        );
        let (mut online, _blue, host) = uploaded_pair("online-run-out", &file.0, Some(60_000));
        host.elapse(1, 0);
        let rules = host_rules();
        let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
        let (ours, at) = hero(&online, red);
        let mut kept = Kept {
            clocked: (online.seat(red).unwrap().clocked(), 1_000),
            ..Kept::default()
        };
        let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        assert!(viewed.tick(1_000).unwrap());
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(viewed.walk(10_000, ours, vec![north]).unwrap(), None);
        let mut seat = viewed.shown_battle(10_000).unwrap();
        host.elapse(1, 61_000);
        for _ in 0..2_000 {
            assert!(viewed.serve(&mut seat).unwrap().is_empty());
            seat.poll(0).unwrap();
            // Until the turn passed too (the review's R6-6): the frames the server's step told come
            // in reads of their own, the battle's last before the level-up's and the End Turn's.
            if seat.over() && !viewed.tick(62_000).unwrap() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(seat.over());
        assert!(!viewed.returned(62_000).unwrap());
        // The battle took all the turn had left at the hand-over (E24 M8 T6b2).
        assert_eq!(viewed.battle_ran(62_000), Some(51_000));
        assert_eq!(viewed.battle_ran(62_000), None);
        assert_eq!(viewed.decision(), None);
        assert!(!viewed.tick(62_100).unwrap());
        assert_eq!(viewed.end_turn(62_200).unwrap(), Ended::Waits);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }

    /// The Castle's template (`Objects.txt`'s line: no installation read).
    pub(crate) const CASTLE: &str = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
        001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";

    /// E24 M8 T6b1's attack (design-m8 §8.36): Red's hero on (5, 5) with the map's `red` army,
    /// Blue's (the computer's) three tiles east with `blue`, nothing else in reach; each with a
    /// town far off (a player left with neither is out of the game).
    pub(crate) fn attack(red: &str, blue: &str) -> String {
        format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2, map_army = {red} }}, \
             {{ at = [8, 5], owner = 1, map_army = {blue} }}]\n\
             towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}, \
             {{ at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }}]\n\
             view = [0, 0, 0]\n"
        )
    }

    /// The battle the server's computer begins against `viewed`'s waiting seat on its turn after
    /// the seat's End Turn at the view's `now` (E24 M8 T6b1): the view's waits until the seat
    /// holds it (its `Snapshot` come), the turns told since grafted on meanwhile; the record's
    /// battle the viewer defends then, open, on its attacker's walk.
    fn attacked(viewed: &mut Viewed<'_, crate::remote::Remote>, now: u64) -> engine::Defended {
        use crate::window::Session as _;
        let red = viewed.player;
        assert_eq!(viewed.end_turn(now).unwrap(), Ended::Waits);
        let mut grew = false;
        for _ in 0..1_000 {
            match viewed.waited(now).unwrap() {
                Ended::Grew => grew = true,
                Ended::Waits => {}
                other => panic!("{other:?}"),
            }
            if viewed.hot.fighting() == Some(red) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(grew && viewed.hot.fighting() == Some(red));
        let played = played_now(viewed);
        let defended = played.defended.last().unwrap().clone();
        assert_eq!((defended.player, defended.winner), (1, None));
        // The attacker's walk in sight, the battle after its moves; its turn open.
        let other = played
            .others
            .iter()
            .find(|o| o.turn == defended.turn)
            .unwrap();
        let walk = &other.walks[defended.walk];
        assert!(other.open && defended.moves == walk.ends.len() && defended.moves > 0);
        defended
    }

    /// `viewed`'s record read as play reads it.
    fn played_now(viewed: &Viewed<'_, crate::remote::Remote>) -> engine::Played {
        use crate::window::Session as _;
        let (record, live) = viewed.record().unwrap();
        let loaded = engine::live(record, viewed.rules, live).unwrap();
        let told = h3_map_view::art::told::ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
        engine::played(&loaded, engine::Art::Told(&told), viewed.rules, &[]).unwrap()
    }

    /// `viewed` waiting on through the computer's turn to the viewer's next (E24 M8 T6b1).
    fn waited_on(viewed: &mut Viewed<'_, crate::remote::Remote>, now: u64) {
        use crate::window::Session as _;
        let mut waited = Ended::Waits;
        for _ in 0..1_000 {
            waited = viewed.waited(now).unwrap();
            if waited == Ended::Again {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(waited, Ended::Again);
        assert!(!viewed.waits() && viewed.tick(now).unwrap());
    }

    #[test]
    fn the_server_s_computer_beats_the_waiting_seat_s_hero_over_the_wire() {
        use h3_battle_client::battle::Remote as _;
        // E24 M8 T6b1 (design-m8 §8.36): Red's Peasant waits through Blue's turn (the server's
        // computer): its twenty Angels walk to Red's hero and attack it. The view holds the battle
        // once its snapshot came (a battle of Red's side, Red's turn not running), fought through
        // the view's session to Red's defeat; the return keeps the view waiting (no turn's time,
        // no decision), the computer's turn going on to Red's next turn. Red's record tells the
        // battle on the attacker's walk, its end the attacker's win with Red's hero off the map;
        // it is the server's.
        use crate::remote::tests::{rules as host_rules, uploaded_alone};
        use crate::window::Session as _;
        let file = MapFile::with(
            "online-defended-lost",
            &attack("[[0, 50]]", "[[12, 5]]"),
            &[CASTLE],
        );
        let (mut online, _host) = uploaded_alone("online-defended-lost", &file.0);
        let rules = host_rules();
        let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        assert!(viewed.tick(1_000).unwrap());
        let defended = attacked(&mut viewed, 1_000);
        let mut seat = viewed.shown_battle(2_000).unwrap();
        fought_online(&mut viewed, &mut seat, 2_000);
        assert!(seat.over());
        assert!(!viewed.returned(3_000).unwrap());
        assert_eq!(viewed.battle_ran(3_000), None);
        assert_eq!(viewed.decision(), None);
        let played = played_now(&viewed);
        let ended = played
            .defended
            .iter()
            .find(|d| d.started == defended.started)
            .unwrap();
        assert_eq!((ended.winner, ended.lost.len()), (Some(0), 1));
        assert_eq!(ended.tile, ended.lost.first().copied());
        waited_on(&mut viewed, 4_000);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }

    #[test]
    fn the_waiting_seat_beats_the_server_s_computer_and_levels_up_untimed() {
        use h3_battle_client::battle::Remote as _;
        // E24 M8 T6b1 (design-m8 §8.36): Blue's ten Angels (the server's computer, which values a
        // human's army at half below Expert, `ai_human_enemy_factor`) attack Red's fifteen; Red
        // wins. Its hero's level-ups hold the game in Blue's turn: each the seat's decision,
        // answered through its seat while the view waits (no turn's time runs for it), the
        // computer's turn going on after the last to Red's next turn. The record tells the
        // defender's win, the attacker off the map and the level-ups after it; it is the server's.
        use crate::remote::tests::{rules as host_rules, uploaded_alone};
        use crate::window::Session as _;
        let file = MapFile::with(
            "online-defended-won",
            &attack("[[12, 15]]", "[[12, 10]]"),
            &[CASTLE],
        );
        let (mut online, _host) = uploaded_alone("online-defended-won", &file.0);
        let rules = host_rules();
        let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        assert!(viewed.tick(1_000).unwrap());
        let defended = attacked(&mut viewed, 1_000);
        let mut seat = viewed.shown_battle(2_000).unwrap();
        fought_online(&mut viewed, &mut seat, 2_000);
        assert!(seat.over());
        // The level-up holds the game: the seat's turn shows (its decision's), no time told.
        assert!(viewed.returned(3_000).unwrap());
        assert_eq!(viewed.battle_ran(3_000), None);
        assert_eq!(viewed.turn_left(3_000), None);
        let played = played_now(&viewed);
        let ended = played
            .defended
            .iter()
            .find(|d| d.started == defended.started)
            .unwrap();
        assert_eq!((ended.winner, ended.lost.len()), (Some(1), 1));
        assert!(!ended.levels.is_empty());
        // Laid out as the window lays it (on the installation; skipped without it): the battle
        // on the attacker's walk, without its box and its end, then its end after it (the first
        // level-up the host's to answer).
        crate::script::tests::with_assets(|assets| {
            let record = || viewed.record().unwrap();
            let (record_now, live) = record();
            let (mut setup, heroes) =
                crate::paint::for_live(assets, (record_now, &rules, live), "Red".into()).unwrap();
            let (record_now, live) = record();
            let turns = crate::paint::live_turns(
                &mut setup.painter,
                (record_now, &rules, live),
                (&heroes, true),
                "Red".into(),
            )
            .unwrap();
            let laid = turns
                .iter()
                .flat_map(|n| &n.walks)
                .find_map(|w| w.defends.first().cloned());
            let laid = laid.unwrap();
            assert_eq!(
                (laid.battle, laid.winner, laid.told, laid.moves),
                (defended.started, -1, None, Some(defended.moves))
            );
            let (record_now, live) = record();
            let end = crate::paint::live_defended(
                &mut setup.painter,
                (record_now, &rules, live),
                defended.started,
                "Red".into(),
            )
            .unwrap()
            .unwrap();
            assert_eq!((end.winner, end.lost.len(), end.told), (1, 1, None));
            assert!(end.levels[0].hosted);
            let (record_now, live) = record();
            let none = crate::paint::live_defended(
                &mut setup.painter,
                (record_now, &rules, live),
                defended.started + 1,
                "Red".into(),
            );
            assert_eq!(none, Ok(None));
        });
        let mut answered = 0;
        while let Some(Decision::LevelUp { .. }) = viewed.decision() {
            let answer = Answer::LevelUp {
                offer: h3_protocol::wire::game::SkillOffer::First,
            };
            assert_eq!(viewed.answer(3_100, answer).unwrap(), None);
            answered += 1;
            // Its next level-up told, if any.
            for _ in 0..50 {
                assert!(viewed.tick(3_200).unwrap());
                if viewed.decision().is_some() || viewed.hot.held().is_none() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        assert!(answered >= 1);
        assert_eq!(played_now(&viewed).levels.len(), answered);
        waited_on(&mut viewed, 4_000);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }

    #[test]
    fn a_server_s_view_dropped_in_its_turn_re_joins_and_plays_on() {
        // E24 M8 T5c2 (design-m8 §8.32): Red's view drops its connection at its first pass on day
        // 1 with its reach asked and not come: the seat re-taken by its token, the query sent
        // again and answered, the seat's clock told anew (the host's clock is never read: the
        // minute whole), the walk and End Turn played on; once only. The seat's record is the
        // server's, the re-join's snapshot one more in it.
        use crate::remote::tests::{rules as host_rules, timed_pair};
        use crate::window::Session as _;
        let (mut online, _blue) = timed_pair("dropped-turn", Some(60_000));
        online.host_mut().plan_drop(Some(1));
        let rules = host_rules();
        let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
        let before = snapshots(&online, red);
        let mut kept = Kept {
            clocked: (online.seat(red).unwrap().clocked(), 1_000),
            ..Kept::default()
        };
        let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        assert!(!viewed.waits() && viewed.tick(1_000).unwrap());
        let hero = viewed.view().unwrap().hero_list[0];
        assert_eq!(viewed.moves(hero).unwrap(), None);
        let lines = viewed.dropped(1_500).unwrap();
        assert_eq!(lines[0], "day 1: dropped the connection", "{lines:?}");
        assert_eq!(
            lines[1..4],
            [
                "welcomed by loopback host",
                "the game's turns: 60000 ms each",
                "joined game 1 as player 0",
            ],
        );
        assert!(
            lines[4].starts_with("re-joined after message "),
            "{lines:?}"
        );
        assert_eq!(
            lines[5..],
            ["the turn's time left after the re-join: 60000 ms"]
        );
        assert!(viewed.dropped(1_600).unwrap().is_empty());
        let mut moves = None;
        for _ in 0..500 {
            moves = viewed.moves(hero).unwrap();
            if moves.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let moves = moves.flatten().unwrap();
        let path = (moves.tiles().iter())
            .find_map(|&(p, _)| moves.path(p).filter(|path| !path.is_empty()))
            .unwrap();
        assert_eq!(viewed.walk(1_700, hero, path).unwrap(), None);
        assert!(viewed.tick(1_800).unwrap());
        assert_eq!(viewed.end_turn(1_900).unwrap(), Ended::Waits);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(lines[0].starts_with("the seat's record: the server's, messages 1 to "));
        assert_eq!(snapshots(&online, red), before + 1);
    }

    #[test]
    fn a_server_s_view_dropped_while_it_waits_takes_up_what_it_missed() {
        // E24 M8 T5c2 (design-m8 §8.32): Blue's view waits through Red's turn; Red walks and ends
        // its turn while Blue's frames lie unread; Blue drops then (day 1): what it missed comes
        // from its record, its turn among it, its view reads its whole record (the re-join's
        // snapshot after the others' turn) and goes on in its turn. The seat's record is the
        // server's.
        use crate::remote::tests::{answered, rules as host_rules, seated_pair};
        use crate::window::Session as _;
        use h3_map_view::art::told::ToldArt;
        let (mut red_seat, blue) = seated_pair("dropped-waits");
        let mut online = blue.seated();
        let rules = host_rules();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert!(view_due(&mut online, blue).unwrap().is_none());
        online.host_mut().plan_drop(Some(1));
        let before = snapshots(&online, blue);
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (blue, 1), &mut kept);
        assert!(viewed.waits());
        // Red's walk and End Turn.
        let view = red_seat.seat(red).unwrap().view.clone().unwrap();
        let hero = view.hero_list[0];
        let (_, moves) = answered(&mut red_seat, red, GameQuery::Moves { hero });
        let Some(GameAnswer::Moves {
            moves: Some(moves), ..
        }) = moves
        else {
            panic!("no moves");
        };
        let path = (moves.tiles().iter())
            .find_map(|&(p, _)| moves.path(p).filter(|path| !path.is_empty()))
            .unwrap();
        let command = AdventureCommand::MoveHero { hero, path };
        let walk = GameCommand::Adventure { command };
        assert_eq!(red_seat.play(red, walk), Ok(None));
        assert_eq!(red_seat.play(red, GameCommand::EndTurn {}), Ok(None));
        std::thread::sleep(std::time::Duration::from_millis(200));
        let lines = viewed.dropped(100).unwrap();
        assert_eq!(lines[0], "day 1: dropped the connection", "{lines:?}");
        let since = lines[4].rsplit_once(": ").unwrap().1;
        let since: usize = since.split_once(" since").unwrap().0.parse().unwrap();
        assert!(since >= 3, "{lines:?}");
        // No time left told: the turn is another's.
        assert_eq!(lines.len(), 5, "{lines:?}");
        let mut waited = Ended::Waits;
        for _ in 0..500 {
            waited = viewed.waited(1_000).unwrap();
            if waited == Ended::Again {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(waited, Ended::Again);
        assert!(!viewed.waits() && viewed.tick(1_100).unwrap());
        let (record, live) = viewed.record().unwrap();
        let loaded = engine::live(record, &rules, live).unwrap();
        let told = ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
        let played = engine::played(&loaded, engine::Art::Told(&told), &rules, &[]).unwrap();
        // The re-join's frames (its snapshot, the seat's clock and turn: the record's last, after
        // what it missed) change nothing the view reads of it.
        let (mut bare, live) = viewed.record().unwrap();
        let snapshot = |m: &ServerMessage| matches!(m, ServerMessage::GameSnapshot { .. });
        let at = bare.messages.iter().rposition(snapshot).unwrap();
        assert!(at > 0);
        bare.messages.truncate(at);
        let loaded = engine::live(bare, &rules, live).unwrap();
        let without = engine::played(&loaded, engine::Art::Told(&told), &rules, &[]).unwrap();
        assert!(played == without && played.waits);
        assert_eq!(viewed.end_turn(1_200).unwrap(), Ended::Waits);
        let mut lines = Vec::new();
        crate::connect::checked(&mut online, &mut lines).unwrap();
        assert!(lines[0].starts_with("the seat's record: the server's, messages 1 to "));
        assert_eq!(snapshots(&online, blue), before + 1);
    }

    #[test]
    fn a_server_s_view_asks_without_waiting_and_waits_through_the_other_s_turn() {
        use crate::host::Host as _;
        use crate::remote::tests::{blue_turn, rules as host_rules, seated_pair};
        use crate::window::Session as _;
        let (mut online, mut blue) = seated_pair("viewed");
        let rules = host_rules();
        let red = PlayerId::new(0);
        let hero = online.seat(red).unwrap().view.as_ref().unwrap().hero_list[0];
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = Viewed {
            shown: online.seat(red).unwrap().turns(),
            hot: &mut online,
            game: None,
            dialogs: None,
            map: &map,
            rules: &rules,
            player: red,
            colour: 0,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept: &mut kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        };
        // A server's: the wire names no map kind; no Save; its first turn the game's first day.
        assert!(viewed.sod() && viewed.first_day());
        assert!(viewed.save(0).is_err());
        assert!(viewed.tick(0).unwrap());
        // The reach and the hall's offer asked without waiting, given once their answers came.
        assert_eq!(viewed.moves(hero).unwrap(), None);
        assert_eq!(viewed.offer(0).unwrap(), None);
        let mut given = None;
        for _ in 0..500 {
            given = viewed.moves(hero).unwrap();
            if given.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(given, Some(Some(_))), "{given:?}");
        let mut offered = None;
        for _ in 0..500 {
            offered = viewed.offer(0).unwrap();
            if offered.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(offered, Some(None));
        // The hero's spell book (E24 M6 T5c2) likewise.
        assert_eq!(viewed.book(hero, &[]).unwrap(), None);
        let mut book = None;
        for _ in 0..500 {
            book = viewed.book(hero, &[]).unwrap();
            if book.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(book, Some(Some(_))), "{book:?}");
        // The tavern's rumour (E24 M6 T6c2a) likewise.
        assert_eq!(viewed.rumour().unwrap(), None);
        let mut rumour = None;
        for _ in 0..500 {
            rumour = viewed.rumour().unwrap();
            if rumour.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(rumour.is_some());
        // The Thieves' Guild (E24 M6 T6c2b) likewise.
        assert_eq!(viewed.thieves_guild().unwrap(), None);
        let mut guild = None;
        for _ in 0..500 {
            guild = viewed.thieves_guild().unwrap();
            if guild.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(guild.is_some());
        // End Turn: Blue's turn runs, the view waits (its turn passed by design).
        assert_eq!(viewed.end_turn(1_000).unwrap(), Ended::Waits);
        assert!(viewed.tick(1_100).unwrap());
        assert_eq!(viewed.waited(1_200).unwrap(), Ended::Waits);
        // Blue's walk: Red's seat told of it, the view grafts it on (E24 M8 T5b1).
        assert!(blue_turn(&mut blue));
        let blue_player = PlayerId::new(1);
        let walk = (0..8).find_map(|hero| {
            let Some(GameAnswer::Moves {
                moves: Some(moves), ..
            }) = blue.query(blue_player, GameQuery::Moves { hero })
            else {
                return None;
            };
            let path = moves
                .tiles()
                .iter()
                .find_map(|&(p, _)| moves.path(p).filter(|path| !path.is_empty()))?;
            Some(AdventureCommand::MoveHero { hero, path })
        });
        let command = GameCommand::Adventure {
            command: walk.unwrap(),
        };
        let mut told = Vec::new();
        assert_eq!(blue.play(blue_player, None, command, &mut told), Ok(Ok(())));
        let mut grew = Ended::Waits;
        for _ in 0..500 {
            grew = viewed.waited(1_500).unwrap();
            if grew != Ended::Waits {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(grew, Ended::Grew);
        assert_eq!(viewed.waited(1_600).unwrap(), Ended::Waits);
        // Blue's End Turn: Red's next turn comes, the view's next day in place.
        let mut told = Vec::new();
        let ended = blue.play(PlayerId::new(1), None, GameCommand::EndTurn {}, &mut told);
        assert_eq!(ended, Ok(Ok(())));
        let mut waited = Ended::Waits;
        for _ in 0..500 {
            waited = viewed.waited(2_000).unwrap();
            if waited != Ended::Waits {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(waited, Ended::Again);
        assert!(viewed.tick(2_100).unwrap() && !viewed.first_day());
        assert_eq!(viewed.view().map(|v| v.day), Some(2));
        assert!(viewed.record().is_ok());
    }

    #[test]
    fn the_kept_messages_in_their_order() {
        // E24 M8 T5b2c3c (design-m8 §8.28): the game's end, a battle of the viewer's, its next
        // turn, the player in turn handed over since the view last waited; none else.
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (both, red_out) = ([true, true], [false, true]);
        let plain =
            |turn, next, now: &[bool]| kept_of(blue, (false, false), (turn, next), (&both, now));
        let all = (Some(blue), true);
        assert_eq!(
            kept_of(blue, (true, true), all, (&both, &red_out)),
            Some(KeptMessage::End)
        );
        assert_eq!(
            kept_of(blue, (false, true), all, (&both, &red_out)),
            Some(KeptMessage::Battle)
        );
        assert_eq!(plain(Some(blue), true, &red_out), Some(KeptMessage::Turn));
        assert_eq!(plain(Some(red), false, &red_out), Some(KeptMessage::Drop));
        // Its turn shown already, Red human still, or a computer in turn from before: nothing.
        assert_eq!(plain(Some(blue), false, &both), None);
        assert_eq!(plain(Some(red), false, &both), None);
        let computer = kept_of(
            blue,
            (false, false),
            (Some(red), false),
            (&red_out, &red_out),
        );
        assert_eq!(computer, None);
        // A player in turn out of the view, or none in turn: nothing.
        assert_eq!(plain(Some(PlayerId::new(5)), false, &red_out), None);
        assert_eq!(plain(None, false, &red_out), None);
        assert_eq!(KeptMessage::Drop.told(), "the player in turn handed over");
        assert_eq!(KeptMessage::End.told(), "the game ended");
        assert_eq!(KeptMessage::Battle.told(), "a battle of the viewer's");
    }

    /// A host's dialog that stays open (E24 M8 T5b2c3c).
    struct Stays;

    impl Dialog for Stays {
        fn input(&mut self, _input: &Input, _now: u64) {}
        fn changed(&self) -> bool {
            false
        }
        fn sounds(&mut self) -> Vec<String> {
            Vec::new()
        }
        fn draw(&mut self, _screen: &mut h3_render::screen::Screen) -> Result<(), String> {
            Ok(())
        }
        fn closed(&self) -> Option<Closed> {
            None
        }
    }

    /// The host's dialogs, its system options staying open.
    #[derive(Default)]
    struct Staying(Settings);

    impl Dialogs for Staying {
        fn settings(&self) -> Settings {
            self.0
        }
        fn system_options(
            &mut self,
            _colour: u8,
            _now: u64,
            _online: bool,
        ) -> Result<Box<dyn Dialog + '_>, String> {
            Ok(Box::new(Stays))
        }
        fn save(
            &mut self,
            _game: &Game,
            _colour: u8,
            _now: u64,
        ) -> Result<Box<dyn Dialog + '_>, String> {
            Ok(Box::new(Stays))
        }
    }

    #[test]
    fn a_message_kept_on_another_s_turn_closes_the_host_s_dialog() {
        // E24 M8 T5b2c3c (design-m8 §8.28; MCL-Q104 (b)): Blue's view waits through Red's turn
        // with its system options open, the session read on at each pass; Red's End Turn: Blue's
        // turn kept, the dialog closed with its cancel (Return) and told. Asking changed nothing:
        // the view's next turn comes as before, and nothing is kept on its own turn.
        use crate::remote::tests::{rules as host_rules, seated_pair};
        use crate::window::Session as _;
        let (mut red_seat, blue) = seated_pair("kept");
        let mut online = blue.seated();
        let rules = host_rules();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert!(view_due(&mut online, blue).unwrap().is_none());
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut host = Staying::default();
        let told = online.seat(blue).unwrap().told();
        let humans = humans_of(&online, blue);
        assert_eq!(humans, vec![true, true]);
        let mut viewed = Viewed {
            shown: online.seat(blue).unwrap().turns(),
            hot: &mut online,
            game: None,
            dialogs: Some(&mut host),
            map: &map,
            rules: &rules,
            player: blue,
            colour: 1,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept: &mut kept,
            waits: true,
            told,
            humans,
        };
        assert_eq!(viewed.kept(0).unwrap(), None);
        {
            let mut dialog = viewed.system_options(10).unwrap();
            dialog.input(&Input::Typed('a'), 10);
            dialog.tick(10);
            crate::dialogs::attend(&mut *dialog, 10);
            assert_eq!(dialog.closed(), None);
            assert!(!dialog.waits() && !dialog.changed() && !dialog.types() && !dialog.boxed());
            assert!(!dialog.hides_cursor() && !dialog.busy() && dialog.sounds().is_empty());
            assert_eq!((dialog.artifact(), dialog.cursor_frame()), (None, None));
            assert_eq!(dialog.music(), None);
            assert!(dialog.report().is_empty());
            assert_eq!(red_seat.play(red, GameCommand::EndTurn {}), Ok(None));
            for _ in 0..500 {
                dialog.tick(20);
                crate::dialogs::attend(&mut *dialog, 20);
                if dialog.closed().is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert_eq!(dialog.closed(), Some(Closed::Return));
            assert_eq!(
                dialog.report(),
                vec!["the host's dialog closed: the viewer's turn came".to_owned()]
            );
            dialog.tick(30);
            assert!(dialog.report().is_empty());
        }
        assert_eq!(viewed.kept(40).unwrap(), Some(KeptMessage::Turn));
        assert_eq!(viewed.waited(50).unwrap(), Ended::Again);
        assert_eq!(viewed.kept(60).unwrap(), None);
        let mut dialog = viewed.system_options(70).unwrap();
        dialog.tick(70);
        crate::dialogs::attend(&mut *dialog, 70);
        assert_eq!(dialog.closed(), None);
        drop(dialog);
        // A server's screens take a pick-up too (E24 M6 T9).
        assert!(viewed.artifact_moves());
    }

    #[test]
    fn the_viewer_s_own_turn_s_end_closes_the_host_s_dialog() {
        // E24 M6 T8 (R7-4; design-m6 §6.50): a hot seat's one-minute turn run out with the system
        // options or Save's screen open: the dialog closed with its cancel (Return) at the pass
        // past it, told, and the view left as at any run-out: where it stood before Red's next
        // day, which the lone human's session began.
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("options-clock", TWO);
        let game = begin(&file.0, Some(&[0][..]), (4, 0), &rules).unwrap();
        let red = PlayerId::new(0);
        // Alone from the start, or the one left of a hot seat (E24's soak).
        for (save, left) in [(false, false), (true, false), (false, true)] {
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let mut kept = Kept::default();
            let mut host = Staying::default();
            let mut view = viewed(&mut hot, (&game, &rules), red, Some(60_000), &mut kept);
            view.dialogs = Some(&mut host);
            view.seated = left.then(|| Seated {
                names: vec![(0, None), (1, None)],
                timed: true,
                computers: false,
                framed: None,
            });
            assert!(view.artifact_moves());
            assert!(view.tick(1_000).unwrap());
            let mut dialog = match save {
                false => view.system_options(1_100).unwrap(),
                true => view.save(1_100).unwrap(),
            };
            crate::dialogs::attend(&mut *dialog, 60_990);
            assert_eq!(dialog.closed(), None);
            crate::dialogs::attend(&mut *dialog, 61_000);
            assert_eq!(dialog.closed(), Some(Closed::Return));
            let line = "the host's dialog closed: the turn is over";
            assert_eq!(dialog.report(), [line]);
            crate::dialogs::attend(&mut *dialog, 61_010);
            assert!(dialog.report().is_empty());
            drop(dialog);
            assert!(!view.tick(61_020).unwrap());
            assert!(view.ran_out.is_some());
            assert_eq!(view.end_turn(61_030).unwrap(), Ended::Again);
            assert!(view.ran_out.is_none() && view.tick(61_040).unwrap());
        }
    }

    #[test]
    fn a_seat_joined_in_another_s_turn_opens_its_view_at_once() {
        use crate::remote::tests::{rules as host_rules, seated_pair};
        use crate::window::Session as _;
        use h3_map_view::art::told::ToldArt;
        let (mut red_seat, blue) = seated_pair("joined");
        let mut online = blue.seated();
        let rules = host_rules();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        // Blue's view due in Red's turn (E24 M8 T5b2a); Red's only once its turn is told, never
        // before the game runs.
        assert!(view_due(&mut online, blue).unwrap().is_none());
        assert_ne!(online.turn(), Some(blue));
        let view = online.seat(blue).unwrap().view.clone().unwrap();
        assert!(view_opens(Some(&view), false, blue));
        assert!(view_opens(Some(&view), true, red));
        assert!(!view_opens(Some(&view), false, red));
        // Taken again in mid-walk: once its hero stands (E24 L7).
        let walks = GameObservation {
            decision: Some(Decision::Walk { hero: 0 }),
            ..view.clone()
        };
        assert!(!view_opens(Some(&walks), true, red));
        let mut before = view.clone();
        before.players.iter_mut().for_each(|p| p.acting = false);
        assert!(!view_opens(Some(&before), false, blue) && !view_opens(None, true, red));
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let told = online.seat(blue).unwrap().told();
        let mut viewed = Viewed {
            shown: online.seat(blue).unwrap().turns(),
            hot: &mut online,
            game: None,
            dialogs: None,
            map: &map,
            rules: &rules,
            player: blue,
            colour: 1,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept: &mut kept,
            waits: true,
            told,
            humans: Vec::new(),
        };
        // Its record starts in Red's turn, open: the view's start plays it at once.
        let (record, live) = viewed.record().unwrap();
        let loaded = engine::live(record, &rules, live).unwrap();
        let told = ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
        let played = engine::played(&loaded, engine::Art::Told(&told), &rules, &[]).unwrap();
        assert!(played.waits);
        assert_eq!(played.turns.len(), 1);
        assert!(viewed.waits() && viewed.first_day());
        assert!(viewed.tick(0).unwrap());
        assert_eq!(viewed.waited(100).unwrap(), Ended::Waits);
        // Red's End Turn: Blue's first turn comes in its view, in place.
        assert_eq!(red_seat.play(red, GameCommand::EndTurn {}), Ok(None));
        let mut waited = Ended::Waits;
        for _ in 0..500 {
            waited = viewed.waited(1_000).unwrap();
            if waited == Ended::Again {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(waited, Ended::Again);
        assert!(!viewed.waits() && viewed.tick(1_100).unwrap());
        assert_eq!(viewed.view().map(|v| v.day), Some(1));
        // Blue's walk: its seat's next turn known once the walk is played (its `GameTurn` after
        // the events), so the view's turn runs on.
        let hero = viewed.view().unwrap().hero_list[0];
        let mut moves = None;
        for _ in 0..500 {
            moves = viewed.moves(hero).unwrap();
            if moves.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let moves = moves.flatten().unwrap();
        let path = moves
            .tiles()
            .iter()
            .find_map(|&(p, _)| moves.path(p).filter(|path| !path.is_empty()))
            .unwrap();
        assert_eq!(viewed.walk(1_200, hero, path).unwrap(), None);
        assert!(viewed.hot.seat(blue).unwrap().legal.is_some());
        assert!(viewed.tick(1_300).unwrap());
        assert_eq!(viewed.end_turn(1_400).unwrap(), Ended::Waits);
    }

    /// `clients/map/book/book-caster.toml` (E24 M6 T5c1): Red's Wizard with a book of six
    /// adventure and sixteen combat spells and 20 spell points, Blue's hero far off.
    const BOOK_CASTER: &str = include_str!("../../../map/book/book-caster.toml");

    /// Red's view of `hot`, its memory `kept`.
    fn red_view<'h, 'r>(
        hot: &'h mut HotSeat<'r>,
        (map, rules): (&'h Path, &'h GameRuleset),
        kept: &'h mut Kept,
    ) -> Viewed<'h, Local<'r>> {
        let red = PlayerId::new(0);
        Viewed {
            shown: hot.seat(red).unwrap().turns(),
            hot,
            game: None,
            dialogs: None,
            map,
            rules,
            player: red,
            colour: 0,
            from: None,
            left: None,
            ran_out: None,
            read: false,
            seated: None,
            limit: None,
            kept,
            waits: false,
            told: 0,
            humans: Vec::new(),
        }
    }

    #[test]
    fn the_spell_book_is_the_engine_s_and_its_memory_the_session_s() {
        // E24 M6 T5c2 (design-m6 §6.22): the hot seat answers a hero's book at once, none for a
        // hero not the viewer's; the book's memory kept by play across its views.
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("book-memory", BOOK_CASTER);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let hero = hot
            .seat(PlayerId::new(0))
            .unwrap()
            .view
            .as_ref()
            .unwrap()
            .hero_list[0];
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let Some(Some(spells)) = viewed.book(hero, &[]).unwrap() else {
            panic!("no book of hero {hero}");
        };
        // Dimension Door (8) at 20 points on the grass at Basic Air.
        assert!(spells.iter().any(|s| (s.spell, s.cost) == (8, 20)));
        assert_eq!(viewed.book(u16::MAX, &[]).unwrap(), Some(None));
        assert_eq!(viewed.book_memory(), None);
        viewed.keep_book(BookMemory::new(Bugs::Fixed));
        drop(viewed);
        let viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        assert_eq!(viewed.book_memory(), Some(BookMemory::new(Bugs::Fixed)));
    }

    #[test]
    fn play_s_spell_books_close_on_a_cast_and_share_their_memory() {
        // E24 M6 T5c2 (design-m6 §6.22): the cast button's book over the map and the hero
        // screen's over its screen, their facts the session's, one memory. On the installation's
        // archives (skipped without them).
        use crate::dialogs::{Closed, Dialog as _, Input};
        use crate::hero_play::{Fixed, HeroScreen};
        use crate::window::Session as _;
        use h3_sdl::{Event, Key};
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("book-hosted", BOOK_CASTER);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let hero = hot
            .seat(PlayerId::new(0))
            .unwrap()
            .view
            .as_ref()
            .unwrap()
            .hero_list[0];
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let fixed = Fixed {
            layout: &layout,
            archives: &archives,
            tables: &tables,
            art: &map_tables.map,
            catalogue: &catalogue,
            manifest: &manifest,
            visitors: &[],
            sod: true,
            no_dismiss: false,
            player: 0,
            bugs: Bugs::Original,
            waiting: false,
            keys: &keys,
        };
        // A point from the book's corner (`map/book/set.toml`'s) on the screen.
        let [cx, cy] = layout.book.dialog.place;
        let on = |[x, y]: [i32; 2]| (cx + x, cy + y);
        let click = |p: [i32; 2]| {
            [true, false].map(|down| Input::Event(Event::Click { down, at: on(p) }, None))
        };
        let key = |k: Key| {
            [
                Input::Event(Event::Key(k), None),
                Input::Event(Event::KeyUp(k), None),
            ]
        };
        let shown = |book: Option<&h3_map_view::book::Book>| book.map(crate::book::shown);
        // The cast button's: a new hero's book on the adventure bookmark, all schools, page 0;
        // the fire tab, then Escape: closed, the memory the session's.
        let mut book = crate::book_play::Hosted::open(&mut viewed, fixed, hero).unwrap();
        assert_eq!(shown(book.book()).as_deref(), Some("adventure 15 0"));
        for input in click([564, 226]).into_iter().chain(key(Key::Escape)) {
            book.input(&input, 0);
        }
        assert_eq!(book.closed(), Some(Closed::Return));
        let lines = book.report();
        assert_eq!(
            lines.last().map(String::as_str),
            Some("the spell book closed"),
            "{lines:?}"
        );
        drop(book);
        // The hero screen's Spell Book (from the screen's corner (64, 7): (567, 325)): its book
        // on the adventure bookmark's fire tab, kept.
        let mut screen = HeroScreen::open(&viewed, fixed, hero).unwrap();
        let spell_book = (64 + 567, 7 + 325);
        for down in [true, false] {
            let input = Input::Event(
                Event::Click {
                    down,
                    at: spell_book,
                },
                None,
            );
            screen.input(&mut viewed, &input, 0);
        }
        assert_eq!(shown(screen.book()).as_deref(), Some("adventure 2 0"));
        // The combat bookmark (its fire tab's first page leaves the emblem's two places empty);
        // Magic Arrow's press: the spell's text in an OK box (the hero screen's book never
        // casts), Enter's OK closing it; the close, then the screen's Exit (Enter): the memory
        // the combat bookmark's.
        for input in click([237, 427]).into_iter().chain(click([156, 217])) {
            screen.input(&mut viewed, &input, 0);
        }
        assert!(screen.boxed() && screen.cursor_frame().is_none());
        for input in key(Key::Return) {
            screen.input(&mut viewed, &input, 0);
        }
        assert!(!screen.boxed() && screen.cursor_frame() == Some(1));
        for input in click([495, 428]).into_iter().chain(key(Key::Return)) {
            screen.input(&mut viewed, &input, 0);
        }
        assert!(screen.closed() && screen.book().is_none());
        drop(screen);
        // The cast button's again: the combat bookmark remembered, its own taken at all schools,
        // page 0; Dimension Door paid (20 of 20): since E24 M6 T5f2 (design-m6 §6.30) its targets
        // asked as the book closes on it, the in-process host's at once: closed on it, told.
        let mut book = crate::book_play::Hosted::open(&mut viewed, fixed, hero).unwrap();
        assert_eq!(shown(book.book()).as_deref(), Some("adventure 15 0"));
        for input in click([156, 313]) {
            book.input(&input, 0);
        }
        assert_eq!(book.closed(), Some(Closed::Return));
        let lines = book.report();
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("the spell book closed on spell 8, ")),
            "{lines:?}"
        );
        let chosen = book.chosen();
        assert_eq!(chosen, Some((8, 1)));
        let targets = book.targets();
        let door_targets = targets.clone();
        assert!(
            matches!(&targets, Some(Ok(t)) if !t.is_empty()),
            "{targets:?}"
        );
        drop(book);
        // E24 M6 T5f2: the door's dialog on the engine's targets, no fact until its target.
        let played = (chosen, targets);
        let closed = crate::cast_play::closed(&mut viewed, 0, (300, hero), played, &[]).unwrap();
        let door = closed.cast;
        assert!(door.targets.as_ref().is_some_and(|t| !t.is_empty()) && !door.answered);
        assert_eq!((door.spell, door.told, door.to), (8, None, None));
        // E24 M6 T5f1 (design-m6 §6.29): what the close plays through the session; since T5f2 a
        // spell with a target whose targets did not come closed with none.
        let none = h3_map_view::live::Cast::closed(300);
        let played = (chosen, None);
        let closed = crate::cast_play::closed(&mut viewed, 0, (300, hero), played, &[]).unwrap();
        assert_eq!(closed.cast, none);
        assert_eq!(closed.lines, ["spell 8: no targets came"]);
        let closed = crate::cast_play::closed(&mut viewed, 0, (300, hero), (None, None), &[]);
        assert_eq!(closed.map(|c| (c.cast, c.lines)), Ok((none, Vec::new())));
        // Which spells take a target is the ruleset's (E24 M6 T8, R4-8): Scuttle Boat's and the
        // door's at every mastery, Town Portal's from Advanced, no other's (15: a combat spell).
        for (spell, mastery, at_target) in [
            (1, 0, true),
            (8, 0, true),
            (9, 1, false),
            (9, 2, true),
            (0, 3, false),
            (15, 3, false),
        ] {
            let told = crate::cast_play::targeted(viewed.rules(), spell, mastery);
            assert_eq!(told, at_target, "{spell} at {mastery}");
        }
        // Town Portal from Advanced without its targets and a spell past the original's: the close
        // with none.
        for chosen in [(9, 2), (300, 0)] {
            let closed =
                crate::cast_play::closed(&mut viewed, 0, (400, hero), (Some(chosen), None), &[]);
            assert_eq!(closed.unwrap().cast.spell, h3_map_view::casts::CLOSED);
        }
        // Summon Boat on the grass: the engine's refusal, GENRLTXT 335's box, free.
        let closed =
            crate::cast_play::closed(&mut viewed, 0, (500, hero), (Some((0, 0)), None), &[])
                .unwrap();
        let (cast, world) = (closed.cast, closed.world);
        assert_eq!(
            (cast.told, cast.spent, cast.played, world),
            (Some(335), None, true, None)
        );
        // View Earth without Earth Magic (E24 M6 T6g, design-m6 §6.47): cast, its points spent
        // at the loop's cast, the view of the world the engine told opened over the map before it.
        let closed =
            crate::cast_play::closed(&mut viewed, 0, (550, hero), (Some((3, 0)), None), &[])
                .unwrap();
        let cast = closed.cast;
        assert_eq!(
            (cast.spell, cast.told, cast.spent, cast.played),
            (3, None, Some(550), true)
        );
        let world = closed.world.unwrap();
        assert_eq!((world.spell, world.mastery), (3, 0));
        assert!(closed.lines[0].starts_with("spell 3 cast, "));
        // Visions cast: GENRLTXT 66, charged at its close; the caster's name its type's.
        let before = viewed.view().unwrap();
        let closed =
            crate::cast_play::closed(&mut viewed, 0, (600, hero), (Some((2, 0)), None), &[])
                .unwrap();
        let cast = closed.cast;
        assert_eq!(
            (cast.spell, cast.told, cast.spent, closed.world),
            (2, Some(66), Some(600), None)
        );
        assert!(
            closed.lines[0].starts_with("spell 2 cast, "),
            "{:?}",
            closed.lines
        );
        let after = viewed.view().unwrap();
        let mana = |v: &GameObservation| {
            let info = v.heroes.iter().find(|h| h.id == hero).unwrap();
            info.details.as_ref().unwrap().mana
        };
        assert!(mana(&after) < mana(&before));
        let name = crate::cast_play::hero_name(&after, hero, &catalogue);
        assert!(!name.is_empty());
        assert_eq!(
            crate::cast_play::hero_name(&after, u16::MAX, &catalogue),
            ""
        );
        // E24 M6 T5f2 (design-m6 §6.30): the door cast at its first target through the session
        // after Visions spent its points: the engine's refusal (the spell points, the book's own)
        // shows nothing, the dialog closed free, answered with no fact and its targets kept; its
        // targets now the same refusal, before any target: the close with none.
        let target = h3_map_view::casts::tiles(&door_targets.unwrap().unwrap()).unwrap()[0];
        let asked = h3_map_view::reach::TargetAsked {
            at: 700,
            cast: 0,
            target,
        };
        let (answered, said) =
            crate::cast_play::chosen(&mut viewed, 0, (&asked, hero), &door).unwrap();
        assert!(
            answered.answered && answered.targets == door.targets,
            "{said:?}"
        );
        assert_eq!(
            (answered.told, answered.to, answered.spent),
            (None, None, None)
        );
        assert!(said[0].contains("refused: SpellPoints"), "{said:?}");
        let targets = viewed.cast_targets(hero, 8).unwrap();
        assert!(
            matches!(&targets, Some(Err(Refusal::Cast(_)))),
            "{targets:?}"
        );
        let played = (Some((8, 1)), targets);
        let closed = crate::cast_play::closed(&mut viewed, 0, (800, hero), played, &[]);
        assert_eq!(closed.unwrap().cast.spell, h3_map_view::casts::CLOSED);
        // On another player's turn (E24 M8 T5b2c3c, design-m8 §8.28): the screen with its book
        // open; the view's next turn kept (here the hot seat's: Red's day 2 after both End Turns,
        // the view waiting as a server's would): the next pass closes both with their cancel,
        // told, the book's memory kept.
        assert_eq!(viewed.end_turn(0).unwrap(), Ended::Left);
        let blue_ended = viewed.hot.play(PlayerId::new(1), GameCommand::EndTurn {});
        assert!(matches!(blue_ended, Ok(None)));
        let waiting = Fixed {
            waiting: true,
            ..fixed
        };
        let mut screen = HeroScreen::open(&viewed, waiting, hero).unwrap();
        for down in [true, false] {
            let at = spell_book;
            screen.input(
                &mut viewed,
                &Input::Event(Event::Click { down, at }, None),
                0,
            );
        }
        assert!(screen.book().is_some());
        screen.tick(&mut viewed, 0);
        assert!(!screen.closed());
        // (The session's pass under a hosted dialog: `dialogs::attend`, E24 M6 T8.)
        viewed.waits = true;
        let why = viewed.passed(0).unwrap().unwrap();
        screen.shut(&mut viewed, why);
        assert!(screen.closed());
        let lines = screen.report();
        assert_eq!(
            lines.last().map(String::as_str),
            Some("the hero screen closed: the viewer's turn came"),
            "{lines:?}"
        );
        assert!(viewed.book_memory().is_some());
        screen.tick(&mut viewed, 0);
        assert!(screen.report().is_empty());
    }

    /// `clients/map/town/situations/castle-upgrade.toml` (E24 M7 T6d2): Red's Castle Ashford with
    /// the Tavern, the Brotherhood of the Sword and the dwellings of levels 1 and 7 in both states,
    /// its own garrison of 10 Pikemen, 2 Angels and 5 Archers, Red's hero on its entrance with 6
    /// Angels and 5 Pikemen.
    const CASTLE_UPGRADE: &str = include_str!("../../../map/town/situations/castle-upgrade.toml");

    #[test]
    fn play_s_town_screen_hosts_the_bars_dialogs() {
        // E24 M7 T6d4 (design-m7 §7.54): the visitor's hero screen from its portrait (a stack
        // moved there, its close the facts after it), the right presses (its quick view, a
        // garrison stack held), the Pikemen's Upgrade bought, the visitor's Angels' disabled one
        // left on the screen to the town's next step; on another player's turn the Archers'
        // disabled Dismiss left likewise, the hero screen closed by a kept message with the
        // screen. On the installation's archives (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        // The town's template the game's (`Objects.txt`), as `h3-map-view situation` writes it.
        let situation = Situation::parse(CASTLE_UPGRADE).unwrap();
        let templates = files::templates(&archives).unwrap();
        let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
        let temp = std::env::temp_dir().join(format!("h3-map-client-play-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let file = MapFile(temp.join("town-dialogs.h3m"));
        fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
        let (_, raw) = crate::paint::read_map(&file.0).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let sources = Sources {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            rules: &rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        };
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let point = |at: (i32, i32)| Input::Event(Event::Pointer(Some(at)), None);
        let click = |town: &mut dyn Dialog, now: u64, at: (i32, i32)| {
            town.input(&point(at), now);
            for down in [true, false] {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
        };
        let key = |town: &mut dyn Dialog, now: u64, k: Key| {
            town.input(&Input::Event(Event::Key(k), None), now);
            town.input(&Input::Event(Event::KeyUp(k), None), now);
        };
        let right = |town: &mut dyn Dialog, now: u64, at: (i32, i32), down: bool| {
            town.input(&point(at), now);
            let button = Key::RightButton;
            let event = if down {
                Event::Key(button)
            } else {
                Event::KeyUp(button)
            };
            town.input(&Input::Event(event, None), now);
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        // The bars' points (`hero-screen`'s, `castle-upgrade`'s): the lower portrait, the upper
        // bar's slots 0 and 2, the lower bar's 0; the dialog's Upgrade; the hero screen's army
        // slots 1 and 3.
        let (portrait, pikemen, archers, angels) = ((270, 515), (334, 419), (458, 419), (334, 515));
        let (upgrade, slot_1, slot_3) = ((217, 273), (64 + 110, 524), (64 + 242, 524));
        let before = viewed.view().unwrap();
        let visitor = before.hero_list[0];
        let open = |viewed: &dyn window::Session| {
            let view = viewed.view().unwrap();
            let facts = Facts::of(&view, TownOpened::Listed(0), &sources, 0).unwrap();
            let mut kit = Kit::new(
                town_tables.clone(),
                (&layout, &map_tables.map, &catalogue),
                &archives,
            )
            .unwrap();
            let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
            (Chain::new(facts), kit, halls)
        };
        let fixed = |halls, waiting| Fixed {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            manifest: &manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls,
            waiting,
            keys: &keys,
            videos: &[],
            build: None,
        };
        let at = (0, [233, 470]);
        let (chain, kit, halls) = open(&viewed);
        let s: &mut dyn window::Session = &mut viewed;
        let given = (s, fixed(&halls, false));
        let mut town = Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        // The visitor's portrait selected, clicked again: its hero screen, drawn over the town.
        click(&mut town, 500, portrait);
        click(&mut town, 600, portrait);
        let lines = town.report();
        let opened = format!("the hero screen of hero {visitor} opened");
        assert!(told(&lines, &opened), "{lines:?}");
        town.draw(&mut pixels).unwrap();
        // Its Pikemen moved from slot 1 to slot 3, Escape: closed, the bars the view's after it.
        click(&mut town, 700, slot_1);
        click(&mut town, 800, slot_3);
        key(&mut town, 900, Key::Escape);
        let lines = town.report();
        assert!(told(&lines, "the hero screen's Manage"), "{lines:?}");
        assert!(told(&lines, "the hero screen closed"), "{lines:?}");
        assert!(town.changed());
        town.draw(&mut pixels).unwrap();
        // The right presses: the visitor's quick view (the mouse hidden), the Archers held.
        right(&mut town, 1_000, portrait, true);
        assert!(town.hides_cursor());
        town.draw(&mut pixels).unwrap();
        right(&mut town, 1_100, portrait, false);
        assert!(!town.hides_cursor());
        right(&mut town, 1_200, archers, true);
        town.draw(&mut pixels).unwrap();
        right(&mut town, 1_300, archers, false);
        let lines = town.report();
        assert!(told(&lines, "Quick(Lower)"), "{lines:?}");
        assert!(told(&lines, "Held((Upper, 2))"), "{lines:?}");
        // The Pikemen's dialog, its creature stepped at its tick; Upgrade, the question's Yes.
        click(&mut town, 1_400, pikemen);
        click(&mut town, 1_500, pikemen);
        town.draw(&mut pixels).unwrap();
        assert!(!town.changed());
        town.tick(1_700);
        assert!(town.changed());
        click(&mut town, 1_800, upgrade);
        key(&mut town, 1_900, Key::Return);
        let lines = town.report();
        assert!(
            told(&lines, "Upgrade") && told(&lines, "taken"),
            "{lines:?}"
        );
        assert_eq!(town.remains(), 0);
        // The visitor's Angels' Upgrade disabled (12 gems against 10): Enter closes the dialog,
        // the button left drawn to the town's next frame step.
        click(&mut town, 2_000, angels);
        click(&mut town, 2_100, angels);
        key(&mut town, 2_200, Key::Return);
        assert!(town.remains() > 0);
        town.tick(2_600);
        town.draw(&mut pixels).unwrap();
        assert_eq!(town.remains(), 0);
        drop(town);
        let after = viewed.view().unwrap();
        let slots = |hero: u16| -> Vec<u8> {
            (viewed.army(hero).unwrap().iter())
                .map(|s| s.slot)
                .collect()
        };
        assert_eq!(slots(visitor), [0, 3]);
        assert_eq!(before.treasury[6] - after.treasury[6], 150);
        // On another player's turn (Blue's): the Archers' dialog, its Dismiss disabled without a
        // draw (`dialog_item_message` 0x5FE588), so none left after its close; the hero screen
        // opened.
        assert_eq!(viewed.end_turn(0).unwrap(), Ended::Left);
        let (chain, kit, halls) = open(&viewed);
        let s: &mut dyn window::Session = &mut viewed;
        let given = (s, fixed(&halls, true));
        let mut town = Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, archers);
        click(&mut town, 600, archers);
        key(&mut town, 700, Key::Return);
        assert_eq!(town.remains(), 0);
        click(&mut town, 800, portrait);
        click(&mut town, 900, portrait);
        let lines = town.report();
        assert!(told(&lines, ", on another's turn"), "{lines:?}");
        assert!(told(&lines, &opened), "{lines:?}");
        town.tick(1_000);
        assert!(town.closed().is_none());
        drop(town);
        // Red's next turn kept with the hero screen open (the hot seat's, the view waiting as a
        // server's would): the screen's next pass closes the hero screen, then the town screen.
        let blue_ended = viewed.hot.play(PlayerId::new(1), GameCommand::EndTurn {});
        assert!(matches!(blue_ended, Ok(None)));
        viewed.waits = true;
        let (chain, kit, halls) = open(&viewed);
        let s: &mut dyn window::Session = &mut viewed;
        let given = (s, fixed(&halls, true));
        let mut town = Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
        click(&mut town, 500, portrait);
        click(&mut town, 600, portrait);
        assert!(told(&town.report(), &opened));
        town.tick(700);
        crate::dialogs::attend(&mut town, 700);
        let lines = town.report();
        assert!(
            told(&lines, "the hero screen closed: the viewer's turn came"),
            "{lines:?}"
        );
        assert!(told(&lines, "the screen ends"), "{lines:?}");
        town.tick(900);
        assert!(town.closed().is_some());
    }

    /// `clients/map/town/situations/dungeon-levels.toml` (E24 M7 T6d2): Red's Dungeon Fenhollow
    /// with every building (the Mana Vortex, the Academy of Battle Scholars), Red's hero at level 1
    /// (50 points) on its entrance (its garrison hero the recording harness's write alone).
    const DUNGEON_LEVELS: &str = include_str!("../../../map/town/situations/dungeon-levels.toml");

    #[test]
    fn play_s_town_screen_hosts_the_visit_s_level_ups() {
        // E24 M7 T6d4 part b (design-m7 §7.55): the opening's `Open` gives the visitor the
        // Academy's 1 000 points, a level with two offers: its dialog over the town screen right
        // after the Academy's box, its OK disabled until an offer is chosen, the right one chosen
        // by a press on its picture, Enter: the engine's decision answered with it through the
        // session, the town again. The level-ups the events tell of a hero, an answer's first
        // level left out. On the installation's archives (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::levels::levels_of;
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources, opened_town};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_protocol::wire::game::{Decision, PrimarySkill, TownCommand};
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        let situation = Situation::parse(DUNGEON_LEVELS).unwrap();
        let templates = files::templates(&archives).unwrap();
        let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
        let temp = std::env::temp_dir().join(format!("h3-map-client-play-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let file = MapFile(temp.join("town-levels.h3m"));
        fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
        let (_, raw) = crate::paint::read_map(&file.0).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let sources = Sources {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            rules: &rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        };
        // Red's `Open` of its town: the visitor's level-up decision opened.
        let opened = TownOpened::Listed(0);
        let town = opened_town(&viewed.view().unwrap(), opened, &sources).unwrap();
        let refused = viewed.town(0, TownCommand::Open { town }).unwrap();
        assert_eq!(refused, None);
        let events = viewed.last_events();
        let view = viewed.view().unwrap();
        let facts = Facts::of(&view, opened, &sources, 0).unwrap();
        let visitor = facts.heroes[1].unwrap();
        assert!(matches!(
            viewed.decision(),
            Some(Decision::LevelUp { level_up }) if level_up.hero == visitor && level_up.level == 2
        ));
        // The level-ups the events tell of the visitor: the decision's (none of another hero);
        // an answer's first `LevelGained` left out (the level it gave), a later one kept.
        let told = levels_of(&events, visitor, (&view, &rules), false);
        assert_eq!(told.len(), 1);
        assert!(told[0].asks && told[0].leveled.chosen.is_none());
        assert!(levels_of(&events, visitor + 1, (&view, &rules), false).is_empty());
        let gained = |level| GameEvent::LevelGained {
            player: 0,
            hero: visitor,
            level,
            primary: PrimarySkill::Attack,
            skill: None,
        };
        let answered = levels_of(&[gained(2), gained(3)], visitor, (&view, &rules), true);
        assert_eq!(answered.len(), 1);
        assert!(!answered[0].asks && answered[0].leveled.up.level == 3);
        let mut kit = Kit::new(
            town_tables.clone(),
            (&layout, &map_tables.map, &catalogue),
            &archives,
        )
        .unwrap();
        let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
        let chain = Chain::new(facts);
        let fixed = Fixed {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            manifest: &manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls: &halls,
            waiting: false,
            keys: &keys,
            videos: &[],
            build: None,
        };
        let s: &mut dyn window::Session = &mut viewed;
        let at = (0, [233, 470]);
        let mut town =
            Hosted::open(&chain, kit, (s, fixed), at, (true, Bugs::Original), &events).unwrap();
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let point = |at: (i32, i32)| Input::Event(Event::Pointer(Some(at)), None);
        let key = |town: &mut dyn Dialog, now: u64, k: Key| {
            town.input(&Input::Event(Event::Key(k), None), now);
            town.input(&Input::Event(Event::KeyUp(k), None), now);
        };
        let click = |town: &mut dyn Dialog, now: u64, at: (i32, i32)| {
            town.input(&point(at), now);
            for down in [true, false] {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        town.tick(400);
        let lines = town.report();
        assert!(told(&lines, "Scholars(1000)"), "{lines:?}");
        assert!(told(&lines, &format!("[({visitor}, 2)]")), "{lines:?}");
        // The boxes closed by Enter until the level-up's dialog shows (two at most: the
        // Vortex's, the Academy's).
        let shown = format!("hero {visitor}'s level-up to level 2 shown");
        for now in [500, 600] {
            if !told(&town.report(), &shown) {
                key(&mut town, now, Key::Return);
            }
        }
        let lines = town.report();
        assert!(told(&lines, &shown), "{lines:?}");
        town.draw(&mut pixels).unwrap();
        // Enter does nothing before an offer is chosen (the OK disabled); the right offer's
        // picture pressed, then Enter: answered with it, the town again.
        key(&mut town, 700, Key::Return);
        assert!(town.report().is_empty());
        click(&mut town, 800, (449, 413));
        assert!(town.changed());
        town.draw(&mut pixels).unwrap();
        key(&mut town, 900, Key::Return);
        let lines = town.report();
        assert!(
            told(&lines, "level-up to level 2 taken: Second"),
            "{lines:?}"
        );
        town.draw(&mut pixels).unwrap();
        drop(town);
        assert_eq!(viewed.decision(), None);
        let after = viewed.view().unwrap();
        let level = (after.heroes.iter())
            .find(|h| h.id == visitor)
            .and_then(|h| h.details.as_ref())
            .map(|d| d.level);
        assert_eq!(level, Some(2));
    }

    /// `clients/map/town/situations/build-visit-play.toml` (E24 M7 T7c2): Red's Dungeon Fenhollow
    /// without the Mana Vortex and the Academy of Battle Scholars, Red's hero at level 1 (50
    /// points) on its entrance and another below it.
    const BUILD_VISIT_PLAY: &str =
        include_str!("../../../map/town/situations/build-visit-play.toml");

    #[test]
    fn play_s_town_screen_hosts_a_build_s_visit() {
        // E24 M7 T7c2 (design-m7 §7.60): the first hero put into Fenhollow's garrison, the second
        // walked onto its entrance, the town opened: the Academy built from the hall visits it,
        // the garrison hero's box and level-up then the visitor's from the build's events, each
        // level-up answering the engine's decision of its hero through the session, then the
        // build's show; no decision left at the screen's close. On the installation's archives
        // (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources, opened_town};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_protocol::wire::game::{TownCommand, TownHeroChange};
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        let situation = Situation::parse(BUILD_VISIT_PLAY).unwrap();
        let templates = files::templates(&archives).unwrap();
        let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
        let temp =
            std::env::temp_dir().join(format!("h3-map-client-play-build-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let file = MapFile(temp.join("town-build-visit.h3m"));
        fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
        let (_, raw) = crate::paint::read_map(&file.0).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let sources = Sources {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            rules: &rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        };
        // Red's `Open` of its town (no visit: neither the Vortex nor the Academy stands), its
        // visitor into the garrison, the other hero's walk onto the entrance, the town opened
        // again.
        let opened = TownOpened::Listed(0);
        let town = opened_town(&viewed.view().unwrap(), opened, &sources).unwrap();
        assert_eq!(viewed.town(0, TownCommand::Open { town }).unwrap(), None);
        assert_eq!(viewed.decision(), None);
        let view = viewed.view().unwrap();
        let garrison = Facts::of(&view, opened, &sources, 0).unwrap().heroes[1].unwrap();
        let entrance = (view.adventure.heroes.iter())
            .find(|h| h.id == garrison)
            .unwrap()
            .pos;
        let enter = TownCommand::Heroes {
            town,
            change: TownHeroChange::Enter {},
        };
        assert_eq!(viewed.town(0, enter).unwrap(), None);
        let visitor = (viewed.view().unwrap().adventure.heroes.iter())
            .find(|h| h.owner == 0 && h.id != garrison)
            .unwrap()
            .id;
        assert_eq!(viewed.walk(100, visitor, vec![entrance]).unwrap(), None);
        assert_eq!(viewed.town(0, TownCommand::Open { town }).unwrap(), None);
        let events = viewed.last_events();
        let view = viewed.view().unwrap();
        let facts = Facts::of(&view, opened, &sources, 0).unwrap();
        assert_eq!(facts.heroes, [Some(garrison), Some(visitor)]);
        let mut kit = Kit::new(
            town_tables.clone(),
            (&layout, &map_tables.map, &catalogue),
            &archives,
        )
        .unwrap();
        let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
        let chain = Chain::new(facts);
        let fixed = Fixed {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            manifest: &manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls: &halls,
            waiting: false,
            keys: &keys,
            videos: &[],
            build: None,
        };
        let s: &mut dyn window::Session = &mut viewed;
        let at = (0, [233, 470]);
        let mut town =
            Hosted::open(&chain, kit, (s, fixed), at, (true, Bugs::Original), &events).unwrap();
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let point = |at: (i32, i32)| Input::Event(Event::Pointer(Some(at)), None);
        let key = |town: &mut dyn Dialog, now: u64, k: Key| {
            town.input(&Input::Event(Event::Key(k), None), now);
            town.input(&Input::Event(Event::KeyUp(k), None), now);
        };
        let click = |town: &mut dyn Dialog, now: u64, at: (i32, i32)| {
            town.input(&point(at), now);
            for down in [true, false] {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        // The samples the inputs started as play's cues take them (E24 M7 T8b,
        // `dialogs::cues`): the effects' names.
        let effects = |town: &mut dyn Dialog| -> Vec<String> {
            (crate::dialogs::cues(town).into_iter())
                .filter_map(|c| match c {
                    h3_map_view::sound::Cue::Effect { name, .. } => Some(name),
                    _ => None,
                })
                .collect()
        };
        let (press, level, build) = ("button.wav", "nwherolv.wav", "buildtwn.wav");
        town.tick(400);
        let lines = town.report();
        assert!(!told(&lines, "the visit's"), "{lines:?}");
        let (opening, slot) = town.panel_pictures();
        // The hall's building; a right press on the Academy's slot holds its popup, no cursor
        // drawn, its release the hall again; the slot's dialog, Escape its Cancel (E24 M7 T8,
        // R2-2).
        click(&mut town, 500, (89, 266));
        town.tick(600);
        let right = |town: &mut dyn Dialog, now: u64, down: bool| {
            let event = if down {
                Event::Key(Key::RightButton)
            } else {
                Event::KeyUp(Key::RightButton)
            };
            town.input(&Input::Event(event, None), now);
        };
        town.input(&point((400, 280)), 600);
        right(&mut town, 600, true);
        assert!(town.hides_cursor());
        right(&mut town, 650, false);
        assert!(!town.hides_cursor());
        click(&mut town, 700, (400, 280));
        key(&mut town, 750, Key::Escape);
        let lines = town.report();
        assert!(!told(&lines, "not modelled"), "{lines:?}");
        // The Academy's slot, Build by Enter (`hall-build-scholars`' points but Build's click):
        // the build's visit's two boxes and two level-ups, the garrison hero's first.
        click(&mut town, 800, (400, 280));
        town.tick(900);
        effects(&mut town);
        key(&mut town, 900, Key::Return);
        town.tick(1000);
        assert_eq!(effects(&mut town), [press]);
        let lines = town.report();
        assert!(told(&lines, "Build"), "{lines:?}");
        assert!(told(&lines, "taken"), "{lines:?}");
        assert!(
            told(&lines, "the build's visit's boxes") && told(&lines, "Scholars(1000)"),
            "{lines:?}"
        );
        assert!(
            told(
                &lines,
                &format!("level-ups (hero, level): [({garrison}, 2), ({visitor}, 2)]")
            ),
            "{lines:?}"
        );
        town.draw(&mut pixels).unwrap();
        // The garrison hero's box closed: its level-up, the left offer, Enter: its decision
        // answered, the visitor's the engine's next. Each level-up's `nwherolv` as it shows
        // (`hero_level_up` 0x4DAA2B), after the box's OK's press.
        key(&mut town, 1100, Key::Return);
        assert_eq!(effects(&mut town), [press, level]);
        let lines = town.report();
        assert!(
            told(
                &lines,
                &format!("hero {garrison}'s level-up to level 2 shown")
            ),
            "{lines:?}"
        );
        click(&mut town, 1200, (351, 413));
        key(&mut town, 1300, Key::Return);
        assert_eq!(effects(&mut town), [press]);
        let lines = town.report();
        assert!(
            told(
                &lines,
                &format!("hero {garrison}'s level-up to level 2 taken: First")
            ),
            "{lines:?}"
        );
        // The visitor's box, its level-up, the right offer, Enter: no decision left.
        key(&mut town, 1400, Key::Return);
        assert_eq!(effects(&mut town), [press, level]);
        let lines = town.report();
        assert!(
            told(
                &lines,
                &format!("hero {visitor}'s level-up to level 2 shown")
            ),
            "{lines:?}"
        );
        click(&mut town, 1500, (449, 413));
        town.draw(&mut pixels).unwrap();
        key(&mut town, 1600, Key::Return);
        // The show begun at the last close: its `buildtwn` (0x5D6D35), once.
        assert_eq!(effects(&mut town), [press, build]);
        let lines = town.report();
        assert!(
            told(
                &lines,
                &format!("hero {visitor}'s level-up to level 2 taken: Second")
            ),
            "{lines:?}"
        );
        // The show's dissolve (8 steps of 66 ms from the box's close at 1600), its flash from
        // 2128 (the Academy hovered by the show), a click at its first step + 50 ms on the garrison
        // hero's first stack: taken once the show ended (E24 M7 T9: the game's input queue), no
        // notice of a building's window over the show (E24 M7 T8, R2-1); the show runs on, its
        // refresh after the visit.
        for now in [1700, 1800, 1900, 2000, 2100, 2128] {
            town.tick(now);
        }
        click(&mut town, 2178, (334, 419));
        assert!(town.report().is_empty());
        assert!(town.screen().showing() && town.screen().selected.is_none());
        for now in (2200..=3000).step_by(100) {
            town.tick(now);
        }
        town.draw(&mut pixels).unwrap();
        assert!(town.report().is_empty());
        assert!(effects(&mut town).is_empty());
        // The panel's picture the load's after the build, its list slot the day's mark; a move
        // of the garrison hero's first stack onto its last slot after it keeps them (E24 M7 T8,
        // R3-5: until the next load).
        let built = town.panel_pictures();
        assert_eq!(built.0, opening);
        assert_ne!(built.1, slot);
        assert!(!town.screen().showing() && town.screen().selected.is_some());
        click(&mut town, 3200, (706, 419));
        town.tick(3300);
        let lines = town.report();
        assert!(told(&lines, "Move") && told(&lines, "taken"), "{lines:?}");
        assert_eq!(town.panel_pictures(), built);
        drop(town);
        assert_eq!(viewed.decision(), None);
        let after = viewed.view().unwrap();
        for hero in [garrison, visitor] {
            let level = (after.heroes.iter())
                .find(|h| h.id == hero)
                .and_then(|h| h.details.as_ref())
                .map(|d| d.level);
            assert_eq!(level, Some(2), "hero {hero}");
        }
    }

    /// `clients/map/town/situations/castle-shipyard.toml` (E24 M7 T1b1): Red's Castle Ashford with
    /// its Shipyard by water, 20 wood and 20 000 gold; `conflux-university.toml` (E24 M7 T6e1):
    /// Red's Conflux Ivybrook with the Magic University, Red's Wizard on its entrance knowing Fire
    /// Magic.
    const CASTLE_SHIPYARD: &str = include_str!("../../../map/town/situations/castle-shipyard.toml");
    const CONFLUX_UNIVERSITY: &str =
        include_str!("../../../map/town/situations/conflux-university.toml");

    #[test]
    fn play_s_town_screen_hosts_the_shipyard_and_the_university() {
        // E24 M7 T6e1 (design-m7 §7.68): the Shipyard's boat dialog over the town screen, its
        // boat stepped at the screen's ticks, Build the engine's `BuildBoat` (the ship's show,
        // then the price: `tests::town`'s `a_boat_s_price_shows_at_its_show_s_end_*`), the boat in
        // the view; on another player's turn Build disabled. The
        // University's dialog of the engine's decision for the visitor: a known skill's box, Air
        // Magic bought, OK; on another player's turn (E24 M7 T6e2, MCL-STUB-208 lifted) laid out
        // read-only from the view: Water's page with Buy disabled, OK closing it with nothing
        // sent. On the installation's archives (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        let templates = files::templates(&archives).unwrap();
        let temp = std::env::temp_dir().join(format!("h3-map-client-play-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let point = |at: (i32, i32)| Input::Event(Event::Pointer(Some(at)), None);
        let click = |town: &mut dyn Dialog, now: u64, at: (i32, i32)| {
            town.input(&point(at), now);
            for down in [true, false] {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
        };
        let key = |town: &mut dyn Dialog, now: u64, k: Key| {
            town.input(&Input::Event(Event::Key(k), None), now);
            town.input(&Input::Event(Event::KeyUp(k), None), now);
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        for (text, name) in [
            (CASTLE_SHIPYARD, "town-shipyard"),
            (CONFLUX_UNIVERSITY, "town-university"),
        ] {
            let situation = Situation::parse(text).unwrap();
            let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
            let file = MapFile(temp.join(format!("{name}.h3m")));
            fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
            let (_, raw) = crate::paint::read_map(&file.0).unwrap();
            let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
            let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
            let manifest = viewed.record().unwrap().0.header.manifest;
            let sources = Sources {
                layout: &layout,
                tables: &map_tables.map,
                texts: &catalogue,
                town: &town_tables,
                battle: &tables,
                map: &art,
                rules: &rules,
                picks: None,
                bugs: Bugs::Original,
                screens: &[],
            };
            let open = |viewed: &dyn window::Session| {
                let view = viewed.view().unwrap();
                let facts = Facts::of(&view, TownOpened::Listed(0), &sources, 0).unwrap();
                let mut kit = Kit::new(
                    town_tables.clone(),
                    (&layout, &map_tables.map, &catalogue),
                    &archives,
                )
                .unwrap();
                let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
                (Chain::new(facts), kit, halls)
            };
            let fixed = |halls, waiting| Fixed {
                layout: &layout,
                tables: &map_tables.map,
                texts: &catalogue,
                town: &town_tables,
                battle: &tables,
                map: &art,
                manifest: &manifest,
                picks: None,
                bugs: Bugs::Original,
                colour: 0,
                halls,
                waiting,
                keys: &keys,
                videos: &[],
                build: None,
            };
            let at = (0, [233, 470]);
            let before = viewed.view().unwrap();
            let (chain, kit, halls) = open(&viewed);
            let s: &mut dyn window::Session = &mut viewed;
            let given = (s, fixed(&halls, false));
            let mut town =
                Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
            town.tick(400);
            if name == "town-shipyard" {
                // The dialog over the screen, its boat stepped at the next tick; Build.
                click(&mut town, 500, (552, 210));
                assert!(told(&town.report(), "the Shipyard's dialog opened"));
                town.draw(&mut pixels).unwrap();
                assert!(!town.changed());
                town.tick(700);
                assert!(town.changed());
                click(&mut town, 800, (309, 433));
                let lines = town.report();
                assert!(
                    told(&lines, "BuildBoat") && told(&lines, "taken"),
                    "{lines:?}"
                );
                town.draw(&mut pixels).unwrap();
                town.tick(3_000);
                town.draw(&mut pixels).unwrap();
                drop(town);
                let after = viewed.view().unwrap();
                assert_eq!(before.treasury[6] - after.treasury[6], 1_000);
                assert_eq!(before.treasury[0] - after.treasury[0], 10);
                assert_eq!(
                    after.adventure.boats.len(),
                    before.adventure.boats.len() + 1
                );
            } else {
                // The University for the visitor: Fire Magic known (its box), Air bought, OK.
                click(&mut town, 500, (195, 224));
                let lines = town.report();
                assert!(
                    told(&lines, "University {") && told(&lines, "taken"),
                    "{lines:?}"
                );
                assert!(told(&lines, "the University's dialog opened"), "{lines:?}");
                town.draw(&mut pixels).unwrap();
                click(&mut town, 600, (211, 462));
                assert!(town.boxed());
                key(&mut town, 700, Key::Return);
                click(&mut town, 800, (315, 462));
                click(&mut town, 900, (315, 522));
                town.draw(&mut pixels).unwrap();
                click(&mut town, 1_000, (367, 534));
                let lines = town.report();
                assert!(told(&lines, "Buy { slot: 1 }"), "{lines:?}");
                assert!(told(&lines, "the University's dialog closed"), "{lines:?}");
                assert!(!town.sounds().is_empty());
                town.draw(&mut pixels).unwrap();
                drop(town);
                let after = viewed.view().unwrap();
                assert_eq!(before.treasury[6] - after.treasury[6], 2_000);
            }
            // On another player's turn (Blue's): the Shipyard's dialog with Build disabled, in a
            // game of its own (T6E-9: the ship built above stands over the dock and takes the
            // click); the University read-only.
            let mut fresh = HotSeat::start(&game, &rules).unwrap();
            let mut fresh_kept = Kept::default();
            let mut viewed = if name == "town-shipyard" {
                red_view(&mut fresh, (&file.0, &rules), &mut fresh_kept)
            } else {
                viewed
            };
            assert_eq!(viewed.end_turn(0).unwrap(), Ended::Left);
            let (chain, kit, halls) = open(&viewed);
            let s: &mut dyn window::Session = &mut viewed;
            let given = (s, fixed(&halls, true));
            let mut town =
                Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
            town.tick(400);
            if name == "town-shipyard" {
                click(&mut town, 500, (552, 210));
                let lines = town.report();
                assert!(told(&lines, "the Shipyard's dialog opened"), "{lines:?}");
                town.draw(&mut pixels).unwrap();
                town.sounds();
                click(&mut town, 600, (309, 433));
                assert!(town.sounds().is_empty(), "Build disabled: no press");
                key(&mut town, 700, Key::Escape);
                let lines = town.report();
                assert!(!told(&lines, "BuildBoat"), "{lines:?}");
                assert!(town.screen().window().is_none());
            } else {
                click(&mut town, 500, (195, 224));
                let lines = town.report();
                assert!(
                    told(&lines, "the University's dialog opened on another's turn"),
                    "{lines:?}"
                );
                assert!(!told(&lines, "University {"), "no command: {lines:?}");
                town.draw(&mut pixels).unwrap();
                // Water's page (Open for the Wizard), Buy disabled: nothing; Cancel, OK.
                click(&mut town, 600, (418, 462));
                click(&mut town, 700, (315, 522));
                click(&mut town, 800, (419, 522));
                click(&mut town, 900, (367, 534));
                let lines = town.report();
                assert!(!told(&lines, "Buy {"), "{lines:?}");
                assert!(told(&lines, "on another's turn: closed"), "{lines:?}");
                assert!(told(&lines, "the University's dialog closed"), "{lines:?}");
            }
            town.draw(&mut pixels).unwrap();
        }
    }

    /// `castle-tavern` (E24 M7 T6e2: Red's Castle Ashford with the Tavern, no hero in it, 20 000
    /// gold).
    const CASTLE_TAVERN: &str = include_str!("../../../map/town/situations/castle-tavern.toml");

    #[test]
    fn play_s_town_screen_hosts_the_tavern() {
        // E24 M7 T6e2 (design-m7 §7.71): the town's Tavern's dialog over the town screen with the
        // engine's rumour and offers, an offer's held hero screen (the cursor hidden), the
        // Thieves' Guild over it and its Exit, Recruit the town's `Hire` (2 500 gold, the hired
        // hero the town's visitor, the hire's dissolve); on another player's turn no rumour and
        // Recruit disabled, Cancel closing it with nothing sent. On the installation's archives
        // (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        let templates = files::templates(&archives).unwrap();
        let temp =
            std::env::temp_dir().join(format!("h3-map-client-tavern-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let point = |at: (i32, i32)| Input::Event(Event::Pointer(Some(at)), None);
        let click = |town: &mut dyn Dialog, now: u64, at: (i32, i32)| {
            town.input(&point(at), now);
            for down in [true, false] {
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        let situation = Situation::parse(CASTLE_TAVERN).unwrap();
        let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
        let file = MapFile(temp.join("town-tavern.h3m"));
        fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
        let (_, raw) = crate::paint::read_map(&file.0).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let sources = Sources {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            rules: &rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        };
        let open = |viewed: &dyn window::Session| {
            let view = viewed.view().unwrap();
            let facts = Facts::of(&view, TownOpened::Listed(0), &sources, 0).unwrap();
            let mut kit = Kit::new(
                town_tables.clone(),
                (&layout, &map_tables.map, &catalogue),
                &archives,
            )
            .unwrap();
            let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
            (Chain::new(facts), kit, halls)
        };
        let videos = crate::tavern::archives_of(&install);
        let fixed = |halls, waiting| Fixed {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            manifest: &manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls,
            waiting,
            keys: &keys,
            videos: &videos,
            build: None,
        };
        let at = (0, [233, 470]);
        let before = viewed.view().unwrap();
        let (chain, kit, halls) = open(&viewed);
        let s: &mut dyn window::Session = &mut viewed;
        let given = (s, fixed(&halls, false));
        let mut town = Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        // The Tavern: its dialog with the engine's rumour (asked at once of a hot seat).
        click(&mut town, 500, (28, 293));
        let lines = town.report();
        assert!(told(&lines, "the tavern dialog opened"), "{lines:?}");
        assert!(told(&lines, "Recruit enabled"), "{lines:?}");
        town.draw(&mut pixels).unwrap();
        assert!(town.due().is_some(), "the clip's next frame");
        town.tick(700);
        // The first offer's hero screen held: the cursor hidden until the release.
        town.input(&point((303, 379)), 800);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), 800);
        assert!(town.hides_cursor());
        town.draw(&mut pixels).unwrap();
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 900);
        assert!(!town.hides_cursor());
        // The Thieves' Guild over it (Red's one Tavern), its Exit.
        click(&mut town, 1_000, (256, 491));
        town.tick(1_010);
        town.draw(&mut pixels).unwrap();
        click(&mut town, 1_100, (747, 556));
        let lines = town.report();
        assert!(told(&lines, "Thieves' Guild closed by Exit"), "{lines:?}");
        // Recruit: the town's hire, the dissolve of the lower bar, its sample.
        click(&mut town, 1_200, (522, 430));
        let lines = town.report();
        assert!(told(&lines, "Hire {") && told(&lines, "taken"), "{lines:?}");
        assert!(
            told(&lines, "the tavern dialog closed after a hire"),
            "{lines:?}"
        );
        assert!(town.sounds().iter().any(|s| s.contains("buildtwn")));
        for now in [1_250, 1_400, 1_600] {
            town.tick(now);
            town.draw(&mut pixels).unwrap();
        }
        drop(town);
        let after = viewed.view().unwrap();
        assert_eq!(before.treasury[6] - after.treasury[6], 2_500);
        assert_eq!(after.hero_list.len(), before.hero_list.len() + 1);
        // On another player's turn (Blue's), in a game of its own (T6E-9: the hired hero is the
        // town's visitor, which refuses Recruit by itself): no rumour, Recruit refused by the turn
        // alone, the Thieves' Guild's button disabled (`MCL-Q326` (a): no click, no T, no press
        // sample), Cancel closes it with nothing sent.
        let mut fresh = HotSeat::start(&game, &rules).unwrap();
        let mut fresh_kept = Kept::default();
        let mut viewed = red_view(&mut fresh, (&file.0, &rules), &mut fresh_kept);
        assert_eq!(viewed.end_turn(0).unwrap(), Ended::Left);
        assert_eq!(viewed.view().unwrap().hero_list, before.hero_list);
        let (chain, kit, halls) = open(&viewed);
        let s: &mut dyn window::Session = &mut viewed;
        let given = (s, fixed(&halls, true));
        let mut town = Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, (28, 293));
        let lines = town.report();
        assert!(told(&lines, "rumour None"), "{lines:?}");
        assert!(told(&lines, "Recruit refused"), "{lines:?}");
        town.draw(&mut pixels).unwrap();
        drop(town.sounds());
        click(&mut town, 600, (522, 430));
        click(&mut town, 650, (256, 491));
        town.tick(660);
        let lines = town.report();
        assert!(!told(&lines, "Hire {"), "{lines:?}");
        assert!(!told(&lines, "Thieves' Guild"), "{lines:?}");
        assert!(town.sounds().is_empty(), "disabled buttons press nothing");
        click(&mut town, 700, (544, 491));
        let lines = town.report();
        assert!(told(&lines, "the tavern dialog closed"), "{lines:?}");
        town.draw(&mut pixels).unwrap();
    }

    /// `ship-play` (E24 M7's T90 read-in: `castle-ship`'s Red's Castle Ashford with every building
    /// and a boat on its Shipyard's spot, and Red's Briarwood, a Fort and the Mage Guild's first two
    /// levels, whose visitor carries a spell book) and the original's recorded `castle-ship` still.
    const SHIP_PLAY: &str = include_str!("../../../map/town/situations/ship-play.toml");
    const CASTLE_SHIP_KEPT: &str = include_str!("../../../map/town/kept/castle-ship.toml");

    #[test]
    fn play_s_town_screen_asks_its_facts_and_sends_the_switch() {
        // E24 M7's T90 read-in (design-m7 §7.56): the opening's town screen's facts asked after
        // its `Open` (`GameQuery::TownScreen`, a hot seat's at once): the ship standing as the
        // original's recorded `castle-ship` (its kept standing set, every piece), none without the
        // answer; a switch sends `TownCommand::Switch` (MCL-Q304: Briarwood's visitor learns its
        // guild's spells) and asks the new town's facts; on another player's turn no `Switch`. On
        // the installation's archives (skipped without them).
        use crate::dialogs::{Dialog, Input};
        use crate::town_play::{Chain, Facts, Fixed, Halls, Hosted, Sources, opened_town};
        use crate::town_screen::Kit;
        use h3_map_view::reach::TownOpened;
        use h3_protocol::wire::game::TownCommand;
        use h3_sdl::{Event, Key};
        use window::Session as _;
        let install = files::default_install();
        if !install.join("Data").exists() {
            return;
        }
        let dir = files::default_map();
        let layout = files::load_layout(&dir).unwrap();
        let map_tables = files::load_tables(&dir).unwrap();
        let tables =
            h3_battle_client::assets::load(&dir.join("../assets"), h3_battle_client::assets::ALL)
                .unwrap();
        let lods = files::read_archives(&install).unwrap();
        let archives = files::parse_archives(&lods).unwrap();
        let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
        let keys = h3_map_view::keys::Keys::original();
        let town_tables = (
            crate::town::load_table(&dir).unwrap(),
            crate::town::load_town_layout(&dir).unwrap(),
        );
        let rules = h3_battle_client::maps::rules().unwrap();
        let situation = Situation::parse(SHIP_PLAY).unwrap();
        let templates = files::templates(&archives).unwrap();
        let bytes = crate::situation::map_bytes(&situation, &install, &templates).unwrap();
        let temp = std::env::temp_dir().join(format!("h3-map-client-play-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let file = MapFile(temp.join("town-ship.h3m"));
        fs::write(&file.0, h3_map::writer::gzip(&bytes)).unwrap();
        let (_, raw) = crate::paint::read_map(&file.0).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&raw).unwrap();
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let bare = Sources {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            rules: &rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        };
        // Ashford's `Open` (the list's second: by the tiles, MCL-Q38), then its screen's facts: the
        // ship.
        let opened = TownOpened::Listed(1);
        let ashford = opened_town(&viewed.view().unwrap(), opened, &bare).unwrap();
        assert_eq!(
            viewed.town(0, TownCommand::Open { town: ashford }).unwrap(),
            None
        );
        let answer = viewed.town_screen(ashford).unwrap().unwrap().unwrap();
        assert!(answer.ship);
        let screens = [(ashford, answer)];
        let sources = Sources {
            screens: &screens,
            ..bare
        };
        let view = viewed.view().unwrap();
        let facts = Facts::of(&view, opened, &sources, 0).unwrap();
        let recorded: toml::Value = toml::from_str(CASTLE_SHIP_KEPT).unwrap();
        let recorded: Vec<u8> = (recorded["standing"].as_array().unwrap().iter())
            .map(|n| u8::try_from(n.as_integer().unwrap()).unwrap())
            .collect();
        assert_eq!(facts.towns[1].standing, recorded);
        let without = Facts::of(&view, opened, &bare, 0).unwrap();
        assert!(!without.towns[1].standing.contains(&20));
        let listed = facts.list[0].clone();
        let briarwood = listed.town;
        let spells_of = |viewed: &dyn window::Session| {
            let view = viewed.view().unwrap();
            let [_, visitor] = h3_map_view::town::played::heroes(&view, &listed, &[]);
            (view.heroes.iter())
                .find(|h| Some(h.id) == visitor)
                .and_then(|h| h.details.as_ref())
                .map(|d| d.spells.len())
                .unwrap()
        };
        let before = spells_of(&viewed);
        let open = |facts: Facts| {
            let mut kit = Kit::new(
                town_tables.clone(),
                (&layout, &map_tables.map, &catalogue),
                &archives,
            )
            .unwrap();
            let halls = Halls::of(&facts, &rules, &mut kit).unwrap();
            (Chain::new(facts), kit, halls)
        };
        let fixed = |halls, waiting| Fixed {
            layout: &layout,
            tables: &map_tables.map,
            texts: &catalogue,
            town: &town_tables,
            battle: &tables,
            map: &art,
            manifest: &manifest,
            picks: None,
            bugs: Bugs::Original,
            colour: 0,
            halls,
            waiting,
            keys: &keys,
            videos: &[],
            build: None,
        };
        let key = |town: &mut dyn Dialog, now: u64, k: Key| {
            town.input(&Input::Event(Event::Key(k), None), now);
            town.input(&Input::Event(Event::KeyUp(k), None), now);
        };
        let told = |lines: &[String], text: &str| lines.iter().any(|l| l.contains(text));
        let at = (0, [233, 470]);
        // Up: Briarwood's `Switch` taken, its screen's facts asked (no ship: no Shipyard).
        let (chain, kit, halls) = open(facts);
        let s: &mut dyn window::Session = &mut viewed;
        let mut town = Hosted::open(
            &chain,
            kit,
            (s, fixed(&halls, false)),
            at,
            (true, Bugs::Original),
            &[],
        )
        .unwrap();
        town.tick(400);
        let lines = town.report();
        assert!(!told(&lines, "'s screen:"), "{lines:?}");
        key(&mut town, 500, Key::Up);
        town.tick(1_000);
        let lines = town.report();
        let switch = format!("Switch {{ town: {briarwood} }} taken");
        assert!(told(&lines, &switch), "{lines:?}");
        let screen = format!("town {briarwood}'s screen: ship false");
        assert!(told(&lines, &screen), "{lines:?}");
        drop(town);
        assert!(spells_of(&viewed) > before);
        // On another player's turn: the switch's facts asked, no `Switch` sent.
        let again = Facts::of(&viewed.view().unwrap(), opened, &sources, 0).unwrap();
        let (chain, kit, halls) = open(again);
        let s: &mut dyn window::Session = &mut viewed;
        let mut town = Hosted::open(
            &chain,
            kit,
            (s, fixed(&halls, true)),
            at,
            (true, Bugs::Original),
            &[],
        )
        .unwrap();
        key(&mut town, 500, Key::Up);
        let lines = town.report();
        assert!(told(&lines, "switched to Briarwood"), "{lines:?}");
        assert!(!told(&lines, "Switch {"), "{lines:?}");
    }

    #[test]
    fn a_monster_s_own_tile_is_reached_from_beside_it_alone() {
        // The engine's reach ends on the tiles a monster guards (the original's search goes on from
        // a guarded tile onto its guard, 0x4B2401): the way to the monster from farther away is
        // `GameQuery::Route`'s (E24 M8, `play/tests/ways.rs`); the hero beside it reaches it, the
        // tiles around it from afar.
        use crate::hot_seat::tests::{hero, walk};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("monster-tile", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let south = |rows: u16| WirePos {
            y: at.y + rows,
            ..at
        };
        let monster = WirePos { y: at.y - 1, ..at };
        let moves = |hot: &mut HotSeat<'_>| {
            let asked = hot.ask(red, GameQuery::Moves { hero: ours }).unwrap();
            let Some(Some(GameAnswer::Moves { moves, .. })) = asked else {
                panic!("not answered at once");
            };
            moves.unwrap()
        };
        assert_eq!(moves(&mut hot).path(monster), Some(vec![monster]));
        assert_eq!(
            hot.play(red, walk(ours, vec![south(1), south(2)])).unwrap(),
            None
        );
        let moves = moves(&mut hot);
        assert_eq!(moves.path(monster), None);
        assert_eq!(moves.path(at), Some(vec![south(1), at]));
        assert!(moves.guarded_tiles().contains(&at));
    }

    #[test]
    fn the_in_process_host_answers_a_query_at_once() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("asked", TWO);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let hero = hot.seat(red).unwrap().view.as_ref().unwrap().hero_list[0];
        let asked = hot.ask(red, GameQuery::Moves { hero }).unwrap();
        assert!(matches!(
            asked,
            Some(Some(GameAnswer::Moves { moves: Some(_), .. }))
        ));
        assert!(!hot.online());
        assert!(hot.restart_of(None).is_none() && hot.save_of(None).is_err());
    }

    #[test]
    fn a_turn_run_out_with_one_human_is_followed_by_its_next_day_in_place() {
        // E24 M5 T8 (F1, R1-1): one human (Red) and a computer, one-minute turns. The session ends
        // Red's day 1 at its time and the computer's at once: Red's day 2 runs, which the view
        // (still day 1's) sees as its turn passed; a walk then is refused by the host, and the
        // expiry box's End Turn ends no second day. Since E24 M6 T8 it is day 2 in place, told in
        // the view's record (the next view stood on day 1's map with day 2's start untold), and
        // the box took nothing of day 2's minute: it runs from the day's start on the screen.
        use crate::hot_seat::tests::hero;
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("lone-clock", TWO);
        let game = begin(&file.0, Some(&[0][..]), (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let day = |hot: &HotSeat<'_>| hot.seat(red).unwrap().view.as_ref().unwrap().day;
        let mut kept = Kept::default();
        let mut view = viewed(&mut hot, (&game, &rules), red, Some(60_000), &mut kept);
        assert!(view.tick(1_000).unwrap());
        assert!(view.tick(60_990).unwrap());
        assert!(!view.tick(61_000).unwrap());
        assert_eq!((view.hot.turn(), day(view.hot)), (Some(red), 2));
        // What a window closed by it tells the map: day 1 as it ended (E24 M6 T8, F3's leftover:
        // the resource bar showed day 2's income under the expiry's box).
        let told = |view: &Viewed<'_, _>| view.closing_view().unwrap().day;
        assert_eq!((told(&view), view.view().unwrap().day), (1, 2));
        let east = WirePos { x: at.x + 1, ..at };
        let refused = view.walk(62_000, ours, vec![east]).unwrap();
        assert_eq!(refused.as_deref(), Some("the turn's time ran out"));
        assert_eq!(view.end_turn(76_000).unwrap(), Ended::Again);
        assert_eq!((view.hot.turn(), day(view.hot)), (Some(red), 2));
        // Day 2's start in the view's record; a view left now is left where it stands.
        let (record, live) = view.record().unwrap();
        let bytes = fs::read(&file.0).unwrap();
        let loaded = engine::live_on_file(record, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
        let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
        assert_eq!(played.turns.len(), 1);
        view.leave();
        assert_eq!(view.left.take().unwrap().view.day, 2);
        assert_eq!(told(&view), 2);
        // Its minute from its start on the screen; day 3 in place by its own End Turn, held to
        // its start too.
        view.started(76_000);
        assert_eq!(view.walk(78_000, ours, vec![east]).unwrap(), None);
        assert!(view.tick(135_990).unwrap());
        assert_eq!(view.end_turn(135_990).unwrap(), Ended::Again);
        assert_eq!(day(view.hot), 3);
        view.started(140_000);
        assert!(view.tick(199_990).unwrap());
        assert!(!view.tick(200_000).unwrap());
    }

    #[test]
    fn a_lone_human_s_cover_in_place_holds_the_session_s_clock() {
        // E24 M5 T8 (F4, R4-1; MCL-Q73, MCL-Q76): a hot seat's view down to one human (Red, its
        // computer Blue), one-minute turns: Red's End Turn at 10 s is its next day in place,
        // covered; the session's clock held from it to the timer's start after the cover (10 s
        // on), so the day runs out a minute after that start, not after the End Turn. The
        // warning's sound's length read once a play, kept for the next view (R4-7).
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("lone-cover", TWO);
        let game = begin(&file.0, Some(&[0][..]), (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let day = |hot: &HotSeat<'_>| hot.seat(red).unwrap().view.as_ref().unwrap().day;
        let mut kept = Kept::default();
        let mut view = viewed(&mut hot, (&game, &rules), red, Some(60_000), &mut kept);
        // A game begun: its uncovered first view sounds the first day (E24 M5 T9b); covered
        // (its start's own), not.
        assert!(view.first_day());
        view.seated = Some(Seated::default());
        assert!(!view.first_day());
        assert!(view.tick(1_000).unwrap());
        assert_eq!(view.end_turn(10_000).unwrap(), Ended::Again);
        assert_eq!(day(view.hot), 2);
        view.started(20_000);
        assert!(view.tick(79_000).unwrap());
        assert!(!view.tick(80_000).unwrap());
        assert_eq!(day(view.hot), 3);
        let mut reads = 0;
        {
            let mut read = || {
                reads += 1;
                Some(921)
            };
            assert_eq!(view.warning_sample(&mut read), Some(921));
            assert_eq!(view.warning_sample(&mut read), Some(921));
        }
        assert_eq!(reads, 1);
    }

    #[test]
    fn an_end_turn_the_game_rejects_is_a_refusal_and_the_view_goes_on() {
        // E24 M5 T8 (F3, R3-1): a guarded pile's question held open after Red's step: Red's End
        // Turn is the game's refusal (its decision open), a line in play's report, not an error;
        // the question declined (a notice's default), the End Turn is Red's next day in place.
        use h3_map_view::reach::Pick;

        use crate::hot_seat::tests::hero;
        use crate::window::Session as _;
        let rules = h3_battle_client::maps::rules().unwrap();
        // Objects.txt's line (the identifiers and numbers alone): a pile of gold.
        let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
        let text = "size = 36\nterrain = \"grass\"\n\
            heroes = [{ at = [5, 5], class = 2, map_army = [[3, 50]] }, \
            { at = [30, 5], class = 5 }, { at = [32, 32], owner = 1 }]\n\
            view = [0, 0, 0]\n\
            objects = [{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
            guards = { army = [[0, 10]], text = \"Guards. Fight?\" } }]\n";
        let file = MapFile::with("guarded-end", text, &[gold]);
        let game = begin(&file.0, Some(&[0][..]), (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let mut view = viewed(&mut hot, (&game, &rules), red, None, &mut kept);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(view.walk(1_000, ours, vec![north]).unwrap(), None);
        let decision = view.decision().unwrap();
        let Ended::Refused(why) = view.end_turn(2_000).unwrap() else {
            panic!("End Turn with a decision open");
        };
        assert!(why.contains("DecisionOpen"), "{why}");
        assert_eq!(view.decision(), Some(decision.clone()));
        let decline = window::wire_answer(&decision, Pick::Yes, true).unwrap();
        assert_eq!(view.answer(3_000, decline).unwrap(), None);
        assert_eq!(view.decision(), None);
        assert_eq!(view.end_turn(4_000).unwrap(), Ended::Again);
    }

    #[test]
    fn a_defender_s_level_up_is_asked_in_the_attacker_s_view_and_answered_by_its_seat() {
        // E24 M5 T9b (design §5.42, `MCL-STUB-19` lifted): Red's hero attacks Blue's, both
        // humans'; Blue's wins and levels up in Red's turn. The battle's return leaves it open:
        // Red's turn runs on in its view, which asks Blue's level-up (its box from Blue's
        // decision, in Blue's colour); Red's own commands are refused meanwhile, and the answer is
        // played as Blue's. Then Red's turn goes on.
        use crate::hot_seat::tests::{fight, hero, strike};
        use crate::window::Session as _;
        use h3_protocol::wire::game::SkillOffer;
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-view", AMBUSH);
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let mut view = viewed(&mut hot, (&game, &rules), red, None, &mut kept);
        assert_eq!(view.held_level(), None);
        assert!(view.tick(1_000).unwrap());
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(view.walk(2_000, ours, vec![east]).unwrap(), None);
        let mut seat = view.shown_battle(3_000).unwrap();
        let serve = |s: &mut GameSeat| {
            let refused = view.serve(s).unwrap();
            assert!(refused.is_empty(), "{refused:?}");
            Vec::new()
        };
        fight(&mut seat, serve, strike);
        assert!(view.returned(4_000).unwrap());
        assert_eq!(view.hot.held(), Some(blue));
        assert!(view.tick(4_100).unwrap());
        // Its box's facts: Blue's decision, Blue's colour; none of Red's.
        let Some(Decision::LevelUp { level_up }) = view.hot.decision(blue) else {
            panic!("Blue's level-up: {:?}", view.hot.decision(blue));
        };
        let (leveled, colour) = view.held_level().unwrap();
        assert_eq!(
            (leveled.up.level, leveled.chosen, colour),
            (level_up.level, None, 1)
        );
        assert_eq!(leveled.up.offers.len(), 2);
        assert_eq!(view.decision(), None);
        // Red's own commands refused while it holds (the view's box is modal).
        let held = "colour 1's level-up holds the game";
        assert_eq!(view.end_turn(4_200).unwrap(), Ended::Refused(held.into()));
        assert_eq!(
            view.walk(4_300, ours, vec![at]).unwrap(),
            Some(held.to_owned())
        );
        // The answer Blue's: accepted in Blue's record, not in Red's.
        let accepted = |view: &Viewed<'_, Local<'_>>, p| {
            let text = view.hot.record(p).unwrap();
            text.matches("GameAccepted").count()
        };
        let (reds, blues) = (accepted(&view, red), accepted(&view, blue));
        let offer = SkillOffer::First;
        let mut answers = 0;
        while view.held_level().is_some() {
            let answer = Answer::LevelUp { offer };
            assert_eq!(view.answer(5_000, answer).unwrap(), None);
            answers += 1;
        }
        assert!(answers > 0);
        assert_eq!(accepted(&view, red), reds);
        assert_eq!(accepted(&view, blue), blues + answers);
        let text = view.hot.record(blue).unwrap();
        let echo = text.lines().rfind(|l| l.contains("GameAccepted"));
        assert!(echo.is_some_and(|l| l.contains("LevelUp")), "{echo:?}");
        // Red's turn goes on: End Turn passes it to Blue.
        assert_eq!((view.hot.held(), view.hot.turn()), (None, Some(red)));
        assert_eq!(view.end_turn(6_000).unwrap(), Ended::Left);
    }

    /// The committed towns map (`fixtures/maps/e09-towns-36.h3m`): Red's main Castle generates its
    /// starting hero and Red has a random hero; Blue's main Stronghold.
    fn towns() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e09-towns-36.h3m")
    }

    #[test]
    fn a_restart_keeps_the_towns_and_heroes_drawn() {
        // E27 M5 T1a (CLT-Q97 (a), CLT-Q178 (a), design §4.6): Blue's choice made Random between
        // Stronghold and Fortress, Red's first random hero drawn; the restart's setup fixes Blue's
        // faction and Red's hero as the game drew them, nothing else, and a game begun from it
        // with another seed draws them so, where the first setup's draws move with the seed.
        use h3_game::{FactionSet, PlayerStart};
        let rules = h3_battle_client::maps::rules().unwrap();
        let mut game = begin(&towns(), None, (5, hot_seat::UNLIMITED), &rules).unwrap();
        let blue = &mut game.setup.players[1].start;
        let (stronghold, fortress) = (FactionId::from_raw(6), FactionId::from_raw(7));
        blue.factions = FactionSet::EMPTY.with(stronghold).with(fortress);
        blue.choice = Some(FactionChoice::Random);
        game.setup.validate(&rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let drawn = hot.drawn(&game);
        assert_eq!(drawn.iter().map(|d| d.colour).collect::<Vec<_>>(), [0, 1]);
        let (red_hero, blue_town) = (drawn[0].hero.unwrap(), drawn[1].town.unwrap());
        assert_eq!(
            (drawn[0].town, drawn[1].hero),
            (Some(FactionId::from_raw(0)), None)
        );
        assert!([stronghold, fortress].contains(&blue_town));
        let again = hot.restarted(&game);
        assert_eq!(
            again.players[1].start.choice,
            Some(FactionChoice::Fixed(blue_town))
        );
        assert_eq!(again.players[0].start.pick, Some(red_hero));
        // Nothing else moved: Red's fixed Castle, Blue's draw of no hero, the map's random towns.
        let mut same = again.clone();
        same.players[1].start.choice = Some(FactionChoice::Random);
        same.players[0].start.pick = None;
        assert_eq!(same, game.setup);
        assert_eq!(
            (again.players[1].start.pick, again.players[0].start.choice),
            (None, Some(FactionChoice::Fixed(FactionId::from_raw(0))))
        );
        again.validate(&rules).unwrap();
        // Begun again with other seeds: the same town and hero; the first setup's draws move.
        let (mut moved_town, mut moved_hero) = (false, false);
        for seed in 6..40 {
            let restarted = Game {
                setup: again.clone(),
                seed,
                ..game.clone()
            };
            let anew = HotSeat::start(&restarted, &rules)
                .unwrap()
                .drawn(&restarted);
            assert_eq!(
                (anew[0].hero, anew[1].town),
                (Some(red_hero), Some(blue_town))
            );
            let first = Game {
                seed,
                ..game.clone()
            };
            let anew = HotSeat::start(&first, &rules).unwrap().drawn(&first);
            moved_hero |= anew[0].hero != Some(red_hero);
            moved_town |= anew[1].town != Some(blue_town);
            if moved_hero && moved_town {
                break;
            }
        }
        assert!(moved_hero && moved_town);
        // A drawn hero the offer does not hold (another faction's), or one an earlier player
        // picked, is not fixed: the draw stays.
        let mut other = drawn.clone();
        other[0].hero = Some(HeroTypeId::from_raw(96));
        assert_eq!(
            restarted(&game.setup, &other, &rules).players[0].start.pick,
            None
        );
        // Red's pick made already, Blue a Castle player whose main town generates its hero (its
        // offer Red's): Red's hero not fixed for Blue too.
        let mut picked = game.setup.clone();
        picked.players[0].start.pick = Some(red_hero);
        let main = picked.players[1]
            .start
            .main_town
            .map(|m| h3_game::MainTown {
                generates_hero: true,
                ..m
            });
        picked.players[1].start = PlayerStart {
            choice: Some(FactionChoice::Fixed(FactionId::from_raw(0))),
            main_town: main,
            ..picked.players[1].start
        };
        assert!(picked.offer(&rules, PlayerId::new(1)).contains(&red_hero));
        let mut both = drawn.clone();
        both[1].hero = Some(red_hero);
        let fixed = restarted(&picked, &both, &rules);
        let picks = |s: &GameSetup| (s.players[0].start.pick, s.players[1].start.pick);
        assert_eq!(picks(&fixed), (Some(red_hero), None));
        // Without Red's pick the same hero is Blue's to keep.
        picked.players[0].start.pick = None;
        both[0].hero = None;
        assert_eq!(
            picks(&restarted(&picked, &both, &rules)),
            (None, Some(red_hero))
        );
    }

    #[test]
    fn the_command_refuses_what_it_does_not_know() {
        for (list, why) in [
            (&[][..], "needs a map file"),
            (&["m", "--humans", "8"][..], "bad colour `8`"),
            (&["m", "--humans", "red"][..], "bad colour `red`"),
            (&["m", "--seed"][..], "needs a value"),
            (&["m", "--seed", "x"][..], "bad number `x`"),
            (&["m", "--bugs", "some"][..], "fixed or original"),
            (&["m", "--duration", "11"][..], "bad duration `11`"),
            (&["m", "--turns", "2", "--check", "1"][..], "runs no window"),
            (
                &["m", "--script", "s", "--check", "1"][..],
                "--script runs no window",
            ),
            (&["m", "--script", "s", "--turns", "1"][..], "no --turns"),
            (&["m", "--fast"][..], "unknown option `--fast`"),
            (&["m", "n"][..], "unexpected `n`"),
        ] {
            let e = Options::parse(&args(list)).unwrap_err();
            assert!(e.contains(why), "{list:?}: {e}");
        }
    }
}
