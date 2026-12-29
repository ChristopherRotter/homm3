//! The computer player's memory (ADR-0030 point 5; CPU-TRN-005; survey §1.6, §4.6): what the
//! policy keeps between its calls, outside the game state, one per computer player. A plain value
//! with a canonical encoding ([`Memory::encode`], [`Memory::decode`]) and a hash
//! ([`Memory::hash`]): the host keeps it beside the journal and saves it with a saved game; a
//! replay rebuilds it by running the policy at the journal's computer commands.
//!
//! Since E31 T2a it holds the turn's frame: the day of the turn it plays, the pass, the turn's
//! flag, the hero a garrison just sent out and the heroes done (the original's sleep, +0x11C,
//! which the computer's turn start clears for every hero and garrison hero). Since T2d the
//! records of its turn start ([`Record`]: the reserve, the weights' inputs, the mean weight, the
//! heroes' values per unit, the threats), kept until its next turn: its answers in the other
//! players' turns read the last start's (survey §4.6). Since T2i the heroes' kept plans
//! ([`Plan`]: the destination, the cost beyond the day's points and the must-go, +0x35 to +0x43),
//! the only fields the original carries into the next turn, kept outside the turn's frame. Since
//! T2j the turn's selected hero with its danger map (the original's turn buffer, CPU-WLK-010), the
//! points the policy took from its heroes beyond the state's (CPU-WLK-011) and the walk in
//! progress (`super::walk::Walk`, CPU-WLK-001), which may span several calls. Since T2k the
//! opt-in record of the turn's events (`super::trace`, [`Memory::record`]), beside the kept plans,
//! which no encoding, hash or comparison reads. Since T3a the errand in progress
//! (`super::errand::Errand`, CPU-TRN-006): a payment with trades, a run's purchases or a
//! formation, spanning calls as the walk does. Since T3b the reach fold in progress at the turn's
//! start and middle (`super::defence::Fold`, CPU-TWN-006: the enemies' searches and the defence
//! fold's place), the two passes' new neighbours, and the join without room among the errands.
//! Since T3c the middle's builds among the errands (`super::build::Builds`, CPU-TWN-010) and the
//! day's marks the policy keeps for a computer-only team below Hard ([`Marks`], CPU-TWN-011).
//! Since `AI-STUB-37` was narrowed the artifacts of its heroes before what may give them more (the
//! walk's, and at the turn's end every hero's, for what a battle of another player's turn gives:
//! `super::equip::Held`, CPU-ART-015).
//! Since T7d the heroes' fight factors' draws in the record (`super::fight::Factors`,
//! CPU-SIM-014), drawn at its first turn's start and kept for the whole game.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos};
use h3_contracts::{HeroId, TownId};
use h3_kernel::hash::{CanonicalHash, StateHasher, hash_of};

use super::defence::Fold;
use super::equip::Held;
use super::errand::Errand;
use super::fight::Factors;
use super::goals::{GoalQuestion, Open};
use super::grail::Grail;
use super::left::Left;
use super::plan::Danger;
use super::spells::SpellGains;
use super::start::{HeroValues, Record};
use super::stock::Seen;
use super::trace::{Census, Dropped, Trace, TraceEvent};
use super::walk::Walk;

/// Version of [`Memory`]'s canonical encoding (`docs/08-work-process.md`, "Versions"; owned by
/// the ai lane): bumped with any change to what it holds or how it is written. v1 (E31 T2a): the
/// turn's frame; v2 (T2d): its start's records; v3 (T2e): the heroes' spell gains beside their
/// experience weights; v4 (T2f): the artifacts' mean after the mean weight; v5 (T2i): the heroes'
/// kept plans after the turn; v6 (T2j): the selection with its danger map, the points overlay and
/// the walk after the record; v7 (T3a): the errand after the walk; v8 (T3b): the passes of the
/// start and the middle, the reach fold after the errand, the errands' join, group and close; v9
/// (T3c): the errands' builds, the kept marks after the reach fold; v10 (T3d): the passes of the
/// middle's hire and gifts, the errands' hire and gifts, the steps' hire and transfer; v11 (T3e):
/// the hero whose turn goes on after its visit, the walk's visited phase, the errands' visit and
/// its exchange, the steps' book, machine, University, its purchase and leaving, and the opening;
/// v12 (T3f): the visit's Artifact Merchants, stock and arrangement stages, a purchase's stock
/// after, the steps' artifact move and stock purchase; v13 (T4b): the errands' meeting and
/// arrangement, an exchange's side (a town, a hero, a map garrison) for its town, a map garrison's
/// bar; v14 (T4c): the walk's armed phase, after the attacker's split; v15 (T4e2): the walk's
/// moved phase's day maximum and boat before the move, its visited phase's points before the
/// visit's gain; v16 (T5b): the visit's hold flag and its merge and emptying stages; v17 (T5g):
/// the record's Grail target and Obelisk count after the artifacts' mean, the walk's dig phases;
/// v18 (T5h): the visit's owner stage after the Grail's build (tag 22); v19 (T6a): the visit's
/// two heroes' exchange stages (tags 23 and 24, each with the garrison hero, u16); v20 (T6b): the
/// visit's upgrades (tag 25, its position u8) and visiting building (tag 26) stages, a purchase's
/// merchants after (0xFD), the steps' upgrade (tag 21: the town u16, the slot u8, the creature
/// u16); v21 (T6g, AI-Q93): the turn's towns its heroes left by a free Castle Gate jump (after the
/// marks: the count, each hero u16 and town u16 in ascending order); v22 (E12 T44, the adventure
/// lane's, `cross-lane`): the errands' map garrison (a step's bar, an exchange's side, a meeting's
/// met) without its object index; v23 (E31 T7c, T7d): the record's
/// fight factors' draws, stocks seen and what the week's visits left (after the towns' counts), the
/// selection shown on its tile (tag 2), the walk's artifacts held before a move and the turn's end's
/// of every hero with its experience, the steps' assembly (tag 22), the errands' purchase preparation (tag 10);
/// v24 (E31, AI-Q102): the tiles the turn's heroes came out at from a teleporter with one exit
/// (after the towns left by a Castle Gate: the count, each hero u16 and tile in ascending order);
/// v25 (E31 T7f3, AI-Q98): the tiles the player was refused a dig on this week (after what the
/// week's visits left: the count, each tile in ascending order); v26 (E13 T2): the goal question
/// open (last in the turn, `super::goals::Open::encode`) and the walk to a goal an agent chose, the
/// heroes in sight as it started; v27 (E24 L5b): the steps' request of an ally (tag 23: the
/// resource u16, the player u8).
pub const MEMORY_ENCODING_VERSION: u32 = 27;

