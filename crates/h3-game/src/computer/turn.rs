//! The turn's frame (E31 T2a; survey §1.1 to §1.4): the passes of `ai_player_turn` 0x525E80
//! (CPU-TRN-002), the order of heroes of `ai_next_hero` 0x526A90 and its copy in the second pass
//! (CPU-TRN-003), a hero's turn of `ai_hero_turn` 0x5261F0 with its garrison step (CPU-TRN-004).
//! One call gives one command: the frame runs on from its memory ([`Turn`]) until a step gives
//! one, and every step after a command reads the state the command made.
//!
//! Since T2i each hero plans (`super::plan`), since T2j on the selection's kept danger map
//! (CPU-WLK-010) and the turn's boat marks (CPU-WLK-007), and walks to its destination
//! (`super::walk`, CPU-WLK-001), a walk spanning calls: the frame resumes a walk in progress first.
//! After a walk the hero is not done: it is picked again while it has points (survey §1.2). Every
//! read of a hero's points goes through the turn's overlay (CPU-WLK-011). Since T3a an errand in
//! progress (`super::errand`, CPU-TRN-006: a payment, a run, a formation, a join) is resumed
//! before all of it ([`errand`], asked by [`super::choose`] before an open decision's answer too).
//! Since T3b the start and the middle fold the enemies' reach twice (`super::defence`,
//! CPU-TWN-006: the defence recruits as errands, then the threat fold; [`Pass::Start`],
//! [`Pass::Middle`]) and an open army dialog is answered by the join without room ([`join`],
//! CPU-ARM-008). Since T3c the middle builds (`super::build`, CPU-TWN-010) and the turn's end keeps
//! the day's marks for the next day (CPU-TWN-011); since T3d the middle is whole: after its builds
//! the hire ([`Pass::Hire`], `super::hire`, CPU-TWN-012 to -014), then the weights and the gifts to
//! the allies ([`Pass::Shares`], `super::shares`, CPU-TWN-015), each an errand. Since T3e a hero's
//! turn on its own town's entrance and a walk's move into its own town visit the town first
//! (`super::visit`, CPU-TWN-016, an errand; [`visit`]), the hero's turn going on after it. Since
//! `AI-STUB-37` was narrowed the turn's first step builds the combinations the battles of the other
//! players' turns completed ([`captured`], CPU-ART-015).
//!
//! Since E12 T40 a hero with a patrol from the map (GAM-HER-007,
//! `h3_adventure::AdventureState::patrol`) plays after the free ones and, at radius 0, never moves;
//! the planning (`super::plan`) keeps its destinations inside. The policy keeps to it on every seat
//! it plays, a human's too: no rule of the engine reads a patrol.

use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos, SearchFog, SearchMode, army_value};
use h3_content::Ruleset;
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_kernel::Rng;
use h3_towns::{TownCommand, TownHeroChange};

use super::armies::join::Join;
use super::artifacts::Valued;
use super::build::{self, Builds};
use super::defence::Fold;
use super::equip::{self, Held};
use super::errand::{self, Errand, Routine};
use super::fight::{Factors, Fighter};
use super::goals::{self, OWN, Open};
use super::hire::{self, Hiring};
use super::left::Left;
use super::meeting::{Meeting, Met};
use super::memory::{Marks, Memory, Pass, Plans, Selection, Turn, ZEROED};
use super::plan::{self, Danger, Outcome, Planner};
use super::shares::Shares;
use super::shop;
use super::spells;
use super::start::{self, Record};
use super::trace::{self, TraceEvent};
use super::trades;
use super::visit::{Visit, holds};
use super::walk::{self, Ctx, Resumed, Walk};
use crate::{Answer, GameCommand, GameRuleset, GameState, HireAnswer, MarketAnswer};

/// The player's heroes on the map from which `ai_next_hero` 0x526A90 sends no garrison hero out
/// (its test of the player record's count +0x1 against 8, as read; the engine's own bound, the
/// town part's `most_heroes`, refuses the move too: [`h3_adventure::AdventureState::town_hero_moves`]).
const HEROES_SENT_OUT_BELOW: usize = 8;

/// Whether a call asks where the heroes go (E13 T2, ADR-0034; `super::goals`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ask {
    /// It never asks: the port's own choices ([`super::choose`], [`super::choose_fair`]).
    Never,
    /// It asks ([`super::choose_or_ask`]), with the answer to the open question, the row.
    Goals(Option<usize>),
}

impl Ask {
    /// The answer to the open question, if it gives one.
    const fn answer(self) -> Option<usize> {
        match self {
            Self::Never => None,
            Self::Goals(row) => row,
        }
    }
}

