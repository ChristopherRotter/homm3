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
//! progress (`super::errand`, CPU-TRN-006: a payment, a run, a formation) is resumed before all
//! of it ([`errand`], asked by [`super::choose`] before an open decision's answer too).
//!
//! What the frame calls and the engine or E31 has not built yet is stubbed: the middle
//! (`AI-STUB-3`, increment 3; the start's records since T2d, `super::start`), the town visit
//! (`AI-STUB-4`, increment 3) and the patrol (`AI-STUB-5`: no patrol in the game state).

use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos, SearchMode, army_value};
use h3_content::Ruleset;
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_kernel::Rng;
use h3_towns::{TownCommand, TownHeroChange};

use super::artifacts::Valued;
use super::errand;
use super::fight::Fighter;
use super::memory::{Memory, Pass, Plans, Turn};
use super::plan::{self, Danger, Outcome, Planner};
use super::spells;
use super::trace::{self, TraceEvent};
use super::walk::{self, Ctx, Resumed, Walk};
use crate::{GameCommand, GameRuleset, GameState};

/// The player's heroes on the map from which `ai_next_hero` 0x526A90 sends no garrison hero out
/// (its test of the player record's count +0x1 against 8, as read; the engine's own bound, the
/// town part's `most_heroes`, refuses the move too: [`h3_adventure::AdventureState::town_hero_moves`]).
const HEROES_SENT_OUT_BELOW: usize = 8;

/// The command of `player`'s turn now, its frame in `memory`: the walk in progress's next command
/// (CPU-WLK-001), a hero's garrison step or a garrison hero sent out, else, once both passes find
/// no hero, `EndTurn` (CPU-TRN-002; survey §1.1). A turn of another day than the memory's starts
/// anew ([`start`]), the kept plans of the heroes `player` no longer owns (on the map or in a
/// town's garrison) dropped. The frame draws nothing (survey §1.1); the planning and the walk's
/// replans draw from `rng` (T2i).
// rule: CPU-TRN-002
pub(super) fn step(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    memory: &mut Memory,
    rng: &mut Rng,
) -> GameCommand {
    let adventure = state.adventure();
    let owns = |hero| {
        let on_map = adventure.heroes().iter().filter(|h| h.owner == player);
        let held = towns_of(state, player).filter_map(|town| adventure.town_hero(town));
        on_map.chain(held).any(|h| h.id == hero)
    };
    let fresh = !memory.plays(state.day());
    let (turn, plans) = memory.turn_of(state.day(), || start(state, rules, player), owns);
    if fresh {
        plans.trace(|_| trace::start(turn, rules));
    }
    loop {
        if let Some(walk) = turn.walk.take() {
            let mut ctx = Ctx {
                state,
                rules,
                player,
                turn: &mut *turn,
                plans: &mut *plans,
                rng: &mut *rng,
            };
            match walk.resume(&mut ctx) {
                Resumed::Command(command) => return command,
                Resumed::Over(hero) => {
                    let on_map = state.adventure().hero(hero);
                    on_map.into_iter().for_each(|hero| {
                        plans.trace(|plans| TraceEvent::WalkEnd(trace::hero(turn, plans, hero)));
                    });
                    let after = on_map.and_then(|hero| garrison(state, rules, player, turn, hero));
                    if let Some(command) = after {
                        return command;
                    }
                }
            }
        }
        let pass = turn.pass;
        if pass == Pass::Over {
            plans.trace(|plans| {
                let heroes = state.adventure().heroes().iter();
                let mine = heroes.filter(|hero| hero.owner == player);
                TraceEvent::TurnEnd(mine.map(|hero| trace::hero(turn, plans, hero)).collect())
            });
            return GameCommand::EndTurn;
        }
        match next_hero(state, rules, player, turn) {
            Pick::Hero(hero, alone) => {
                let frame = (&mut *turn, &mut *plans);
                if let Some(command) = hero_turn(state, rules, player, frame, (hero, alone), rng) {
                    return command;
                }
            }
            Pick::SentOut(town, hero) => {
                turn.next = Some(hero);
                return heroes(town, TownHeroChange::Leave);
            }
            Pick::None if pass == Pass::First => {
                plans.trace(|_| TraceEvent::Middle);
                middle(state, player, turn);
                turn.pass = Pass::Second;
            }
            Pick::None => turn.pass = Pass::Over,
        }
    }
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
) -> Option<GameCommand> {
    let turn = memory.today(state.day())?;
    let mut errand = turn.errand.take()?;
    let mut ctx = errand::Ctx {
        state,
        rules,
        player,
        record: &mut turn.record,
    };
    let command = errand.resume(&mut ctx);
    if command.is_some() {
        turn.errand = Some(errand);
    }
    command
}