/// A computer player's memory (ADR-0030 point 5; CPU-TRN-005): empty at the player's first turn
/// in a game (the original's records survive from an earlier game, a quirk candidate not
/// reproduced, §4.6), then the frame of the turn it plays. [`super::choose`] reads and writes it;
/// a host keeps one per computer player and hands the same one to every call for that player.
// rule: CPU-TRN-005
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory {
    turn: Option<Turn>,
    plans: Plans,
}

/// A hero's kept plan (the original's hero +0x35 to +0x43, written at the end of every
/// `ai_hero_destination` 0x42E0B0, 0x42EBAB..0x42EBE9): kept while the destination is some (a
/// hero whose destination is none, −1, has no plan: no reader of +0x41 or +0x43 asks one then).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Plan {
    /// The destination (+0x35, +0x39, +0x3D).
    pub(super) destination: Pos,
    /// The cost beyond the points left the destination's node lies (+0x41, a word).
    pub(super) beyond: u16,
    /// Whether the destination is a must-go (+0x43).
    pub(super) must_go: bool,
}

/// The heroes' kept plans, by hero in ascending id order; and the turn's record (E31 T2k), which
/// the planning and the frame write to (every two records are equal: the plans alone compare).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Plans(Vec<(HeroId, Plan)>, pub(super) Trace);

impl Plans {
    /// `hero`'s kept plan, if it has one.
    pub(super) fn get(&self, hero: HeroId) -> Option<Plan> {
        self.0
            .binary_search_by_key(&hero, |&(h, _)| h)
            .ok()
            .map(|at| self.0[at].1)
    }

    /// Keeps `plan` as `hero`'s (none: drops its plan).
    pub(super) fn set(&mut self, hero: HeroId, plan: Option<Plan>) {
        match (self.0.binary_search_by_key(&hero, |&(h, _)| h), plan) {
            (Ok(at), Some(plan)) => self.0[at].1 = plan,
            (Ok(at), None) => {
                self.0.remove(at);
            }
            (Err(at), Some(plan)) => self.0.insert(at, (hero, plan)),
            (Err(_), None) => {}
        }
    }

    /// The turn start's (`ai_turn_start` 0x4297C0 at 0x42980E and 0x429873): every must-go
    /// cleared; the plans of heroes `owns` refuses dropped (the agent's: the original resets a
    /// hero's fields when it is hired, `hero_reset`).
    fn start(&mut self, owns: impl Fn(HeroId) -> bool) {
        self.0.retain(|&(hero, _)| owns(hero));
        for (_, plan) in &mut self.0 {
            plan.must_go = false;
        }
    }
}

/// Why [`Memory::decode`] refused its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    /// Written in another encoding version than [`MEMORY_ENCODING_VERSION`]: the version read.
    Version(u32),
    /// The bytes end early, hold a value outside its range (a tag, a pass, a flag, the done
    /// heroes not in ascending order, a rate's row outside 1 to 10, a record's heroes or towns
    /// not in ascending order, a threat or a town's count of 0, a hero's draw outside its
    /// bounds, a danger map past 2^20 tiles or its tiles not in
    /// ascending order, past its size or of 0, the overlay's heroes not in ascending order or a
    /// point count of 0, a walk's index past its path or its move's end before the index or past
    /// the path, a walk's phase or outcome code, an errand's routine, step, bar, shape, slot or
    /// phase tag, a building past a record's most, a run's best past its offers or the slots, the
    /// plans' heroes not in ascending order, a must-go not 0 or 1, an open goal question without a
    /// choice or of more places than one lists) or go on after the memory.
    Malformed,
}

