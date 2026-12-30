//! A record's own walks and turns (E24 M4 T4a2, *provisional*; `docs/epics/E24-design.md`
//! §5.13): the record folded from its first observation (`GameObservation::fold` each event,
//! `reveal` each reveal) and each of the viewer's own commands turned into the timeline's facts,
//! as a recording gives them.
//!
//! - **A walk** (its `MoveHero` echoed, `GameAccepted`): the path's tiles, the points its hero's
//!   `MovementChanged` left and the tiles the command's `GameReveal` explored for the viewer, as a
//!   [`Move`] closed by the next `GameTurn`. Since E24 M8 (MCL-Q39 (a), design-m8 §8.62) step by
//!   step ([`stepped`]): each step's points its `HeroStepped`'s (protocol v112), its tiles those of
//!   the reveal within the hero's scouting radius of the tile it enters; what the visit at its end
//!   changes of either past the steps.
//! - **A turn's start** (each of the viewer's `TurnStarted`: its turns after the first, and since
//!   E24 M4 T6 its first where the record starts in another player's turn, [`Played::waits`]): a
//!   live part's `[[turn]]` table as a recording's (`crate::live::Turn::read`): the kingdom by the panels
//!   (`super::panels`) of the observation folded to it, the date's window at its first frame
//!   (`player_turn_start` 0x4CC7D0 asks it, design §5.1), the week's and the month's kind as the
//!   fold holds them, a normal one's name the one the game drew (GAM-CAL-005, E24 L5: MCL-Q40
//!   (a), the same for every player). The table holds no
//!   millisecond (`at` 0) and no heroes or boats: nothing moves out of the viewer's own turns in
//!   T4a2's games (the other players' turns are T4c's). Since E24 M4 T4b2 the table is built once
//!   the message's events are folded: the engine tells the heroes' new points after
//!   `TurnStarted`.
//! - **A visit** (E24 M4 T4b1, design §5.14): each of the viewer's `MoveHero` echoed as a
//!   [`Visit`] at its path's last tile (the visited object's entrance, or its own tile visited
//!   from beside) with the command's events, then each answer the record gives after it with its
//!   own ([`super::visits`] tells what it shows).
//! - **A boat** (E24 M4 T4b2, design §5.15): a walk's `Boarded` or `Landed` its [`Move::sea`],
//!   the timeline's boarding or landing at its last step in place of Part A's boats and water.
//! - **A level-up** ([`Leveled`]): a `LevelUpOpened` (two offers) or a `LevelGained` without one
//!   (none or one), its dialog's facts as a recording's `[[level_up]]` gives them
//!   ([`crate::levels::LevelUp`]: the hero's type, the level, the primary skill, each offer's
//!   skill and the level it reaches, since E24 M6 T3a the engine's, MCL-Q66) and the offer the
//!   record took.
//! - **Another player's turn** (E24 M4 T4c, design §5.16): its `TurnStarted` to its `TurnEnded`,
//!   the steps of its heroes the record shows (a step the viewer sees, by its start or its end
//!   tile or a neighbour of either explored: the engine's `seen_by` is the original's
//!   `step_seen`), each hero's run of steps an [`OtherWalk`]; a turn with any is a computer's turn
//!   in sight, a `[[turn]]` table of kind 5 (the computer's colour, the sand and the glass at 0)
//!   among the viewer's ([`OtherTurn::turn`]). The record tells neither the computer's heroes'
//!   points nor kind 5's value (the value 1 000, no points left) nor which of its heroes take a turn
//!   without a step in sight; since E24 L6 (MCL-Q43 (a), MCL-Q45 (a)) a game played on this machine
//!   has its host tell the glass's level and those heroes ([`HostTurn`]), and a step the viewer sees
//!   at one end is told whole (MCL-Q44 (a)). Since E24 M4 T6 (the reviewer's R1-1, R1-3, R1-5): a turn
//!   under way at the record's start or at its end is read too ([`Played::waits`],
//!   [`OtherTurn::open`]); each command's steps a move of their own ([`OtherEnd`]), with what the
//!   command then takes, removes or flags. Since E24 M8 T5b3 (design-m8 §8.21, MCL-Q53 (a)) a
//!   hero the record's start does not show walks too, with its look as it came into sight
//!   ([`OtherWalk::came`]: `HeroSighted`, protocol v104, or the viewer's reveal); one whose type
//!   the record does not tell is still left out (MCL-Q53 (c)), its commands' results as a
//!   stepless command's ([`Played::between`]).
//! - **The viewer's commands** ([`Command`], E24 M4 T4c): each one echoed, in order, for a record
//!   played without a recording (`crate::director`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_content::{ArtifactTypeId, CompiledHeroEffect, HeroEffect};
use h3_game::GameRuleset;
use h3_kernel::Handle;
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Answer, Boat as WireBoat, DaySpells, Decision, GameCommand,
    GameEvent, GameObservation, Known, MapHero, Month, Object, Pos as WirePos, PrimarySkill,
    StepEnd, SystemCommand, Week,
};
use h3_protocol::wire::{Observation, ServerMessage, Side, WireU64};
use toml::{Table, Value};

use super::changes::Grown;
use super::errands::Errand;
use super::gains::{Gained, Gains};
use super::steps::{Stream, Walker, revealed};
use super::visits::winner;
use super::{Art, Creatures, Loaded, Refused, after, changes, int, panels, resume, row};
use crate::art::told::ToldArt;
use crate::art::{MapArt, ObjectArt};
use crate::asks::Fade;
use crate::levels::{LevelUp, Offer};
use crate::live::{
    Boat, Chosen, ChosenTown, Facing, LiveBoat, LiveHero, Stack, TownListed, TurnStatus,
};
use crate::objects;
use crate::reach::TownAfter;
use crate::scholar::{self, Scholar};
use crate::tables::TownArt;
use crate::timeline::{CastSeen, Direction, Halt, Later, Leap, Move, Sea, SeenHero, Sighted};
use crate::town::{self, fired::Fired};
use crate::turn;

/// A week as the record's events told it: its name, where it is a normal one's, and its kind.
type NamedWeek = (Option<u8>, Week);
/// A month likewise.
type NamedMonth = (Option<u8>, Month);

/// The date's window (`Status`'s kind 1) at its first frame.
const DATE_WINDOW: i64 = 1;

/// A record's own walks and turns' starts, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    /// What the record told of the map in the viewer's own turns that no walk, answer or battle of
    /// its shows (E24 M8 T9, R3-1, *provisional*: a town's taken in a battle or a Lookout Tower's
    /// tiles, a beaten player's flags), one a message, in order: a live view's to show once its
    /// map waits ([`crate::timeline::Loop::learn`]). A record's next walk or turn table carries
    /// each too, whichever comes first.
    pub loose: Vec<Sighted>,
    /// The viewer's walks (the timeline's `Start::moves`).
    pub moves: Vec<Move>,
    /// Where each walk left its hero (E24 M4 T4b1: its last step's tile), none where it took no
    /// step (a visit from beside).
    pub ends: Vec<Option<Pos>>,
    /// The viewer's turns' starts after the first (since E24 M4 T6 its first too where the record
    /// starts in another player's turn, [`Played::waits`]) and the other players' turns in sight,
    /// each a `[[turn]]` table.
    pub turns: Vec<Value>,
    /// The viewer's heroes in its kingdom's list as each of [`Played::turns`] starts, by their
    /// record ids, slot by slot (E24 M4 T6, the reviewer's R1-4: the next day's selection and
    /// choices follow the record's lists, a hero lost or hired; a computer's turn's the viewer's
    /// then).
    pub lists: Vec<Vec<u16>>,
    /// The viewer's towns' choices as each of [`Played::turns`] starts, by its town list's order
    /// (E24 M8 T9, R4-3: a town lost or taken since the view's start moves the places); none for a
    /// computer's turn.
    pub towns: Vec<Vec<Option<ChosenTown>>>,
    /// The record starts in another player's turn (E24 M4 T6, the reviewer's R1-1: its viewer not
    /// acting at its first observation, as every player's record starts at the game's start): the
    /// map plays the turn's change to the first of [`Played::turns`] at its start.
    pub waits: bool,
    /// The viewer's visits (E24 M4 T4b1), one a walk, in order.
    pub visits: Vec<Visit>,
    /// The towns the viewer's visits took (E24 M8 T10, design-m8 §8.57), each with its visit's
    /// walk ([`Visit::walk`]): its row and its choice as the view had it once the events that took
    /// it were told, for the town's list at once ([`crate::timeline::Start::took`]).
    pub took: Vec<(usize, TownListed)>,
    /// What each Prison's visit that freed its prisoner changed (E24 L1, design §9.16), with its
    /// visit's walk ([`crate::timeline::Took::freed`]): the hero come out and the kingdom's heroes
    /// as the view had them once the batch was told.
    pub freed: Vec<(usize, Arc<TownAfter>)>,
    /// Where each teleporter's visit put the viewer's hero (E24 L1, design §9.17), with its visit's
    /// walk ([`crate::timeline::Took::leaps`]).
    pub leaps: Vec<(usize, Leap)>,
    /// Whether the viewer's quest log lists a quest, each time its session told the log, with the last
    /// visit's walk, in another player's turn the next walk's place (E24 L9b, R-l9-2, R-l9b-5;
    /// [`crate::timeline::Took::logs`]).
    pub logs: Vec<(usize, bool)>,
    /// Where Space's visits put the viewer's heroes (E24 L1): the walks before each, its hero (the
    /// record's id) and the exit, where its next walk starts.
    pub sent: Vec<(usize, u16, Pos)>,
    /// The viewer's heroes' level-ups (E24 M4 T4b1), in order: each visit's its own
    /// ([`Visit::levels`]; since E24 M4 T6, the reviewer's R2-3, the record's start's experience
    /// is no longer followed through the tables' thresholds).
    pub levels: Vec<Leveled>,
    /// The viewer's walk in progress as the record ends (L7), to read its steps on; play's alone.
    pub walker: Option<Walker>,
    /// Each of [`Played::moves`]' hero, the record's id (E24 M4 T4c: a hero's walks chain from
    /// where its last left it).
    pub walkers: Vec<u16>,
    /// The viewer's commands, in order (E24 M4 T4c), but a battle's (E24 M4 T6, R5-6: the battle
    /// handed over whole takes none of the map's time).
    pub commands: Vec<Command>,
    /// The other players' turns in sight (E24 M4 T4c), in order.
    pub others: Vec<OtherTurn>,
    /// The heroes the record's start shows, by their ids, on their tiles (E24 M4 T4c: a record's
    /// heroes matched with the live part's).
    pub shown: Vec<(u16, Pos)>,
    /// The viewer's heroes' places in its kingdom's list at the start, by their ids (E24 M4 T4c:
    /// the panels' order, their types'; a hero hired later not listed).
    pub slots: Vec<(u16, usize)>,
    /// What other players' commands without a step in sight changed (E24 M4 T4c2: a pickup from
    /// beside, `ObjectRemoved` alone; MCL-Q46 (c), *provisional*: the record does not tell the
    /// hero; since E24 M4 T6, R1-5, an object flagged and a hero lost too, and a left-out hero's,
    /// MCL-Q53), each with the place among [`Played::turns`] of the next turn table: changed as
    /// that turn starts, nothing shown (its pickups off at once with the rest). Since E24 M8 T9
    /// (R5-2) also what the viewer's own commands told of the map in its turn before
    /// ([`OtherEnd::told`], [`Played::loose`]'s): the view showed it itself, but where the turn's
    /// time ran out with the visit's box open (its box dropped, its answer the server's).
    pub between: Vec<(usize, OtherEnd)>,
    /// The battles the viewer defends (E24 M5 T6c, design §5.34), in order.
    pub defended: Vec<Defended>,
    /// The heroes' own names by type as the view's looks give them at the record's end (E24 M6
    /// T3a, MCL-Q61: [`super::hero_names`]), every hero sighted by then among them: play's names
    /// in place of the map file's.
    pub names: BTreeMap<u8, String>,
    /// The objects the view's frames told by the record's end (E24 M8 T2b3b2: play's, the start's
    /// art with those its reveals told after them, each one's index for good); none for a record
    /// drawn on its map's file.
    pub told: Option<ToldArt>,
    /// What each of the viewer's turns' starts fired (E24 M7 T6c4, design-m7 §7.49: the map's
    /// timed events and its towns' events, `crate::town::fired`), with its place among
    /// [`Played::turns`]; the game's first day's are [`Played::opening_fired`].
    pub fired: Vec<(usize, Vec<Fired>)>,
    /// The place among [`Played::turns`] of the viewer's first turn where it is the game's first
    /// human's and computers played before it (E24 L6, `MCL-QUIRK-126`): the original's game begins
    /// there, so its boxes ([`Played::fired`]) open as the game's start's do.
    pub first_day: Option<usize>,
    /// The window of the player whose turn began last before each of the viewer's turns' starts
    /// (E24 M7, design-m7 §7.107: `turn::window` by the players' colours and seats, public), seen
    /// or not, with its place among [`Played::turns`]; none for one that no other's came before.
    pub before: Vec<(usize, TurnStatus)>,
    /// The days left to take a town the viewer was told at its turns' starts (E24 M8 T8b: its
    /// `DaysLeft`), each with its place among [`Played::turns`].
    pub left: Vec<(usize, u8)>,
    /// The last town's losses the viewer was told on its own turns (E24 L12: its `LastTownLost`), each
    /// with the place among [`Played::turns`] of the next turn table and how many of [`Played::moves`]
    /// came before it, the one it ended among them.
    pub lost: Vec<(usize, usize)>,
    /// The objects added in play to a record drawn on its map's file (E24 L12: a creature month's
    /// monsters, dug holes), in order; none in play and for a record drawn on its told objects, whose
    /// art holds them ([`Played::told`]).
    pub grown: Vec<Grown>,
    /// What the game's start fired for the viewer (E24 M7 T8b, `MCL-STUB-8` lifted: the record's
    /// `GameStartEvents`, protocol v143, told, not folded: `town::fired::of`); none where the
    /// record tells none (a later view's record, a viewer the start fired nothing for).
    pub opening_fired: Vec<Fired>,
    /// The visits' gains' combination questions with the record's answers (E24 M6 T6h, design-m6
    /// §6.48; a record of a SoD map's file alone: play asks its host).
    pub gains: Vec<Gained>,
    /// What each of the viewer's casts' reveals told of the map in a live view's record (E24 M6
    /// T8, R4-3, design-m6 §6.51), in order: given with the cast to the loop, no longer to the
    /// next walk. None in a record drawn on its map's file, whose player shows no cast: the next
    /// walk's as before.
    pub casts: Vec<CastSeen>,
}

/// One of the viewer's commands in a record (E24 M4 T4c, *provisional*), as a record played
/// without a recording gives it to the map (`crate::director`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// A hero's walk (`MoveHero`): the hero, the path's last tile.
    Walk {
        /// The record's hero id.
        hero: u16,
        /// The path's last tile.
        to: Pos,
    },
    /// Space's visit again of the object the hero stands on (`Revisit`; E24 L1).
    Visit {
        /// The record's hero id.
        hero: u16,
    },
    /// End Turn.
    EndTurn,
    /// A question's or a choice's answer.
    Answer(Answer),
    /// A command of a screen the map has not (a town's, a hero's, an army's: M5's): not shown. A
    /// battle's is none of the map's commands (E24 M4 T6, R5-6).
    Other,
    /// The battle the command before began (E24 M4 T5b1, design §5.20, *provisional*: an answer's,
    /// a guards' question accepted; a walk's is its [`crate::timeline::Move::battle`]): the
    /// record's number of the `GameEvents` whose `BattleStarted` began it. No command of the
    /// record's: the map hands the battle over where that command's box closes.
    Battle(u32),
}

/// Another player's turn in the viewer's sight (E24 M4 T4c, design §5.16, *provisional*): its
/// place among [`Played::turns`], its colour and its heroes' walks the record shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherTurn {
    /// Its `[[turn]]` table's place among [`Played::turns`].
    pub turn: usize,
    /// The player's colour.
    pub player: u8,
    /// Its heroes' runs of steps, in order.
    pub walks: Vec<OtherWalk>,
    /// The record ends in it (E24 M4 T6, the reviewer's R1-1, *provisional*): its walks so far,
    /// no end; a table even without a walk, so that the End Turn before it has a turn to show.
    pub open: bool,
}

