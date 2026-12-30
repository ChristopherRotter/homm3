//! The engine's reach in play (E24 M5 T4a, *provisional*; `docs/epics/E24-design.md` §5.26): the
//! facts a live view asks of the hot seat's host while the viewer walks, in place of a record's or
//! a recording's.
//!
//! - **A stand** ([`Stand`]): the selected hero standing between two of the engine's commands, by
//!   its place among the map's heroes and the walks and turns the loop took so far (since T4b the
//!   answers, since T8 the battles given, since E24 M6 T8 the hosted windows closed, a cast's book
//!   among them). The engine's answer for it holds until the next of them, so the loop asks it
//!   once per stand.
//! - **The reach** ([`Reach`]): the selected hero's moves today (`GameQuery::Moves`, the engine's
//!   `h3_adventure::Reach`): each tile it reaches with the path there as a click shows it (every
//!   arrow green: a step the points pay today, `timeline::arrows`) and what the path costs (the
//!   cursor's, `Hover::cursor`). Only today's: a tile beyond it has its way. Since E24 M5
//!   T11d (protocol v109, MCL-Q37 (a) for them) the tiles it reaches that a monster guards
//!   (`Moves::guarded`): the cursor's attack there, as the original's guard bit gives it. Since
//!   E24 L5 (v171) the towns and garrisons an army defends (`Moves::defended`): the attack too.
//! - **The way** ([`Way`], E24 M8, design-m8 §8.62): the selected hero's path to one tile past
//!   today's reach, its later days' arrows red, with the days the cursor shows
//!   (`GameQuery::Route`).
//! - **The host's facts** ([`Hosted`]): the reaches given so far and the walks the engine refused
//!   (a direction key's step into an obstacle: nothing happens, as the original's
//!   `hero_step_allowed` refuses it), so that a loop run again from before them plays them alike.
//!   A refusal holds for its stand: the same walk asked again there (a held key's repeats against
//!   a wall) is refused at once, not asked again.
//! - **A walk asked** ([`WalkAsked`]): a path's walk or a key's step whose facts the loop lacks:
//!   the host plays its `MoveHero` and gives its facts (`Loop::add_walks`) or its refusal
//!   (`Loop::refuse_walk`).
//!
//! Since E24 M5 T4b (*provisional*; design §5.27) the boxes the player answers:
//!
//! - **An answer asked** ([`AnswerAsked`]): a visit's question whose answers are the host's
//!   (`timeline::Question::hosted`: the engine's decision open) closed by one of its buttons
//!   ([`Pick`]); the host plays the session's `Answer` and gives what it shows (`Loop::add_answer`),
//!   kept by the visit's find, the question's place among its visit's and the button.
//! - **A revisit asked** ([`RevisitAsked`]): Space with the selected hero on an object's
//!   entrance; the host plays the engine's `Revisit` and gives the find its visit tells
//!   (`Loop::add_revisit`), kept by the stand (which counts the revisits taken).
//! - **A level-up asked** ([`LevelAsked`]): a level-up's dialog whose offer is the host's
//!   (`timeline::LevelBox::hosted`) closed by its OK with an offer chosen; the host plays it and
//!   gives the levels the engine opens after it (`Loop::add_level`), kept by the hero and the level.
//!
//! Since E24 M5 T4c (*provisional*; design §5.28) the screens' notices a live view shows where a
//! screen of M6 or M7 has no decision ([`Hosted::notices`], `crate::notice`): laid out by the
//! window for the view, not the host's answers.
//!
//! Since E24 M5 T6a (*provisional*; design §5.33) the viewer's battles:
//!
//! - **A battle asked** ([`BattleAsked`]): a battle of the viewer's walk or answer the map hands
//!   over where the record player would (a walk's end as a plain cut, a switch where it shows the
//!   battle whole) whose result the host has not given: the host hosts the battle in the window
//!   (the battle client on the session's seat) and gives its result as the record laid out again
//!   tells it ([`Fought`], `Loop::add_battle`), kept by the battle's number; a switch's battle is
//!   then closed in the same millisecond (`timeline::Action::BattleClosed`), as the record player
//!   closes a record's. Since E24 M5 T8 (F5, R5-2) with the walked hero's army as the engine
//!   projects it, which a plain cut's return shows ([`Hosted::armies`]).
//!
//! Since E24 M7 T3b2a (*provisional*; design-m7 §7.23) a town screen's close tells what its moves
//! changed on the map ([`TownAfter`], [`Closing::after`]): the heroes gone into a garrison and
//! come out of one, the kingdom's heroes and towns as the engine's view has them after.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::game::{Moves, Pos as WirePos, ThievesGuild};
use h3_ui::message::MessageBox;

use crate::finds::HeroShown;
use crate::hover::Learnt;
use crate::live::{Arrow, Drawn, HeroStatus, KingdomHero, LiveBoat, Stack, TownListed};
use crate::notice::Notice;
use crate::timeline::{self, Answer, Halt, LevelBox, Move, SeenHero};

/// The selected hero standing between two of the engine's commands (E24 M5 T4a): its place among
/// the map's heroes (`Start::heroes`), the engine's walks and the turns' starts the loop took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stand {
    /// The hero's place among the map's heroes.
    pub hero: usize,
    /// The engine's walks taken so far.
    pub walks: usize,
    /// The turns' starts taken so far.
    pub turns: usize,
    /// The host's answers taken so far (E24 M5 T4b: a reach asked under a decision the engine
    /// held open is none, and an answer may change it); since E24 M6 T8 (R4-1, design-m6 §6.51)
    /// each hosted window's close one of them: a spell cast from the book, a worn artifact, an
    /// army's move, a Castle Gate's jump from the town screen (E24 M7 T6e4) change the reach.
    pub answers: usize,
    /// The battles handed over whose results the host gave (E24 M5 T8, R2-1: a reach asked at a
    /// walk's plain cut, the engine holding its battle open, is none, and the battle changes it).
    pub battles: usize,
}