/// The command of `player`'s turn now, its frame in `memory`: the start's or the middle's defence
/// recruits ([`fold`], CPU-TWN-006), the walk in progress's next command (CPU-WLK-001), a hero's
/// garrison step or a garrison hero sent out, else, once both passes find no hero, `EndTurn`
/// (CPU-TRN-002; survey §1.1). A turn of another day than the memory's starts anew ([`start`]),
/// the kept plans of the heroes `player` no longer owns (on the map or in a town's garrison)
/// dropped. The frame draws nothing (survey §1.1) but the first turn's start the heroes' fight
/// factors ([`start`], CPU-SIM-014); the planning and the walk's replans draw from `rng` (T2i) and search with the variant's fog `fog` (the planner's, [`Planner::fog`]).
/// None when it opened a goal question instead (`super::goals`, only where `ask` asks): the next
/// call goes on from its answer, the port's own choice where `ask` has none.
// rule: CPU-TRN-002
pub(super) fn step(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    (rng, fog): (&mut Rng, SearchFog),
    digs: &dyn Fn(HeroId) -> bool,
    ask: Ask,
) -> Option<GameCommand> {
    let adventure = state.adventure();
    let owns = |hero| {
        let on_map = adventure.heroes().iter().filter(|h| h.owner == player);
        let held = towns_of(state, player).filter_map(|town| adventure.town_hero(town));
        on_map.chain(held).any(|h| h.id == hero)
    };
    let (turn, plans) = memory.turn_of(
        state.day(),
        |last| start(state, rules, player, last, rng),
        owns,
    );
    if let Some(command) = captured(state, rules, player, turn, fog) {
        return Some(command);
    }
    let answered = turn.goal.take().and_then(|open| {
        let hero = adventure.hero(open.question.hero);
        hero.filter(|hero| hero.owner == player).zip(Some(open))
    });
    if let Some((hero, open)) = answered {
        let row = ask.answer().unwrap_or(OWN);
        let walk = goals::answered((state, rules), fog, (turn, plans), (hero, open), row);
        let command = goes(state, rules, player, turn, hero, walk);
        if command.is_some() {
            return command;
        }
    }
    while turn.goal.is_none() {
        if matches!(turn.pass, Pass::Start | Pass::Middle) {
            if let Some(command) = fold(state, rules, player, turn, fog) {
                return Some(command);
            }
            if turn.pass == Pass::First {
                plans.trace(|_| trace::start(turn, rules));
            }
            continue;
        }
        let rest = match turn.pass {
            Pass::Hire => hire(state, rules, player, (&mut *turn, &*plans), fog),
            Pass::Shares => gifts(state, rules, player, turn, fog),
            _ => None,
        };
        if let Some(command) = rest {
            return Some(command);
        }
        if matches!(turn.pass, Pass::Shares) {
            continue;
        }
        if let Some(walk) = turn.walk.take() {
            let mut ctx = Ctx {
                state,
                rules,
                player,
                turn: &mut *turn,
                plans: &mut *plans,
                rng: &mut *rng,
                fog,
                digs,
            };
            let after = match walk.resume(&mut ctx) {
                Resumed::Command(command) => Some(command),
                Resumed::Visit(hero, town) => visit(state, rules, player, turn, (hero, town), fog),
                // An errand that gives nothing (the attacker's split with nothing to change, a
                // gain with nothing to arrange): the walk goes on at once.
                Resumed::Errand(errand) => {
                    match resumed(state, rules, player, turn, *errand, fog) {
                        None => continue,
                        command => command,
                    }
                }
                Resumed::Over(hero) => {
                    // A hero lost in its own attack: the next one is selected anew.
                    // stub: AI-STUB-42
                    let on_map = state.adventure().hero(hero);
                    on_map.into_iter().for_each(|hero| {
                        plans.trace(|plans| TraceEvent::WalkEnd(trace::hero(turn, plans, hero)));
                    });
                    on_map.and_then(|hero| garrison(state, rules, player, turn, hero))
                }
            };
            if let Some(command) = after {
                return Some(command);
            }
        }
        let pass = turn.pass;
        if pass == Pass::Over {
            plans.trace(|plans| {
                let heroes = state.adventure().heroes().iter();
                let mine = heroes.filter(|hero| hero.owner == player);
                TraceEvent::TurnEnd(mine.map(|hero| trace::hero(turn, plans, hero)).collect())
            });
            turn.marks.next = build::marks(state, player);
            turn.held = held(state, player);
            return Some(GameCommand::EndTurn);
        }
        let visited = turn.visit.take().and_then(|(hero, alone)| {
            let on_map = state.adventure().hero(hero);
            on_map.map(|hero| (hero, alone, true))
        });
        if let Some(hero) = visited {
            let frame = (&mut *turn, &mut *plans);
            let command = hero_turn(state, rules, player, frame, hero, (rng, fog), ask);
            if command.is_some() {
                return command;
            }
            continue;
        }
        match next_hero(state, rules, player, turn) {
            Pick::Hero(hero, alone) => {
                let frame = (&mut *turn, &mut *plans);
                let hero = (hero, alone, false);
                let command = hero_turn(state, rules, player, frame, hero, (rng, fog), ask);
                if command.is_some() {
                    return command;
                }
            }
            Pick::SentOut(town, hero) => {
                turn.next = Some(hero);
                return Some(heroes(town, TownHeroChange::Leave));
            }
            Pick::None if pass == Pass::First => {
                let mean = turn.record.mean;
                plans.trace(|_| TraceEvent::Middle { mean });
                middle(state, rules, player, turn);
            }
            Pick::None => turn.pass = Pass::Over,
        }
    }
    None
}

/// The experience and the artifacts of `player`'s heroes, on the map or in a town's garrison, by
/// hero in ascending order (CPU-ART-015): what a battle of another player's turn gives them is
/// found by comparison.
fn held(state: &GameState, player: PlayerId) -> Vec<(HeroId, (u32, Held))> {
    let adventure = state.adventure();
    let on_map = adventure.heroes().iter().filter(|h| h.owner == player);
    let garrisoned = towns_of(state, player).filter_map(|town| adventure.town_hero(town));
    let mut held: Vec<(HeroId, (u32, Held))> = on_map
        .chain(garrisoned)
        .filter_map(|hero| {
            let details = state.hero(hero.id);
            details.map(|details| (hero.id, (details.experience, Held::of(details, false))))
        })
        .collect();
    // A hero is on the map or in one garrison: each once.
    let _ = h3_kernel::order::sort_by_unique_key(&mut held, |&(hero, _)| hero);
    held
}