/// A run of one of another player's heroes' steps the record shows (E24 M4 T4c).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OtherWalk {
    /// The record's hero id.
    pub hero: u16,
    /// Its look where the record's start does not show it (E24 M8 T5b3, design-m8 §8.21, MCL-Q53
    /// (a)): as it came into sight (another player's `HeroSighted`, the viewer's reveal), on the
    /// tile it came into sight on; the timeline's map hero of its type, else this one added as
    /// the walk begins. None for a hero the start shows.
    pub came: Option<SeenHero>,
    /// Its steps.
    pub steps: Vec<OtherStep>,
    /// Each of its moves' ends (E24 M4 T6, the reviewer's R1-3: one command's steps a move, the
    /// last at its last step), in order, with what the command changes after its steps.
    pub ends: Vec<OtherEnd>,
    /// The hero was chosen in the viewer's sight as its turn came, whether it steps or not (E24 L6,
    /// MCL-Q45 (a)): the host's word ([`HostTurn::chosen`]), or a record's of a hero that turned to
    /// what it visits from beside (`HeroTurned`).
    pub chosen: bool,
    /// The hourglass's levels told in it (E24 L6, MCL-Q43 (a), [`HostTurn`]), each with the steps
    /// before it.
    pub glass: Vec<(usize, u8)>,
}

/// A move's end of another player's hero (E24 M4 T6, the reviewer's R1-3, R1-5, *provisional*):
/// its command's last step, and what the command changes on the map after its steps, each by the
/// record's facts alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OtherEnd {
    /// The walk's steps up to it.
    pub after: usize,
    /// The number of the record's message that told it (E24 L3, R-l3-5: how far the map is behind
    /// what it was told, `crate::timeline::Loop::behind`).
    pub message: Option<u32>,
    /// What the walk's hero takes off the map after it (`ObjectRemoved`: a pickup, since E24 L6 also a
    /// monster beaten or gone, a guard or a Prison), by their anchors, each with its dissolve's sound
    /// ([`fade`]): the hero turned to it.
    pub taken: Vec<(Pos, Fade)>,
    /// The other objects off the map after it, whose taker the record does not tell, by their
    /// anchors: off at once, nothing dissolved.
    pub removed: Vec<Pos>,
    /// The objects flagged after it (`ObjectFlagged`), by their anchors, each with its owner's
    /// colour.
    pub flagged: Vec<(Pos, u8)>,
    /// The heroes off the map after it (`HeroRemoved`: a hero lost in sight), by their record ids.
    pub lost: Vec<u16>,
    /// The heroes the record's start does not show off the map after it (E24 M8 T5b3: one come
    /// into sight since, [`OtherWalk::came`]), by their record indexes (their types).
    pub gone: Vec<u8>,
    /// The empty boats the viewer is told of after it (E24 M4 T6, the reviewer's R3-3: a boat
    /// built, `BoatBuilt`; between tables, [`Played::between`], also the viewer's own boats told
    /// with no walk of its after them, a `GameReveal`'s).
    pub boats: Vec<LiveBoat>,
    /// What else it tells of the map (E24 M8 T9, `super::changes`: a town taken, a hero hired in
    /// sight, an ally's tiles explored, a beaten player's flags).
    pub told: Sighted,
}

impl OtherEnd {
    /// Whether it changes nothing, its place aside.
    fn is_empty(&self) -> bool {
        *self
            == Self {
                after: self.after,
                ..Self::default()
            }
    }
}

impl OtherWalk {
    /// The walk of no hero ([`OtherWalk::bare`]).
    const fn none() -> Self {
        Self {
            hero: u16::MAX,
            came: None,
            steps: Vec::new(),
            ends: Vec::new(),
            chosen: false,
            glass: Vec::new(),
        }
    }

    /// Whether it is no hero's walk but what the turn told before its first step in sight (E24 M8
    /// T9, *provisional*): no step, its [`OtherWalk::ends`] alone; since E24 M8 T8a also what an
    /// attack on the viewer without a walk of its hero's in sight lies on ([`Defended::walk`]).
    #[must_use]
    pub fn bare(&self) -> bool {
        self.steps.is_empty() && self.hero == u16::MAX
    }
}

/// One step of another player's hero (`HeroStepped`): its two tiles, since E24 L6 (MCL-Q44 (a),
/// protocol v173) both told wherever the viewer sees the hero on one, and what it does with a boat
/// (`Boarded`, `Landed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtherStep {
    /// The tile it left; none out of a garrison.
    pub from: Option<Pos>,
    /// The tile it entered.
    pub to: Option<Pos>,
    /// The end where the viewer does not see it, if one.
    pub unseen: Option<StepEnd>,
    /// A boat boarded or left there.
    pub sea: Option<Sea>,
    /// The way it faces as it comes into sight, its step's (E24 M8 T10, `HeroSighted`).
    pub facing: Option<Facing>,
}

/// Another player's turn being read.
struct OtherOpen {
    player: u8,
    colour: u8,
    /// The number of the message being read.
    message: u32,
    walks: Vec<OtherWalk>,
    /// Whether the command's events under way have a step (E24 M4 T4c2: an object removed in a
    /// command without one is taken without a walk; E24 M4 T6, R1-3: its first step a new move).
    stepped: bool,
    /// Whether they have an end of their own already ([`OtherOpen::aside`]).
    apart: bool,
    /// The hero last told coming into sight, its boat (E24 M8 T9, R3-6) and its facing then.
    sighted: Option<(u16, Option<u8>, Option<Facing>)>,
    /// The viewer was attacked in it (E24 M8 T8a): a turn to show, its walks in sight or not.
    attacked: bool,
    /// The last walk's hero is the one acting, with a step or without (E24 L6: chosen in sight), in a
    /// record played on its own (`recorded`) in the command under way alone.
    acting: bool,
    recorded: bool,
}

impl OtherOpen {
    /// Player `player`'s turn started, told in the message numbered `message`, its colour by
    /// `observation`; `recorded`: no host's facts.
    fn new(observation: &GameObservation, player: u8, message: u32, recorded: bool) -> Self {
        Self {
            player,
            colour: colour(observation, player),
            message,
            walks: Vec::new(),
            stepped: false,
            apart: false,
            sighted: None,
            attacked: false,
            acting: false,
            recorded,
        }
    }

    /// The next message, numbered `message`: a command's events.
    fn command(&mut self, message: u32) {
        (self.stepped, self.apart, self.message) = (false, false, message);
        self.acting &= !self.recorded;
    }

    /// The hourglass's level `level` told here (E24 L6): after the last walk's steps so far, before
    /// the first one in a walk of none.
    fn glass(&mut self, level: u8) {
        let mut walk = self.walks.pop().unwrap_or_else(OtherWalk::none);
        walk.glass.push((walk.steps.len(), level));
        self.walks.push(walk);
    }

    /// The turn of the hero `hero` came (E24 L6, [`OtherWalk::chosen`]), its look `came` where the
    /// start does not show it: a walk of its own; none: of one the viewer does not see, so that
    /// nothing after it is the last walk's hero's doing.
    fn choose(&mut self, hero: Option<(u16, Option<SeenHero>)>) {
        self.acting = hero.is_some();
        let walk = hero.map(|(hero, came)| OtherWalk {
            hero,
            came,
            chosen: true,
            ..OtherWalk::none()
        });
        self.walks.extend(walk);
    }

    /// The end of a move after `after` steps, told now.
    fn told(&self, after: usize) -> OtherEnd {
        OtherEnd {
            after,
            message: Some(self.message),
            ..OtherEnd::default()
        }
    }

    /// What the turn tells now without a step of the command's (E24 M8 T9, *provisional*): an end
    /// of its own after the last walk's steps so far, its place in the turn; before the first
    /// step in sight a walk of none ([`OtherWalk::bare`]).
    fn aside(&mut self) -> &mut OtherEnd {
        if self.walks.is_empty() {
            self.walks.push(OtherWalk::none());
        }
        let last = self.walks.len() - 1;
        let told = self.told(self.walks[last].steps.len());
        let walk = &mut self.walks[last];
        if !core::mem::replace(&mut self.apart, true) || walk.ends.is_empty() {
            walk.ends.push(told);
        }
        let end = walk.ends.len() - 1;
        &mut walk.ends[end]
    }

    /// Where what the command tells after its steps goes: its move's end, else the turn's own
    /// ([`OtherOpen::aside`]).
    fn end(&mut self) -> &mut OtherEnd {
        let stepped = self.stepped && !self.apart;
        let mut walks = self.walks.iter();
        match walks.rposition(|w| stepped && !w.ends.is_empty()) {
            Some(w) => {
                let end = self.walks[w].ends.len() - 1;
                &mut self.walks[w].ends[end]
            }
            None => self.aside(),
        }
    }

    /// The place among its walks of the one the attack of the hero `attacker` on the viewer comes in
    /// and that walk's moves before it (E24 M8 T8a, design-m8 §8.50 step 5): the last walk where it
    /// is the attacker's, else one of no hero behind it ([`OtherWalk::bare`]: an attack from beside
    /// after another hero walked, or by a hero never in sight, MCL-Q53 (c)).
    fn attack(&mut self, attacker: Option<u16>) -> (usize, usize) {
        let own = |w: &OtherWalk| w.bare() || Some(w.hero) == attacker;
        if !self.walks.last().is_some_and(own) {
            self.walks.push(OtherWalk::none());
        }
        self.attacked = true;
        let last = self.walks.len() - 1;
        (last, self.walks[last].ends.len())
    }

    /// Whether the viewer sees a step of the turn or is attacked in it.
    fn seen(&self) -> bool {
        self.attacked || self.walks.iter().any(|w| !w.bare())
    }

    /// Its turn as the place `turn` among the tables, `open` if the record ends in it.
    fn turn(self, turn: usize, open: bool) -> OtherTurn {
        OtherTurn {
            turn,
            player: self.colour,
            walks: self.walks,
            open,
        }
    }
}

/// Player `player`'s colour in `observation` (its own number where the list has none).
fn colour(observation: &GameObservation, player: u8) -> u8 {
    observation
        .players
        .get(usize::from(player))
        .map_or(player, |p| p.colour)
}

/// The status window of player `player`'s turn as it is built ([`Played::before`]).
fn window_of(observation: &GameObservation, player: u8) -> TurnStatus {
    let human = (observation.players.get(usize::from(player))).is_some_and(|p| p.human);
    turn::window(colour(observation, player), human)
}

/// How an object of the record's type `object_type` leaves the map under `rules` where a hero takes
/// it (E24 L6, design-last §9.60: every one dissolves, whoever's hero it is): a wandering monster
/// with `killfade.82M` (`monster_fight` 0x4A6D38), any other with a pickup's sound (a pile
/// `visit_resource_pile` 0x4A4BE0, a guard 0x4A87D8 and 0x4A9BD6, a Prison 0x4A3F4A).
#[must_use]
pub fn fade(rules: &GameRuleset, object_type: u16) -> Fade {
    let kind = rules
        .adventure()
        .object_type(ObjectTypeId::from_raw(object_type))
        .map(|t| &t.kind);
    match kind {
        Some(ObjectKind::Monster { .. }) => Fade::Killfade,
        _ => Fade::Pickup,
    }
}

/// The walk key of a revisit (E24 M5 T4b, Space's `Revisit`): [`Visit::walk`] is this plus the
/// revisits before it in the record (since E24 M5 T8, F3, R3-2: each its own key, two with no walk
/// between them too), past every walk's place, so that no walk's end tells its find.
pub const REVISIT: usize = usize::MAX / 2 + 1;

/// The walk key of the visit whose decision was open as the record starts (E24 M8 T10, design-m8
/// §8.57: a seat that came back to it): before every revisit's, past every walk's place.
pub const OPENED: usize = REVISIT - 1;

/// What [`follow`] adds to a visit's key.
const FOLLOWS: usize = 1 << (usize::BITS - 4);

/// The walk key of the visit that goes on once the visit `walk` is over (E24 L4, design-last §9.41:
/// the entered object's, or an event's, after its guard's): past every walk's place too, so that no
/// walk's end tells its find, and told by the end of the one before it.
#[must_use]
pub const fn follow(walk: usize) -> usize {
    if walk >= OPENED - 3 && walk <= OPENED {
        walk - 1
    } else {
        walk + FOLLOWS
    }
}

/// Whether the walk key `walk` is one of a visit that goes on after another's ([`follow`]).
#[must_use]
pub const fn follows(walk: usize) -> bool {
    match walk {
        OPENED => false,
        _ if walk >= OPENED - 3 && walk < OPENED => true,
        _ => walk % REVISIT >= FOLLOWS,
    }
}

/// The visit of the walk key `walk`: the key of the one it goes on after, itself where it goes on after
/// none, and how many go on between them ([`follow`]).
#[must_use]
pub const fn rank(walk: usize) -> (usize, usize) {
    let base = walk / REVISIT * REVISIT;
    if walk >= OPENED - 3 && walk <= OPENED {
        (OPENED, OPENED - walk)
    } else {
        (base + walk % FOLLOWS, (walk - base) / FOLLOWS)
    }
}

/// One of the viewer's visits in a record (E24 M4 T4b1, design §5.14, *provisional*): a walk's
/// last tile, the visited object's entrance or its own tile visited from beside, the command's
/// events and the answers the record gives after it, each with its events. Since E24 M4 T6 (the
/// reviewer's R2-1, R2-3, R2-4) its walk, its hero, what the hero held as it began and the visit's
/// level-ups; the visit goes on through its army dialog (a reward's creatures with no room).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    /// The walk's last tile.
    pub at: Pos,
    /// The walk's place among [`Played::moves`] (R2-1: each visit to a tile played at its own
    /// walk's end); a revisit's [`REVISIT`] plus the revisits before it (E24 M5 T4b; F3, R3-2).
    pub walk: usize,
    /// The walk's hero (the record's id) and its type (none without details: R2-3, R2-4, its
    /// level-ups' dialog and Pandora's Box's boxes name it).
    pub hero: u16,
    /// The hero's type.
    pub hero_type: Option<u8>,
    /// What the hero held as the walk began (R2-4): a record tells its spell points and its
    /// battle bonuses as they are after a change, so what a visit changed is told against this.
    pub held: Held,
    /// The visit's level-ups (R2-3: a `LevelUpOpened` or a `LevelGained` without one while the
    /// visit's events are read, its battle's end's too), their places among [`Played::levels`].
    pub levels: Vec<usize>,
    /// The command's events, the creatures the visit's readings name by the original's numbers
    /// (E24 M5 T4c, `Creatures::event`; every other one the record's handle).
    pub events: Vec<GameEvent>,
    /// The decision its command opened as the session told it (E24 L12: `GameDecision`, in every record
    /// since protocol v123), numbered as [`Visit::events`]: what its question asks whole, whatever the
    /// answer; none in an older record and for a visit that asked nothing.
    pub decision: Option<Decision>,
    /// The answers after it, in order, each with its events (numbered as [`Visit::events`]).
    pub answers: Vec<(Answer, Vec<GameEvent>)>,
    /// The tiles each answer's `GameReveal` explored for the viewer, by the answers' order (E24
    /// M5 T4c, design §5.29: a Cartographer's map), in the view's order; since E24 M5 T8 (R2-10)
    /// with what they show of the map's objects.
    pub revealed: Vec<(Vec<Pos>, Sighted)>,
    /// The battle it began (E24 M4 T5b2, design §5.21): its command's or an answer's.
    pub battle: Option<Battled>,
    /// The colour of the flag it raises (E24 M4 T6, the reviewers' R3-1 and R3-4): the first
    /// `ObjectFlagged` of its events, its answers' or its battle's end, its owner (a player id)
    /// in that player's colour by the observation then; none without one.
    pub flag: Option<u8>,
    /// What Scholar taught its hero and the hero it met, of the viewer's (E24 M6 T8, R3-4, design
    /// §6.54): the box before the meeting's window.
    pub scholar: Option<Scholar>,
    /// What the viewer knows of the Seer's Hut or the Quest Guard it told of (E24 L9b,
    /// E24-design-last.md §9.98); none for another object.
    pub errand: Option<Errand>,
}

/// What a visit's hero held as its walk began (E24 M4 T6, the reviewer's R2-4): its spell points
/// and the morale and luck no once-mark names (`Bonuses`), as the record's observation holds
/// them; since E24 M5 T9c3 (design §5.45) its army by slot, its creatures by the original's
/// numbers (the Sirens' losses and the Stables' upgrade are told by slot).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    /// The spell points.
    pub mana: u16,
    /// The morale.
    pub morale: i8,
    /// The luck.
    pub luck: i8,
    /// The army's slots.
    pub army: [Option<Stack>; 7],
    /// The spells learned, a bit each by the original's numbers (E24 L1: a Shrine's refusal).
    pub spells: u128,
    /// The secondary skills, a bit each (E24 L1: a Witch Hut's refusal).
    pub skills: u128,
    /// The Spell Book worn (E24 L1).
    pub book: bool,
    /// What the viewer knows of the visited object once the visit was told (E24 L1,
    /// E24-design-last.md §9.12: the view's `known`, ADV-VIS-006): none where the walk did not reach
    /// it.
    pub taught: Option<Taught>,
}