/// The selected hero's reach today, as the engine answers it (E24 M5 T4a).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reach {
    /// The path to each tile it reaches, its arrows in order from the hero's tile.
    pub paths: Vec<Vec<Arrow>>,
    /// The points each path costs, by the tile's column and row on the hero's level.
    pub costs: BTreeMap<(i32, i32), u32>,
    /// The tiles it reaches that a monster guards, by column and row on the hero's level (E24 M5
    /// T11d, `Moves::guarded` since protocol v109; MCL-Q37 (a) for them): the cursor's attack
    /// there (`Hover::cursor_in`).
    pub guarded: BTreeSet<(i32, i32)>,
    /// The entrances on the hero's level of the towns and garrisons an army defends against it
    /// (E24 L5, `Moves::defended` since protocol v171; MCL-Q37 (a), the rest), reached today or
    /// not: the cursor's attack there too.
    pub defended: BTreeSet<(i32, i32)>,
    /// Whether the original cuts its hero's walks to the steps the points pay (E24 M8, MCL-Q189
    /// (a); 0x407D9E: a flyer's, a water walker's; [`crate::engine::cut`]), so that none past them
    /// is tried.
    pub cut: bool,
}

impl Reach {
    /// The reach of `moves` (the engine's answer), each path's arrows by the walk's table
    /// `table` (`path_arrow_frames`, `timeline::arrows`); none for a tree that does not read (a
    /// malformed answer, a tile off the map's 256 columns or rows).
    #[must_use]
    pub fn of(moves: &Moves, table: &[u8]) -> Option<Self> {
        // The tree's tiles read once (E24 M5 T8, R2-9: `Moves::path` reads them all again for
        // each tile reached); each path a node's chain of parents back to node 0 (a step packs
        // `8 * parent + d`, its parent an earlier node: `Moves::nodes` reads no other tree).
        let nodes = moves.nodes()?;
        let origin = tile(moves.origin)?;
        let mut reach = Self::default();
        let reached = moves.left.iter().enumerate().filter(|&(_, &left)| left > 0);
        for (k, &left) in reached {
            let mut path = Vec::new();
            let mut node = k + 1;
            while node > 0 {
                path.push(tile(nodes[node])?);
                node = usize::try_from(moves.steps[node - 1] >> 3).unwrap_or(0);
            }
            path.reverse();
            reach.paths.push(timeline::arrows(table, origin, &path)?);
            let to = nodes[k + 1];
            let cost = moves.points.saturating_sub(left - 1);
            reach.costs.insert((i32::from(to.x), i32::from(to.y)), cost);
        }
        let guarded = moves.guarded_tiles().into_iter();
        reach.guarded = guarded.map(|t| (i32::from(t.x), i32::from(t.y))).collect();
        let defended = (moves.defended.iter()).filter(|t| t.level == moves.origin.level);
        reach.defended = defended.map(|t| (i32::from(t.x), i32::from(t.y))).collect();
        Some(reach)
    }
}

