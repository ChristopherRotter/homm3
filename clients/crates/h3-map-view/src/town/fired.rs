//! The events a viewer's turn start fired, as play's record tells them (E24 M7 T6c4;
//! `docs/epics/E24-design-m7.md` §7.49): the boxes [`super::events`] lays out from the map in a
//! recording, read from the engine's events instead (no map text or table read in play, M5's
//! rule).
//!
//! - **A map's timed event** (`GameEvent::TimedEventFired`, its text since protocol v126): its text
//!   and the change it made, the treasury's `ResourceGained` and `ResourceLost` before it (the
//!   amounts actually given and taken: the original's pictures, design-m7 §7.45).
//! - **A town event** (`GameEvent::TownEventFired`, TWN-EVT-001): its town's name and faction as
//!   the view showed them, its text and its change as a timed event's; each building it built
//!   (`TownBuilt` with the event, TWN-EVT-003) by its original id with the boxes the town's heroes
//!   took from it (its visits' events after it, [`visit::boxes`]: the Stables' week mark from
//!   anywhere in the start, the engine telling it at the command's end); the creatures it added
//!   (TWN-EVT-004), from the town's view the engine tells after its buildings' (TWN-VEW-004): each
//!   level's count added to its upgraded dwelling, else to its plain one.
//!
//! The first day's (E24 M7 T8b, `MCL-STUB-8` lifted; MCL-Q311 (a)): the game's start tells them
//! whole in its `GameStartEvents` (protocol v143), told, not folded: its snapshot already shows
//! what they made, so [`before_start`] undoes them to give [`of`] the view before them.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::FactionId;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, GameObservation};
use h3_towns::{MAX_AVAILABLE, TownRecord, TownRuleset};

use super::played::{Listed, code, entrance, heroes, town_name_of};
use super::visit::{self, Visited, VisitedTown};
use crate::art::MapArt;
use crate::engine::Creatures;
use crate::live::TownName;

/// One event a turn start fired, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fired {
    /// A map's timed event: its text (none: empty) and the change it made, by resource.
    Timed {
        /// Its text.
        text: String,
        /// The change it made.
        change: [i32; 7],
    },
    /// A town event.
    Town(TownFired),
}

/// A town event a turn start fired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownFired {
    /// The town's id.
    pub town: u16,
    /// Its name as the view showed it.
    pub name: TownName,
    /// Its faction's original code.
    pub faction: u8,
    /// The event's text (none: empty).
    pub text: String,
    /// The change it made, by resource.
    pub change: [i32; 7],
    /// The buildings it built in the order built (their ids), each by its original id with the
    /// boxes the town's heroes took from it (the garrison hero's, then the visitor's).
    pub built: Vec<(u8, Vec<Visited>)>,
    /// The creatures it added by level, each the original's number and its count.
    pub added: Vec<(u16, u16)>,
}