/// What a visit's object is known to hold after it ([`Held::taught`]), by the original's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taught {
    /// Nothing the view tells (a pickup taken, an object of another kind).
    Nothing,
    /// A find emptied, by this visit or before it.
    Emptied,
    /// A Shrine's spell; none for one without a spell to give.
    Spell(Option<u16>),
    /// A Witch Hut's skill; none for one with none to teach.
    Skill(Option<u16>),
    /// A Tree of Knowledge's price, in gems or in gold (E24 L5b); none told for a free one.
    Price {
        /// In gems.
        gems: bool,
    },
}

impl Held {
    /// Whether the hero had learned `spell` (E24 L1).
    #[must_use]
    pub fn knows_spell(&self, spell: u16) -> bool {
        self.spells & bit(spell) != 0
    }

    /// Whether the hero knew the secondary skill `skill` (E24 L1).
    #[must_use]
    pub fn knows_skill(&self, skill: u16) -> bool {
        self.skills & bit(skill) != 0
    }
}

/// The bit of `n` in a set of handles; none past it.
fn bit(n: u16) -> u128 {
    1_u128.checked_shl(n.into()).unwrap_or(0)
}

/// The Spell Book's artifact.
const SPELL_BOOK: u16 = 0;

/// The battle a visit began (E24 M4 T5b2, design §5.21, *provisional*): the record's number of
/// the `GameEvents` whose `BattleStarted` began it, and the events from its `BattleEnded` on in
/// the batch that ends it (its result, then its effects on the map); none before its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battled {
    /// The `GameEvents`' number.
    pub started: u32,
    /// The events from its end on.
    pub ended: Vec<GameEvent>,
    /// The tile it is fought at (its `BattleStarted`'s: the defender's, E24 M5 T6a: a guarding
    /// monster's whose zone the walk entered); none off the map.
    pub tile: Option<Pos>,
    /// The defender's first stack's creature (by the original's number) and the defender's whole
    /// count, as the battle's first snapshot shows them (E24 M5 T6e3, design §5.37,
    /// *provisional*: a dwelling's guards' question in a record, whose `OfferOpened` names no
    /// guards); none without a snapshot.
    pub guards: Option<(u16, u32)>,
    /// The defending hero (its `BattleStarted`'s second, the record's id; E24 M5 T8, F5, R5-1):
    /// another player's hero on whatever object it stands, a town's visitor or its garrison
    /// hero; none against a monster, guards or a town or garrison without one.
    pub defender: Option<u16>,
    /// The visit's hero's army after it, by slot, as the record's `GameArmies` after its end
    /// told it (E24 M8 T3d, `SRV-STUB-9` lifted: its survivors, the creatures its rest joined);
    /// none where the record told none (the army as it was; a record before protocol v129).
    pub army: Option<[Option<Stack>; 7]>,
    /// Hidden (E24 M8 T6c, design-m8 §8.39: Quick Combat, its `BattleStarted`'s `hidden`, protocol
    /// v148): no battle screen, its boxes over the map.
    pub hidden: bool,
}

/// A battle the viewer defends (E24 M5 T6c, design §5.34, *provisional*): another player's hero
/// attacks the viewer's hero, town or garrison in that player's turn (a `BattleStarted` the
/// record tells in another player's turn: the engine tells a battle to its sides alone), with
/// what its end changes on the map and the viewer's level-ups after it, each by the record's
/// facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defended {
    /// The attacker's colour (the player whose turn it is).
    pub player: u8,
    /// The record's number of the `GameEvents` whose `BattleStarted` began it.
    pub started: u32,
    /// The tile it is fought at (its `BattleStarted`'s: the defending hero's, the town's or the
    /// garrison's entrance); none off the map.
    pub tile: Option<Pos>,
    /// The defending hero (the record's id); none: a town or a garrison without one.
    pub hero: Option<u16>,
    /// Its winner as the timeline's `battle` line gives it (0 the attacker, 1 the defender, −1
    /// none); none before its end.
    pub winner: Option<i32>,
    /// The heroes off the map at its end (`HeroRemoved`: the beaten side's), by their tiles.
    pub lost: Vec<Pos>,
    /// The objects that changed owner at its end (`TownCaptured`, `ObjectFlagged`: a town or a
    /// garrison taken), by their anchors, each with its new owner's colour.
    pub flagged: Vec<(Pos, u8)>,
    /// The viewer's level-ups after it (its defending hero's), their places among
    /// [`Played::levels`].
    pub levels: Vec<usize>,
    /// The attacker's walk it comes in (E24 M8 T6b1, design-m8 §8.36, *provisional*): its place
    /// among its turn's [`OtherTurn::walks`], the last one then; since E24 M8 T8a (design-m8 §8.50)
    /// one of no hero ([`OtherWalk::bare`]) where the turn's last walk is another hero's (an attack
    /// from beside with no step in sight first) or there is none.
    pub walk: usize,
    /// The moves of that walk before it ([`OtherWalk::ends`] then; E24 M8 T6b1): its hero may
    /// walk on after it.
    pub moves: usize,
    /// Its turn's `[[turn]]` table's place among [`Played::turns`] (its [`OtherTurn::turn`];
    /// E24 M8 T6b1).
    pub turn: usize,
    /// Hidden (E24 M8 T6c, design-m8 §8.39: its `BattleStarted`'s `hidden`, the defending
    /// human's Quick Combat): no battle screen, its result over the waiting view.
    pub hidden: bool,
}

/// One of the viewer's heroes' level-ups in a record (E24 M4 T4b1, *provisional*): its dialog's
/// facts and the offer the record's answer took (none: no offer, or none taken yet); since E24 M4
/// T6 (the reviewer's R2-3: any hero's dialog) the hero's class, which the dialog names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leveled {
    /// The dialog's facts.
    pub up: LevelUp,
    /// The offer taken, the dialog's left first.
    pub chosen: Option<usize>,
    /// The hero type's class in the record's rules (0 for a type they do not hold).
    pub class: u8,
    /// The hero's own portrait as the view's looks give it (E24 M6 T3a, MCL-Q61); none: its
    /// type's.
    pub portrait: Option<u8>,
}

impl Leveled {
    /// Hero `hero`'s level-up `up` with the offer `chosen`, its class in `rules` and its own
    /// portrait by `observation`'s looks.
    fn of(
        up: LevelUp,
        chosen: Option<usize>,
        (observation, rules, hero): (&GameObservation, &GameRuleset, u16),
    ) -> Self {
        let class = class_of(rules, up.hero);
        let portrait = observation.hero_looks.of(hero, u16::from(up.hero)).portrait;
        Self {
            up,
            chosen,
            class,
            portrait,
        }
    }
}

/// A walk being read: its tiles, the points it left and the tiles explored before it.
struct Open {
    hero: u16,
    tiles: Vec<Pos>,
    points: Option<i32>,
    /// The points each step left, as its `HeroStepped` tells its owner (v112, MCL-Q39 (a)); none
    /// in a record of before.
    left: Vec<Option<i32>>,
    /// The hero's scouting radius ([`scouting`]).
    radius: i32,
    /// Whether the hero can still move then ([`Move::can_move`]).
    can_move: Option<bool>,
    /// The view's bits before it.
    before: Vec<WireU64>,
    end: Option<Pos>,
    /// The hero's steps the record tells (E24 M4 T6: [`Move::stops`]).
    steps: usize,
    sea: Option<Sea>,
    /// The record's number of its `GameEvents` whose `BattleStarted` began a battle (E24 M4 T5b1).
    battle: Option<u32>,
    /// The empty boats the viewer is told of since the walk before (E24 M4 T6, R3-3).
    boats: Vec<LiveBoat>,
    /// What its reveals (and those since the walk before) show of the map's objects (E24 M5 T8,
    /// R2-10).
    sighted: Sighted,
    /// Its hero flies ([`flies`]).
    flying: bool,
    /// Streamed step by step (`Walk`: L7, `super::steps`).
    stream: Option<Stream>,
}

/// The walks and turns of `loaded`'s record (the module's documentation), its map's art `art`
/// under `rules`; the game's templates `templates` (`Objects.txt`: since E24 M5 T9a a random
/// monster's picture a reveal shows, as `super::start`'s).
///
/// # Errors
/// [`Refused::NoStart`]; a path's tile off the map's positions ([`Refused::Line`]: the message's
/// line counted from the header's, blank lines left out).
pub fn played(
    loaded: &Loaded,
    art: Art<'_>,
    rules: &GameRuleset,
    templates: &[ObjectTemplate],
) -> Result<Played, Refused> {
    played_drawn(loaded, art, rules, (templates, None))
}