/// What the host gave a live view so far (E24 M5 T4a): each stand's reach and the walks the engine
/// refused, by their stands and tiles; since E24 M5 T4b the questions' answers and the level-ups'
/// next levels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hosted {
    /// The view opens in the viewer's own turn: its selected hero lifted off its tile, as the
    /// turn's start chose it (`hero_select` from 0x40778C and 0x4CCAB4; E24 L11: Enter its screen
    /// at once). A recording's view, set through the minimap, has it put back.
    pub lifted: bool,
    /// The boxes of a turn's start after whose close a level-up may open (E24 L11: an Academy's a
    /// town event built, [`crate::timeline::Loop::learnt_asked`]).
    pub learning: Vec<Arc<MessageBox>>,
    /// The closes of such boxes at which the game held none open.
    pub unlearnt: Vec<u32>,
    /// The reaches given, by their stands.
    pub reaches: Vec<(Stand, Arc<Reach>)>,
    /// What the hints read of the viewer's game with the hero of each stand as it stands (E24 L1,
    /// E24-design-last.md §9.15: the visit marks and the contents), given with its reach; none given:
    /// the view's own.
    pub hints: Vec<(Stand, Arc<Learnt>)>,
    /// The host answers ways (E24 M8, design-m8 §8.62, §8.70: `GameQuery::Ways`): the paths past
    /// today's reach and the cursor's days ([`crate::timeline::Loop::ways_asked`]); not taken, today's
    /// reach alone, as before.
    pub routes: bool,
    /// The ways given, by their milliseconds.
    pub ways: Ways,
    /// The destinations of the viewer's heroes at the view's start, each by its record's index
    /// ([`crate::timeline::Loop::goals`]: the view's before, a save's).
    pub goals: Vec<(u8, Pos)>,
    /// The walks refused: each one's stand and tiles.
    pub refused: Vec<(Stand, Vec<Pos>)>,
    /// The answers given (E24 M5 T4b): what each shows, by its question ([`AnswerKey`]).
    pub answers: Vec<(AnswerKey, Answer)>,
    /// The level-ups answered (E24 M5 T4b): the levels the engine opened after each, by its hero
    /// (its place among the map's heroes) and level.
    pub levels: Vec<((usize, u8), Vec<LevelBox>)>,
    /// The hero's status after each level-up answered (E24 M6 T3a, MCL-Q65, *provisional*): its
    /// primary skills, morale and luck as the engine's facts give them after the answer, by the
    /// hero and level as [`Hosted::levels`]; the status window takes them at the visit's last
    /// level-up's close (a Leadership's morale, a Luck's luck: no client table in play).
    pub shown: Vec<((usize, u8), HeroShown)>,
    /// The viewer's treasury as the engine tells it (E24 L1, design §9.10), by the millisecond it was
    /// told from: the reply's to the question asked then. What a visit's end shows on the resource
    /// bar ([`Hosted::treasury_at`]), whatever its telling gave.
    pub treasury: Vec<(u32, [i32; 7])>,
    /// Whether the viewer's quest log lists a quest as the engine tells it (E24 L9, design-last
    /// §9.93), by the millisecond it was told from, as [`Hosted::treasury`]: the Quest Log button's
    /// state from a visit's end on ([`Hosted::log_lit_at`]).
    pub log_lit: Vec<(u32, bool)>,
    /// Space's revisits given (E24 M5 T4b), by their stands: the find each tells (its place among
    /// the loop's finds), none where the engine refused it or it tells nothing.
    pub revisits: Vec<(Stand, Option<usize>)>,
    /// The clicks on a Shipyard of the player's team given (E24 M6 T9, design-m6 §6.65), by their
    /// milliseconds: the find each tells (its place among the loop's finds), none where the host
    /// has none.
    pub shipyards: Vec<(u32, Option<usize>)>,
    /// The seed of the client's own picks (E24 M5 T4b, `crate::picks`: a pickup's sound, a
    /// computer turn's music); none: the picks in turn.
    pub picks: Option<u64>,
    /// The notices of the screens without a decision (E24 M5 T4c, design §5.28: the hero screen,
    /// the town screen, the spell book, [`Notice::SCREENS`]), each its box (style 1); one not
    /// given: nothing shown, as before.
    pub notices: Vec<(Notice, Arc<MessageBox>)>,
    /// The battles the host hosted and gave the result of (E24 M5 T6a, design §5.33), by the
    /// record's number of the `GameEvents` whose `BattleStarted` began each: none is asked again.
    pub battles: Vec<u32>,
    /// The End Turns the engine refused (E24 M5 T8, F3, R3-1: a decision of the viewer's open), by
    /// the millisecond of their turn's change: none is asked again, the view goes on.
    pub ends: Vec<u32>,
    /// The walked hero's army as the engine projects it after each battle the host gave (E24 M5
    /// T8, F5, R5-2), by the battle's number: a plain cut's return shows it (a find's fight
    /// carries its own, `timeline::Fight::army`, since E24 M8 T3d a record's too).
    pub armies: Vec<(u32, [Option<Stack>; 7])>,
    /// The ends of the battles the viewer defended that the host gave after each (E24 M8 T6b1,
    /// design-m8 §8.36, *provisional*: a server's computer's attack on the waiting viewer, its
    /// battle still open when the attacker's walk was told): each its winner, the defender's
    /// level-ups, the heroes lost and the objects flagged ([`timeline::Loop::add_defended`]).
    pub defends: Vec<timeline::Defend>,
    /// The host takes the system options (E27 M5 T1b, decision 79: the shell's dialog hosted over
    /// play's map): the System Options button and its hotkey ask it
    /// ([`crate::timeline::Loop::dialog_asked`]); not taken, the button is not built, as before.
    pub dialogs: bool,
    /// The host's first graphics option (E27 M5 T7, decision 116, CLT-Q184; *provisional*, the
    /// agent's name): under its dialogs the objects step and the idle redraws run. Off (the
    /// default, the comparisons'): the map stands still under them, as the original's
    /// (`system_options_proc` runs `adventure_tick` alone); the edge scroll waits for the close
    /// either way, and so does the turn's expiry's box (the host closes its dialog as the turn's
    /// time runs out: E24 M6 T8, `crate::timeline::Loop::expire`).
    pub animated_under_dialogs: bool,
    /// The host takes the town screen (E24 M7 T3a: play's window hosts it): the selected town's
    /// slot and a town of the viewer's clicked on the map ask it
    /// ([`crate::timeline::Loop::town_asked`]); not taken, the town screen's notice, as before.
    pub towns: bool,
    /// The host takes the hero screen (E24 M6 T3c1b, design-m6 §6.11: play's window hosts it):
    /// the selected hero's slot and the selected hero clicked on the map ask it
    /// ([`crate::timeline::Loop::hero_asked`]); not taken, the hero screen's notice, as before.
    pub heroes: bool,
    /// The host takes the spell book (E24 M6 T5c2, design-m6 §6.22: play's window hosts it): the
    /// cast button and its hotkey C ask it for the selected hero
    /// ([`crate::timeline::Loop::book_asked`]); not taken, the spell book's notice, as before.
    pub books: bool,
    /// The host takes the Thieves' Guild's window (E24 M7 T6b4, design-m7 §7.44: play's window
    /// hosts it): a Den of Thieves' visit asks it after its box
    /// ([`crate::timeline::Loop::thieves_asked`]); not taken, the box alone, as before.
    pub thieves: bool,
    /// The host takes the plain view of the world (E24 M6 T9, design-m6 §6.58: play's window hosts
    /// it): the key V asks it ([`crate::timeline::Loop::world_asked`]); not taken, the key does
    /// nothing, as before.
    pub worlds: bool,
    /// The host takes the quest log (E24 L9, `docs/epics/E24-design-last.md` §9.93: play's window hosts
    /// it): the Quest Log button and its key ask it ([`crate::timeline::Loop::quests_asked`]); not
    /// taken, its notice, as before.
    pub quests: bool,
    /// The host takes the Kingdom Overview (E24 L10, design-last §9.105: play's window hosts it): the
    /// panel's button and its key ask it ([`crate::timeline::Loop::kingdom_asked`]); not taken, its
    /// notice, as before.
    pub kingdoms: bool,
    /// The towns whose screens the overviews closed for, each with the close's millisecond, asked
    /// there ([`crate::timeline::Loop::close_kingdom`]).
    pub kingdom_opens: Vec<(u32, OverviewTown)>,
    /// Whether it lays out the popups a right press on the map shows (E24 M6 T9, design-m6 §6.58):
    /// asked by the press ([`crate::timeline::Loop::popup_asked`]); not taken, it shows nothing.
    pub popups: bool,
    /// The input on every turn not the viewer's (E24 M8 T5b2c1, design-m8 §8.22, §8.24): a
    /// server's view, whose other players' turns (a computer's too: the server plays them all)
    /// take the map's own input as the original's network game takes it on the machines that do
    /// not play them (`adventure_input_gate` 0x408860; [`crate::timeline::Loop`]'s waiting
    /// input). Not taken, the input waits through another's turn for the next human's start, as
    /// a single machine's computer turn (before).
    pub others: bool,
    /// The loop shows the others' turns it was told of again from its start on, and nothing else
    /// (E24 L8, `timeline::Loop::again_alone`): Replay Opponent Turn over a view that began after
    /// them.
    pub again: bool,
    /// With [`Self::again`]: the game has other humans, a server's or a hot seat's, whose replay shows
    /// a battle against the viewer by what it changed and a beaten hero's fade as well (E24 M8,
    /// design-m8 §8.69; `timeline::Loop::plainly`); a single game's as the original's records.
    pub humans: bool,
    /// The dialogs the host hosted and closed (E27 M5 T1b), by the millisecond each was asked at:
    /// none is asked again. Since E24 M7 T3a the town screens too.
    pub closed: Vec<u32>,
    /// Each hosted dialog's close (E27 M5 T2b1, CLT-Q182 (b)), by the millisecond it was asked at
    /// (E27 M5 T7: a run again from before the close keeps the map still from the ask to it):
    /// [`Closing`] ([`crate::timeline::Loop::close_dialog`]).
    pub closes: Vec<(u32, Closing)>,
    /// The questions whose window ([`timeline::Question::window`]) the host could not open (E24 M6
    /// T8, design-m6 §6.50), each by its find and its place among its visit's
    /// ([`AnswerKey::find`], [`AnswerKey::nth`]): each opens its box, its window's notice, whose
    /// OK asks the answer ([`crate::timeline::Loop::window_failed`]).
    pub unopened: Vec<(usize, u8)>,
    /// The milliseconds at which a server's session kept a message on another player's turn while
    /// a box the viewer opened showed (E24 M8 T5b2c3c, design-m8 §8.28; MCL-Q104 (b)): the box
    /// open then closes there with its cancel ([`crate::timeline::Loop::keep`]).
    pub kept: Vec<u32>,
    /// The window's focus lost (false) or regained, each at its millisecond, in order (E24 M6 T9,
    /// design-m6 §6.58: a cast's wait for its spell's sound ends with the sound the loss stops,
    /// [`crate::timeline::Loop::focus`]).
    pub focus: Vec<(u32, bool)>,
    /// How long a hot seat's cover's sound is heard, ms (none: it is not), each change from its
    /// millisecond on, in order (E24 M6 T9, design-m6 §6.62: the turn's start waits for it,
    /// [`crate::timeline::Loop::cover_heard`]).
    pub covers: Vec<(u32, Option<u32>)>,
    /// How long a monolith's sound is heard, ms, as [`Hosted::covers`] (E24 L1, design §9.17: its
    /// jump waits for it, [`crate::timeline::Loop::leap_heard`]).
    pub leaps: Vec<(u32, Option<u32>)>,
    /// The player's program waits for no sound to end (E24 M6 T9, the setting `wait_for_sounds`
    /// off): what plays goes on where a wait's end would cut it.
    pub runs_on: bool,
    /// What a server's host grafted onto the view's turns while it waited (E24 M8 T5b1; kept in
    /// the start since E24 M8 T5c's check, design-m8 §8.33, [`timeline::Grafts`]): a loop started
    /// afresh, the window's headless check, holds each grown turn's parts until they came, as the
    /// live loop did, and takes the next turn only once its graft came.
    pub grafts: timeline::Grafts,
    /// The viewer's hosted level-ups the server answered by its default at their time's run-out
    /// (E24 M8 T6b3, design-m8 §8.38): each by its hero and level as [`Hosted::levels`], with the
    /// millisecond the host told it at and the offer the server's choice took; the dialog open
    /// then closes with it, no box ([`crate::timeline::Loop::level_out`]).
    pub outs: Vec<((usize, u8), u32, usize)>,
    /// The waits for another player's level-up the host ended (E24 M8 T6b3): each by the battle
    /// whose defender levelled ([`timeline::Fight::defender_wait`]) and the millisecond it ended
    /// at ([`crate::timeline::Loop::wait_end`]).
    pub waited: Vec<(u32, u32)>,
    /// The questions hidden battles asked, as the host told them (E24 M8 T6c, design-m8 §8.39:
    /// [`crate::timeline::Loop::hidden_ask`]), each by its battle, in order.
    pub hidden: Vec<(u32, timeline::HiddenAsk)>,
    /// The answers to them the host played (E24 M8 T6c: [`crate::timeline::Loop::add_hidden_answer`]),
    /// each by its battle and the question's place among its battle's.
    pub hidden_answers: Vec<(u32, usize)>,
    /// The boxes the host told over the map, in order (E24 M8 T8b, design-m8 §8.50:
    /// [`crate::timeline::Loop::say_box`]).
    pub boxes: Vec<timeline::HostBox>,
    /// The host's words that it opens something over the map once the others' walks told before are
    /// shown, in order (E24 M8, MCL-Q193: an ally's exchange, the viewer's own end:
    /// [`crate::timeline::Loop::show_walks`]).
    pub walks: Vec<timeline::HostWalks>,
    /// The grafts ([`Hosted::grafts`]) laid at once, by their milliseconds: told while a screen of the
    /// host's lay over the map (E24 M8, design-m8 §8.69: [`crate::timeline::Loop::overtake`]).
    pub overtaken: Vec<u32>,
    /// The last town's warnings of the viewer's End Turns, each by the millisecond the turn's
    /// change asked the host at (E24 M8 T8b: [`crate::timeline::Loop::warn_turns`]).
    pub warnings: Vec<(u32, Arc<MessageBox>)>,
    /// What the host told of the map in the viewer's own turns that no walk, answer or cast shows
    /// (E24 M8 T9, the review's R3-1: [`crate::timeline::Loop::learn`]), each at its millisecond.
    pub learnt: Vec<(u32, timeline::Sighted)>,
    /// The system options play's map reads (E24 M8 T10, design-m8 §8.60), each set by the
    /// millisecond they hold from: at 0 the view's start's, later a hosted dialog's close's
    /// ([`crate::timeline::Loop::set_options`]); none: the start's own fields (a recording's).
    pub options: Vec<(u32, timeline::Options)>,
    /// The allies' towns the viewer selected as the host's view has them (E24 M8 T10, design-m8
    /// §8.57: [`crate::timeline::Loop::ally_asked`]), each by its click's millisecond and its
    /// entrance; none where the view shows no town there.
    pub allies: Vec<((u32, Pos), Option<TownListed>)>,
    /// The finds of the decisions the game held open as the view opened (E24 M8 T10, design-m8
    /// §8.57: [`crate::timeline::Loop::open_find`]), each opened once at its millisecond.
    pub opens: Vec<timeline::Opens>,
    /// What a window over the map showed in the map's status window while it stayed open (E24 M6
    /// T9, design-m6 §6.57: a hire's purchase), each at its millisecond
    /// ([`crate::timeline::Loop::enlist`]).
    pub enlisted: Vec<(u32, crate::finds::Gain)>,
    /// The adventure options, the puzzle map, the scenario information and the digs (E24 L8,
    /// design-last §9.80): what of them the host takes, what it closed and answered.
    pub screens: timeline::screens::ScreensHost,
    /// The heroes (by their types) whose status the answer to a turn's start's question changed
    /// (E24 M6, design-m6 §6.70), each at its millisecond ([`crate::timeline::Loop::equipped`]).
    pub equipped: Vec<(u32, (u8, HeroShown))>,
}