/// The frame of the turn the memory's player plays (`ai_player_turn` 0x525E80; CPU-TRN-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Turn {
    /// The day of the turn: a call on another day starts a new turn.
    pub(super) day: u32,
    /// The pass the turn is in.
    pub(super) pass: Pass,
    /// The turn's flag F (survey §1.1 step 4): the difficulty above Easy and a town owned, at the
    /// start and again after the middle; a reveal clears it (T2j).
    pub(super) flag: bool,
    /// The hero a garrison sent out (`ai_next_hero` 0x526A90's last branch), which plays next
    /// without the alone flag.
    pub(super) next: Option<HeroId>,
    /// The hero whose turn goes on after its town visit at the turn's start, and its alone flag
    /// (`ai_hero_turn` 0x5261F0 after 0x526262; E31 T3e).
    pub(super) visit: Option<(HeroId, bool)>,
    /// The heroes done this turn (the original's sleep, +0x11C), in ascending order.
    pub(super) asleep: Vec<HeroId>,
    /// The records of the turn's start (CPU-STA-001).
    pub(super) record: Record,
    /// The player's selected hero and the turn's buffer, the danger map built when it was
    /// selected (`ai_hero_turn` 0x5261F0 at 0x526340..0x5263B1; CPU-WLK-010): none from a pass's
    /// end (`ai_next_hero` 0x526A90 at 0x526B9A, the second pass's copy at 0x5260F9).
    pub(super) selected: Option<Selection>,
    /// The points the policy took from its heroes beyond the state's, by hero in ascending order
    /// (CPU-WLK-011): the original writes the points (+0x4D) itself, the engine has no command for
    /// it. [`ZEROED`] for a hero whose points went to 0; never 0.
    pub(super) spent: Vec<(HeroId, u32)>,
    /// The walk in progress (`ai_hero_walk` 0x42FEE0; CPU-WLK-001).
    pub(super) walk: Option<Walk>,
    /// The errand in progress (CPU-TRN-006), resumed first.
    pub(super) errand: Option<Errand>,
    /// The reach fold of the start or the middle in progress (CPU-TWN-006): its searches, kept
    /// for the threat fold after the defence fold, and the defence fold's place.
    pub(super) fold: Option<Fold>,
    /// The day's marks the policy keeps (CPU-TWN-011, `super::build::marks`).
    pub(super) marks: Marks,
    /// The towns each hero left by a free Castle Gate jump this turn (the fixed side, E31 T6g,
    /// AI-Q93: without AI-QUIRK-1 the jump costs no points), by hero and town in ascending order:
    /// closed in the hero's planning's gate answers for the rest of the turn
    /// (`plan::gates::Gates::closing`), so that its jumps end.
    pub(super) gated: Vec<(HeroId, TownId)>,
    /// The tiles each hero came out at this turn from a teleporter with one exit
    /// (`plan::ways::exit`; AI-Q102), by hero and tile in ascending order: at both ends of one,
    /// the way is closed in the hero's searches for the rest of the turn (`plan::ways::closed`).
    /// Kept for the fair variant and, without AI-QUIRK-1, for the faithful one.
    pub(super) crossed: Vec<(HeroId, Pos)>,
    /// The experience and the artifacts of the player's heroes at the turn's end, by hero in
    /// ascending order, until its next turn's start builds what the battles between completed
    /// (CPU-ART-015): none but after a turn's end.
    pub(super) held: Vec<(HeroId, (u32, Held))>,
    /// The goal question open until its answer ([`super::choose_or_ask`], ADR-0034): the hero's
    /// turn goes on from it. None in a turn no agent plays.
    pub(super) goal: Option<Open>,
}

/// The player's selected hero (its record's +4) and what stands with its selection
/// ([`Turn::selected`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Selection {
    /// The selected hero.
    pub(super) hero: HeroId,
    /// The turn's buffer: the danger map built at its selection (CPU-WLK-010).
    pub(super) danger: Danger,
    /// Whether the hero stands shown on its tile (CPU-WLK-015; the adventure manager's +0x20C
    /// clear), so that the planning reads it there; lifted off it else.
    pub(super) shown: bool,
}

impl Selection {
    /// `hero` selected (`hero_select` 0x417B20), lifted off its tile, its turn's buffer `danger`.
    pub(super) const fn of(hero: HeroId, danger: Danger) -> Self {
        Self {
            hero,
            danger,
            shown: false,
        }
    }
}

/// The day's marks the policy keeps for a computer-only team below Hard (CPU-TWN-011): the
/// second day of a town's mark, which the engine does not keep (TWN-BLD-004).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// The player's towns read as built in today: those built in on the day before, kept from the
    /// last turn when it was that day's; in ascending order.
    pub(super) kept: Vec<TownId>,
    /// The player's towns built in today, read at the turn's end for the next day; in ascending
    /// order.
    pub(super) next: Vec<TownId>,
}

/// The most tiles a danger map the decoding accepts has (2^20, 4 MiB: a map of 724 × 724 on two
/// levels), so that forged bytes reserve no more.
const MOST_TILES: u32 = 1 << 20;

/// The overlay of a hero whose points the original set to 0 (CPU-WLK-011).
pub(super) const ZEROED: u32 = u32::MAX;

/// `hero`'s points as the policy reads them (CPU-WLK-011): the state's less the overlay `spent`
/// takes from it, at least 0.
// rule: CPU-WLK-011
pub(super) fn points(spent: &[(HeroId, u32)], hero: &HeroOnMap) -> u32 {
    let less = spent
        .binary_search_by_key(&hero.id, |&(h, _)| h)
        .map_or(0, |at| spent[at].1);
    hero.movement.saturating_sub(less)
}

/// A turn's pass (survey §1.1): the start's folds, the first pass of heroes, the middle's folds,
/// the second pass, the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pass {
    /// The turn's start (step 3): its defence fold, then its records (CPU-STA-001, CPU-TWN-006).
    Start,
    /// The first pass of heroes (step 5).
    First,
    /// The middle (step 6): its defence fold, then its threat fold (CPU-TWN-006, CPU-STA-004).
    Middle,
    /// The middle's hire (step 6, after the builds' errand; CPU-TWN-012).
    Hire,
    /// The middle's weights and its gifts to its allies (step 6, after the hire's errand;
    /// CPU-TWN-015).
    Shares,
    /// The second pass, after the middle (step 7).
    Second,
    /// The end (step 8): the turn ends.
    Over,
}

impl Pass {
    /// The pass's code in the encoding.
    const fn code(self) -> u8 {
        match self {
            Self::Start => 0,
            Self::First => 1,
            Self::Middle => 2,
            Self::Second => 3,
            Self::Over => 4,
            Self::Hire => 5,
            Self::Shares => 6,
        }
    }