/// [`played`] with the towns' pictures `town_art` (`[map.towns]`; E24 M8 T9: a town a reveal shows,
/// one another player builds a Fort or a Capitol in, drawn by its view as a start's).
///
/// # Errors
/// As [`played`]'s.
pub fn played_drawn(
    loaded: &Loaded,
    art: Art<'_>,
    rules: &GameRuleset,
    (templates, town_art): (&[ObjectTemplate], Option<&TownArt>),
) -> Result<Played, Refused> {
    let by = changes::Drawing {
        rules,
        creatures: &loaded.creatures,
        templates,
        towns: town_art,
    };
    let mut observation = loaded.first()?.clone();
    // Play's art grows with what the reveals tell (E24 M8 T2b3b2), each told object's index for
    // good; a file's holds every object.
    let mut told: Option<ToldArt> = match art {
        Art::Told(told) => Some(told.clone()),
        Art::File(_) => None,
    };
    let file_art = art.map();
    let viewer = observation.adventure.viewer;
    // A record starts at the game's start (E24 M4 T6, R1-1): a viewer not acting there waits for
    // the player that acts, whose turn is under way.
    let waits = !observation
        .players
        .get(usize::from(viewer))
        .is_some_and(|p| p.acting);
    let mut moves = Vec::new();
    let mut ends = Vec::new();
    let mut turns = Vec::new();
    let mut open: Option<Open> = None;
    // The week's and the month's names and kinds as the start holds them (E24 L5).
    let mut week = (observation.week_name, observation.week.clone());
    let mut month = (observation.month_name, observation.month);
    let mut visits: Vec<Visit> = Vec::new();
    let mut took = Vec::new();
    let mut freed = Vec::new();
    let mut logs = Vec::new();
    let mut leaps: Vec<(usize, Leap)> = Vec::new();
    let mut sent = Vec::new();
    // Whether the last message told a jump with no walk under way: the reveal after it is the exit's.
    let mut leaping = false;
    // The visit the next events belong to (the last one, from its walk to another command), and
    // whether its army dialog is open (E24 M4 T6, R2-4).
    let mut visiting = false;
    let mut army = false;
    let mut levels = Vec::new();
    // The level-up opened and not answered yet (its place among `levels`).
    let mut pending = None;
    let mut walkers = Vec::new();
    let mut commands = Vec::new();
    let mut others = Vec::new();
    let acting = observation
        .players
        .iter()
        .position(|p| p.acting)
        .and_then(|p| u8::try_from(p).ok());
    let mut other: Option<OtherOpen> = acting.filter(|_| waits).map(|p| {
        let first = loaded.record.header.first;
        OtherOpen::new(&observation, p, first, loaded.live.is_none())
    });
    // The player whose turn began last (E24 M7, design-m7 §7.107), for the viewer's next start.
    let mut began = (other.as_ref()).map(|o| window_of(&observation, o.player));
    let mut last_began = Vec::new();
    // What is due at the next turn table (E24 M4 T6, R1-6: what a turn without a step in sight
    // told; since E24 M8 T9 what a new day tells), and what each table was given.
    let mut due = OtherEnd::default();
    let mut between = Vec::new();
    let mut lists = Vec::new();
    let mut towns = Vec::new();
    // The empty boats the viewer is told of with no walk of its open (E24 M4 T6, R3-3: a boat
    // built, a reveal's), the next walk's or the next table's, whichever comes first.
    let mut told_boats: Vec<LiveBoat> = Vec::new();
    // What the reveals with no walk open and no answer's show of the map's objects (E24 M5 T8,
    // R2-10), the next walk's; since E24 M8 T9 every told fact no walk has, the next walk's or the
    // next table's, whichever comes first, the viewer's own turns' apart too (`loose`). The
    // import's objects as a start pairs them with the map's.
    let mut told_sighted = Sighted::default();
    // What each cast's reveal told (E24 M6 T8, R4-3), and whether the last command is a cast.
    let mut casts: Vec<CastSeen> = Vec::new();
    let mut casting = false;
    let mut loose: Vec<Sighted> = Vec::new();
    // The table of the viewer's turn the last events started: what the reveal after them shows is
    // its start's (E24 M8 T9: a new day's Cover of Darkness).
    let mut starting: Option<usize> = None;
    // The visit whose decision is open as the record starts (E24 M8 T10): its answers and what they
    // tell are its own; a level-up of a battle the viewer defended (in another's turn) until it
    // closes.
    let mut came_back = false;
    if let Some((visit, up)) = open_visit(&observation, rules, &loaded.creatures) {
        pending = up.as_ref().map(|_| levels.len());
        army = matches!(observation.decision, Some(Decision::ArmyDialog { .. }));
        levels.extend(up);
        visits.push(visit);
        (visiting, came_back) = (true, waits);
    }
    let kept = super::kept(file_art);
    let shown: Vec<(u16, Pos)> = observation
        .adventure
        .heroes
        .iter()
        .filter_map(|h| tile(h.pos.x, h.pos.y, h.pos.level).map(|at| (h.id, at)))
        .collect();
    let known: Vec<u16> = shown.iter().map(|&(id, _)| id).collect();
    // The heroes come into sight since the start: those a reveal brought (E24 M5 T12a), since E24
    // M8 T5b3 those another player's turn brought too (`HeroSighted`), each with its look as it came
    // ([`OtherWalk::came`]), one of the start's again too (E24 L6).
    let mut looks: Vec<(u16, SeenHero)> = Vec::new();
    let slots = slots(&observation, viewer);
    // Whether the last command accepted is an answer that has begun no battle yet (E24 M4 T5b1).
    let mut answering = false;
    // The visit whose battle is under way (E24 M4 T5b2).
    let mut fighting: Option<usize> = None;
    // The visit whose battle ended and whose rest waits for the winner's level-ups (E24 M5 T6e2,
    // design §5.37: the engine gives a won guards' battle's reward, a mine's flag, a dwelling's
    // hire after them, GAM-DEC-007): its level-ups' answers' events are its battle's end's.
    let mut resting: Option<usize> = None;
    let mut rested = false;
    // The battles the viewer defends, and the one under way (E24 M5 T6c).
    let mut defended: Vec<Defended> = Vec::new();
    let mut defending: Option<usize> = None;
    // The visit whose battle (or its rest) the last `GameEvents` ended (E24 M8 T3d): the
    // `GameArmies` after it tell its hero's army.
    let mut armied: Option<usize> = None;
    // What each of the viewer's turns' starts fired (E24 M7 T6c4), and the game's start (T8b).
    let mut fired = Vec::new();
    // Its first turn, once it started: the game's first human's (none of an earlier colour).
    let mut first_day = None;
    let first = observation.players.iter().position(|player| player.human);
    let mut begun = !waits || first != Some(usize::from(viewer));
    let mut left = Vec::new();
    let mut lost = Vec::new();
    // The objects added in play to a map's file's (E24 L12).
    let mut grown = Vec::new();
    let mut opening_fired = Vec::new();
    // The gains' combination questions (E24 M6 T6h): SoD's (`hero_give_artifact` 0x4E30AB), a
    // record's file's.
    let mut gains = (loaded.file.as_ref())
        .filter(|file| file.raw.header.version == h3_map::model::Version::Sod)
        .map(|_| Gains::default());
    let messages = resume::parts(&loaded.record.messages);
    for (i, message) in messages.iter().map(|(i, m)| (*i, &**m)).skip(1) {
        let art = told.as_ref().map_or(file_art, |t| &t.art);
        match message {
            // The walk's own stop (L7): what its steps tell goes on.
            ServerMessage::GameAccepted {
                command:
                    GameCommand::Answer {
                        answer: Answer::Stop {},
                    },
                ..
            } if (open.as_mut().and_then(|w| w.stream.as_mut())).is_some_and(Stream::stop) => {}
            ServerMessage::GameAccepted { command, .. } => {
                starting = None;
                close(
                    &mut open,
                    &observation,
                    (art, &visits),
                    (&mut moves, &mut ends, &mut walkers),
                );
                // A battle's command takes none of the map's time (E24 M4 T6, the reviewer's
                // R5-6): the battle is handed over whole, or not at all.
                if !in_battle(command) {
                    commands.push(command_of(command));
                }
                answering = matches!(command, GameCommand::Answer { .. });
                // A level-up's answer (or the army dialog the rest opened) keeps the rest going:
                // its events (the next batch) the rest's.
                let levelling = matches!(
                    command,
                    GameCommand::Answer {
                        answer: Answer::LevelUp { .. }
                    }
                ) || (army && matches!(command, GameCommand::Manage { .. }));
                resting = resting.filter(|_| levelling);
                rested = resting.is_some();
                casting = told.is_some() && matches!(command, GameCommand::Cast { .. });
                if casting {
                    casts.push(CastSeen::default());
                }
                match command {
                    // A flight with its stop (E12 T39, ADV-MOV-016, v153) is drawn as a walk.
                    GameCommand::Adventure {
                        command:
                            command @ (AdventureCommand::MoveHero { hero, path }
                            | AdventureCommand::Walk { hero, path, .. }
                            | AdventureCommand::FlyTo { hero, path, .. }),
                    } => {
                        let tiles = path[..steps(command, path.len())]
                            .iter()
                            .map(|p| tile(p.x, p.y, p.level))
                            .collect::<Option<Vec<_>>>()
                            .ok_or_else(|| {
                                Refused::Line(i + 2, "a path's tile off the map".into())
                            })?;
                        visiting = match tiles.last() {
                            Some(&at) => {
                                let (hero_type, held) =
                                    held(&observation, *hero, &loaded.creatures);
                                visits.push(Visit {
                                    decision: None,
                                    at,
                                    walk: moves.len(),
                                    hero: *hero,
                                    hero_type,
                                    held,
                                    levels: Vec::new(),
                                    events: Vec::new(),
                                    answers: Vec::new(),
                                    revealed: Vec::new(),
                                    battle: None,
                                    flag: None,
                                    scholar: None,
                                    errand: None,
                                });
                                true
                            }
                            None => false,
                        };
                        open = Some(Open {
                            hero: *hero,
                            tiles,
                            points: None,
                            left: Vec::new(),
                            radius: scouting(&observation, *hero, rules),
                            can_move: None,
                            before: observation.adventure.explored.clone(),
                            end: None,
                            steps: 0,
                            sea: None,
                            battle: None,
                            boats: core::mem::take(&mut told_boats),
                            sighted: core::mem::take(&mut told_sighted),
                            flying: flies(&observation, *hero, rules),
                            stream: matches!(command, AdventureCommand::Walk { .. })
                                .then(Stream::default),
                        });
                    }
                    GameCommand::Answer { answer } => {
                        if let Some(visit) = visits.last_mut().filter(|_| visiting) {
                            visit.answers.push((*answer, Vec::new()));
                            visit.revealed.push((Vec::new(), Sighted::default()));
                        }
                    }
                    // Space's visit again of the entered object under the hero (E24 M5 T4b,
                    // ADV-TEL-008): a visit on its tile with no walk of its own, keyed past the
                    // walks ([`REVISIT`]: its find told by the host at Space, never at a walk's
                    // end), each by its own count (E24 M5 T8, F3, R3-2).
                    GameCommand::Adventure {
                        command: AdventureCommand::Revisit { hero },
                    } => {
                        let at = observation
                            .adventure
                            .heroes
                            .iter()
                            .find(|h| h.id == *hero)
                            .and_then(|h| tile(h.pos.x, h.pos.y, h.pos.level));
                        visiting = at.is_some_and(|at| {
                            let (hero_type, held) = held(&observation, *hero, &loaded.creatures);
                            // (One that goes on after a guard's is no revisit of its own.)
                            let own = |v: &&Visit| v.walk >= REVISIT && !follows(v.walk);
                            let before = visits.iter().filter(own).count();
                            visits.push(Visit {
                                decision: None,
                                at,
                                walk: REVISIT + before,
                                hero: *hero,
                                hero_type,
                                held,
                                levels: Vec::new(),
                                events: Vec::new(),
                                answers: Vec::new(),
                                revealed: Vec::new(),
                                battle: None,
                                flag: None,
                                scholar: None,
                                errand: None,
                            });
                            true
                        });
                    }
                    // The visit's army dialog's commands (E24 M4 T6, R2-4: a reward's creatures
                    // with no room, GAM-DEC-004): the visit goes on to the dialog's close and what
                    // follows it (the reward's experience, its level-ups).
                    GameCommand::Manage { .. } if army => {}
                    _ => visiting = false,
                }
                if let Some(gains) = &mut gains {
                    let k = visits.len();
                    let visit = (visits.last().filter(|_| visiting))
                        .map(|v| (k - 1, v.hero, v.answers.len()));
                    gains.command(command, visit, (&observation, rules.core()));
                }
            }
            ServerMessage::GameEvents { n, events } => {
                // A streamed walk's step, or its end (L7): its own opening and close are no visit's.
                let closed = open.as_mut().and_then(|walk| walk.command(events));
                leaping = false;
                // The visit that goes on after its guard's (E24 L4): one of its own.
                let next = resume::next(events, &visits, (&observation, &loaded.creatures));
                let resumed = next.is_some();
                if resumed {
                    visits.extend(next);
                    (visiting, resting) = (true, None);
                }
                // A visit's events, their creatures by the original's numbers (E24 M5 T4c).
                if let Some(visit) = visits.last_mut().filter(|_| visiting) {
                    let own = |&(k, e): &(usize, &GameEvent)| {
                        Some(k) != closed && !matches!(e, GameEvent::WalkOpened { .. })
                    };
                    let numbered = (events.iter().enumerate().filter(own))
                        .map(|(_, e)| loaded.creatures.event(e));
                    match visit.answers.last_mut() {
                        Some((_, after)) => after.extend(numbered),
                        None => visit.events.extend(numbered),
                    }
                }
                // The view before a Prison's visit that frees its prisoner (E24 L1).
                let jailed = (visiting && frees(events, viewer)).then(|| observation.clone());
                // The viewer's turn's start (E24 M4 T4b2): its table once the batch is folded (the
                // engine tells the heroes' new points after `TurnStarted`: `game-boats` at 1460).
                let mut starts = false;
                // Where its start's events begin, and the view before them (E24 M7 T6c4).
                let mut started = None;
                // What this machine's host shows of a computer's command before it (E24 L6).
                let host = loaded.live.as_ref().and_then(|live| live.turn_at(*n));
                let garrison = host.is_some_and(|host| host.garrison);
                if let Some(o) = &mut other {
                    o.command(*n);
                    if let Some(host) = host {
                        host.glass.iter().for_each(|&level| o.glass(level));
                        for hero in &host.chosen {
                            let look = |hero: u16| looks.iter().find(|(id, _)| *id == hero);
                            let came = |hero: u16| look(hero).map(|&(_, look)| look);
                            let shown = hero.filter(|h| known.contains(h) || came(*h).is_some());
                            o.choose(shown.map(|hero| (hero, came(hero))));
                        }
                    }
                }
                starting = None;
                let mut own_told = Sighted::default();
                // A server's default at a level-up's run-out (E24 M8 T6b3) is no command of the
                // viewer's: its level opens the batch, the rest's as after an answer (E24 M7's
                // review, item 3, design-m7 §7.106: the reward's boxes were lost).
                if pending.is_some()
                    && matches!(events.first(), Some(GameEvent::LevelGained { .. }))
                {
                    rested = resting.is_some();
                }
                // A visit's battle ended (E24 M4 T5b2): its result and its effects on the map.
                let mut ended = None;
                if let Some(k) = fighting
                    && let Some(end) = events
                        .iter()
                        .position(|e| matches!(e, GameEvent::BattleEnded { .. }))
                    && let Some(battle) = visits.get_mut(k).and_then(|v| v.battle.as_mut())
                {
                    // Its creatures by the original's numbers (E24 M5 T6e2: a bank's joined).
                    battle.ended = events[end..]
                        .iter()
                        .map(|e| loaded.creatures.event(e))
                        .collect();
                    fighting = None;
                    ended = Some(k);
                    resting = Some(k);
                } else if let Some(k) = resting.filter(|_| core::mem::take(&mut rested))
                    && let Some(battle) = visits.get_mut(k).and_then(|v| v.battle.as_mut())
                {
                    // Its rest after a level-up's answer (E24 M5 T6e2): the reward's events.
                    battle
                        .ended
                        .extend(events.iter().map(|e| loaded.creatures.event(e)));
                    ended = Some(k);
                }
                // A battle the viewer defends ended (E24 M5 T6c): its winner and what its end
                // changes on the map; the batch's level-ups its own.
                let mut defence = None;
                if let Some(k) = defending
                    && let Some(end) = events
                        .iter()
                        .position(|e| matches!(e, GameEvent::BattleEnded { .. }))
                    && let Some(battle) = defended.get_mut(k)
                {
                    defence_ended(battle, &events[end..], &observation);
                    defending = None;
                    defence = Some(k);
                }
                // (The same frames tell the army of a visit gone on.)
                armied = ended.or(armied.filter(|_| resumed));
                // The visit the batch's level-ups and army dialog are of (E24 M4 T6, R2-3, R2-4):
                // the one under way, else the one whose battle the batch ends.
                let owner = if visiting {
                    visits.len().checked_sub(1)
                } else {
                    ended
                };
                // An offer accepted: a boat built with it is its visit's answer's (E24 M6 T9).
                let accepted = (events.iter())
                    .any(|e| matches!(e, GameEvent::OfferAnswered { accepted: true, .. }));
                for (k, event) in events.iter().enumerate() {
                    match event {
                        GameEvent::ArmyDialogOpened { .. } => army = owner.is_some(),
                        GameEvent::DecisionClosed { .. } => army = false,
                        // The visit's flag (E24 M4 T6, the reviewers' R3-1, R3-4): the record
                        // names its owner by its player id, the map draws its colour.
                        GameEvent::Adventure {
                            event: AdventureEvent::ObjectFlagged { owner: player, .. },
                        } => {
                            if let Some(visit) = owner.and_then(|k| visits.get_mut(k)) {
                                visit.flag.get_or_insert(colour(&observation, *player));
                            }
                        }
                        _ => {}
                    }
                    // What it takes away, by the view before it (E24 M8 T9).
                    let leaves = leaver(&observation, event);
                    let hidden = hides(&observation, event, garrison);
                    let picture = town_art.and_then(|art| town_picture(&observation, event, art));
                    observation.fold(event);
                    // A level-up's facts with the event folded (E24 M6 T3a, MCL-Q66: a
                    // `LevelGained`'s skill at the level the hero's details hold after it).
                    let leveled = levels.len();
                    level(&mut levels, &mut pending, (&observation, rules), event);
                    if levels.len() > leveled {
                        if let Some(visit) = owner.and_then(|k| visits.get_mut(k)) {
                            visit.levels.push(leveled);
                        } else if let Some(battle) = defence.and_then(|k| defended.get_mut(k)) {
                            battle.levels.push(leveled);
                        }
                    }
                    if let (Some(o), GameEvent::Adventure { event }) = (&mut other, event) {
                        // A hero another player's turn brings into sight (E24 M8 T5b3, MCL-Q53
                        // (a)): its look as the fold took it, the last one told (E24 M8 T9).
                        if let AdventureEvent::HeroSighted {
                            hero, boat, facing, ..
                        } = event
                        {
                            o.sighted = Some((*hero, *boat, Facing::from_number(*facing)));
                            let heroes = observation.adventure.heroes.iter();
                            let came: Vec<MapHero> =
                                heroes.filter(|h| h.id == *hero).cloned().collect();
                            let came = looks_of(&came, &observation, rules);
                            changes::look(&mut looks, &came);
                        }
                        let seen = Seen {
                            known: &known,
                            looks: &looks,
                            observation: &observation,
                            rules,
                            levels: host.map_or(&[], |host| &host.steps),
                        };
                        // (One hidden leaves with what the command told of the map: below.)
                        if !hidden {
                            other_event(o, event, &seen);
                        }
                    } else if let GameEvent::Adventure {
                        event: AdventureEvent::BoatBuilt { tile: at, .. },
                    } = event
                    {
                        // A boat the viewer built (E24 M4 T6, R3-3): the open walk's, else the
                        // next walk's or table's; a Shipyard's dialog's Build puts its own on its
                        // tile (`visits::told`, E24 M6 T9).
                        let boat = built(&observation, *at).filter(|_| !accepted);
                        match open.as_mut() {
                            Some(walk) => walk.boats.extend(boat),
                            None => told_boats.extend(boat),
                        }
                    }
                    // What it tells of the map besides (E24 M8 T9, `super::changes`): in another
                    // player's turn at its place there, in the viewer's own the message's, else (a
                    // new day's) the next table's.
                    let mut facts = Sighted::default();
                    let changed = !matches!(event, GameEvent::TownChanged { .. })
                        || town_art.and_then(|art| town_picture(&observation, event, art))
                            != picture;
                    let walked = matches!(
                        event,
                        GameEvent::Adventure {
                            event: AdventureEvent::ObjectFlagged { .. }
                                | AdventureEvent::ObjectRemoved { .. }
                        }
                    );
                    if changed && !(walked && other.is_some()) {
                        let find = |object_type: u16, anchor: WirePos| {
                            let file = loaded.file.as_ref();
                            let mut objects = file.map_or(&[][..], |f| &f.setup.map.objects).iter();
                            let k = objects.position(|e| super::is_at(e, object_type, anchor));
                            k.and_then(|k| kept.get(k).copied())
                        };
                        let coloured = |player: u8| Some(colour(&observation, player));
                        let at: (changes::Find<'_>, changes::Colour<'_>) = (&find, &coloured);
                        let growing = match told.as_mut() {
                            Some(told) => changes::Growing::Told(told),
                            None => changes::Growing::File {
                                art: file_art,
                                grown: &mut grown,
                            },
                        };
                        changes::object_told(event, &observation, growing, at, by, &mut facts);
                    }
                    if let Some(id) = changes::arrival(event) {
                        let heroes = observation.adventure.heroes.iter();
                        let came: Vec<MapHero> = (heroes)
                            .filter(|h| h.id == id && h.owner != viewer)
                            .cloned()
                            .collect();
                        let came = looks_of(&came, &observation, rules);
                        changes::look(&mut looks, &came);
                        facts.heroes.extend(came.iter().map(|&(_, seen)| seen));
                    }
                    let removed = matches!(
                        event,
                        GameEvent::Adventure {
                            event: AdventureEvent::HeroRemoved { .. }
                        }
                    );
                    facts
                        .lost
                        .extend(leaves.filter(|_| hidden || !(removed && other.is_some())));
                    if !facts.is_empty() {
                        match &mut other {
                            Some(o) => o.end().told.add(facts),
                            None if !starts && plays(&observation, viewer) => own_told.add(facts),
                            None => due.told.add(facts),
                        }
                    }
                    match event {
                        // The viewer's walk began a battle (E24 M4 T5b1, design §5.20): its end
                        // hands the battle over; an answer's, the box it closes. Since E24 M8
                        // T6c (design-m8 §8.39) a hidden one's boxes over the map.
                        GameEvent::BattleStarted {
                            tile: at,
                            heroes,
                            hidden,
                        } => {
                            // The visit's battle (E24 M4 T5b2): its end's events kept below.
                            if visiting && let Some(visit) = visits.last_mut() {
                                visit.battle = Some(Battled {
                                    started: *n,
                                    ended: Vec::new(),
                                    tile: tile(at.x, at.y, at.level),
                                    guards: None,
                                    defender: heroes[1],
                                    army: None,
                                    hidden: *hidden,
                                });
                                fighting = Some(visits.len() - 1);
                            }
                            if let Some(walk) = open.as_mut() {
                                walk.battle.get_or_insert(*n);
                            } else if let Some(o) = &mut other {
                                // A battle the viewer defends (E24 M5 T6c, design §5.34): in
                                // another player's turn (none of the viewer's answers begins
                                // it: a level-up of an earlier one answered), its end read
                                // below. Since E24 M8 T6b1 its place in its attacker's walk.
                                answering = false;
                                defending = Some(defended.len());
                                let (walk, moves) = o.attack(heroes[0]);
                                defended.push(Defended {
                                    player: o.colour,
                                    started: *n,
                                    tile: tile(at.x, at.y, at.level),
                                    hero: heroes[1],
                                    winner: None,
                                    lost: Vec::new(),
                                    flagged: Vec::new(),
                                    levels: Vec::new(),
                                    walk,
                                    moves,
                                    turn: turns.len(),
                                    hidden: *hidden,
                                });
                            } else if core::mem::take(&mut answering) {
                                commands.push(Command::Battle(*n));
                            }
                        }
                        GameEvent::Adventure {
                            event:
                                AdventureEvent::HeroStepped {
                                    hero, to, points, ..
                                },
                        } => {
                            if let Some(walk) = open.as_mut().filter(|w| w.hero == *hero) {
                                walk.end = to.and_then(|to| tile(to.x, to.y, to.level));
                                walk.steps += 1;
                                let left = points.map(|p| i32::try_from(p).unwrap_or(i32::MAX));
                                walk.left.push(left);
                            }
                        }
                        GameEvent::Adventure {
                            event:
                                AdventureEvent::MovementChanged {
                                    hero,
                                    movement,
                                    can_move,
                                    ..
                                },
                        } => {
                            if let Some(walk) = open.as_mut().filter(|w| w.hero == *hero) {
                                walk.points = Some(i32::try_from(*movement).unwrap_or(i32::MAX));
                                walk.can_move = Some(*can_move);
                            }
                        }
                        GameEvent::Adventure {
                            event: AdventureEvent::Boarded { hero, boat, .. },
                        } => {
                            if let Some(walk) = open.as_mut().filter(|w| w.hero == *hero) {
                                walk.sea = Some(Sea::Board(*boat));
                            }
                        }
                        GameEvent::Adventure {
                            event:
                                AdventureEvent::Landed {
                                    hero,
                                    boat,
                                    at,
                                    facing,
                                },
                        } => {
                            if let Some(walk) = open.as_mut().filter(|w| w.hero == *hero) {
                                walk.sea = landed(*at, *boat, *facing).or(walk.sea);
                            }
                        }
                        // Told where the player acts alone (A-55, the rule's GAM-END-002).
                        GameEvent::LastTownLost { player }
                            if *player == viewer && other.is_none() =>
                        {
                            lost.push((turns.len(), moves.len() + usize::from(open.is_some())));
                        }
                        GameEvent::WeekStarted {
                            week: _,
                            kind,
                            name,
                        } => week = (*name, kind.clone()),
                        GameEvent::MonthStarted {
                            month: _,
                            kind,
                            name,
                        } => month = (*name, *kind),
                        GameEvent::TurnStarted { player } if *player == viewer => {
                            starts = true;
                            started = Some((k, observation.clone()));
                        }
                        GameEvent::TurnStarted { player } => {
                            let recorded = loaded.live.is_none();
                            other = Some(OtherOpen::new(&observation, *player, *n, recorded));
                            began = Some(window_of(&observation, *player));
                        }
                        GameEvent::TurnEnded { player } => {
                            if let Some(o) = other.take_if(|o| o.player == *player) {
                                if !o.seen() {
                                    // Nothing in sight but what it told: the next table's.
                                    let ends = o.walks.into_iter().flat_map(|w| w.ends);
                                    ends.for_each(|end| extend(&mut due, end));
                                } else {
                                    let art = told.as_ref().map_or(file_art, |t| &t.art);
                                    turns.push(computer_turn(
                                        &observation,
                                        loaded,
                                        art,
                                        rules,
                                        (&week, month),
                                        (o.colour, heroes_of(&o.walks)),
                                    ));
                                    lists.push(list(&observation, viewer));
                                    towns.push(Vec::new());
                                    // What came before it at its start (R1-6); the boats told
                                    // meanwhile (R3-3).
                                    due.boats.append(&mut told_boats);
                                    before(&mut due, &mut told_sighted);
                                    give(&mut between, &mut due, turns.len());
                                    others.push(o.turn(turns.len() - 1, false));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                // What its object is known to hold now, where the walk came to it (E24 L1).
                if let Some(visit) = visits.last_mut().filter(|_| visiting) {
                    let came = (open.as_ref()).is_none_or(|w| w.steps + 1 >= w.tiles.len());
                    let taught = came.then(|| taught(&observation, visit.at, &loaded.creatures));
                    visit.held.taught = taught.or(visit.held.taught);
                }
                // The quest object it told of, as the view knows it now (E24 L9b).
                if let Some(visit) = visits.last_mut().filter(|_| visiting) {
                    let told = || Errand::told(events, &observation, &loaded.creatures);
                    visit.errand = visit.errand.take().or_else(told);
                }
                // A meeting's lessons, by both heroes' details after them (E24 M6 T8, R3-4).
                if let Some(visit) = visits.last_mut().filter(|_| visiting) {
                    let taught = scholar::of(&observation, events, rules);
                    visit.scholar = visit.scholar.take().or(taught);
                }
                // A town the batch's visit took, with what the batch told of it (E24 M8 T10).
                let taken = events.iter().find_map(|e| match e {
                    GameEvent::Adventure {
                        event: AdventureEvent::TownCaptured { town, owner, .. },
                    } if *owner == viewer => Some(*town),
                    _ => None,
                });
                if let (Some(town), Some(visit)) = (taken, owner.and_then(|k| visits.get(k))) {
                    let art = told.as_ref().map_or(file_art, |t| &t.art);
                    let picks = loaded.live.as_ref().and_then(|l| l.picks);
                    let town = observation.towns.iter().find(|t| t.town == town);
                    let town =
                        town.and_then(|t| panels::town_listed(t, art, picks, &loaded.creatures));
                    took.extend(town.map(|town| (visit.walk, town)));
                }
                // The visit's own batch's, or its battle's end's (a hero beaten on the exit).
                if let Some(visit) = owner.and_then(|k| visits.get(k))
                    && let Some(to) = leap(visit.hero, events)
                {
                    let leap = Leap {
                        to,
                        revealed: Vec::new(),
                        sighted: Sighted::default(),
                        army: [None; 7],
                    };
                    leaps.push((visit.walk, leap));
                    leaping = open.is_none();
                    // Where its walk leaves it (a record's next one starts there): the one under
                    // way, else (a battle's end) its own; Space's visit has none.
                    if visit.walk >= REVISIT {
                        sent.push((moves.len(), visit.hero, to));
                    } else if let Some(walk) = &mut open {
                        walk.end = Some(to);
                    } else {
                        // (A visit that goes on after its guard's: that walk's.)
                        let end = ends.get_mut(visit.walk % FOLLOWS);
                        end.into_iter().for_each(|end| *end = Some(to));
                    }
                }
                if let (Some(jailed), Some(visit)) = (jailed, visits.last()) {
                    let art = told.as_ref().map_or(file_art, |t| &t.art);
                    let views = (&jailed, &observation);
                    let after = after::freed(views, art, (rules, &loaded.creatures));
                    freed.push((visit.walk, Arc::new(after)));
                }
                if starts {
                    let art = told.as_ref().map_or(file_art, |t| &t.art);
                    let (table, chosen) = turn(&observation, loaded, art, rules, &week, month);
                    turns.push(table);
                    towns.push(chosen);
                    // What its start fired (E24 M7 T6c4, design-m7 §7.49).
                    let told_by = loaded.live.as_ref();
                    let picks = told_by.and_then(|l| l.picks);
                    let lent = told_by.map_or(&[][..], |l| l.lent_at(*n));
                    let numbers = (rules, &loaded.creatures);
                    for event in started.iter().flat_map(|(k, _)| &events[*k..]) {
                        if let GameEvent::DaysLeft { player, days } = event
                            && *player == viewer
                        {
                            left.push((turns.len() - 1, *days));
                        }
                    }
                    if !core::mem::replace(&mut begun, true) && observation.day == 1 {
                        first_day = Some(turns.len() - 1);
                    }
                    fired.extend(started.take().map(|(k, before)| {
                        let from = (picks, lent);
                        let of = town::fired::of(&events[k..], &before, art, numbers, from);
                        (turns.len() - 1, of)
                    }));
                    last_began.extend(began.take().map(|w| (turns.len() - 1, w)));
                    lists.push(list(&observation, viewer));
                    due.boats.append(&mut told_boats);
                    before(&mut due, &mut told_sighted);
                    give(&mut between, &mut due, turns.len());
                    starting = turns.len().checked_sub(1);
                }
                if !own_told.is_empty() {
                    told_sighted.add(own_told.clone());
                    loose.push(own_told);
                }
                if came_back && observation.decision.is_none() {
                    (visiting, came_back) = (false, false);
                }
            }
            ServerMessage::GameReveal { n, reveal } => {
                // An answer's reveal (E24 M5 T4c: a Cartographer's map), kept by its answer.
                let answered = visits
                    .last_mut()
                    .filter(|v| visiting && open.is_none() && !v.answers.is_empty());
                let before = observation.adventure.explored.clone();
                // What it shows of the map's objects (E24 M5 T8, R2-10): the answer's, else the
                // open walk's, else the next walk's (as its boats).
                let file =
                    (loaded.file.as_ref()).map(|file| ((file, file_art, &kept[..]), &mut grown));
                let mut sighted = revealed(
                    reveal,
                    &mut observation,
                    (told.as_mut(), file),
                    &mut looks,
                    by,
                )?;
                let art = told.as_ref().map_or(file_art, |t| &t.art);
                // The empty boats it shows (E24 M4 T6, the reviewer's R3-3): the open walk's, else
                // the next walk's or table's.
                let boats = reveal.adventure.boats.iter().filter_map(live_boat);
                match (open.as_mut(), casts.last_mut().filter(|_| casting)) {
                    (Some(walk), _) => walk.shown(boats.collect(), sighted),
                    // A cast's own (E24 M6 T8, R4-3): neither the next walk's nor told apart.
                    (None, Some(cast)) => {
                        cast.boats.extend(boats);
                        cast.sighted.add(sighted);
                    }
                    // No walk's: its tiles with the rest (E24 M8 T9, R3-1).
                    (None, None) => {
                        let tiles = explored_since(&observation, art, &before);
                        if let Some((kept, shown)) = answered.and_then(|v| v.revealed.last_mut()) {
                            kept.extend(&tiles);
                            shown.add(sighted.clone());
                        }
                        if let Some((_, leap)) = leaps.last_mut().filter(|_| leaping) {
                            leap.revealed.extend(&tiles);
                            leap.sighted.add(sighted.clone());
                        }
                        sighted.explored = tiles;
                        sighted.boats.extend(boats);
                        match (&mut other, starting) {
                            // Another player's turn's, an end of its own: its message comes after
                            // the command's events, which a live view may have taken already.
                            (Some(o), _) => {
                                o.command(*n);
                                o.aside().told.add(sighted);
                            }
                            (None, Some(table)) => at_table(&mut between, table, sighted),
                            (None, None) => {
                                told_sighted.add(sighted.clone());
                                loose.push(sighted);
                            }
                        }
                    }
                }
            }
            // E24 M8 T3a (v123): the viewer's decision as the session told it, its view whole.
            ServerMessage::GameDecision { decision, .. } => {
                observation.decision_told(decision.as_ref());
                // A quest's question's own text and experience (E24 L9b).
                let mut asked = visits.last_mut().and_then(|v| v.errand.as_mut());
                if let (Some(errand), Some(decision)) = (&mut asked, decision) {
                    errand.offered(decision);
                }
                // The question its visit's command opened (E24 L12).
                let asks = (visits.last_mut())
                    .filter(|v| visiting && v.answers.is_empty() && v.decision.is_none());
                if let Some((visit, decision)) = asks.zip(decision.as_ref()) {
                    visit.decision = Some(loaded.creatures.decision(decision));
                }
            }
            // E24 M8 T3c (v127): its own heroes' facts as the session told them.
            ServerMessage::GameFacts { facts, .. } => observation.facts_told(facts),
            // E24 M8 T3d (v129): its own heroes' armies as the session told them; a visit's hero's
            // after the battle the last batch ended, its battle's.
            ServerMessage::GameArmies { armies, .. } => {
                observation.armies_told(armies);
                let fought = (armied.and_then(|k| visits.get_mut(k)))
                    .filter(|v| armies.iter().any(|a| a.hero == v.hero))
                    .and_then(|v| v.battle.as_mut().map(|battle| (v.hero, battle)));
                if let Some((hero, battle)) = fought {
                    battle.army = Some(held(&observation, hero, &loaded.creatures).1.army);
                }
            }
            // E24 M8 T3e1 (v130): its own heroes' details as the session told them (a new day's
            // spell points, an added artifact's place, a level-up's offered levels).
            ServerMessage::GameDetails { details, .. } => {
                observation.details_told(details);
                let begun = starting.and_then(|turn| turns.get_mut(turn));
                begun
                    .into_iter()
                    .for_each(|turn| panels::mana_told(turn, &observation));
                if let Some(gains) = &mut gains {
                    gains.details(&observation, rules.core());
                }
            }
            // E12 T17 (v136): its quest log as the session told it, whole.
            ServerMessage::GameQuests { quests, .. } => {
                observation.quests_told(quests);
                // The last visit's (E24 L9b): its quest, its log's button after it. In another
                // player's turn (a quest of the log completed there) the walk's to come: the last
                // visit left the button as it was.
                let key = match (&other, visits.last_mut()) {
                    (Some(_), _) => Some(moves.len()),
                    (None, visit) => visit.map(|visit| {
                        let log = |errand: &mut Errand| errand.log(&observation, &loaded.creatures);
                        visit.errand.iter_mut().for_each(log);
                        visit.walk
                    }),
                };
                logs.extend(key.map(|key| (key, crate::quest_log::lists(&observation.quests))));
            }
            // The game's start's events (E24 M7 T8b, `MCL-STUB-8` lifted): told, not folded (the
            // snapshot shows what they made).
            ServerMessage::GameStartEvents { n, events } => {
                let live = loaded.live.as_ref();
                let from = (
                    live.and_then(|l| l.picks),
                    live.map_or(&[][..], |l| l.lent_at(*n)),
                );
                let numbers = (rules, &loaded.creatures);
                opening_fired = town::fired::of(events, &observation, art, numbers, from);
            }
            // (A streamed walk's stop alone is its owner's to give until its end, L7.)
            ServerMessage::GameTurn { .. } => {
                if let Some(over) = open.take_if(|walk| !walk.goes_on()) {
                    visiting &= !unvisited(&over, &mut visits, visiting);
                    close(
                        &mut Some(over),
                        &observation,
                        (art, &visits),
                        (&mut moves, &mut ends, &mut walkers),
                    );
                }
            }
            ServerMessage::GameSnapshot {
                observation: snapshot,
                ..
            } => {
                let before = core::mem::replace(&mut observation, snapshot.clone());
                // A later snapshot's objects not told before (E24 M8 T2b3b2, *provisional*), the
                // next walk's as a reveal's with no walk open.
                if let Some(t) = told.as_mut() {
                    let new = t.view(&observation.adventure).map_err(Refused::Told)?;
                    changes::resolve_dwellings(t, new.start, by);
                    let added = changes::add_missing(t, &observation.adventure.objects, by);
                    if !(new.is_empty() && added.is_empty()) {
                        let none = vec![false; t.art.objects.len()];
                        let first = new.start;
                        let fresh: Vec<Object> = (observation.adventure.objects.iter())
                            .filter(|o| t.find(o, &none).is_some_and(|i| i >= first))
                            .cloned()
                            .collect();
                        let seen = (&observation, &fresh[..]);
                        let explored = &before.adventure.explored;
                        let sighted = super::sighted_told((t, first), by, seen, explored);
                        told_sighted.add(Sighted { added, ..sighted });
                    }
                }
            }
            // A visit's battle's first snapshot (E24 M5 T6e3, design §5.37): its guards.
            ServerMessage::Snapshot {
                observation: battle,
                ..
            } => {
                if let Some(b) = fighting
                    .and_then(|k| visits.get_mut(k))
                    .and_then(|v| v.battle.as_mut())
                {
                    b.guards = b.guards.or_else(|| guards(battle, &loaded.creatures));
                }
            }
            _ => {}
        }
    }
    let art = told.as_ref().map_or(file_art, |t| &t.art);
    let walking = open.as_ref().filter(|w| w.goes_on()).map(|w| w.hero);
    if let Some(walk) = &open {
        unvisited(walk, &mut visits, visiting);
    }
    close(
        &mut open,
        &observation,
        (art, &visits),
        (&mut moves, &mut ends, &mut walkers),
    );
    // A visit of a walk stopped on the way (E24 M4 T6: an event, a guard's battle) is where the
    // walk stopped, not at its path's last tile.
    for visit in &mut visits {
        if let (Some(walk), Some(&Some(end))) = (moves.get(visit.walk), ends.get(visit.walk))
            && walk.stops.is_some()
            && !walk.beside()
        {
            visit.at = end;
        }
    }
    // A turn under way at the record's end (E24 M4 T6, R1-1): its walks so far, no end.
    if let Some(o) = other {
        due.boats.append(&mut told_boats);
        before(&mut due, &mut told_sighted);
        turns.push(computer_turn(
            &observation,
            loaded,
            art,
            rules,
            (&week, month),
            (o.colour, heroes_of(&o.walks)),
        ));
        lists.push(list(&observation, viewer));
        towns.push(Vec::new());
        give(&mut between, &mut due, turns.len());
        others.push(o.turn(turns.len() - 1, true));
    }
    Ok(Played {
        loose,
        moves,
        ends,
        turns,
        lists,
        towns,
        waits,
        visits,
        took,
        freed,
        logs,
        leaps,
        sent,
        levels,
        walkers,
        commands,
        others,
        shown,
        slots,
        between,
        defended,
        names: super::hero_names(&observation),
        walker: (walking.zip(told.clone()))
            .map(|(hero, told)| Walker::new(hero, told, observation, looks)),
        told,
        fired,
        first_day,
        before: last_began,
        left,
        lost,
        grown,
        opening_fired,
        gains: gains.map(|g| g.found).unwrap_or_default(),
        casts,
    })
}

/// Whether the viewer's hero `hero` flies as its step sounds test it (E24 M6 T8, R4-5, design-m6
/// §6.51: `hero_move_loop` 0x407CCB, `hero_move_step` 0x481351): Fly's level on for the day
/// (+0x112) or Angel Wings worn (by `rules`: a worn artifact, or a part of one, that flies), on
/// land; in a boat the water's own sound.
fn flies(observation: &GameObservation, hero: u16, rules: &GameRuleset) -> bool {
    lifted(
        (observation, hero, rules),
        |spells| spells.fly.is_some(),
        |e| matches!(e, HeroEffect::Flying { .. }),
    )
}

/// Whether the original cuts the walks of the viewer's hero `hero` to the steps its points pay
/// (`hero_move_loop` 0x407D53 to 0x407D9E; E24 M8, MCL-Q189 (a), [`crate::reach::Reach::cut`]): one
/// that flies or walks on water (+0x112, +0x116, Angel Wings, the Boots of Levitation), on land.
#[must_use]
pub fn cut(observation: &GameObservation, hero: u16, rules: &GameRuleset) -> bool {
    lifted(
        (observation, hero, rules),
        |spells| spells.fly.is_some() || spells.water_walk.is_some(),
        |e| {
            matches!(
                e,
                HeroEffect::Flying { .. } | HeroEffect::WaterWalking { .. }
            )
        },
    )
}

/// Whether the viewer's hero `hero`, on land, has one of the day's spells `on` or wears an artifact
/// (or a part of one) with an effect `by`.
fn lifted(
    (observation, hero, rules): (&GameObservation, u16, &GameRuleset),
    on: impl Fn(&DaySpells) -> bool,
    by: impl Fn(&CompiledHeroEffect) -> bool,
) -> bool {
    let core = rules.core();
    let gives = |id: ArtifactTypeId| core.artifact(id).is_some_and(|a| a.effects.iter().any(&by));
    let worn = |raw: u16| {
        let id = ArtifactTypeId::from_raw(raw);
        gives(id)
            || core
                .artifact(id)
                .is_some_and(|a| a.parts.iter().any(|&p| gives(p)))
    };
    let on_map = observation.adventure.heroes.iter().find(|h| h.id == hero);
    let info = observation.heroes.iter().find(|h| h.id == hero);
    let details = info.and_then(|h| h.details.as_ref());
    on_map.is_some_and(|h| {
        h.boat.is_none()
            && (h.own.as_ref().is_some_and(|own| on(&own.spells))
                || details.is_some_and(|d| d.worn.iter().flatten().any(|a| worn(a.artifact))))
    })
}

/// A defended battle's end (E24 M5 T6c): `ended` the batch's events from its `BattleEnded` on,
/// the players' colours by `observation`.
fn defence_ended(battle: &mut Defended, ended: &[GameEvent], observation: &GameObservation) {
    for event in ended {
        match event {
            GameEvent::BattleEnded { result, .. } => battle.winner = Some(winner(result)),
            GameEvent::Adventure {
                event: AdventureEvent::HeroRemoved { pos, .. },
            } => battle.lost.extend(tile(pos.x, pos.y, pos.level)),
            GameEvent::Adventure {
                event:
                    AdventureEvent::TownCaptured { anchor, owner, .. }
                    | AdventureEvent::ObjectFlagged { anchor, owner, .. },
            } => {
                let colour = colour(observation, *owner);
                battle
                    .flagged
                    .extend(tile(anchor.x, anchor.y, anchor.level).map(|at| (at, colour)));
            }
            _ => {}
        }
    }
}

/// How many heroes `walks` are of.
fn heroes_of(walks: &[OtherWalk]) -> usize {
    walks
        .iter()
        .filter(|w| !w.bare())
        .fold(Vec::new(), |mut seen, w| {
            if !seen.contains(&w.hero) {
                seen.push(w.hero);
            }
            seen
        })
        .len()
}

/// Whether `command` is a battle's (the viewer's own or the system's for it, E24 M4 T6): none of
/// the map's [`Played::commands`].
fn in_battle(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Battle { .. }
            | GameCommand::System {
                command: SystemCommand::Battle { .. }
            }
    )
}

/// The steps of `command`'s path, `len` long, that its walk takes by its own word: a flight's up
/// to its stop (E12 T39), any other's whole.
fn steps(command: &AdventureCommand, len: usize) -> usize {
    match command {
        AdventureCommand::FlyTo { stop, .. } => {
            usize::try_from(*stop).map_or(len, |stop| len.min(stop.saturating_add(1)))
        }
        _ => len,
    }
}

/// A command echoed as the map's [`Command`].
fn command_of(command: &GameCommand) -> Command {
    match command {
        GameCommand::Adventure {
            command:
                command @ (AdventureCommand::MoveHero { hero, path }
                | AdventureCommand::Walk { hero, path, .. }
                | AdventureCommand::FlyTo { hero, path, .. }),
        } => path[..steps(command, path.len())]
            .last()
            .and_then(|p| tile(p.x, p.y, p.level))
            .map_or(Command::Other, |to| Command::Walk { hero: *hero, to }),
        GameCommand::Adventure {
            command: AdventureCommand::Revisit { hero },
        } => Command::Visit { hero: *hero },
        GameCommand::EndTurn {} => Command::EndTurn,
        GameCommand::Answer { answer } => Command::Answer(*answer),
        _ => Command::Other,
    }
}

/// What [`other_event`] reads: the heroes the record's start shows (by their ids), the looks of
/// those come into sight since (E24 M8 T5b3, by their ids), the observation folded so far (the
/// players' colours) and the rules (the objects' kinds).
struct Seen<'a> {
    known: &'a [u16],
    looks: &'a [(u16, SeenHero)],
    observation: &'a GameObservation,
    rules: &'a GameRuleset,
    /// The hourglass's levels after the command's steps ([`HostTurn::steps`]).
    levels: &'a [(Pos, u8)],
}

/// Another player's hero's event folded into its turn `other` (E24 M4 T4c): a step a new step
/// (a new walk when another hero steps; since E24 M4 T6, R1-3, a command's first step a new move
/// of the walk), a boarding or a landing its last step's; an object removed or flagged and a hero
/// removed the move's end's (E24 M4 T6, R1-5); one in a command without a step, or of a hero the
/// start does not show and whose look the record does not tell (MCL-Q53 (c): left out), at its
/// place in the turn with no hero (E24 M4 T4c2, MCL-Q46; since E24 M8 T9 [`OtherOpen::aside`],
/// before as the next turn started). Since E24 M8 T5b3 a hero come into sight since the start
/// walks with its look ([`OtherWalk::came`]) and is lost by its type ([`OtherEnd::gone`]).
fn other_event(other: &mut OtherOpen, event: &AdventureEvent, seen: &Seen<'_>) {
    // The look of a hero the start does not show, as it came into sight (none of the start's).
    let came = |hero: &u16| {
        seen.looks
            .iter()
            .find(|(id, _)| id == hero)
            .map(|&(_, l)| l)
    };
    match event {
        AdventureEvent::HeroStepped {
            hero,
            from,
            to,
            unseen,
            ..
        } => {
            let came = came(hero);
            // stub: MCL-Q53 (c) (a hero the start does not show, its type not told)
            if came.is_none() && !seen.known.contains(hero) {
                return;
            }
            let first = !core::mem::replace(&mut other.stepped, true) || other.apart;
            other.apart = false;
            // Its boat (E24 M8 T9, R3-6) and its facing as it comes into sight.
            let sighted = other.sighted.take_if(|(id, ..)| id == hero);
            let step = OtherStep {
                from: from.and_then(|p| tile(p.x, p.y, p.level)),
                to: to.and_then(|p| tile(p.x, p.y, p.level)),
                unseen: *unseen,
                sea: sighted.map(|(_, boat, _)| Sea::Seen(boat)),
                facing: sighted.and_then(|(.., facing)| facing),
            };
            let told = other.told(1);
            match other.walks.last_mut().filter(|w| w.hero == *hero) {
                Some(walk) => {
                    walk.steps.push(step);
                    let after = walk.steps.len();
                    match walk.ends.last_mut().filter(|_| !first) {
                        Some(end) => end.after = after,
                        None => walk.ends.push(OtherEnd { after, ..told }),
                    }
                }
                None => other.walks.push(OtherWalk {
                    hero: *hero,
                    came,
                    steps: vec![step],
                    ends: vec![told],
                    chosen: false,
                    glass: Vec::new(),
                }),
            }
            let level = |at: Pos| seen.levels.iter().find(|(p, _)| *p == at);
            if let Some(&(_, level)) = step.to.and_then(level) {
                other.glass(level);
            }
        }
        // A record's own word for who visits from beside (E24 L6, MCL-Q46 (a)): told where it faced
        // another way before.
        AdventureEvent::HeroTurned { hero, .. } if other.recorded && !other.stepped => {
            let came = came(hero);
            if other.walks.last().is_some_and(|w| w.hero == *hero) {
                other.acting = true;
            } else if came.is_some() || seen.known.contains(hero) {
                other.choose(Some((*hero, came)));
            }
        }
        AdventureEvent::Boarded { hero, boat, .. } => {
            if let Some(step) = last_step(other, *hero) {
                step.sea = Some(Sea::Board(*boat));
            }
        }
        AdventureEvent::Landed {
            hero,
            boat,
            at,
            facing,
        } => {
            let sea = landed(*at, *boat, *facing);
            match last_step(other, *hero) {
                Some(step) => step.sea = sea.or(step.sea),
                // A hero the start does not show (MCL-Q53 (c), E24 M4 T6): the boat it leaves
                // at the next turn's start, with its commands' other results.
                None if !seen.known.contains(hero) => {
                    if let Some(Sea::Land(boat)) = sea {
                        other.aside().boats.push(boat);
                    }
                }
                None => {}
            }
        }
        AdventureEvent::ObjectRemoved {
            object_type,
            anchor,
        } => {
            if let Some(at) = tile(anchor.x, anchor.y, anchor.level) {
                let taken = other.acting || (other.stepped && !other.apart);
                let end = other.end();
                if taken {
                    end.taken.push((at, fade(seen.rules, *object_type)));
                } else {
                    end.removed.push(at);
                }
            }
        }
        AdventureEvent::ObjectFlagged { anchor, owner, .. } => {
            if let Some(at) = tile(anchor.x, anchor.y, anchor.level) {
                let colour = colour(seen.observation, *owner);
                other.end().flagged.push((at, colour));
            }
        }
        AdventureEvent::HeroRemoved { hero, .. } => {
            let end = other.end();
            match came(hero) {
                Some(look) => end.gone.push(look.id),
                None => end.lost.push(*hero),
            }
        }
        // A boat built in sight (E24 M4 T6, the reviewer's R3-3).
        AdventureEvent::BoatBuilt { tile: at, .. } => {
            let boat = built(seen.observation, *at).into_iter();
            boat.for_each(|boat| other.end().boats.push(boat));
        }
        _ => {}
    }
}

/// A `Landed`'s boat left on `at`, of type `boat` facing `facing` (its number); a facing past 7
/// the timeline refuses (E24 M4 T6, the reviewer's R3-6: [`Sea::Unfaced`]); none off the map's
/// positions.
fn landed(at: WirePos, boat: u8, facing: u8) -> Option<Sea> {
    let at = tile(at.x, at.y, at.level)?;
    Some(match Facing::from_number(facing) {
        Some(facing) => Sea::Land(LiveBoat {
            at,
            kind: boat,
            facing,
        }),
        None => Sea::Unfaced(facing),
    })
}

/// An empty boat of the record as the timeline draws it ([`LiveBoat`]); none off the map's
/// positions or with a facing past 7.
pub(super) fn live_boat(boat: &WireBoat) -> Option<LiveBoat> {
    let p = boat.tile;
    Some(LiveBoat {
        at: tile(p.x, p.y, p.level)?,
        kind: boat.kind,
        facing: Facing::from_number(boat.facing)?,
    })
}

/// The boat `BoatBuilt` put on `at`, as the observation folded with it holds it (its type, the
/// built boats' facing: `GameObservation::fold`'s).
fn built(observation: &GameObservation, at: WirePos) -> Option<LiveBoat> {
    observation
        .adventure
        .boats
        .iter()
        .find(|b| b.tile == at)
        .and_then(live_boat)
}

/// `from`'s changes added to `into`'s.
fn extend(into: &mut OtherEnd, from: OtherEnd) {
    into.taken.extend(from.taken);
    into.removed.extend(from.removed);
    into.flagged.extend(from.flagged);
    into.lost.extend(from.lost);
    into.gone.extend(from.gone);
    into.boats.extend(from.boats);
    into.told.add(from.told);
}

/// Whether player `player`'s turn runs in `observation`.
fn plays(observation: &GameObservation, player: u8) -> bool {
    let players = &observation.players;
    players.get(usize::from(player)).is_some_and(|p| p.acting)
}

/// What the viewer's turns told with no walk of its since (`since`), before what is due at the
/// next table (E24 M8 T9).
fn before(due: &mut OtherEnd, since: &mut Sighted) {
    let mut first = core::mem::take(since);
    first.add(core::mem::take(&mut due.told));
    due.told = first;
}

/// `told` with what the turn table `table` was given (E24 M8 T9: its start's reveal).
fn at_table(between: &mut Vec<(usize, OtherEnd)>, table: usize, told: Sighted) {
    match between.last_mut().filter(|(t, _)| *t == table) {
        Some((_, end)) => end.told.add(told),
        None => between.push((
            table,
            OtherEnd {
                told,
                ..OtherEnd::default()
            },
        )),
    }
}

/// The type of another player's hero `event` takes off the map or into a garrison, by the view
/// before it (E24 M8 T9); none for the viewer's own and any other event.
fn leaver(observation: &GameObservation, event: &GameEvent) -> Option<u8> {
    let GameEvent::Adventure {
        event:
            AdventureEvent::HeroRemoved { hero, .. } | AdventureEvent::GarrisonEntered { hero, .. },
    } = event
    else {
        return None;
    };
    let viewer = observation.adventure.viewer;
    let heroes = &observation.adventure.heroes;
    let theirs = heroes.iter().any(|h| h.id == *hero && h.owner != viewer);
    let mut infos = observation.heroes.iter();
    let info = infos.find(|h| theirs && h.id == *hero);
    info.and_then(|h| u8::try_from(h.hero_type).ok())
}

/// Whether the hero `event` takes off the map is hidden at once (`hero_hide` 0x4D76E0: no dissolve, no
/// sound), not lost in a battle (`battle_aftermath` 0x4AC930), by the view before it (E24 L6's
/// review, R-l6-1): it goes into a `garrison` ([`super::HostTurn::garrison`]), or its player is out of
/// the game (`hero_leave_game` from 0x4F13C6).
fn hides(observation: &GameObservation, event: &GameEvent, garrison: bool) -> bool {
    let GameEvent::Adventure {
        event: AdventureEvent::HeroRemoved { hero, .. },
    } = event
    else {
        return false;
    };
    let mut heroes = observation.adventure.heroes.iter();
    let owner = heroes.find(|h| h.id == *hero).map(|h| h.owner);
    let player = owner.and_then(|owner| observation.players.get(usize::from(owner)));
    garrison || player.is_some_and(|player| player.defeated.is_some())
}

/// The picture of the town `event` changes the view of, by `observation` and the towns' pictures
/// `art` (E24 M8 T9); none for any other event.
fn town_picture<'a>(
    observation: &GameObservation,
    event: &GameEvent,
    art: &'a TownArt,
) -> Option<(&'a str, u32)> {
    let GameEvent::TownChanged { town, .. } = event else {
        return None;
    };
    let view = observation.towns.iter().find(|t| t.town == *town);
    view.and_then(|view| super::town_drawn(view, art))
}

/// The changes `due` given to the turn table just pushed (`tables` long: E24 M4 T4c2, since T6
/// [`Played::between`]), none when there are none.
fn give(between: &mut Vec<(usize, OtherEnd)>, due: &mut OtherEnd, tables: usize) {
    if !due.is_empty() {
        between.push((tables - 1, core::mem::take(due)));
    }
}

/// The viewer's heroes in its kingdom's list in `observation`, slot by slot, by their ids
/// ([`Played::lists`]).
fn list(observation: &GameObservation, viewer: u8) -> Vec<u16> {
    slots(observation, viewer)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

/// The last step of `hero`'s walk under way in `other`.
fn last_step(other: &mut OtherOpen, hero: u16) -> Option<&mut OtherStep> {
    other
        .walks
        .last_mut()
        .filter(|w| w.hero == hero)?
        .steps
        .last_mut()
}

/// The viewer's heroes' places in its kingdom's list in `observation` (`super::panels`' order:
/// their types', then their places on the map), by their ids.
fn slots(observation: &GameObservation, viewer: u8) -> Vec<(u16, usize)> {
    // The hero list's order (GAM-HER-003; E24 M5 T3b), the types' at a new game (`panels`').
    let mut own: Vec<(usize, u16, usize, u16)> = observation
        .adventure
        .heroes
        .iter()
        .enumerate()
        .filter(|(_, h)| h.owner == viewer)
        .filter_map(|(i, h)| {
            let info = observation.heroes.iter().find(|info| info.id == h.id);
            info.map(|info| (panels::listed(observation, h.id), info.hero_type, i, h.id))
        })
        .collect();
    own.sort_unstable();
    own.iter()
        .enumerate()
        .map(|(slot, &(_, _, _, id))| (id, slot))
        .collect()
}

/// Where `events` put the viewer's hero `hero` on another tile at once (E24 L1: a teleporter's
/// visit's `HeroTeleported`).
fn leap(hero: u16, events: &[GameEvent]) -> Option<Pos> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure {
            event:
                AdventureEvent::HeroTeleported {
                    hero: h,
                    to: Some(to),
                    ..
                },
        } if *h == hero => tile(to.x, to.y, to.level),
        _ => None,
    })
}