/// The events `events` (a viewer's turn start's, from its `TurnStarted` to its batch's end) fired
/// on the view `before` them (the module's documentation), the towns' entrances on `map`, the
/// towns' records and the Stables' object type of `rules`, the creatures by the original's numbers
/// of `creatures`, an unnamed town's name drawn by the picks' seed `picks`.
#[must_use]
pub fn of(
    events: &[GameEvent],
    before: &GameObservation,
    map: &MapArt,
    (rules, creatures): (&GameRuleset, &Creatures),
    picks: Option<u64>,
) -> Vec<Fired> {
    let viewer = before.adventure.viewer;
    let stables = visit::stables(rules);
    // The viewer sits here, the towns' owner (the Vortex's box: `visit::VisitedTown`).
    let here = before.players.get(usize::from(viewer)).map(|p| p.colour);
    // The Stables' week marks, told at the command's end.
    let marks: Vec<GameEvent> = events.iter().filter(|e| mark(e)).cloned().collect();
    let mut seen = before.clone();
    let mut out = Vec::new();
    let mut change = [0; 7];
    // A building's view is told after it (`TownChanged`); the one after the buildings' is the
    // creatures'.
    let mut viewed = true;
    for (k, event) in events.iter().enumerate() {
        let open = match out.last_mut() {
            Some(Fired::Town(fired)) => Some(fired),
            _ => None,
        };
        // The viewer's own (a record tells no other's).
        let own = |player: u8| i64::from(player == viewer);
        match event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => add(&mut change, *resource, i64::from(*amount) * own(*player)),
            GameEvent::ResourceLost {
                player,
                resource,
                amount,
            } => add(&mut change, *resource, -i64::from(*amount) * own(*player)),
            GameEvent::TimedEventFired { text, .. } => out.push(Fired::Timed {
                text: text.clone().unwrap_or_default(),
                change: core::mem::take(&mut change),
            }),
            GameEvent::TownEventFired { town, text, .. } => {
                let shown = seen.towns.iter().find(|t| t.town == *town);
                let fired = shown.map(|t| TownFired {
                    town: t.town,
                    name: town_name_of(t, picks),
                    faction: code(rules, t.faction).unwrap_or(0),
                    text: text.clone().unwrap_or_default(),
                    change: core::mem::take(&mut change),
                    built: Vec::new(),
                    added: Vec::new(),
                });
                out.extend(fired.map(Fired::Town));
            }
            GameEvent::TownBuilt {
                town,
                building,
                event: Some(_),
                ..
            } => {
                let fired = open.filter(|f| f.town == *town);
                let record = record_of(rules, &seen, *town);
                let built = record.and_then(|r| r.buildings.get(usize::from(*building)));
                let original = built.and_then(|b| b.original_id.map(|o| (o, b.roles.stables)));
                (fired.zip(original).into_iter()).for_each(|(fired, (original, stabled))| {
                    // Its visits' events: those to the next event's or building's but the marks,
                    // and the Stables' marks for the Stables.
                    let rest = &events[k + 1..];
                    let end = rest.iter().position(marker).unwrap_or(rest.len());
                    let own = rest[..end].iter().filter(|e| !mark(e));
                    let marked = marks.iter().filter(|_| stabled);
                    let told: Vec<GameEvent> = own.chain(marked).cloned().collect();
                    let heroes = town_heroes(&seen, map, fired.town);
                    let place = VisitedTown::of(&seen, fired.town, here.as_slice());
                    let boxes = visit::boxes(&told, heroes, place, stables).concat();
                    fired.built.push((original, boxes));
                    viewed = false;
                });
            }
            GameEvent::TownChanged {
                town,
                buildings: Some(after),
                ..
            } => {
                // A building's view is its own; the one after them the creatures'.
                let fired = open.filter(|f| f.town == *town);
                let creatures_view = fired.filter(|_| core::mem::replace(&mut viewed, true));
                (creatures_view.into_iter()).for_each(|fired| {
                    let had = (seen.towns.iter())
                        .find(|t| t.town == *town)
                        .and_then(|t| t.buildings.as_ref())
                        .map(|b| b.available.as_slice());
                    let record = record_of(rules, &seen, *town);
                    let counts = (had.unwrap_or_default(), after.available.as_slice());
                    fired.added = record
                        .map_or_else(Vec::new, |r| added(counts, (rules.towns(), r), creatures));
                });
            }
            _ => {}
        }
        seen.fold(event);
    }
    out
}

/// The view `after` (a record's first snapshot, which already shows what the game's start made)
/// with the game's start's events `events` undone (E24 M7 T8b, `MCL-STUB-8` lifted: its
/// `GameStartEvents`, told, not folded), the view [`of`] reads them from: the viewer's treasury
/// less each of its gains and plus each of its losses, today's timed events less theirs, each
/// town's ever-built set less its builds; and the creatures' counts of a town whose first view
/// told is its event's creatures' (no build's view before it, from which [`of`] reads them
/// otherwise) the counts its builds leave at the game's start (*provisional*, the agent's call:
/// the start tells no view before them, so they are the engine's TWN-GRO-005 read again,
/// [`setup_counts`]; the first day's count before its events is the setup's).
#[must_use]
pub fn before_start(
    after: &GameObservation,
    events: &[GameEvent],
    rules: &GameRuleset,
) -> GameObservation {
    let viewer = after.adventure.viewer;
    let mut before = after.clone();
    // The towns whose first view told is the creatures' (none built before it).
    let mut built: Vec<u16> = Vec::new();
    let mut viewed: Vec<u16> = Vec::new();
    let mut counted: Vec<u16> = Vec::new();
    for event in events {
        match event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } if *player == viewer => {
                let held = before.treasury.get_mut(usize::from(*resource));
                held.into_iter()
                    .for_each(|h| *h = h.saturating_sub(*amount));
            }
            GameEvent::ResourceLost {
                player,
                resource,
                amount,
            } if *player == viewer => {
                let held = before.treasury.get_mut(usize::from(*resource));
                held.into_iter()
                    .for_each(|h| *h = h.saturating_add(*amount));
            }
            GameEvent::TimedEventFired { event, .. } => {
                let today = &mut before.events_today;
                if let Some(k) = today.iter().rposition(|e| e == event) {
                    today.remove(k);
                }
            }
            GameEvent::TownBuilt { town, building, .. } => {
                built.push(*town);
                let view = before.towns.iter_mut().find(|t| t.town == *town);
                let buildings = view.and_then(|t| t.buildings.as_mut());
                let bit = 1_u64.checked_shl(u32::from(*building)).unwrap_or(0);
                buildings.into_iter().for_each(|b| b.built.0 &= !bit);
            }
            GameEvent::TownChanged {
                town,
                buildings: Some(_),
                ..
            } if !viewed.contains(town) => {
                viewed.push(*town);
                if !built.contains(town) {
                    counted.push(*town);
                }
            }
            _ => {}
        }
    }
    for town in counted {
        let view = before.towns.iter_mut().find(|t| t.town == town);
        if let Some(view) = view {
            let record = rules.towns().town(FactionId::from_raw(view.faction));
            if let (Some(record), Some(buildings)) = (record, view.buildings.as_mut()) {
                let counts = setup_counts(rules, record, buildings.built.0);
                buildings.available = counts;
            }
        }
    }
    before
}