/// A hosted dialog's close as the host tells it (E27 M5 T2b1, CLT-Q182 (b); since E27 M5 T7,
/// decision 116, *provisional*: a struct of the agent's, with the box): the map's millisecond it
/// closed at, the mouse's point then, and the box the map shows over its whole redraw (Save's
/// GENRLTXT 351, laid out by the host's window; none after any other close).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closing {
    /// The map's millisecond the dialog closed at.
    pub at: u32,
    /// The mouse's point then.
    pub point: [i32; 2],
    /// The box shown after the close's redraw (a plain box's OK, its close the hint at the
    /// mouse again: `crate::timeline::Loop::dialog_gone`).
    pub told: Option<Arc<MessageBox>>,
    /// The tile whose hero of the kingdom's is chosen after the redraw (E24 M7 T3a: the town
    /// screen's visitor, `town_screen_open` 0x5BE210's `hero_select`); none after any other close.
    pub select: Option<[i32; 3]>,
    /// What a town screen's moves changed on the map (E24 M7 T3b2a), taken before the redraw;
    /// since E24 M6 T3c1b a hero screen's too (its army's moves, its dismissal); none after any
    /// other close, or a screen's whose facts the host does not give.
    pub after: Option<Arc<TownAfter>>,
    /// The music track the dialog asked for last (E24 M7 T8b: the town screen's faction's, its
    /// loads' `play_music`); none for a dialog that asked none. The close asks no track of its
    /// own (`town_screen_done`, `manager_run`): the dialog's plays on over the map, and the map's
    /// requests after it compare with it (`crate::sound::Sound::window_music`).
    pub music: Option<String>,
}