/// Whether `events` free a Prison's prisoner for `viewer` (E24 L1).
fn frees(events: &[GameEvent], viewer: u8) -> bool {
    let freed =
        |e: &GameEvent| matches!(e, GameEvent::PrisonerFreed { player, .. } if *player == viewer);
    events.iter().any(freed)
}

/// What the viewer of `observation` knows of the object a visit to `at` visits (E24 L1,
/// [`Taught`]): the last of the view's in the map's order with the tile among those it is visited
/// from (ADV-OBJ-003), spells by `creatures`' numbers.
fn taught(observation: &GameObservation, at: Pos, creatures: &Creatures) -> Taught {
    let adventure = &observation.adventure;
    let mut objects = adventure.objects.iter().rev();
    let object = objects.find(|o| {
        let (anchor, mask) = (tile(o.anchor.x, o.anchor.y, o.anchor.level), o.visitable.0);
        let away = anchor.filter(|a| a.z == at.z).and_then(|a| {
            let (column, row) = (a.x.checked_sub(at.x)?, a.y.checked_sub(at.y)?);
            (column < MASK_COLUMNS)
                .then(|| u32::from(row) * u32::from(MASK_COLUMNS) + u32::from(column))
        });
        away.is_some_and(|bit| mask.checked_shr(bit).unwrap_or(0) & 1 == 1)
    });
    let known = object.and_then(|o| {
        let mut known = adventure.known.iter();
        known.find(|k| (k.object_type, k.anchor) == (o.object_type, o.anchor))
    });
    match known.map(|k| &k.known) {
        Some(Known::Emptied { emptied: true }) => Taught::Emptied,
        Some(Known::Spell { spell }) => Taught::Spell(spell.map(|s| creatures.spell(s))),
        Some(Known::Skill { skill }) => Taught::Skill(*skill),
        Some(Known::Price { price }) if !price.is_empty() => Taught::Price {
            gems: price.iter().any(|p| p.resource == super::visits::GEMS),
        },
        _ => Taught::Nothing,
    }
}