/// The combinations that `player`'s heroes completed since its last turn's end ([`Turn::held`]),
/// as the turn's first errand (CPU-ART-015): its first command, the errand kept; none for none.
/// A battle gives a hero artifacts outside its player's turn: the loser's
/// (`battle_capture_artifacts` 0x46A070, each through `hero_give_artifact` 0x4E3070), built in
/// the original at once, in the battle's end, and arranged by nothing. Since E12 T41 so does an
/// ally's computer that meets it (`ADV-QUIRK-90`), which builds nothing (`hero_equip_artifact`
/// 0x4E2A00): in a team a hero's new artifacts are a battle's when it gained experience since, as
/// the winner that captures does (GAM-BAT-002, GAM-BAT-004).
// rule: CPU-ART-015
fn captured(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    fog: SearchFog,
) -> Option<GameCommand> {
    let adventure = state.adventure();
    let mut others = (0..adventure.players()).map(PlayerId::new);
    let team = others.any(|other| other != player && adventure.allied(other, player));
    let mut last = None;
    let mut builds = Vec::new();
    for (hero, (experience, held)) in core::mem::take(&mut turn.held) {
        let details = state.own_details(player, hero);
        if let Ok(details) = details
            && (!team || details.experience != experience)
        {
            builds.extend(held.builds(rules.core(), (hero, details)));
            last = Some(hero);
        }
    }
    let errand = last.and_then(|hero| equip::follow(builds, (hero, false)))?;
    resumed(state, rules, player, turn, errand, fog)
}

/// The errand in progress of `player`'s turn now (CPU-TRN-006; `super::errand`): its next command,
/// the errand kept, or none when the memory holds no turn of the day or no errand or the errand
/// ends (dropped). [`super::choose`] asks it first, before an open decision's answer and the
/// frame's walk and passes: an errand's dialogs (the hire dialog, the market window) are its own.
// rule: CPU-TRN-006
pub(super) fn errand(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    fog: SearchFog,
) -> Option<GameCommand> {
    let turn = memory.today(state.day())?;
    let mut errand = turn.errand.take()?;
    let mut ctx = errand::Ctx {
        state,
        rules,
        player,
        record: &mut turn.record,
        kept: &turn.marks.kept,
        fog,
    };
    let command = errand.resume(&mut ctx);
    if command.is_some() {
        turn.errand = Some(errand);
    }
    command
}

/// The turn's start (`ai_turn_start` 0x4297C0, survey §1.5; CPU-TRN-002): no hero done (every
/// hero's and garrison hero's +0x11C cleared), the turn's flag ([`turn_flag`]), its reach folds
/// ([`Pass::Start`]: since T3b the enemies' searches, `super::start::reaches`, folded first for
/// the defence recruits, [`fold`]) and, once they are done, the start's records
/// ([`super::start::recorded`], CPU-STA-001); meanwhile the record is the last turn's, which the
/// recruits' trades read and write as the original's record (the reserve, the means and the
/// demand of its last computation; a memory with no last turn holds the original's zeros, with
/// the rate's first row); no hero selected (the last pass ended with none), no points overlaid,
/// no walk; the towns the last turn built in kept marked when it was the day before's
/// (CPU-TWN-011: the mark's second day of a computer-only team below Hard, `super::build::marks`);
/// the last turn's end's artifacts, for [`captured`]. A record without the heroes' fight factors
/// (the memory's first turn; the original draws them at the new game) draws them from `rng`
/// ([`Factors::draw`], CPU-SIM-014).
// rule: CPU-SIM-014
pub(super) fn start(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    last: Option<Turn>,
    rng: &mut Rng,
) -> Turn {
    let day = state.day();
    // The first day of this week: a turn before it leaves nothing of what its visits left.
    let since = day.saturating_sub(u32::from(state.weekday(rules).get()).saturating_sub(1));
    let kept = last
        .as_ref()
        .filter(|last| last.day.wrapping_add(1) == day)
        .map_or(Vec::new(), |last| last.marks.next.clone());
    let first = Record {
        markets: 1,
        ..Record::default()
    };
    let before = last.as_ref().is_some_and(|last| last.day < since);
    let (mut record, held) = last.map_or((first, Vec::new()), |last| (last.record, last.held));
    if before {
        record.left = Left::default();
    }
    if record.factors == Factors::default() {
        record.factors = Factors::draw(rules, rng);
    }
    Turn {
        day,
        pass: Pass::Start,
        flag: turn_flag(state, player),
        next: None,
        visit: None,
        asleep: Vec::new(),
        record,
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: Some(Fold::new(start::reaches(state, rules, player))),
        marks: Marks {
            kept,
            next: Vec::new(),
        },
        gated: Vec::new(),
        crossed: Vec::new(),
        held,
        goal: None,
    }
}