    /// The pass of `code`, if it is one's.
    const fn of_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Start),
            1 => Some(Self::First),
            2 => Some(Self::Middle),
            3 => Some(Self::Second),
            4 => Some(Self::Over),
            5 => Some(Self::Hire),
            6 => Some(Self::Shares),
            _ => None,
        }
    }
}

impl Turn {
    /// Whether `hero` is done this turn.
    pub(super) fn is_asleep(&self, hero: HeroId) -> bool {
        self.asleep.binary_search(&hero).is_ok()
    }

    /// Marks `hero` done this turn (the original's +0x11C set), once.
    pub(super) fn sleep(&mut self, hero: HeroId) {
        let _ = self
            .asleep
            .binary_search(&hero)
            .map_err(|at| self.asleep.insert(at, hero));
    }

    /// `hero` left `town` by a free Castle Gate jump ([`Self::gated`]).
    pub(super) fn left_by_gate(&mut self, hero: HeroId, town: TownId) {
        let _ = (self.gated)
            .binary_search(&(hero, town))
            .map_err(|at| self.gated.insert(at, (hero, town)));
    }

    /// `hero` came out at `exit` from the teleporter whose one exit it is ([`Self::crossed`]).
    pub(super) fn came_out(&mut self, hero: HeroId, exit: Pos) {
        let _ = (self.crossed)
            .binary_search(&(hero, exit))
            .map_err(|at| self.crossed.insert(at, (hero, exit)));
    }

    /// The selection when it is `hero`'s.
    pub(super) fn selection(&self, hero: HeroId) -> Option<&Selection> {
        self.selected.as_ref().filter(|now| now.hero == hero)
    }

    /// Whether the player's selected hero stands shown on its tile (CPU-WLK-015): `shown` from a
    /// stop (`adventure_hero_stop` 0x417680) on, lifted off it again by its next step
    /// (`mobilize_hero` 0x4175E0). Nothing without one.
    // rule: CPU-WLK-015
    pub(super) fn show(&mut self, shown: bool) {
        self.selected
            .iter_mut()
            .for_each(|selected| selected.shown = shown);
    }

    /// `hero`'s points as the policy reads them ([`points`]).
    pub(super) fn points(&self, hero: &HeroOnMap) -> u32 {
        points(&self.spent, hero)
    }

    /// Takes `less` more points from `hero` (CPU-WLK-011): [`ZEROED`] for the points set to 0
    /// (a visit's 1: [`Self::visited`]); none for 0.
    // rule: CPU-WLK-011
    pub(super) fn spend(&mut self, hero: HeroId, less: u32) {
        if less == 0 {
            return;
        }
        match self.spent.binary_search_by_key(&hero, |&(h, _)| h) {
            Ok(at) => self.spent[at].1 = self.spent[at].1.saturating_add(less),
            Err(at) => self.spent.insert(at, (hero, less)),
        }
    }

    /// `hero_visit_here` 0x4ACCA0's points less 1, at least 0, before the visit itself
    /// (CPU-WLK-011; E31 T4e2): one more taken from `hero`, but no more than the state's points
    /// `before` the visit's own gain, as the original's points were 0 there (its less 1 lost, and
    /// whatever it took before with them) and a gain after it counts whole; an overlay of 0 is
    /// none.
    // rule: CPU-WLK-011
    pub(super) fn visited(&mut self, hero: HeroId, before: u32) {
        let at = self.spent.binary_search_by_key(&hero, |&(h, _)| h);
        let less = at
            .map_or(0, |at| self.spent[at].1)
            .saturating_add(1)
            .min(before);
        match (at, less) {
            (Ok(at), 0) => {
                self.spent.remove(at);
            }
            (Ok(at), less) => self.spent[at].1 = less,
            (Err(_), 0) => {}
            (Err(at), less) => self.spent.insert(at, (hero, less)),
        }
    }
}

impl Memory {
    /// An empty memory: no turn played yet.
    pub const fn new() -> Self {
        Self {
            turn: None,
            plans: Plans(
                Vec::new(),
                Trace {
                    on: false,
                    events: Vec::new(),
                    census: Census {
                        level_ups: 0,
                        decisions: 0,
                        dropped: 0,
                    },
                    shown: false,
                    selected: Vec::new(),
                },
            ),
        }
    }

    /// Keeps the heroes it selects from now on for [`Self::take_selected`], or none (E24 L6; off by
    /// default, and in a decoded memory): for a host that shows the computers' turns. It never
    /// changes a choice, the encoding, the hash or the memory's equality.
    pub fn show(&mut self, on: bool) {
        self.plans.1.shown = on;
    }

    /// The heroes selected since the last call, in order (CPU-WLK-010: each one whose turn comes
    /// with points left while another is the selected one, whether it then does anything or not).
    pub fn take_selected(&mut self) -> Vec<HeroId> {
        core::mem::take(&mut self.plans.1.selected)
    }

    /// `hero`'s points on `day` as the policy reads them (CPU-WLK-011): the state's, less what the
    /// day's turn set aside.
    pub(super) fn points_on(&self, day: u32, hero: &HeroOnMap) -> u32 {
        let turn = self.turn.as_ref().filter(|turn| turn.day == day);
        turn.map_or(hero.movement, |turn| turn.points(hero))
    }

    /// Turns the record of the turn's events on or off (E31 T2k, `super::trace`): off by default;
    /// it never changes a choice, the encoding, the hash or the memory's equality.
    pub fn record(&mut self, on: bool) {
        self.plans.1.on = on;
    }

    /// The events recorded since the last call, in order (none while the record is off).
    pub fn take_record(&mut self) -> Vec<TraceEvent> {
        core::mem::take(&mut self.plans.1.events)
    }