/// The turn's start (`ai_turn_start` 0x4297C0, survey §1.5; CPU-TRN-002): no hero done (every
/// hero's and garrison hero's +0x11C cleared), the first pass, the turn's flag ([`turn_flag`])
/// and since T2d the start's records ([`super::start::record`], CPU-STA-001); no hero selected
/// (the last pass ended with none), no points overlaid, no walk.
fn start(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Turn {
    Turn {
        day: state.day(),
        pass: Pass::First,
        flag: turn_flag(state, player),
        next: None,
        asleep: Vec::new(),
        record: super::start::record(state, rules, player),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
    }
}

/// The middle between the passes (`ai_turn_middle` 0x428DD0, survey §1.5): after it the turn's
/// flag is set again as at the start (`ai_player_turn` 0x525FD5), so a reveal of the first pass
/// that cleared it counts again in the second.
fn middle(state: &GameState, player: PlayerId, turn: &mut Turn) {
    // stub: AI-STUB-3
    turn.flag = turn_flag(state, player);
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
/// of heroes (GAM-HER-003), the alone flag when it alone qualified. A free hero before a
/// patrolling one: the engine has no patrol, every hero is free (`AI-STUB-5`). With none the
/// player's selected hero none (0x526B9A, 0x5260F9: the selection and its danger map dropped,
/// CPU-WLK-010); then with fewer than eight heroes on the map,
/// the first of its towns (in `TownId` order, the engine's order of a player's towns) whose
/// garrison hero carries creatures, has points and is not done, with no hero on its entrance:
/// that hero sent out, if the engine allows the move (`TownHeroChange::Leave`; the original's
/// `town_garrison_to_visitor` 0x5BE390 tests nothing more).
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
    // stub: AI-STUB-5
    let mut best: Option<((u16, u32), &HeroOnMap)> = None;
    let mut qualifying = 0_usize;
    for hero in adventure
        .heroes()
        .iter()
        .filter(|hero| hero.owner == player && turn.points(hero) > 0 && !turn.is_asleep(hero.id))
    {
        qualifying += 1;
        let key = (primary_sum(state, rules, hero.id), hero.listed);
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
/// first a visit of the town on whose entrance it stands (`ai_town_visit` 0x5253D0, increment 3:
/// `AI-STUB-4`) and the patrol of radius 0 that never moves (`AI-STUB-5`); then with points left
/// (every hero picked has them until the visit spends points) the selection and the danger map
/// ([`select`]), the boat marks (`walk::marks`) and the search ([`search_and_walk`]): a
/// destination starts the walk, which the frame resumes, its garrison step after it; else the
/// hero is done and [`garrison`]'s step.
// rule: CPU-TRN-004
fn hero_turn(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (turn, plans): (&mut Turn, &mut Plans),
    (hero, alone): (&HeroOnMap, bool),
    rng: &mut Rng,
) -> Option<GameCommand> {
    let second = turn.pass == Pass::Second;
    plans.trace(|plans| TraceEvent::HeroTurn {
        hero: trace::hero(turn, plans, hero),
        second,
    });
    // stub: AI-STUB-4
    // stub: AI-STUB-5
    let alone = select(state, rules, turn, (hero, alone));
    let marks = walk::marks(state, rules, player);
    match search_and_walk(state, rules, (turn, plans), (hero, alone, &marks), rng) {
        Outcome::Walks(walking) => {
            plans.trace(|plans| TraceEvent::WalkStart(trace::hero(turn, plans, hero)));
            let points = turn.points(hero);
            let walk = Walk::start((state, hero), walking, (plans, points), marks);
            turn.walk = Some(walk);
            None
        }
        Outcome::Nothing | Outcome::Waits => {
            turn.sleep(hero.id);
            garrison(state, rules, player, turn, hero)
        }
    }
}

/// The selection (`ai_hero_turn` 0x5261F0 at 0x526340..0x5263B1; survey §1.3 steps 3, 4;
/// CPU-WLK-010): a hero not the player's selected one is selected, the turn's buffer cleared and
/// the danger map built into it (`plan::danger_map`: none on Easy without a human on the team);
/// the selected hero picked again (it walked last) keeps the buffer and loses its alone flag.
/// Returns the alone flag.
// rule: CPU-WLK-010
fn select(
    state: &GameState,
    rules: &GameRuleset,
    turn: &mut Turn,
    (hero, alone): (&HeroOnMap, bool),
) -> bool {
    let again = turn
        .selected
        .as_ref()
        .is_some_and(|&(selected, _)| selected == hero.id);
    if again {
        return false;
    }
    let danger = state.hero(hero.id).map_or_else(Danger::default, |details| {
        let fighter = Fighter {
            on_map: hero,
            details,
        };
        plan::danger_map(state, rules, fighter)
    });
    turn.selected = Some((hero.id, danger));
    alone
}

/// A hero's search (`ai_hero_turn` 0x5261F0 at 0x526571; survey §1.3, §1.4): the planning
/// (`plan::search_and_walk`) of the hero ([`planning`]) with the turn's boat marks `marks`;
/// nothing for a hero without details.
fn search_and_walk(
    state: &GameState,
    rules: &GameRuleset,
    (turn, plans): (&Turn, &mut Plans),
    (hero, alone, marks): (&HeroOnMap, bool, &[Pos]),
    rng: &mut Rng,
) -> Outcome {
    let marks = (marks, SearchMode::Plan);
    planning(state, rules, turn, hero, marks, |planner| {
        plan::search_and_walk(planner, plans, alone, rng)
    })
    .unwrap_or(Outcome::Nothing)
}

/// `f` of the planner of `hero` in `turn` (none for a hero without details): on its values'
/// reads (the turn start's record and weights, its caster record), the turn's danger map (the
/// selection's, CPU-WLK-010; an empty one for another hero's), the turn's flag, the boat marks
/// and the search's mode of `marks`, its points and its colleagues' through the overlay
/// (CPU-WLK-011).
pub(super) fn planning<T>(
    state: &GameState,
    rules: &GameRuleset,
    turn: &Turn,
    hero: &HeroOnMap,
    (marks, mode): (&[Pos], SearchMode),
    f: impl FnOnce(&Planner<'_>) -> T,
) -> Option<T> {
    let empty = Danger::default();
    let danger = turn
        .selected
        .as_ref()
        .filter(|&&(selected, _)| selected == hero.id)
        .map_or(&empty, |(_, danger)| danger);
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
        let valued = Valued::with(state, rules, (record, &weights), (fighter, caster));
        let planner = Planner {
            mode,
            marks,
            spent: &turn.spent,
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
fn owner(state: &GameState, town: TownId) -> Option<PlayerId> {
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