/// The reach folds of the start or the middle in progress (CPU-TWN-006; `ai_enemy_reach_fold`
/// 0x4280E0 twice): the defence fold's next town's recruits as an errand, its first command;
/// once the defence fold is over, the threat fold on the same searches: at the start the whole
/// start's records ([`super::start::recorded`]) and the first pass; in the middle the threats
/// and the towns' counts, then the builds (`super::build::Builds`, CPU-TWN-010: the excluded
/// creatures once, the day's builds as an errand, its first command) and the middle's hire
/// ([`Pass::Hire`], which waits for the builds' errand: [`hire`]).
// rule: CPU-TWN-006, CPU-TWN-010
fn fold(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    fog: SearchFog,
) -> Option<GameCommand> {
    let mut fold = turn.fold.take().unwrap_or_default();
    let mut ctx = errand::Ctx {
        state,
        rules,
        player,
        record: &mut turn.record,
        kept: &turn.marks.kept,
        fog,
    };
    if let Some((errand, command)) = fold.defend(&mut ctx) {
        turn.fold = Some(fold);
        turn.errand = Some(errand);
        return Some(command);
    }
    if turn.pass == Pass::Start {
        // The census of the errands dropped so far goes on with the new record (E31 T5e1), as do
        // the heroes' fight factors (CPU-SIM-014), what the player saw in the markets (CPU-OBJ-017)
        // and what the week's visits left (CPU-TRN-007).
        let factors = core::mem::take(&mut turn.record.factors);
        let seen = core::mem::take(&mut turn.record.seen);
        let left = core::mem::take(&mut turn.record.left);
        let read = (&fold.reaches[..], &left);
        let recorded = start::recorded(state, rules, player, read, turn.flag);
        turn.record = Record {
            factors,
            seen,
            left,
            dropped: turn.record.dropped,
            ..recorded
        };
        turn.pass = Pass::First;
        return None;
    }
    let (threats, towns) = start::threats(state, rules, player, &fold.reaches);
    ctx.record.threats = threats;
    ctx.record.towns = towns;
    let mut builds = Errand::of(Routine::Build(Builds::new(state, rules, player)));
    let command = builds.resume(&mut ctx);
    turn.pass = Pass::Hire;
    turn.errand = command.is_some().then_some(builds);
    command
}

/// The visit of `town` by `hero` (`ai_town_visit` 0x5253D0; CPU-TWN-016; `super::visit::Visit`)
/// as the turn's errand, its first command. The victory town's hold is decided at its start
/// (`super::visit::holds`, CPU-TWN-024; E31 T5b): a hero that holds the town has its points set
/// to 0 (the overlay's, CPU-WLK-011; 0x525359), as the visit's errand cannot; the Grail's building
/// before it (CPU-TWN-025) changes nothing the hold reads. The hero's points left are read after
/// it: nothing else in the visit spends them.
// rule: CPU-TWN-016, CPU-TWN-024
fn visit(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    (hero, town): (HeroId, TownId),
    fog: SearchFog,
) -> Option<GameCommand> {
    let held = holds(state, rules, (player, &turn.record), (hero, town));
    if held {
        turn.spend(hero, ZEROED);
    }
    let moves = state
        .adventure()
        .hero(hero)
        .is_some_and(|on_map| turn.points(on_map) > 0);
    let routine = Routine::Visit(Visit::new(hero, town, (moves, held)));
    begin(state, rules, player, turn, routine, fog)
}

/// The middle's hire (`ai_turn_middle` 0x428DD0 at 0x428EA4, after its builds; CPU-TWN-012):
/// the hire of the day (`super::hire::choice`) as an errand (CPU-TWN-013: the Tavern's build,
/// the hire), its first command; then the middle's gifts ([`Pass::Shares`], which wait for it).
// rule: CPU-TWN-012
fn hire(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (turn, plans): (&mut Turn, &Plans),
    fog: SearchFog,
) -> Option<GameCommand> {
    turn.pass = Pass::Shares;
    let hiring = Hiring {
        state,
        rules,
        player,
        turn,
        plans,
        fog,
    };
    let chosen = hire::choice(&hiring);
    chosen.and_then(|hire| begin(state, rules, player, turn, Routine::Hire(hire), fog))
}

/// The middle's end (`ai_turn_middle` 0x428DD0 at 0x428EA9 to 0x429002; CPU-TWN-015): the
/// record's weights recomputed (`ai_resource_weights` 0x428740, `super::start::reweigh`), the
/// turn's flag set again as at the start (`ai_player_turn` 0x525FD5: a reveal of the first pass
/// that cleared it counts again in the second; the middle changes neither of its reads), the
/// second pass, and the gifts to the allies (`super::shares::Shares`) as an errand, its first
/// command, which the second pass waits for. The original's warning box for a negative resource
/// (0x42902B, a debug message) is not a rule.
// rule: CPU-TWN-015
fn gifts(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    fog: SearchFog,
) -> Option<GameCommand> {
    start::reweigh(&mut turn.record, state, rules, player);
    turn.flag = turn_flag(state, player);
    turn.pass = Pass::Second;
    let ctx = errand::Ctx {
        state,
        rules,
        player,
        record: &mut turn.record,
        kept: &turn.marks.kept,
        fog,
    };
    let shares = Shares::of(&ctx);
    shares.and_then(|shares| begin(state, rules, player, turn, Routine::Shares(shares), fog))
}

/// The errand of `routine` started in `turn` (CPU-TRN-006): its first command, the errand kept;
/// none when it gives none.
fn begin(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    routine: Routine,
    fog: SearchFog,
) -> Option<GameCommand> {
    resumed(state, rules, player, turn, Errand::of(routine), fog)
}

/// The errand `errand`, its batch perhaps given already, started in `turn` (CPU-TRN-006): its
/// first command, the errand kept; none when it gives none.
fn resumed(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    mut errand: Errand,
    fog: SearchFog,
) -> Option<GameCommand> {
    let mut ctx = errand::Ctx {
        state,
        rules,
        player,
        record: &mut turn.record,
        kept: &turn.marks.kept,
        fog,
    };
    let command = errand.resume(&mut ctx);
    turn.errand = command.is_some().then_some(errand);
    command
}