    /// The census of the stubs' fallbacks since the last call (E31 T5e1, [`Census`]): the defaults
    /// [`super::choose`] took and the errands it dropped. Counted whatever the record's switch; it
    /// never changes a choice, the encoding, the hash or the memory's equality, and a decoded
    /// memory's starts at none.
    pub fn take_census(&mut self) -> Census {
        let mut census = core::mem::take(&mut self.plans.1.census);
        if let Some(turn) = self.turn.as_mut() {
            census.dropped = core::mem::take(&mut turn.record.dropped).0;
        }
        census
    }

    /// One more open decision of its own answered by the default (`AI-STUB-6`; E31 T5e1): a
    /// level-up's or another's.
    pub(super) const fn defaulted(&mut self, level_up: bool) {
        let census = &mut self.plans.1.census;
        if level_up {
            census.level_ups = census.level_ups.saturating_add(1);
        } else {
            census.decisions = census.decisions.saturating_add(1);
        }
    }

    /// The frame of the turn of `day`, if the memory holds it (no turn started).
    pub(super) fn today(&mut self, day: u32) -> Option<&mut Turn> {
        self.turn.as_mut().filter(|turn| turn.day == day)
    }

    /// Whether the memory holds an errand of the turn of `day` ([`super::choose_fair`]'s test).
    pub(super) fn errand_on(&self, day: u32) -> bool {
        (self.turn.as_ref()).is_some_and(|turn| turn.day == day && turn.errand.is_some())
    }

    /// The record of the turn of `day` and the heroes' kept plans, while the memory holds that
    /// turn (the answers' reads, E31 T4a).
    pub(super) fn record_of(&self, day: u32) -> Option<(&Record, &Plans)> {
        self.turn
            .as_ref()
            .filter(|turn| turn.day == day)
            .map(|turn| (&turn.record, &self.plans))
    }

    /// The record of the memory's last turn, whatever its day (E31 T4b: a level-up in another
    /// player's turn reads the record the computer's last turn left, as the original's lives on).
    pub(super) fn last_record(&self) -> Option<&Record> {
        self.turn.as_ref().map(|turn| &turn.record)
    }

    /// The goal question open in the memory, which [`super::choose_or_ask`] opened and its next
    /// call with an answer closes (ADR-0034): none for none.
    #[must_use]
    pub fn question(&self) -> Option<&GoalQuestion> {
        let open = (self.turn.as_ref()).and_then(|turn| turn.goal.as_ref());
        open.map(|open| &open.question)
    }

    /// The goal question open in the turn of `day`.
    pub(super) fn question_on(&self, day: u32) -> Option<&GoalQuestion> {
        self.question()
            .filter(|_| (self.turn.as_ref()).is_some_and(|turn| turn.day == day))
    }

    /// The Grail target and the team's Obelisk count of the memory's last record (CPU-STA-009;
    /// E31 T5h, for `h3 ai trace`'s trace T-B): none before its first turn. A read for tools; no
    /// choice reads it here.
    #[must_use]
    pub fn grail(&self) -> Option<(Option<Pos>, u8)> {
        self.last_record()
            .map(|record| (record.grail.target, record.grail.visited))
    }

    /// The frame of the turn of `day` and the heroes' kept plans, the frame started by `start`
    /// when the memory holds another day's or none (the computer's turn start, survey §1.5: every
    /// done mark and must-go cleared, the plans of the heroes `owns` refuses dropped), given the
    /// last turn, if one: the original's record lives on until the start recomputes it, and the
    /// marks it kept for the next day (CPU-TWN-011).
    pub(super) fn turn_of(
        &mut self,
        day: u32,
        start: impl FnOnce(Option<Turn>) -> Turn,
        owns: impl Fn(HeroId) -> bool,
    ) -> (&mut Turn, &mut Plans) {
        let turn = match self.turn.take() {
            Some(turn) if turn.day == day => turn,
            last => {
                self.plans.start(owns);
                start(last)
            }
        };
        (self.turn.insert(turn), &mut self.plans)
    }