/// What a town screen's moves changed on the map, told at its close (E24 M7 T3b2a, design-m7
/// §7.23, *provisional*: a struct of the agent's). Each heroes' move changes the map at once in the
/// original: the visitor into the garrison (`town_visitor_to_garrison` 0x4B9FC0) and a swap's
/// old visitor (`town_swap_heroes` 0x5BE450) leave the player's list (closed up; the selection
/// cleared when it was the one) and are taken off the map (`hero_hide` 0x4D76E0); the garrison hero
/// out (`town_garrison_to_visitor` 0x5BE390) and a swap's old garrison hero are put on the entrance
/// and appended to the list (`hero_place` 0x4D7900). The screen's procedure draws none of it on
/// the map: the screen's close does (`manager_run` 0x4B0C70's `adventure_full_update` 0x417420
/// with 1, 0: both lists, the status window forced, the view and the minimap), so the loop takes
/// the moves' sum at the close.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TownAfter {
    /// The heroes gone into a garrison, by their records' indexes (their types: the mouse-over's
    /// [`crate::hover::Facts::heroes`]): off the map and out of the hero list.
    pub gone: Vec<u8>,
    /// The heroes come out of a garrison onto its entrance, each added after the map's heroes as a
    /// reveal's ([`SeenHero`]: its look, its record's index).
    pub came: Vec<SeenHero>,
    /// The kingdom's heroes after the moves, in the hero list's order (the engine's view's): each
    /// one's record's index, its slot's row and its status window (its army after the screen's
    /// stacks' moves).
    pub heroes: Vec<(u8, KingdomHero, HeroStatus)>,
    /// The kingdom's towns after the screen as the engine's view gives them: each one's status
    /// window (its garrison's) and its row in the town list (E24 M7 T4d2, design-m7 §7.30: its
    /// portrait by its faction, fort and day's mark; a build marks the day, a Fort its portrait).
    /// Since E24 M8 T10 (design-m8 §8.57) by their entrances ([`crate::live::ChosenTown::at`]),
    /// not by the running list's places, which hold a town taken in the view last; one left out as
    /// it was, one the list does not hold yet at its end.
    pub towns: Vec<TownListed>,
    /// The towns whose map picture the screen's builds changed (E24 M7 T4d2, design-m7 §7.30:
    /// `town_build_effects` 0x5BEDE0 gives the town's object a new picture,
    /// `object_template_redraw` 0x4C9990, when a first fort level or the Capitol stands where
    /// none stood), each by its object's index in the map's art with what it is drawn as now;
    /// shown from the close's whole update.
    pub pictures: Vec<(usize, Drawn)>,
    /// The kingdom's resources after the screen (E24 M7 T4d2: a build's cost spent; the close's
    /// whole update draws the resource bar again, `resource_bar_update` 0x403F00); none: as they
    /// were.
    pub resources: Option<[i32; 7]>,
    /// The hero the hero screen dismissed (E24 M6 T3c1b, design-m6 §6.11), by its record's index:
    /// taken off the map with its view dissolved before the rest
    /// (`crate::timeline::Loop::dialog_gone`); none at a town screen's close or a hero screen's
    /// without a dismissal.
    pub dismissed: Option<u8>,
    /// The empty boats the screen built (E24 M7 T6e1, design-m7 §7.68: the town's Shipyard's
    /// `create_boat` on the town's spot): the view's after it not in its before, put on the map
    /// at the close (the view's next draw shows them, as a map Shipyard's).
    pub boats: Vec<LiveBoat>,
    /// The heroes a town's Castle Gate sent (E24 M7 T6e4, design-m7 §7.81: `hero_relocate`
    /// 0x41D930), by their records' indexes, each with the entrance it stands on now: the same
    /// map hero on another tile, facing as it did.
    pub moved: Vec<(u8, Pos)>,
    /// The tiles the screen's moves explored (E24 M7 T6e4: `hero_relocate`'s `reveal_disk` round
    /// the entrance; a build's reveal too).
    pub revealed: Vec<Pos>,
    /// The hero the close chooses was selected by a Castle Gate alone, no visitor in the town
    /// shown last (E24 M7 T9, design-m7 §7.98: `hero_select` with its last flag clear, then no
    /// choice at the close): no button drawn for it, no path laid, no terrain's music asked.
    pub unshown: bool,
}