/// The columns of an object's mask of tiles (`Object::visitable`'s layout: bit `row × 8 + column` the
/// tile `column` left of and `row` above its anchor).
const MASK_COLUMNS: u8 = 8;

/// Hero `hero`'s type and what it holds in `observation` (E24 M4 T6, R2-4: [`Held`]; since E24 M5
/// T9c3 its army, numbered by `creatures`); none and nothing for a hero without details or not
/// on the map.
pub(super) fn held(
    observation: &GameObservation,
    hero: u16,
    creatures: &Creatures,
) -> (Option<u8>, Held) {
    let details = observation
        .heroes
        .iter()
        .find(|i| i.id == hero)
        .and_then(|i| i.details.as_ref());
    let own = observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_ref());
    let bonuses = own.map(|o| &o.bonuses);
    let stacks = own.map_or(&[][..], |o| &o.army);
    let army = core::array::from_fn(|slot| {
        let stack = stacks.iter().find(|s| usize::from(s.slot) == slot)?;
        Some(Stack {
            creature: creatures.number(stack.creature),
            count: i32::try_from(stack.count).unwrap_or(i32::MAX),
        })
    });
    let held = Held {
        mana: details.map_or(0, |d| d.mana),
        morale: bonuses.map_or(0, |b| b.morale),
        luck: bonuses.map_or(0, |b| b.luck),
        army,
        spells: details.map_or(0, |d| {
            let spells = d.spells.iter().map(|&s| creatures.spell(s));
            spells.fold(0, |set, s| set | bit(s))
        }),
        skills: details.map_or(0, |d| d.skills.iter().fold(0, |set, s| set | bit(s.skill))),
        book: details.is_some_and(|d| {
            let mut worn = d.worn.iter().flatten();
            worn.any(|a| a.artifact == SPELL_BOOK)
        }),
        taught: None,
    };
    let hero_type = details.and_then(|d| u8::try_from(d.hero_type).ok());
    (hero_type, held)
}