/// The middle between the passes (`ai_turn_middle` 0x428DD0, survey §1.5), its start: the
/// record's reserve less the day's income, at least 0 (0x428E11 to 0x428E32, the income
/// `player_daily_income` 0x4B8AF0's), then both reach folds again on new searches
/// ([`super::start::reaches`], [`Pass::Middle`], [`fold`]).
// rule: CPU-TWN-006
fn middle(state: &GameState, rules: &GameRuleset, player: PlayerId, turn: &mut Turn) {
    let income = trades::income(state, rules, player);
    for (reserve, daily) in turn.record.reserve.iter_mut().zip(income) {
        *reserve = reserve.wrapping_sub(daily).max(0);
    }
    turn.fold = Some(Fold::new(start::reaches(state, rules, player)));
    turn.pass = Pass::Middle;
}

/// The join without room of `player`'s open army dialog (CPU-ARM-008; `super::armies::join`): a
/// join's dialog (not a mine's Leave Guards) while the memory holds the turn of the day starts
/// the join as the turn's errand; its first command, the errand kept. None: no such dialog, no
/// turn, or the join gives none (the caller answers by default).
// rule: CPU-ARM-008
pub(super) fn join(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    fog: SearchFog,
) -> Option<GameCommand> {
    let open = state
        .army_dialog(player)
        .filter(|_| state.leave_guards(player).is_none());
    let ((hero, group), turn) = open.zip(memory.today(state.day()))?;
    begin(
        state,
        rules,
        player,
        turn,
        Routine::Join(Join::new(hero, group)),
        fog,
    )
}

/// An own mine's Leave Guards dialog of `player`'s, closed at once (CPU-ANS-013, since E31
/// T4e1): the original shows it to a human visitor alone (`visit_mine` 0x4A39A0 at 0x4A3A00), its
/// computer leaving the mine's guards as they are; the engine opens it for every owner's visitor
/// (GAM-DEC-004, ADV-MIN-002), and its close keeps the group on the mine. None for any other
/// decision.
// rule: CPU-ANS-013
pub(super) fn leave_guards(state: &GameState, player: PlayerId) -> Option<GameCommand> {
    state
        .leave_guards(player)
        .map(|_| GameCommand::Answer(Answer::Close))
}

/// The exchange of an open meeting or map garrison's exchange of `player`'s (`ai_meeting`
/// 0x525DC0, `ai_garrison_visit` 0x524370; CPU-ANS-010): the meeting's errand
/// (`super::meeting::Meeting`) begun with its first command; none for any other decision or
/// outside its turn (the default then closes it). An ally's hero as an own one where the engine
/// takes it (GAM-TEM-003, `GameState::takes_from_allies`: a seat that is no human's), else left at
/// once; always left by the fair variant, which `fog` tells, as it plays by a human's rules (E12
/// T41, ADR-0030 points 11 and 14). A meeting with a hero, an own or an ally's, exchanged or left,
/// shows the visitor on its tile again (`visit_hero` 0x4A2800 at 0x4A280C, before its test of the
/// team, no lift after `ai_meeting`; CPU-WLK-015).
pub(super) fn meet(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    fog: SearchFog,
) -> Option<GameCommand> {
    let own = || {
        state.meeting_ally_of(player).is_none()
            || fog == SearchFog::Computer && state.takes_from_allies(rules, player)
    };
    let met = state
        .meeting(player)
        .map(|[visitor, other]| {
            if own() {
                Meeting::new(visitor, Met::Hero(other))
            } else {
                Meeting::left(visitor, Met::Hero(other))
            }
        })
        .or_else(|| {
            state
                .exchange(player)
                .map(|exchange| Meeting::new(exchange.hero, Met::Garrison))
        });
    let (meeting, turn) = met.zip(memory.today(state.day()))?;
    if state.meeting(player).is_some() {
        turn.show(true);
        // What the exchange puts on completes nothing and is arranged by itself (CPU-ART-015):
        // the walk that met it at a gate's other end kept the artifacts before its jump.
        turn.walk.iter_mut().for_each(|walk| walk.held = None);
    }
    begin(state, rules, player, turn, Routine::Meeting(meeting), fog)
}

/// The answer in an open purchase's window of `player`'s (`super::shop::answer`; CPU-ANS-006 to
/// -009), with the memory's turn of the day; leaving a Black Market begins the errand
/// (`super::shop::Arrange`), resumed at the next call, of the combinations its purchases completed
/// (CPU-ART-015: against the walk's artifacts before its move there, taken from it, so that the
/// walk deals with no gain of its own), then of the hero's arrangement when the purchases end with
/// it. None for any other decision or outside its turn.
pub(super) fn shop(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    fog: SearchFog,
) -> Option<GameCommand> {
    let answer = memory
        .record_of(state.day())
        .and_then(|turn| shop::answer(state, rules, player, turn))?;
    let stock = state
        .hire_dialog(player)
        .filter(|_| fog == SearchFog::Human && answer == Answer::Hire(HireAnswer::Close))
        .and_then(|dialog| shop::left(state, rules, dialog));
    let left = matches!(answer, Answer::Market(MarketAnswer::Leave));
    let visit = state.market(player).filter(|_| left);
    let ended = visit.and_then(|visit| shop::ended(state, rules, visit));
    let mut turn = memory.today(state.day());
    let kept = turn.as_deref_mut().zip(stock);
    kept.into_iter()
        .for_each(|(turn, (pos, counts))| turn.record.left.keep(pos, counts));
    turn.zip(ended).into_iter().for_each(|(turn, hero)| {
        let held = turn.walk.as_mut().and_then(|walk| walk.held.take());
        let builds = held.zip(state.hero(hero.0)).map(|(held, details)| {
            let bought = (hero.0, details);
            held.builds(rules.core(), bought)
        });
        turn.errand = equip::follow(builds.unwrap_or_default(), hero);
    });
    Some(GameCommand::Answer(answer))
}