impl Hosted {
    /// The reach given for `stand`.
    #[must_use]
    pub fn reach(&self, stand: Stand) -> Option<&Arc<Reach>> {
        self.reaches
            .iter()
            .find(|(s, _)| *s == stand)
            .map(|(_, r)| r)
    }

    /// Whether the walk along `tiles` from `stand` was refused.
    #[must_use]
    pub fn refuses(&self, stand: Stand, tiles: &[Pos]) -> bool {
        self.refused.iter().any(|(s, p)| *s == stand && p == tiles)
    }

    /// What the answer `asked` shows, given.
    #[must_use]
    pub fn answer(&self, asked: AnswerKey) -> Option<&Answer> {
        self.answers
            .iter()
            .find(|(a, _)| *a == asked)
            .map(|(_, answer)| answer)
    }

    /// The revisit of `stand` given: the find it tells, if any.
    #[must_use]
    pub fn revisit(&self, stand: Stand) -> Option<Option<usize>> {
        self.revisits
            .iter()
            .find(|(s, _)| *s == stand)
            .map(|&(_, told)| told)
    }

    /// The Shipyard's click at `t` given: the find it tells, if any.
    #[must_use]
    pub fn shipyard(&self, t: u32) -> Option<Option<usize>> {
        (self.shipyards.iter()).find_map(|&(at, told)| (at == t).then_some(told))
    }

    /// Whether the battle the record's `GameEvents` numbered `battle` began was hosted and its
    /// result given (E24 M5 T6a).
    #[must_use]
    pub fn fought(&self, battle: u32) -> bool {
        self.battles.contains(&battle)
    }

    /// The end of the battle `battle` the viewer defended, as the host gave it (E24 M8 T6b1).
    #[must_use]
    pub fn defended(&self, battle: u32) -> Option<&timeline::Defend> {
        self.defends.iter().find(|d| d.battle == battle)
    }

    /// The walked hero's army after the battle `battle` the host gave (E24 M5 T8, F5, R5-2).
    #[must_use]
    pub fn army(&self, battle: u32) -> Option<[Option<Stack>; 7]> {
        self.armies
            .iter()
            .find(|(b, _)| *b == battle)
            .map(|&(_, army)| army)
    }

    /// The viewer's treasury at `t` as the engine told it last (E24 L1, design §9.10); none told: the
    /// view's own sums.
    #[must_use]
    pub fn treasury_at(&self, t: u32) -> Option<[i32; 7]> {
        (self.treasury.iter().rev())
            .find(|&&(at, _)| at <= t)
            .map(|&(_, have)| have)
    }