/// The creatures' counts the dwellings of `record` ever built in `built` (a bit per building id)
/// give at the game's setup under `rules` (the engine's TWN-GRO-005, `h3_towns::first_creatures`
/// read again; E24 M7 T8b, *provisional*): each base dwelling's index its creature's core growth,
/// then each dwelling of a higher step, in id order, its line's lower steps' counts summed (held
/// at [`MAX_AVAILABLE`]) and theirs 0; a horde none. One count per creature index of the part.
fn setup_counts(rules: &GameRuleset, record: &TownRecord, built: u64) -> Vec<u16> {
    let part = rules.towns();
    let mut counts = vec![0_u16; part.indexes()];
    let ever = |id: usize| u32::try_from(id).is_ok_and(|id| id < 64 && built >> id & 1 == 1);
    let dwellings = |upgraded: bool| {
        (record.buildings.iter().enumerate())
            .filter(move |&(id, _)| ever(id))
            .filter_map(|(_, b)| b.roles.dwelling)
            .filter(move |d| (d.step != 0) == upgraded)
    };
    for d in dwellings(false) {
        let index = part.index_of(d.line, d.step);
        let creature = index.and_then(|i| part.index_creature(record, i));
        let growth = (creature.and_then(|c| rules.core().creature(c))).map_or(0, |c| c.growth);
        let at = index.and_then(|i| counts.get_mut(i));
        at.into_iter().for_each(|c| *c = growth);
    }
    for d in dwellings(true) {
        let lower = (0..d.step).filter_map(|step| part.index_of(d.line, step));
        let sum = lower.fold(0_u16, |sum, from| {
            let count = counts.get_mut(from).map_or(0, core::mem::take);
            sum.saturating_add(count)
        });
        let at = part
            .index_of(d.line, d.step)
            .and_then(|i| counts.get_mut(i));
        at.into_iter().for_each(|c| *c = sum.min(MAX_AVAILABLE));
    }
    counts
}

/// `amount` added to `change`'s `resource` (none past the seven).
fn add(change: &mut [i32; 7], resource: u16, amount: i64) {
    (change.get_mut(usize::from(resource)).into_iter())
        .for_each(|have| *have = i32::try_from(i64::from(*have) + amount).unwrap_or(*have));
}

/// A hero's week mark taken or given (the Stables', told at the command's end).
fn mark(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::Adventure {
            event: AdventureEvent::TimedMarkChanged { .. }
        }
    )
}

/// An event that ends a building's visits: the next building's, a town event's or a timed one's.
fn marker(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::TownBuilt { .. }
            | GameEvent::TownEventFired { .. }
            | GameEvent::TimedEventFired { .. }
    )
}

/// The town record of the faction of the town `town` in `seen` under `rules`.
fn record_of<'r>(
    rules: &'r GameRuleset,
    seen: &GameObservation,
    town: u16,
) -> Option<&'r TownRecord> {
    (seen.towns.iter())
        .find(|t| t.town == town)
        .and_then(|shown| rules.towns().town(FactionId::from_raw(shown.faction)))
}

/// The garrison hero and the visitor (the viewer's hero on its entrance on `map`) of the town
/// `town` in `seen`, by id ([`super::played::heroes`]).
fn town_heroes(seen: &GameObservation, map: &MapArt, town: u16) -> [Option<u16>; 2] {
    let listed = Listed {
        town,
        name: String::new(),
        entrance: (seen.towns.iter())
            .find(|t| t.town == town)
            .and_then(|t| entrance(map, t)),
        frame: 0,
    };
    heroes(seen, &listed)
}

/// The creatures the counts `available` gained from `had` (by the town part `part`'s creature
/// indexes, E09 T91e; a missing count 0) by line, of the town record `record`: each line's
/// highest step's gain, else the next lower one's (SoD's: each level's upgraded dwelling's,
/// else its plain one's), the creature by the original's number of `creatures`.
fn added(
    (had, available): (&[u16], &[u16]),
    (part, record): (&TownRuleset, &TownRecord),
    creatures: &Creatures,
) -> Vec<(u16, u16)> {
    let count = |counts: &[u16], index: usize| counts.get(index).copied().unwrap_or(0);
    (1..=part.lines())
        .filter_map(|line| {
            (0..part.steps())
                .rev()
                .filter_map(|step| part.index_of(line, step))
                .map(|index| {
                    (
                        index,
                        count(available, index).saturating_sub(count(had, index)),
                    )
                })
                .find(|&(_, count)| count > 0)
                .and_then(|(index, count)| {
                    part.index_creature(record, index)
                        .map(|creature| (creatures.number(creature.raw()), count))
                })
        })
        .collect()
}