    /// The canonical encoding (v11, [`MEMORY_ENCODING_VERSION`]), little-endian: the version
    /// (u32); 0 without a turn, else 1, the turn's day (u32), its pass (u8: 0 the start, 1 the
    /// first, 2 the middle, 3 the second, 4 the end, 5 the middle's hire, 6 its gifts), its flag
    /// (u8: 0 or 1), the hero sent out (u8 0, or 1 and the hero's id as u16), the hero whose turn
    /// goes on after its visit (u8 0, or 1, the hero's id u16 and its alone flag u8), the number of heroes done (u32) and each one's id (u16) in ascending order;
    /// then the start's record: the Eye value (i32), the number of resources (u32) and per
    /// resource the reserve, then the means, then the demand (i32 each), the rate's row (u8, 1 to
    /// 10), the mean weight (i32), the artifacts' mean (its f32 bits, u32), the Grail target (u8
    /// 0, or 1 and the tile: its column and row u16 each, its level u8) and the team's Obelisk
    /// count it was computed at (u8), and three lists, each
    /// its length (u32) then its entries in ascending id order: the heroes' values per unit (the
    /// hero's id u16, the experience weight's f32 bits u32, then the spell gains as i32: one Spell
    /// Power, one round, a Knowledge point, the mana doubled, the mana refilled), the threats (the
    /// hero's id u16, the threat i32, not 0) and the towns' counts (the town's id u16, the count
    /// u8, not 0); then the heroes' fight factors' draws, their number (u32) and by hero type the
    /// two (u8 each: 75 to 100, 100 to 125); then the Black Markets seen (CPU-OBJ-017, the fair
    /// variant's: their number u32, each in ascending order its anchor's column and row u16 each and
    /// its level u8, then what it held unsold: its length u32 and the artifacts' ids u16) and the
    /// Artifact Merchants (CPU-TWN-029: u8 0 never seen, else 1 and what they held unsold, as a
    /// market's); then what the fair variant's visits left this week (CPU-TRN-007: their number u32,
    /// each in ascending order its tile's column and row u16 each and its level u8, then the
    /// creatures left there: their number u32 and each count u32) and the tiles it was refused a dig
    /// on this week (their number u32, each as such a tile, in ascending order); then the
    /// selection (u8 0 none, else 1 with the hero lifted off its tile or 2 with
    /// it shown there (CPU-WLK-015), the hero's id u16 and its danger map: its width and height u16
    /// each, its number of tiles u32, then the tiles not 0, their number u32 and each its index u32,
    /// in ascending order, and its danger i32), the overlay (its length u32, each in ascending hero
    /// order the hero's id u16 and the points u32, not 0), the walk
    /// (u8 0 none, else 1 and the walk, `Walk::encode`), the errand (u8 0 none, else 1 and the
    /// errand, `Errand::encode`), the reach fold (u8 0 none, else 1 and the fold,
    /// `Fold::encode`) and the kept marks (CPU-TWN-011: today's, then the next day's, each its
    /// length u32 and the towns' ids u16 in ascending order), the towns left by a free gate jump
    /// (their number u32, each hero u16 and town u16), the tiles its heroes came out at from a
    /// teleporter with one exit (their number u32, each in ascending order the hero's id u16 and
    /// the tile's column and row u16 each and its level u8) and the heroes' artifacts at the turn's
    /// end (their number u32, each hero's id u16 in ascending order, its experience u32 and its
    /// artifacts, `Held::encode`) and the open goal question (u8 0 none, else 1 and it,
    /// `Open::encode`);
    /// last the kept plans, their number (u32)
    /// and each in ascending hero order: the hero's id (u16), the destination's column and row
    /// (u16 each) and level (u8), the cost beyond (u16) and the must-go (u8: 0 or 1).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(16);
        out.extend_from_slice(&MEMORY_ENCODING_VERSION.to_le_bytes());
        match &self.turn {
            None => out.push(0),
            Some(turn) => {
                out.push(1);
                out.extend_from_slice(&turn.day.to_le_bytes());
                out.push(turn.pass.code());
                out.push(u8::from(turn.flag));
                match turn.next {
                    None => out.push(0),
                    Some(hero) => {
                        out.push(1);
                        out.extend_from_slice(&hero.raw().to_le_bytes());
                    }
                }
                match turn.visit {
                    None => out.push(0),
                    Some((hero, alone)) => {
                        out.push(1);
                        out.extend_from_slice(&hero.raw().to_le_bytes());
                        out.push(u8::from(alone));
                    }
                }
                write_count(&mut out, turn.asleep.len());
                for hero in &turn.asleep {
                    out.extend_from_slice(&hero.raw().to_le_bytes());
                }
                encode_record(&mut out, &turn.record);
                encode_frame(&mut out, turn);
            }
        }
        write_count(&mut out, self.plans.0.len());
        for (hero, plan) in &self.plans.0 {
            out.extend_from_slice(&hero.raw().to_le_bytes());
            write_pos(&mut out, plan.destination);
            out.extend_from_slice(&plan.beyond.to_le_bytes());
            out.push(u8::from(plan.must_go));
        }
        out
    }

    /// The memory [`Self::encode`] wrote into `bytes`: the only memory whose encoding they are.
    ///
    /// # Errors
    ///
    /// [`MemoryError::Version`] for another version's bytes, [`MemoryError::Malformed`] for bytes
    /// that are no memory's encoding.
    pub fn decode(bytes: &[u8]) -> Result<Self, MemoryError> {
        let mut reader = Reader(bytes);
        let version = u32::from_le_bytes(reader.take().ok_or(MemoryError::Malformed)?);
        if version != MEMORY_ENCODING_VERSION {
            return Err(MemoryError::Version(version));
        }
        let turn = match reader.take::<1>().ok_or(MemoryError::Malformed)? {
            [0] => None,
            [1] => Some(reader.turn().ok_or(MemoryError::Malformed)?),
            _ => return Err(MemoryError::Malformed),
        };
        let plans = reader.plans().ok_or(MemoryError::Malformed)?;
        if reader.0.is_empty() {
            Ok(Self { turn, plans })
        } else {
            Err(MemoryError::Malformed)
        }
    }

    /// The canonical hash: FNV-1a over [`Self::encode`]'s bytes (`h3_kernel::hash`).
    pub fn hash(&self) -> u64 {
        hash_of(self)
    }
}

impl CanonicalHash for Memory {
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_bytes(&self.encode());
    }
}