    /// What the hints read with the hero of `stand` (E24 L1, [`Hosted::hints`]), given.
    #[must_use]
    pub fn hints_at(&self, stand: Stand) -> Option<&Arc<Learnt>> {
        self.hints
            .iter()
            .find(|(at, _)| *at == stand)
            .map(|(_, learnt)| learnt)
    }

    /// Whether the viewer's quest log lists a quest at `t` as the engine told it last (E24 L9,
    /// design-last §9.93); none told: the start's state stands.
    #[must_use]
    pub fn log_lit_at(&self, t: u32) -> Option<bool> {
        (self.log_lit.iter().rev())
            .find(|&&(at, _)| at <= t)
            .map(|&(_, lit)| lit)
    }

    /// The box of `notice` (E24 M5 T4c), given.
    #[must_use]
    pub fn notice(&self, notice: Notice) -> Option<&Arc<MessageBox>> {
        self.notices
            .iter()
            .find(|(n, _)| *n == notice)
            .map(|(_, laid)| laid)
    }

    /// The levels the engine opened after hero `hero`'s level-up to `level`, given.
    #[must_use]
    pub fn leveled(&self, hero: usize, level: u8) -> Option<&[LevelBox]> {
        self.levels
            .iter()
            .find(|(key, _)| *key == (hero, level))
            .map(|(_, next)| next.as_slice())
    }

    /// Hero `hero`'s status after its level-up to `level` was answered (E24 M6 T3a), given.
    #[must_use]
    pub fn shown_after(&self, hero: usize, level: u8) -> Option<HeroShown> {
        self.shown
            .iter()
            .find(|(key, _)| *key == (hero, level))
            .map(|&(_, shown)| shown)
    }
}

/// A question's button as the engine's answer takes it (E24 M5 T4b): its OK (a choice's first
/// picture), a choice's second picture, its Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// The OK, or a choice's first picture.
    Yes,
    /// A choice's second picture.
    Second,
    /// The Cancel.
    No,
}

/// A question answered (E24 M5 T4b): its visit's find (its place among the loop's finds), its
/// place among the questions the visit asks (0 the first; a monster's flight after its offer
/// declined the second) and the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerKey {
    /// The find.
    pub find: usize,
    /// The question's place among its visit's.
    pub nth: u8,
    /// The button.
    pub pick: Pick,
}

/// What opened the town screen in play (E24 M7 T3a, design §7.20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownOpened {
    /// The selected town's slot in the kingdom's town list (its place there).
    Listed(usize),
    /// The selected town clicked on the map, any of its cells (its object, the map's order;
    /// `tile_click_path` 0x40AAC4 with no hero selected on the tile's level, E24 M7 T8b).
    Map(usize),
    /// A hero's walk into a town of the viewer's (E24 M7 T3a2, its object): the visit ran its
    /// buildings and the learning, so no `Open` is sent.
    Entered(usize),
}

/// The town whose screen the Kingdom Overview closed for (E24 L10, R-l10-3), as the host's view has
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverviewTown {
    /// Its place in the viewer's list there.
    pub place: usize,
    /// Its entrance, what its screen is asked by ([`TownAsked::door`]); none where the map's art does
    /// not know it.
    pub door: Option<Pos>,
}

/// The hero screen asked of the host (E24 M6 T3c1b, `crate::timeline::Loop::hero_asked`): its
/// millisecond and the selected hero's place in the kingdom's hero list (the engine's view's
/// order, as the list's rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroAsked {
    /// The millisecond it was asked at.
    pub at: u32,
    /// The hero's place in the kingdom's hero list.
    pub place: usize,
    /// The hero by its record's index, its type (E24 M8 T9, R4-6: as [`TownAsked::door`]); none
    /// where the view does not know it.
    pub id: Option<u8>,
    /// Asked on another player's turn in a server's view (E24 M8 T5b2c3a, design-m8 §8.25): the
    /// screen's changes disabled ([`crate::hero::Screen::waiting`]).
    pub waiting: bool,
}

/// The spell book asked of the host by the cast button or its hotkey C (E24 M6 T5c2,
/// `crate::timeline::Loop::book_asked`): its millisecond and the selected hero's place in the
/// kingdom's hero list, as [`HeroAsked`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookAsked {
    /// The millisecond it was asked at.
    pub at: u32,
    /// The hero's place in the kingdom's hero list.
    pub place: usize,
}

/// Play's cast at the target chosen in its dialog or Town Portal's list, asked of the host (E24 M6
/// T5f2, design-m6 §6.30, `crate::timeline::Loop::target_asked`): the choice's millisecond (the
/// click's, the list's OK's), the cast's place among the loop's casts and the target (the tile
/// clicked, the town's entrance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetAsked {
    /// The choice's millisecond.
    pub at: u32,
    /// The cast's place among the loop's casts (`crate::timeline::Start::casts`).
    pub cast: usize,
    /// The target.
    pub target: Pos,
}

/// The town screen asked of the host (E24 M7 T3a, `crate::timeline::Loop::town_asked`): its
/// millisecond and what opened it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownAsked {
    /// The millisecond it was asked at.
    pub at: u32,
    /// What opened it.
    pub opened: TownOpened,
    /// A list's slot's town by its entrance (E24 M8 T9, R4-6: the host's view is ahead of the one
    /// shown, a town lost since moves the places); none for one opened on the map, or whose choice
    /// is not known.
    pub door: Option<Pos>,
    /// Asked on another player's turn in a server's view (E24 M8 T5b2c3b, design-m8 §8.25): the
    /// screen's changes disabled (`crate::town::sequence::Screen::wait`), no `Open` sent.
    pub waiting: bool,
}