/// The visit of the decision open in `observation` (E24 M8 T10, [`OPENED`]), on its hero's tile, and
/// its level-up; none without one, or for one no visit asks ([`crate::notice::visitor`]).
fn open_visit(
    observation: &GameObservation,
    rules: &GameRuleset,
    creatures: &Creatures,
) -> Option<(Visit, Option<Leveled>)> {
    let decision = observation.decision.as_ref()?;
    let asks = crate::notice::visitor(decision);
    let mut heroes = observation.adventure.heroes.iter();
    let (hero, at) = (heroes.find(|h| Some(h.id) == asks))
        .and_then(|h| tile(h.pos.x, h.pos.y, h.pos.level).map(|at| (h.id, at)))?;
    let up = match decision {
        Decision::LevelUp { level_up } => leveled(observation, rules, level_up),
        _ => None,
    };
    let (hero_type, held) = held(observation, hero, creatures);
    let visit = Visit {
        decision: None,
        at,
        walk: OPENED,
        hero,
        hero_type,
        held,
        levels: up.iter().map(|_| 0).collect(),
        events: Vec::new(),
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        scholar: None,
        errand: Errand::asking(decision, observation, creatures),
    };
    Some((visit, up))
}

/// A level-up's facts folded into `levels` with `event` (E24 M4 T4b1): a `LevelUpOpened`'s
/// dialog with its two offers, `pending` until its `LevelGained` gives the offer taken; a
/// `LevelGained` without one a dialog with none or its one offer, taken. Since E24 M6 T3a
/// (MCL-Q66) each offer's level the engine's: a `LevelUpOpened`'s `levels`, a `LevelGained`'s
/// skill's the hero's details in `observation` (the view with `event` folded) hold after it; a
/// hero `observation` holds no details of gives none.
fn level(
    levels: &mut Vec<Leveled>,
    pending: &mut Option<usize>,
    (observation, rules): (&GameObservation, &GameRuleset),
    event: &GameEvent,
) {
    match *event {
        GameEvent::LevelUpOpened {
            hero,
            level,
            primary,
            offers,
            levels: reached,
            ..
        } => {
            let offers = [(offers[0], reached[0]), (offers[1], reached[1])];
            if let Some(up) = level_up(observation, hero, level, primary, &offers) {
                *pending = Some(levels.len());
                levels.push(Leveled::of(up, None, (observation, rules, hero)));
            }
        }
        GameEvent::LevelGained {
            hero,
            level,
            primary,
            skill,
            ..
        } => {
            if let Some(open) = pending.take().and_then(|i| levels.get_mut(i)) {
                open.chosen =
                    skill.and_then(|s| open.up.offers.iter().position(|o| u16::from(o.skill) == s));
                return;
            }
            // The skill learned at the level the hero's details hold after it (the fold's).
            let details = observation
                .heroes
                .iter()
                .find(|i| i.id == hero)
                .and_then(|i| i.details.as_ref());
            let learned = |skill: u16| {
                details
                    .and_then(|d| d.skills.iter().find(|s| s.skill == skill))
                    .map_or(1, |s| s.level)
            };
            let offers: Vec<(u16, u8)> = skill.into_iter().map(|s| (s, learned(s))).collect();
            if let Some(up) = level_up(observation, hero, level, primary, &offers) {
                let chosen = skill.map(|_| 0);
                levels.push(Leveled::of(up, chosen, (observation, rules, hero)));
            }
        }
        _ => {}
    }
}

/// The class of hero type `hero` in `rules` (0 for a type they do not hold).
fn class_of(rules: &GameRuleset, hero: u8) -> u8 {
    rules
        .core()
        .hero_type(Handle::from_raw(u16::from(hero)))
        .and_then(|t| u8::try_from(t.class.index()).ok())
        .unwrap_or(0)
}

/// A level-up decision `up` as its owner's `observation` shows it (E24 M5 T9b, design §5.42:
/// another human's, a two humans' battle's defender that won, asked in the attacker's view;
/// `MCL-STUB-19` lifted): its dialog's facts as a record's `LevelUpOpened` gives them, the hero's
/// class in `rules`, no offer taken; none for a hero `observation` holds no details of.
#[must_use]
pub fn leveled(
    observation: &GameObservation,
    rules: &GameRuleset,
    up: &h3_protocol::wire::game::LevelUp,
) -> Option<Leveled> {
    let offers = [(up.offers[0], up.levels[0]), (up.offers[1], up.levels[1])];
    let hero = up.hero;
    let up = level_up(observation, hero, up.level, up.primary, &offers)?;
    Some(Leveled::of(up, None, (observation, rules, hero)))
}

/// The level-up `event` tells as [`played`] folds it alone (E24 M7 T6d4, design-m7 §7.55: a
/// visit's level-ups over the town screen in play): a `LevelUpOpened`'s dialog with its two
/// offers, none taken; a `LevelGained`'s with none or its one offer, taken, the skill at the level
/// `observation`'s hero details hold (the view after the event); none for another event or a hero
/// `observation` holds no details of.
#[must_use]
pub fn told_level(
    observation: &GameObservation,
    rules: &GameRuleset,
    event: &GameEvent,
) -> Option<Leveled> {
    let mut levels = Vec::new();
    level(&mut levels, &mut None, (observation, rules), event);
    levels.pop()
}