/// The bytes [`Memory::decode`] has not read yet.
pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl Reader<'_> {
    /// The next `N` bytes, if there are as many.
    pub(super) fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    /// A hero's id.
    pub(super) fn hero(&mut self) -> Option<HeroId> {
        self.take()
            .map(|bytes| HeroId::new(u16::from_le_bytes(bytes)))
    }

    /// A flag (0 or 1).
    pub(super) fn flag(&mut self) -> Option<bool> {
        match self.take()? {
            [0] => Some(false),
            [1] => Some(true),
            _ => None,
        }
    }

    /// A tile: its column and row (u16 each) and its level (u8).
    pub(super) fn pos(&mut self) -> Option<Pos> {
        let [x0, x1, y0, y1, level] = self.take()?;
        Some(Pos::new(
            u16::from_le_bytes([x0, x1]),
            u16::from_le_bytes([y0, y1]),
            level,
        ))
    }

    /// A tile or none: a tag (0 none, 1 a tile) and the tile.
    pub(super) fn maybe_pos(&mut self) -> Option<Option<Pos>> {
        if self.flag()? {
            self.pos().map(Some)
        } else {
            Some(None)
        }
    }

    /// A `u32`.
    pub(super) fn word(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }

    /// A turn's frame (after its tag 1).
    fn turn(&mut self) -> Option<Turn> {
        let day = u32::from_le_bytes(self.take()?);
        let [pass] = self.take()?;
        let pass = Pass::of_code(pass)?;
        let flag = self.flag()?;
        let next = match self.take()? {
            [0] => None,
            [1] => Some(self.hero()?),
            _ => return None,
        };
        let visit = if self.flag()? {
            Some((self.hero()?, self.flag()?))
        } else {
            None
        };
        let asleep = self.ascending(|reader| reader.hero().map(|hero| (hero, ())))?;
        let asleep = asleep.into_iter().map(|(hero, ())| hero).collect();
        let record = self.record()?;
        let selected = match self.take()? {
            [0] => None,
            [tag @ (1 | 2)] => Some(Selection {
                hero: self.hero()?,
                danger: self.danger()?,
                shown: tag == 2,
            }),
            _ => return None,
        };
        let spent = self.ascending(|reader| {
            let hero = reader.hero()?;
            reader
                .word()
                .filter(|&less| less != 0)
                .map(|less| (hero, less))
        })?;
        let walk = if self.flag()? {
            Some(Walk::decode(self)?)
        } else {
            None
        };
        let errand = if self.flag()? {
            Some(Errand::decode(self)?)
        } else {
            None
        };
        let fold = if self.flag()? {
            Some(Fold::decode(self)?)
        } else {
            None
        };
        let mut towns = || {
            let towns = self.ascending(|reader| {
                let town = reader.take().map(u16::from_le_bytes)?;
                Some((TownId::new(town), ()))
            })?;
            Some(towns.into_iter().map(|(town, ())| town).collect())
        };
        let marks = Marks {
            kept: towns()?,
            next: towns()?,
        };
        let gated = self.ascending(|reader| {
            let hero = reader.hero()?;
            let town = reader.take().map(u16::from_le_bytes)?;
            Some(((hero, TownId::new(town)), ()))
        })?;
        let gated = gated.into_iter().map(|(left, ())| left).collect();
        let crossed = self.ascending(|reader| Some(((reader.hero()?, reader.pos()?), ())))?;
        let crossed = crossed.into_iter().map(|(out, ())| out).collect();
        let held = self.ascending(|reader| {
            let (hero, experience) = (reader.hero()?, reader.word()?);
            Some((hero, (experience, Held::decode(reader)?)))
        })?;
        let goal = if self.flag()? {
            Some(Open::decode(self)?)
        } else {
            None
        };
        Some(Turn {
            day,
            pass,
            flag,
            next,
            visit,
            asleep,
            record,
            selected,
            spent,
            walk,
            errand,
            fold,
            marks,
            gated,
            crossed,
            held,
            goal,
        })
    }

    /// A danger map ([`encode_frame`]).
    fn danger(&mut self) -> Option<Danger> {
        let width = u16::from_le_bytes(self.take()?);
        let height = u16::from_le_bytes(self.take()?);
        let size = self.word().filter(|&size| size <= MOST_TILES)?;
        let set = self.ascending(|reader| {
            let index = reader.word().filter(|&index| index < size)?;
            reader
                .int()
                .filter(|&danger| danger != 0)
                .map(|d| (index, d))
        })?;
        let mut tiles = vec![0; size as usize];
        for (index, danger) in set {
            tiles[index as usize] = danger;
        }
        Some(Danger {
            width,
            height,
            tiles,
        })
    }

    /// The kept plans ([`Memory::encode`]).
    fn plans(&mut self) -> Option<Plans> {
        let plans = self.ascending(|reader| {
            let hero = reader.hero()?;
            let plan = Plan {
                destination: reader.pos()?,
                beyond: u16::from_le_bytes(reader.take()?),
                must_go: reader.flag()?,
            };
            Some((hero, plan))
        })?;
        Some(Plans(plans, Trace::default()))
    }

    /// An `i32`.
    pub(super) fn int(&mut self) -> Option<i32> {
        self.take().map(i32::from_le_bytes)
    }

    /// A list's length, then its entries by `entry`, their keys in strictly ascending order. No
    /// room reserved by the length: a forged one ends at the first missing entry.
    pub(super) fn ascending<K: Ord + Copy, V>(
        &mut self,
        mut entry: impl FnMut(&mut Self) -> Option<(K, V)>,
    ) -> Option<Vec<(K, V)>> {
        let count = u32::from_le_bytes(self.take()?);
        let mut list: Vec<(K, V)> = Vec::new();
        for _ in 0..count {
            let (key, value) = entry(self)?;
            if list.last().is_some_and(|&(last, _)| last >= key) {
                return None;
            }
            list.push((key, value));
        }
        Some(list)
    }

    /// A start's record ([`encode_record`]).
    fn record(&mut self) -> Option<Record> {
        let eyes = self.int()?;
        let resources = u32::from_le_bytes(self.take()?);
        let mut arrays: [Vec<i32>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for array in &mut arrays {
            for _ in 0..resources {
                array.push(self.int()?);
            }
        }
        let [markets] = self.take()?;
        if !(1..=10).contains(&markets) {
            return None;
        }
        let mean = self.int()?;
        let artifacts = u32::from_le_bytes(self.take()?);
        let target = self.maybe_pos()?;
        let [visited] = self.take()?;
        let heroes = self.ascending(|reader| {
            let hero = reader.hero()?;
            let experience = u32::from_le_bytes(reader.take()?);
            let spells = SpellGains {
                power: reader.int()?,
                rounds: reader.int()?,
                knowledge: reader.int()?,
                doubled: reader.int()?,
                refilled: reader.int()?,
            };
            Some((hero, HeroValues { experience, spells }))
        })?;
        let threats = self.ascending(|reader| {
            let hero = reader.hero()?;
            reader
                .int()
                .filter(|&threat| threat != 0)
                .map(|threat| (hero, threat))
        })?;
        let towns = self.ascending(|reader| {
            let town = TownId::new(u16::from_le_bytes(reader.take()?));
            let [count] = reader.take()?;
            (count != 0).then_some((town, count))
        })?;
        let mut factors = Vec::new();
        for _ in 0..u32::from_le_bytes(self.take()?) {
            factors.push(self.take().filter(|&pair| Factors::drawn(pair))?);
        }
        let [reserve, means, demand] = arrays;
        Some(Record {
            eyes,
            reserve,
            means,
            demand,
            markets,
            mean,
            artifacts,
            grail: Grail { target, visited },
            heroes,
            threats,
            towns,
            factors: Factors(factors),
            seen: Seen::decode(self)?,
            left: Left::decode(self)?,
            dropped: Dropped(0),
        })
    }
}