/// The turn's flag F (survey §1.1 step 4): the game's difficulty above Easy (the game's +0x1F6D8
/// not 0) and a town owned (the player record's +0x3E not 0).
fn turn_flag(state: &GameState, player: PlayerId) -> bool {
    state.adventure().difficulty() > 0 && towns_of(state, player).next().is_some()
}

/// The next hero to play ([`next_hero`]).
pub(super) enum Pick<'s> {
    /// A hero on the map, and the alone flag: it alone qualified.
    Hero(&'s HeroOnMap, bool),
    /// A garrison hero to send out onto its town's entrance; it plays next, without the alone
    /// flag.
    SentOut(TownId, HeroId),
    /// No hero: the pass ends.
    None,
}

/// The next hero of `player`'s pass (`ai_next_hero` 0x526A90, the second pass's copy at
/// 0x526000; survey §1.2; CPU-TRN-003): the hero a garrison just sent out, if it stands on the
/// map; else among its heroes on the map with points left (the overlay's, CPU-WLK-011) and not
/// done, the least sum of the primary skills ([`primary_sum`]), a tie to the earlier in its list
/// of heroes (GAM-HER-003), the alone flag when it alone qualified. Before the sum a hero without
/// a patrol comes before one with (0x526B42, the copy's 0x5260A2; GAM-HER-007, E12 T40), whatever
/// its radius. With none the player's selected hero none (0x526B9A, 0x5260F9: the selection and its
/// danger map dropped, CPU-WLK-010); then with fewer than eight heroes on the map, the first of its
/// towns (in `TownId` order, the engine's order of a player's towns) whose garrison hero carries
/// creatures, has points and is not done, with no hero on its entrance: that hero sent out, if the
/// engine allows the move (`TownHeroChange::Leave`; the original's `town_garrison_to_visitor`
/// 0x5BE390 tests nothing more).
// rule: CPU-TRN-003
pub(super) fn next_hero<'s>(
    state: &'s GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
) -> Pick<'s> {
    let adventure = state.adventure();
    if let Some(hero) = turn.next.take().and_then(|hero| adventure.hero(hero)) {
        return Pick::Hero(hero, false);
    }
    let mut best: Option<((bool, u16, u32), &HeroOnMap)> = None;
    let mut qualifying = 0_usize;
    for hero in adventure
        .heroes()
        .iter()
        .filter(|hero| hero.owner == player && turn.points(hero) > 0 && !turn.is_asleep(hero.id))
    {
        qualifying += 1;
        let patrols = adventure.patrol(hero.id).is_some();
        let key = (patrols, primary_sum(state, rules, hero.id), hero.listed);
        if best.is_none_or(|(least, _)| key < least) {
            best = Some((key, hero));
        }
    }
    if let Some((_, hero)) = best {
        return Pick::Hero(hero, qualifying == 1);
    }
    turn.selected = None;
    let on_map = adventure
        .heroes()
        .iter()
        .filter(|hero| hero.owner == player)
        .count();
    if on_map >= HEROES_SENT_OUT_BELOW {
        return Pick::None;
    }
    let most = most_heroes(rules);
    towns_of(state, player)
        .find_map(|town| {
            let held = adventure.town_hero(town)?;
            let sent = adventure.town_visitor(town).is_none()
                && carries_creatures(&held.army)
                && turn.points(held) > 0
                && !turn.is_asleep(held.id);
            sent.then_some((town, held.id))
        })
        .filter(|&(town, _)| adventure.town_hero_moves(rules.adventure(), player, (town, most))[1])
        .map_or(Pick::None, |(town, hero)| Pick::SentOut(town, hero))
}

/// A hero's primary skills as `ai_next_hero` 0x526A90 sums them (survey §1.2): each of the four
/// effective values the adventure map reads (`h3_heroes::primary_skills`, the original's +0x476
/// to +0x479 with the worn artifacts) counted by [`counted`], Attack and Defense from 0, Spell
/// Power and Knowledge from 1.
fn primary_sum(state: &GameState, rules: &GameRuleset, hero: HeroId) -> u16 {
    state
        .hero(hero)
        .map_or(0, |details| primary_sum_of(details, rules.core()))
}

/// [`primary_sum`] of a hero's details (`hero_primary_sum` 0x4E5960 sums the same: each held to
/// 0 to 99, Spell Power and Knowledge at least 1; E31 T2f, the Ballista's value).
pub(super) fn primary_sum_of(details: &HeroDetails, core: &Ruleset) -> u16 {
    let [attack, defense, power, knowledge] = h3_heroes::primary_skills(details, core);
    counted(attack, 0) + counted(defense, 0) + counted(power, 1) + counted(knowledge, 1)
}

/// The primary sum a meeting of two colleagues compares (`ai_meeting` 0x525DC0, its value at
/// 0x528D0C; CPU-ANS-010, CPU-OBJ-007): with `slips` (AI-QUIRK-1) [`primary_sum_of`], the worn
/// artifacts counted (`hero_equip_artifact` 0x4E2A00 adds theirs to the summed +0x476 to +0x479),
/// so the artifacts the meeting moves after the army can turn the sums and the next meeting moves
/// all back (survey §5.5 #86); without, the hero's own skills alone (`HeroDetails::primary`),
/// each counted alike (the user's, AI-Q58).
pub(super) fn meeting_sum_of(details: &HeroDetails, core: &Ruleset, slips: bool) -> u16 {
    if slips {
        return primary_sum_of(details, core);
    }
    let [attack, defense, power, knowledge] = details.primary;
    counted(attack, 0) + counted(defense, 0) + counted(power, 1) + counted(knowledge, 1)
}