/// The dialog's facts of hero `hero`'s level `level` (its type, the primary skill raised, each of
/// `offers` with the level it reaches, the engine's: E24 M6 T3a, MCL-Q66, HER-LVL-005); none for
/// a hero without details in `observation` or an offer past the skills' bytes.
fn level_up(
    observation: &GameObservation,
    hero: u16,
    level: u8,
    primary: PrimarySkill,
    offers: &[(u16, u8)],
) -> Option<LevelUp> {
    let details = observation
        .heroes
        .iter()
        .find(|i| i.id == hero)
        .and_then(|i| i.details.as_ref())?;
    let offers = offers
        .iter()
        .map(|&(skill, level)| {
            Some(Offer {
                skill: u8::try_from(skill).ok()?,
                level,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(LevelUp {
        hero: u8::try_from(details.hero_type).unwrap_or(u8::MAX),
        level,
        primary: match primary {
            PrimarySkill::Attack => 0,
            PrimarySkill::Defense => 1,
            PrimarySkill::Power => 2,
            PrimarySkill::Knowledge => 3,
        },
        offers,
    })
}

impl Open {
    /// A command's `events` begin: the place of the event that closes the streamed walk, if one
    /// does ([`Stream::command`]).
    fn command(&mut self, events: &[GameEvent]) -> Option<usize> {
        let points = self.left.last().copied().flatten();
        let points = points.and_then(|points| u32::try_from(points).ok());
        let path = (self.hero, self.tiles.len());
        (self.stream.as_mut())?.command(events, path, (self.steps, points))
    }

    /// Whether its next step, or its stop, is still to come.
    fn goes_on(&self) -> bool {
        self.stream.as_ref().is_some_and(Stream::open)
    }

    /// The empty `boats` and what else a reveal shows: its own, or a later step's of a streamed one.
    fn shown(&mut self, boats: Vec<LiveBoat>, sighted: Sighted) {
        let later = Later { boats, sighted };
        let own = match &mut self.stream {
            Some(stream) => stream.reveal(later),
            None => Some(later),
        };
        if let Some(own) = own {
            self.boats.extend(own.boats);
            self.sighted.add(own.sighted);
        }
    }
}

/// Whether the streamed `walk` visited nothing, in progress or stopped by its owner (L7): its visit,
/// the last of `visits` where it is `visiting`, taken away.
fn unvisited(walk: &Open, visits: &mut Vec<Visit>, visiting: bool) -> bool {
    let none = |s: &Stream| s.open() || s.halted();
    let unvisited = walk.stream.as_ref().is_some_and(none);
    if unvisited && visiting {
        visits.pop();
    }
    unvisited
}

/// Why the walk `walk` ended on the tile before its path's last, its visit `visit`'s events told
/// and `observation` folded ([`Move::halt`]): an event there, its guards' battle too; else a last
/// step the points left did not pay (ADV-MOV-006, MCL-Q189 (a)), which no visit from beside leaves:
/// one is paid, so not from a tile left without points, the hero turns to it first (0x480946),
/// and something stands there. One toward an object the hero faces already may be either
/// (*provisional*: read as the visit, which play's walk knows better,
/// [`crate::reach::WalkAsked::tried`]).
fn halted(
    walk: &Open,
    visit: Option<&Visit>,
    observation: &GameObservation,
    art: &MapArt,
) -> Option<Halt> {
    let last = *walk
        .tiles
        .last()
        .filter(|_| walk.steps + 1 == walk.tiles.len())?;
    let fought = visit.and_then(|v| v.battle.as_ref()).map(|b| b.tile);
    if walk.steps > 0
        && (fought.is_some_and(|at| at.is_some() && at == walk.end)
            || visit.is_some_and(|v| super::visits::fired(&v.events).is_some()))
    {
        return Some(Halt::Event);
    }
    if walk.points != Some(0) || fought.is_some() {
        return None;
    }
    let mut heroes = observation.adventure.heroes.iter();
    let turned = heroes.find(|h| h.id == walk.hero).is_some_and(|h| {
        let at = tile(h.pos.x, h.pos.y, h.pos.level);
        let way = at.and_then(|at| Direction::between(at, last));
        way.map(Direction::number) == Some(u32::from(h.facing))
    });
    let left = walk.left.last().copied().flatten();
    (left == Some(0) || !turned || !met(last, observation, art)).then_some(Halt::Unpaid)
}

/// Whether something a hero may visit from beside stands on `at`: an object of the map's with its
/// entrance there (one taken since too), one come in play, or a hero.
fn met(at: Pos, observation: &GameObservation, art: &MapArt) -> bool {
    let here = |p: &WirePos| tile(p.x, p.y, p.level) == Some(at);
    let door = (i32::from(at.x), i32::from(at.y));
    let laid =
        |(i, o): (usize, &ObjectArt)| o.anchor.z == at.z && objects::entrance(art, i) == Some(door);
    let adventure = &observation.adventure;
    adventure.heroes.iter().any(|h| here(&h.pos))
        || adventure.objects.iter().any(|o| here(&o.anchor))
        || art.objects.iter().enumerate().any(laid)
}

/// The walk read so far closed: its [`Move`] with the tiles explored since it opened, its points
/// and its reveal step by step ([`stepped`]).
fn close(
    open: &mut Option<Open>,
    observation: &GameObservation,
    (art, visits): (&MapArt, &[Visit]),
    (out, ends, walkers): (&mut Vec<Move>, &mut Vec<Option<Pos>>, &mut Vec<u16>),
) {
    let Some(walk) = open.take() else {
        return;
    };
    let steps = walk.tiles.len();
    let revealed = explored_since(observation, art, &walk.before);
    // The record's walk short of its path (E24 M4 T6): its last node visited from beside, or
    // stopped on the way after its last step told.
    let stops = (walk.steps < steps).then_some(walk.steps);
    // One in progress, or its owner's stop (L7), ended by nothing it met.
    let short = walk.goes_on() || walk.stream.as_ref().is_some_and(Stream::halted);
    let visit = visits.last().filter(|v| v.walk == out.len());
    let halt = (!short)
        .then(|| halted(&walk, visit, observation, art))
        .flatten();
    let last = match stops {
        Some(n) if n + 1 < steps || short || halt == Some(Halt::Event) => n.saturating_sub(1),
        _ => steps.saturating_sub(1),
    };
    let stops = stops.filter(|_| !walk.goes_on());
    let taken = walk.steps.min(steps);
    let goes_on = walk.goes_on();
    let points = left_by_step(&walk.left, walk.points, (last, steps));
    let per_step = stepped(&walk.tiles[..taken], revealed, (walk.radius, steps));
    out.push(Move {
        tiles: walk.tiles,
        points,
        // The engine's word is the walk's at its end, not a step's on the way (L7).
        can_move: walk.can_move.filter(|_| !goes_on),
        revealed: per_step,
        sea: walk.sea,
        battle: walk.battle,
        boats: walk.boats,
        stops,
        halt,
        sighted: walk.sighted,
        flying: walk.flying,
        stream: walk.stream.and_then(|stream| stream.told(taken)),
    });
    ends.push(walk.end);
    walkers.push(walk.hero);
}

/// The points after each of a walk's `steps` ([`Move::points`]; E24 M8, MCL-Q39 (a)): `told` those
/// the taken steps told, `end` the command's (its one `MovementChanged`, sent after everything it
/// did): the last node's `last` where no step told its own (one visited from beside, a record of
/// before v112), and past the steps where the visit at the walk's end changed them (the Swan
/// Pond's 0, the Oasis' 800 more, a boat's).
fn left_by_step(
    told: &[Option<i32>],
    end: Option<i32>,
    (last, steps): (usize, usize),
) -> Vec<Option<i32>> {
    let mut points: Vec<Option<i32>> = told.iter().copied().take(steps).collect();
    points.resize(steps, None);
    match points.get_mut(last) {
        Some(own @ None) => *own = end,
        Some(own) if *own != end && end.is_some() => points.push(end),
        _ => {}
    }
    points
}

/// The tiles each of a walk's `steps` reveals ([`Move::revealed`]; E24 M8, MCL-Q39 (a)): of
/// `revealed`, the whole walk's, those each of the steps `taken` enters shows within the hero's
/// scouting `radius` (ADV-FOG-002's disk, `reveal_disk` 0x49D160's), each at the first that does; the
/// rest past the steps, what the visit at the walk's end shows (an observatory's: 0x4A9AC6, after
/// its box).
fn stepped(taken: &[Pos], revealed: Vec<Pos>, (radius, steps): (i32, usize)) -> Vec<Vec<Pos>> {
    let mut per_step = vec![Vec::new(); steps];
    let mut rest = Vec::new();
    for tile in revealed {
        let shown = taken.iter().position(|to| {
            let (dx, dy) = (
                i32::from(to.x) - i32::from(tile.x),
                i32::from(to.y) - i32::from(tile.y),
            );
            to.z == tile.z && dx * dx + dy * dy <= radius * radius + radius
        });
        match shown {
            Some(k) => per_step[k].push(tile),
            None => rest.push(tile),
        }
    }
    if !rest.is_empty() {
        per_step.push(rest);
    }
    per_step
}

/// The viewer's hero `hero`'s scouting radius (ADV-FOG-001; `hero_scouting_radius` 0x4E4070): the
/// adventure's by `rules` and the tiles its skills at their levels and its worn artifacts (each
/// type once, a combination's parts too) add.
fn scouting(observation: &GameObservation, hero: u16, rules: &GameRuleset) -> i32 {
    let core = rules.core();
    let tiles = |effects: &[CompiledHeroEffect]| -> i32 {
        let more = effects.iter().map(|e| match e {
            HeroEffect::ScoutingRadius { tiles } => i32::from(*tiles),
            _ => 0,
        });
        more.sum()
    };
    let info = observation.heroes.iter().find(|h| h.id == hero);
    let details = info.and_then(|h| h.details.as_ref());
    let skills = details.iter().flat_map(|d| &d.skills).map(|s| {
        core.skill(Handle::from_raw(s.skill))
            .map_or(0, |skill| tiles(skill.effects(s.level)))
    });
    let worn: BTreeSet<ArtifactTypeId> = details
        .iter()
        .flat_map(|d| d.worn.iter().flatten())
        .map(|a| ArtifactTypeId::from_raw(a.artifact))
        .flat_map(|id| {
            let parts = core.artifact(id).map(|a| a.parts.clone());
            parts.into_iter().flatten().chain([id])
        })
        .collect();
    let artifacts = worn
        .iter()
        .map(|&id| core.artifact(id).map_or(0, |a| tiles(&a.effects)));
    i32::from(rules.adventure().params().scouting_radius())
        + skills.sum::<i32>()
        + artifacts.sum::<i32>()
}

/// The guards a battle's `snapshot` shows (E24 M5 T6e3, [`Battled::guards`]): the defender's
/// first stack by its slot, its creature numbered by `creatures`, and every defender's stack
/// counted (as the engine's offer of a dwelling's guards names them); none without a defender.
fn guards(snapshot: &Observation, creatures: &Creatures) -> Option<(u16, u32)> {
    let defenders = || snapshot.stacks.iter().filter(|s| s.side == Side::Defender);
    let count = defenders().map(|s| s.count).sum();
    defenders()
        .min_by_key(|s| s.slot)
        .map(|first| (creatures.number(first.creature), count))
}

/// Kind 5's value the record gives none for (MCL-Q43): 1 000, the panel's own part.
const OTHER_VALUE: i64 = 1000;

/// Another player's turn in sight as a `[[turn]]` table (E24 M4 T4c, the module's
/// documentation): the viewer's panels' kingdom with the computer's `heroes` walking (each with
/// no points left, selected the first: MCL-Q43), kind 5 for its `colour` at frame 0 with the
/// value [`OTHER_VALUE`], the week and the month as the fold holds them.
fn computer_turn(
    observation: &GameObservation,
    loaded: &Loaded,
    art: &MapArt,
    rules: &GameRuleset,
    (week, month): (&NamedWeek, NamedMonth),
    (colour, heroes): (u8, usize),
) -> Value {
    let mut table = Table::new();
    let picks = loaded.live.as_ref().and_then(|l| l.picks);
    let numbered = (rules, &loaded.creatures);
    panels::insert(&mut table, observation, picks, art, numbered);
    table.remove("realm");
    table.remove("chosen");
    // The computer's heroes' points and kind 5's value are told by nobody: the glass rises by its
    // host's level where there is one (E24 L6, [`HostTurn::glass`]).
    let mut kingdom = table
        .remove("kingdom")
        .and_then(|k| k.as_table().cloned())
        .unwrap_or_default();
    kingdom.insert(
        "heroes".to_string(),
        Value::Array(vec![row(&[0, 1, 0, 0, 0]); heroes]),
    );
    // None selected without a walking hero (E24 M4 T6: a turn under way at the record's end).
    let selected = i64::from(heroes > 0);
    kingdom.insert("selected".to_string(), row(&[selected, 0]));
    table.insert("kingdom".to_string(), Value::Table(kingdom));
    let mut status = Table::new();
    status.insert("kind".to_string(), Value::Integer(5));
    for key in ["sand", "glass"] {
        status.insert(key.to_string(), Value::Integer(0));
    }
    status.insert("crest".to_string(), Value::Integer(i64::from(colour)));
    status.insert("value".to_string(), Value::Integer(OTHER_VALUE));
    table.insert("at".to_string(), Value::Integer(0));
    table.insert("player".to_string(), Value::Integer(i64::from(colour)));
    table.insert("status".to_string(), Value::Table(status));
    table.insert("week".to_string(), week_calendar(week, &loaded.creatures));
    table.insert(
        "month".to_string(),
        month_calendar(month, &loaded.creatures),
    );
    Value::Table(table)
}

/// A viewer's turn's start as a `[[turn]]` table (the module's documentation), and its towns'
/// choices then ([`Played::towns`]).
fn turn(
    observation: &GameObservation,
    loaded: &Loaded,
    art: &MapArt,
    rules: &GameRuleset,
    week: &NamedWeek,
    month: NamedMonth,
) -> (Value, Vec<Option<ChosenTown>>) {
    // The panels' kingdom; their status window, kingdom's window and heroes' choices are the
    // start's.
    let mut table = Table::new();
    let picks = loaded.live.as_ref().and_then(|l| l.picks);
    let numbered = (rules, &loaded.creatures);
    panels::insert(&mut table, observation, picks, art, numbered);
    table.remove("realm");
    let chosen = table.remove("chosen").as_ref().and_then(Chosen::read);
    // Its start's selection (`player_turn_start` 0x4CCA94, E24 M7 T8b): the first hero that can
    // move (none sleeps: the engine has no sleep), else the first town, else none.
    let kingdom = table.get_mut("kingdom").and_then(Value::as_table_mut);
    kingdom.into_iter().for_each(|kingdom| {
        let read = crate::live::Kingdom::read(&Value::Table(kingdom.clone()));
        let selected = read.map(|read| read.turn_selection().row().map(int));
        selected.into_iter().for_each(|selected| {
            kingdom.insert("selected".to_string(), row(&selected));
        });
    });
    let colour = observation
        .players
        .get(usize::from(observation.adventure.viewer))
        .map_or(0, |p| i64::from(p.colour));
    let mut status = Table::new();
    status.insert("kind".to_string(), Value::Integer(DATE_WINDOW));
    status.insert("frame".to_string(), Value::Integer(0));
    table.insert("at".to_string(), Value::Integer(0));
    table.insert("player".to_string(), Value::Integer(colour));
    table.insert("status".to_string(), Value::Table(status));
    table.insert("week".to_string(), week_calendar(week, &loaded.creatures));
    table.insert(
        "month".to_string(),
        month_calendar(month, &loaded.creatures),
    );
    let towns = chosen.map(|c| c.towns).unwrap_or_default();
    (Value::Table(table), towns)
}

/// A week's `[kind, name or creature]` (`crate::live::Calendar`): a normal one's name the one the
/// game drew (E24 L5, MCL-Q40 (a); none told, the first week's: the list's first, no message naming
/// it), a building's week the Deity's (kind 2; since E24 M5 T4c, design §5.29, with the engine's
/// creatures and growth, `[2, creature, upgrade, bonus]`, −1 none: the line's first two steps, the
/// original's box's two, of the wire's list since E09 T91e); a creature by the original's number
/// (`creatures`, E24 M5 T4c).
fn week_calendar(&(name, ref kind): &NamedWeek, creatures: &Creatures) -> Value {
    let number = |c: u16| i64::from(creatures.number(c));
    match *kind {
        Week::Normal {} => row(&[0, name.map_or(0, i64::from)]),
        Week::Creature { creature } => row(&[1, number(creature)]),
        Week::Of {
            ref creatures,
            bonus,
        } => {
            let creature = |at: usize| creatures.get(at).copied().flatten().map_or(-1, number);
            row(&[2, creature(0), creature(1), i64::from(bonus)])
        }
    }
}

/// A month's `[kind, name or creature]` (as [`week_calendar`]; the Plague kind 2).
fn month_calendar((name, kind): NamedMonth, creatures: &Creatures) -> Value {
    match kind {
        Month::Normal {} => row(&[0, name.map_or(0, i64::from)]),
        Month::Creature { creature } => row(&[1, i64::from(creatures.number(creature))]),
        Month::Plague {} => row(&[2, 0]),
    }
}

/// The viewer's explored tiles that the view's bits `before` did not hold, level by level, row by
/// row (a map is at most 252 tiles a side; E24 M5 T4c: an answer's reveal, a walk's).
pub(super) fn explored_since(
    observation: &GameObservation,
    art: &MapArt,
    before: &[WireU64],
) -> Vec<Pos> {
    let a = &observation.adventure;
    let stride = usize::from(a.stride);
    let size = u8::try_from(art.size).unwrap_or(u8::MAX);
    let levels = u8::try_from(art.levels).unwrap_or(u8::MAX);
    let mut tiles = Vec::new();
    for z in 0..levels {
        for y in 0..size {
            let row = usize::from(z) * usize::from(size) + usize::from(y);
            for x in 0..size {
                let at = usize::from(x);
                let i = row * stride + at / 64;
                let word = a.explored.get(i).map_or(0, |w| w.0) & !before.get(i).map_or(0, |w| w.0);
                if word >> (at % 64) & 1 == 1 {
                    tiles.push(Pos { x, y, z });
                }
            }
        }
    }
    tiles
}

/// The viewer's tiles that the view's bits `before` held explored and the view's do not now, as
/// [`explored_since`] orders them (E24 M8 T9, R3-1: a Cover of Darkness's hide).
pub(super) fn hidden_since(
    observation: &GameObservation,
    art: &MapArt,
    before: &[WireU64],
) -> Vec<Pos> {
    let now = &observation.adventure.explored;
    if before.iter().zip(now).all(|(b, n)| b.0 & !n.0 == 0) {
        return Vec::new();
    }
    let mut earlier = observation.clone();
    earlier.adventure.explored = before.to_vec();
    explored_since(&earlier, art, now)
}

/// The looks of the heroes `revealed` shows but the viewer's own (E24 M5 T12a, MCL-Q94 (a)), by
/// their record ids: each drawn as a start draws a hero it never saw turn (its type's class, its owner's
/// colour, its boat under its owner's flag, facing right), with the mouse-over's facts (its type,
/// whether the view's looks name it: since E24 M6 T3a, MCL-Q61); one whose type `observation`
/// (the view with the reveal folded) does not hold, or off the map's range, left out.
pub(super) fn looks_of(
    revealed: &[MapHero],
    observation: &GameObservation,
    rules: &GameRuleset,
) -> Vec<(u16, SeenHero)> {
    let viewer = observation.adventure.viewer;
    let others = revealed.iter().filter(|h| h.owner != viewer);
    let heroes: Vec<MapHero> = others.cloned().collect();
    let mut ids = Vec::new();
    let seen = seen_heroes(&heroes, observation, &mut ids, rules);
    ids.into_iter().zip(seen).collect()
}

/// The looks of the heroes `heroes` not among `known`, which they join (E24 M5 T12a): as
/// [`looks_of`]'s.
pub(super) fn seen_heroes(
    heroes: &[MapHero],
    observation: &GameObservation,
    known: &mut Vec<u16>,
    rules: &GameRuleset,
) -> Vec<SeenHero> {
    let mut seen = Vec::new();
    for hero in heroes {
        if known.contains(&hero.id) {
            continue;
        }
        let Some(at) = tile(hero.pos.x, hero.pos.y, hero.pos.level) else {
            continue;
        };
        let info = observation.heroes.iter().find(|i| i.id == hero.id);
        let Some((hero_type, class)) = info.and_then(|i| {
            let record = rules.core().hero_type(Handle::from_raw(i.hero_type))?;
            Some((i.hero_type, record.class.index()))
        }) else {
            continue;
        };
        let owner = colour(observation, hero.owner);
        let id = u8::try_from(hero_type).unwrap_or(u8::MAX);
        known.push(hero.id);
        seen.push(SeenHero {
            hero: LiveHero {
                at,
                class: u8::try_from(class).unwrap_or(u8::MAX),
                owner,
                facing: Facing::from_number(hero.facing).unwrap_or(Facing::Right),
                boat: hero.boat.map(|kind| Boat {
                    kind,
                    colour: owner,
                }),
            },
            id,
            own_name: observation.hero_looks.of(hero.id, hero_type).name.is_some(),
        });
    }
    seen
}

/// A wire tile as the map's position; none past a byte.
pub(super) fn tile(x: u16, y: u16, level: u8) -> Option<Pos> {
    match (u8::try_from(x), u8::try_from(y)) {
        (Ok(x), Ok(y)) => Some(Pos { x, y, z: level }),
        _ => None,
    }
}