/// A list's length as the encoding writes it (u32).
pub(super) fn write_count(out: &mut Vec<u8>, len: usize) {
    out.extend_from_slice(&u32::try_from(len).unwrap_or(u32::MAX).to_le_bytes());
}

/// A start's record as [`Memory::encode`] writes it.
fn encode_record(out: &mut Vec<u8>, record: &Record) {
    out.extend_from_slice(&record.eyes.to_le_bytes());
    write_count(out, record.reserve.len());
    for array in [&record.reserve, &record.means, &record.demand] {
        for value in array {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    out.push(record.markets);
    out.extend_from_slice(&record.mean.to_le_bytes());
    out.extend_from_slice(&record.artifacts.to_le_bytes());
    write_maybe_pos(out, record.grail.target);
    out.push(record.grail.visited);
    write_count(out, record.heroes.len());
    for (hero, values) in &record.heroes {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        out.extend_from_slice(&values.experience.to_le_bytes());
        let g = values.spells;
        for value in [g.power, g.rounds, g.knowledge, g.doubled, g.refilled] {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    write_count(out, record.threats.len());
    for (hero, threat) in &record.threats {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        out.extend_from_slice(&threat.to_le_bytes());
    }
    write_count(out, record.towns.len());
    for (town, count) in &record.towns {
        out.extend_from_slice(&town.raw().to_le_bytes());
        out.push(*count);
    }
    write_count(out, record.factors.0.len());
    for pair in &record.factors.0 {
        out.extend_from_slice(pair);
    }
    record.seen.encode(out);
    record.left.encode(out);
}

/// A tile as the encoding writes it: its column and row (u16 each), its level (u8).
pub(super) fn write_pos(out: &mut Vec<u8>, pos: Pos) {
    out.extend_from_slice(&pos.x.to_le_bytes());
    out.extend_from_slice(&pos.y.to_le_bytes());
    out.push(pos.level);
}

/// A tile or none as the encoding writes it: 0, or 1 and the tile.
pub(super) fn write_maybe_pos(out: &mut Vec<u8>, pos: Option<Pos>) {
    out.push(u8::from(pos.is_some()));
    pos.into_iter().for_each(|pos| write_pos(out, pos));
}

/// The turn's selection, overlay, walk and errand as [`Memory::encode`] writes them.
fn encode_frame(out: &mut Vec<u8>, turn: &Turn) {
    let tag = |selected: &Selection| if selected.shown { 2 } else { 1 };
    out.push(turn.selected.as_ref().map_or(0, tag));
    turn.selected.iter().for_each(|selected| {
        let danger = &selected.danger;
        out.extend_from_slice(&selected.hero.raw().to_le_bytes());
        out.extend_from_slice(&danger.width.to_le_bytes());
        out.extend_from_slice(&danger.height.to_le_bytes());
        write_count(out, danger.tiles.len());
        let set: Vec<(u32, i32)> = (0..=u32::MAX)
            .zip(&danger.tiles)
            .filter(|&(_, &d)| d != 0)
            .map(|(index, &d)| (index, d))
            .collect();
        write_count(out, set.len());
        for (index, d) in set {
            out.extend_from_slice(&index.to_le_bytes());
            out.extend_from_slice(&d.to_le_bytes());
        }
    });
    write_count(out, turn.spent.len());
    for (hero, less) in &turn.spent {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        out.extend_from_slice(&less.to_le_bytes());
    }
    out.push(u8::from(turn.walk.is_some()));
    turn.walk.iter().for_each(|walk| walk.encode(out));
    out.push(u8::from(turn.errand.is_some()));
    turn.errand.iter().for_each(|errand| errand.encode(out));
    out.push(u8::from(turn.fold.is_some()));
    turn.fold.iter().for_each(|fold| fold.encode(out));
    for towns in [&turn.marks.kept, &turn.marks.next] {
        write_count(out, towns.len());
        towns
            .iter()
            .for_each(|town| out.extend_from_slice(&town.raw().to_le_bytes()));
    }
    write_count(out, turn.gated.len());
    for (hero, town) in &turn.gated {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        out.extend_from_slice(&town.raw().to_le_bytes());
    }
    write_count(out, turn.crossed.len());
    for &(hero, exit) in &turn.crossed {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        write_pos(out, exit);
    }
    write_count(out, turn.held.len());
    for (hero, (experience, held)) in &turn.held {
        out.extend_from_slice(&hero.raw().to_le_bytes());
        out.extend_from_slice(&experience.to_le_bytes());
        held.encode(out);
    }
    out.push(u8::from(turn.goal.is_some()));
    turn.goal.iter().for_each(|goal| goal.encode(out));
}