/// One primary skill as `ai_next_hero` 0x526A90 counts it: its signed byte above 99 as 99,
/// above 0 as itself, else `floor` (0 for Attack and Defense, 1 for Spell Power and Knowledge).
pub(super) fn counted(value: u8, floor: u16) -> u16 {
    match i8::from_ne_bytes([value]) {
        100.. => 99,
        skill @ 1..=99 => skill.unsigned_abs().into(),
        _ => floor,
    }
}

/// `hero`'s turn (`ai_hero_turn` 0x5261F0; survey §1.3; CPU-TRN-004), `alone` its alone flag:
/// first, unless `visited` (its turn going on after it), a visit of its own town on whose entrance
/// it stands (`ai_town_visit` 0x5253D0 at 0x526262, at every pick; [`visit`], CPU-TWN-016): the
/// visit's errand, the hero kept to go on ([`Turn::visit`]); then a hero with a patrol of radius 0
/// (GAM-HER-007, E12 T40) loses its points and its turn ends, no selection, search or garrison
/// step (0x526267 to 0x526281): it never moves; then with points left (the visit spends none, but
/// its victory town's hold sets them to 0, CPU-TWN-024: then nothing but the garrison step,
/// 0x5262B0) the selection and the danger map
/// ([`select`]), the boat marks (`walk::marks`) and the search ([`search_and_walk`]): a destination
/// starts the walk, which the frame resumes, its garrison step after it; else the hero is done and
/// [`garrison`]'s step. A pick on a town's entrance, the player's or an ally's,
/// ends its visit with the selected hero shown on its tile (0x52596B; CPU-WLK-015). Where `ask`
/// asks, the search's end is a goal question instead ([`goals::ask`], [`Turn::goal`]), unless it
/// leaves nothing to choose.
// rule: CPU-TRN-004
fn hero_turn(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (turn, plans): (&mut Turn, &mut Plans),
    (hero, alone, visited): (&HeroOnMap, bool, bool),
    (rng, fog): (&mut Rng, SearchFog),
    ask: Ask,
) -> Option<GameCommand> {
    if !visited {
        let second = turn.pass == Pass::Second;
        plans.trace(|plans| TraceEvent::HeroTurn {
            hero: trace::hero(turn, plans, hero),
            second,
        });
        let entered = state.adventure().map().town_at(hero.pos);
        entered.iter().for_each(|_| turn.show(true));
        let town = entered.filter(|&town| owner(state, town) == Some(player));
        if let Some(town) = town {
            turn.visit = Some((hero.id, alone));
            return visit(state, rules, player, turn, (hero.id, town), fog);
        }
    }
    // The points the overlay's (CPU-WLK-011), so the hero is not picked again in either pass.
    let patrol = state.adventure().patrol(hero.id);
    if patrol.is_some_and(|patrol| patrol.radius == 0) {
        turn.spend(hero.id, ZEROED);
        return None;
    }
    if turn.points(hero) == 0 {
        return garrison(state, rules, player, turn, hero);
    }
    if turn.selection(hero.id).is_none() {
        plans.select(hero.id);
    }
    let alone = select(state, rules, turn, (hero, alone));
    let marks = walk::marks(state, rules, player);
    let last = plans.get(hero.id).map(|plan| plan.destination);
    let outcome = search_and_walk(
        state,
        rules,
        (turn, plans),
        (hero, alone, &marks),
        (rng, fog),
    );
    let mut own = None;
    let walk = match outcome {
        Outcome::Walks(walking) => {
            own = walking.destination.pos;
            plans.trace(|plans| TraceEvent::WalkStart(trace::hero(turn, plans, hero)));
            let points = turn.points(hero);
            let target = turn.record.grail.target;
            Some(Walk::start(
                (state, rules),
                (fog, &turn.record.left),
                (hero, target),
                walking,
                (plans, points),
                marks,
            ))
        }
        Outcome::Nothing | Outcome::Waits => None,
    };
    if ask != Ask::Never
        && let Some(question) = goals::ask((state, rules), fog, turn, hero, (last, own))
    {
        turn.goal = Some(Open { question, walk });
        return None;
    }
    goes(state, rules, player, turn, hero, walk)
}

/// What `hero`'s planning ends in (`ai_hero_turn` 0x5261F0 after 0x526571): its walk `walk`, which
/// the frame resumes; none: the hero done and [`garrison`]'s step.
fn goes(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &mut Turn,
    hero: &HeroOnMap,
    walk: Option<Walk>,
) -> Option<GameCommand> {
    if walk.is_none() {
        turn.sleep(hero.id);
        return garrison(state, rules, player, turn, hero);
    }
    turn.walk = walk;
    None
}

/// The selection (`ai_hero_turn` 0x5261F0 at 0x526340..0x5263B1; survey §1.3 steps 3, 4;
/// CPU-WLK-010): a hero not the player's selected one is selected, the turn's buffer cleared and
/// the danger map built into it (`plan::danger_map`: none on Easy without a human on the team),
/// the hero lifted off its tile; the selected hero picked again (it walked last) keeps the buffer,
/// stands as its last stop left it (shown or lifted, CPU-WLK-015) and loses its alone flag.
/// Returns the alone flag.
// rule: CPU-WLK-010, CPU-WLK-015
fn select(
    state: &GameState,
    rules: &GameRuleset,
    turn: &mut Turn,
    (hero, alone): (&HeroOnMap, bool),
) -> bool {
    if turn.selection(hero.id).is_some() {
        return false;
    }
    let danger = state.hero(hero.id).map_or_else(Danger::default, |details| {
        let fighter = Fighter {
            on_map: hero,
            details,
        };
        plan::danger_map(state, rules, (fighter, &turn.record.factors))
    });
    turn.selected = Some(Selection::of(hero.id, danger));
    alone
}