/// The Thieves' Guild's window asked of the host (E24 M7 T6b4, design-m7 §7.44,
/// `crate::timeline::Loop::thieves_asked`): its millisecond (the Den's box's close) and the guild
/// the visit told (`crate::engine::visits::thieves`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThievesAsked {
    /// The millisecond it was asked at.
    pub at: u32,
    /// The guild.
    pub guild: Arc<ThievesGuild>,
}

/// A question's answer the loop lacks, asked of the host (E24 M5 T4b): the millisecond of the
/// button's click and the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerAsked {
    /// The click's millisecond.
    pub at: u32,
    /// The question and the button.
    pub asked: AnswerKey,
}

/// A level-up's offer the loop lacks the next of, asked of the host (E24 M5 T4b): the millisecond
/// of the OK's click, the hero (its place among the map's heroes), the level and the offer chosen
/// (the dialog's left first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelAsked {
    /// The click's millisecond.
    pub at: u32,
    /// The hero.
    pub hero: usize,
    /// The level.
    pub level: u8,
    /// The offer chosen.
    pub offer: usize,
}

/// Space's revisit the loop lacks, asked of the host (E24 M5 T4b): the millisecond of the key and
/// the selected hero's stand (on an object's entrance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevisitAsked {
    /// The key's millisecond.
    pub at: u32,
    /// The stand.
    pub stand: Stand,
}

/// A click on a Shipyard of the player's team the loop lacks, asked of the host (E24 M6 T9,
/// design-m6 §6.65): the click's millisecond, the tile clicked, and the selected hero as the click
/// left it (its place among the map's heroes), none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShipyardAsked {
    /// The click's millisecond.
    pub at: u32,
    /// The tile clicked, the Shipyard's.
    pub tile: [i32; 3],
    /// The selected hero.
    pub hero: Option<usize>,
}

/// A battle whose result the loop lacks, asked of the host where the map hands it over (E24 M5
/// T6a, design §5.33): the millisecond of the hand-over (a walk's end, or the switch's battle
/// whole), the record's number of the `GameEvents` whose `BattleStarted` began it and whether a
/// switch hands it over (closed by the host in that millisecond, `timeline::Action::BattleClosed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BattleAsked {
    /// The hand-over's millisecond.
    pub at: u32,
    /// The battle.
    pub battle: u32,
    /// A switch hands it over (else a plain cut).
    pub switch: bool,
    /// Hidden (E24 M8 T6c, design-m8 §8.39: Quick Combat): no battle to host, the host's play of
    /// it told as its questions ([`crate::timeline::Loop::hidden_ask`]) and its result.
    pub hidden: bool,
}

/// The human's answer to a hidden battle's question that the host is to play (E24 M8 T6c,
/// design-m8 §8.39; [`crate::timeline::Loop::hidden_asked`]): its box's close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HiddenAsked {
    /// The close's millisecond.
    pub at: u32,
    /// The battle.
    pub battle: u32,
    /// The question's place among the battle's.
    pub k: usize,
    /// Its OK (else its Cancel).
    pub ok: bool,
}

/// A battle's result as the host gives it (E24 M5 T6a, design §5.33): the visit's fight as the
/// record laid out again after the battle tells it (its winner, what the map shows after it, the
/// experience, the monster it takes off), the answer that began it as it shows after it (its
/// boxes, its flag: a mine's, Pandora's Box's rewards) and the visit's level-ups (the engine's,
/// open: their offers the host's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fought {
    /// The fight.
    pub fight: timeline::Fight,
    /// The answer that began it, its fight left out; none for a walk's.
    pub answer: Option<Answer>,
    /// The visit's level-ups.
    pub levels: Vec<LevelBox>,
}

/// A walk whose facts the loop lacks, asked of the host (E24 M5 T4a): the millisecond it starts
/// at, the stand it starts from (its hero's place among the map's heroes) and the tiles it steps
/// onto (a key's step's one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkAsked {
    /// The walk's millisecond.
    pub at: u32,
    /// The stand it starts from.
    pub stand: Stand,
    /// The tiles, in order, as `MoveHero` takes them.
    pub tiles: Vec<Pos>,
    /// Whether the last of them is a step the points left do not pay, as far as the loop knows
    /// (E24 M8, MCL-Q189 (a)): one past today's reach.
    pub tried: bool,
}

impl WalkAsked {
    /// The walk's facts `moved`, the host's, by what the loop knew as it asked ([`WalkAsked::tried`]):
    /// a last tile the record's reader could only take for one visited from beside was a step not
    /// paid, whose walk tells no find. Whether it was.
    pub fn settle(&self, moved: &mut Move) -> bool {
        let unpaid = self.tried && moved.beside() && {
            let last = moved.tiles.len().saturating_sub(1);
            moved.battle.is_none() && moved.points.get(last) == Some(&Some(0))
        };
        if unpaid {
            moved.halt = Some(Halt::Unpaid);
        }
        unpaid
    }

    /// The tiles as the wire's (`MoveHero`'s path).
    #[must_use]
    pub fn path(&self) -> Vec<WirePos> {
        self.tiles
            .iter()
            .map(|p| WirePos {
                x: u16::from(p.x),
                y: u16::from(p.y),
                level: p.z,
            })
            .collect()
    }
}

/// The map's tile of the wire's `at`, none off the map's 256 columns or rows.
fn tile(at: WirePos) -> Option<Pos> {
    Some(Pos {
        x: u8::try_from(at.x).ok()?,
        y: u8::try_from(at.y).ok()?,
        z: at.level,
    })
}

mod ways;
pub use ways::{Field, Looks, Way, Ways, WaysAsked, WaysGiven};

#[cfg(test)]
mod tests;