/// A hero's search (`ai_hero_turn` 0x5261F0 at 0x526571; survey §1.3, §1.4): the planning
/// (`plan::search_and_walk`) of the hero ([`planning`]) with the turn's boat marks `marks` and the
/// variant's fog `fog`; nothing for a hero without details.
fn search_and_walk(
    state: &GameState,
    rules: &GameRuleset,
    (turn, plans): (&Turn, &mut Plans),
    (hero, alone, marks): (&HeroOnMap, bool, &[Pos]),
    (rng, fog): (&mut Rng, SearchFog),
) -> Outcome {
    let marks = (marks, SearchMode::Plan, fog);
    planning(state, rules, turn, hero, marks, |planner| {
        plan::search_and_walk(planner, plans, alone, rng)
    })
    .unwrap_or(Outcome::Nothing)
}

/// `f` of the planner of `hero` in `turn` (none for a hero without details): on its values'
/// reads (the turn start's record and weights, its caster record), the turn's danger map (the
/// selection's, CPU-WLK-010; an empty one for another hero's) and whether it stands shown on its
/// tile (the selection's, CPU-WLK-015), the turn's flag, the boat marks,
/// the search's mode and the variant's fog of `marks`, its points and its colleagues' through the
/// overlay (CPU-WLK-011).
pub(super) fn planning<T>(
    state: &GameState,
    rules: &GameRuleset,
    turn: &Turn,
    hero: &HeroOnMap,
    (marks, mode, fog): (&[Pos], SearchMode, SearchFog),
    f: impl FnOnce(&Planner<'_>) -> T,
) -> Option<T> {
    let empty = Danger::default();
    let selected = turn.selection(hero.id);
    let danger = selected.map_or(&empty, |now| &now.danger);
    let shown = selected.is_some_and(|now| now.shown);
    let on_map = HeroOnMap {
        movement: turn.points(hero),
        ..hero.clone()
    };
    state.hero(hero.id).map(|details| {
        let fighter = Fighter {
            on_map: &on_map,
            details,
        };
        let record = &turn.record;
        let weights = record.weights(rules);
        let caster = spells::record(state, rules, fighter);
        let valued = Valued::with(state, rules, (record, &weights), (fighter, caster)).under(fog);
        let planner = Planner {
            mode,
            marks,
            fog,
            spent: &turn.spent,
            kept: &turn.marks.kept,
            gated: &turn.gated,
            crossed: &turn.crossed,
            shown,
            ..Planner::new((state, rules), &valued, (record, danger, turn.flag))
        };
        f(&planner)
    })
}

/// The garrison step at the end of `hero`'s turn (`ai_hero_turn` 0x52667F; survey §1.3 step 7):
/// a hero without points (the overlay's, 0x52668A) or done (0x526691) on an own town's
/// entrance goes into the garrison when no hero holds it (`TownHeroChange::Enter`: the original's
/// `town_visitor_to_garrison` 0x4B9FC0 does nothing when the armies do not merge, as the engine
/// refuses); with a garrison hero the two change places when that hero has points and is not
/// done, or carries creatures worth less than the visitor's army (`army_value` 0x44AC80,
/// `h3_adventure::army_value`; `TownHeroChange::Swap`). No step where the engine refuses it.
fn garrison(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    turn: &Turn,
    hero: &HeroOnMap,
) -> Option<GameCommand> {
    if turn.points(hero) > 0 && !turn.is_asleep(hero.id) {
        return None;
    }
    let adventure = state.adventure();
    let town = adventure
        .map()
        .town_at(hero.pos)
        .filter(|&town| owner(state, town) == Some(player))?;
    let (change, index) = match adventure.town_hero(town) {
        None => (TownHeroChange::Enter, 0),
        Some(held) => {
            let awake = turn.points(held) > 0 && !turn.is_asleep(held.id);
            let core = rules.core();
            let weaker = carries_creatures(&held.army)
                && army_value(core, &held.army) < army_value(core, &hero.army);
            if !(awake || weaker) {
                return None;
            }
            (TownHeroChange::Swap, 2)
        }
    };
    let legal = adventure.town_hero_moves(rules.adventure(), player, (town, most_heroes(rules)));
    legal[index].then(|| heroes(town, change))
}

/// Whether an army holds a creature (`army_creature_count` 0x44ADA0 above 0).
fn carries_creatures(army: &[ArmyStack]) -> bool {
    army.iter().any(|stack| stack.count > 0)
}

/// The hero move `change` at `town` (TWN-ROW-002 to -004).
const fn heroes(town: TownId, change: TownHeroChange) -> GameCommand {
    GameCommand::Town(TownCommand::Heroes { town, change })
}

/// The town part's most heroes on the map (TWN-ROW-003), the bound of the engine's moves.
fn most_heroes(rules: &GameRuleset) -> u8 {
    rules
        .towns()
        .params()
        .map_or(0, |params| params.most_heroes)
}

/// The owner of `town`, none for a neutral town.
pub(super) fn owner(state: &GameState, town: TownId) -> Option<PlayerId> {
    let adventure = state.adventure();
    adventure
        .map()
        .town_object(town)
        .and_then(|index| adventure.owner(index))
}

/// `player`'s towns in `TownId` order: the engine's order of a player's towns (its upper bars',
/// `AdventureState::upper_bars`), for the original's town list (player +0x40).
pub(super) fn towns_of(
    state: &GameState,
    player: PlayerId,
) -> impl Iterator<Item = TownId> + use<'_> {
    let count = state.adventure().map().towns().len();
    (0..=u16::MAX)
        .take(count)
        .map(TownId::new)
        .filter(move |&town| owner(state, town) == Some(player))
}
