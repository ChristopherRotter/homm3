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
//!   (`TownCreaturesAdded`, TWN-EVT-004, protocol v158: E24 M7 R6), one per line, in the engine's
//!   order.
//!
//! The first day's (E24 M7 T8b, `MCL-STUB-8` lifted; MCL-Q311 (a)): the game's start tells them
//! whole in its `GameStartEvents` (protocol v143; since v158 with the Stables' week mark at its
//! end), told, not folded: its snapshot already shows what they made. [`of`] reads every change
//! from the events, of the view only what they leave as it is (the towns' names and factions,
//! their heroes), so the snapshot serves as well as a view before them (R6: until then the view
//! before the start was rebuilt from the snapshot, the first day's counts by TWN-GRO-005 again).

use alloc::string::String;
use alloc::vec::Vec;

use h3_content::FactionId;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, GameObservation, HeroChange};
use h3_towns::{BuildingRoles, TownRecord};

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

/// The events `events` (a viewer's turn start's, from its `TurnStarted` to its batch's end, or the
/// game's start's) fired, the towns and their heroes as the viewer's view `seen` shows them, the one
/// before them or after (the module's documentation), the towns' entrances on `map`, the
/// towns' records and the Stables' object type of `rules`, the creatures by the original's numbers
/// of `creatures`, an unnamed town's name drawn by the picks' seed `picks`; an ally's human's
/// visitor's gifts in what its own seat was told of the same command, `lent` ([`gift`]; its box is
/// its owner's human here, `town_visit_buildings` 0x5BDC25, in the town's owner's turn too: E24
/// L11).
#[must_use]
pub fn of(
    events: &[GameEvent],
    seen: &GameObservation,
    map: &MapArt,
    (rules, creatures): (&GameRuleset, &Creatures),
    (picks, lent): (Option<u64>, &[GameEvent]),
) -> Vec<Fired> {
    let viewer = seen.adventure.viewer;
    let stables = visit::stables(rules);
    // The viewer sits here, the towns' owner (the Vortex's box: `visit::VisitedTown`).
    let here = seen.players.get(usize::from(viewer)).map(|p| p.colour);
    // The Stables' week marks, told at the command's end.
    let marks: Vec<GameEvent> = events.iter().filter(|e| mark(e)).cloned().collect();
    let mut out = Vec::new();
    let mut change = [0; 7];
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
                let record = record_of(rules, seen, *town);
                let built = record.and_then(|r| r.buildings.get(usize::from(*building)));
                let original = built.and_then(|b| b.original_id.map(|o| (o, &b.roles)));
                (fired.zip(original).into_iter()).for_each(|(fired, (original, roles))| {
                    // Its visits' events: those to the next event's or building's but the marks,
                    // and the Stables' marks for the Stables.
                    let rest = &events[k + 1..];
                    let end = rest.iter().position(marker).unwrap_or(rest.len());
                    let own = rest[..end].iter().filter(|e| !mark(e));
                    let marked = marks.iter().filter(|_| roles.stables);
                    let given = lent.iter().filter(|e| gift(roles, e));
                    let told: Vec<GameEvent> = own.chain(marked).chain(given).cloned().collect();
                    let heroes = town_heroes(seen, map, fired.town);
                    let place = VisitedTown::of(seen, fired.town, here.as_slice());
                    let boxes = visit::boxes(&told, heroes, place, stables).concat();
                    fired.built.push((original, boxes));
                });
            }
            GameEvent::TownCreaturesAdded {
                town,
                creature,
                count,
                ..
            } => {
                let fired = open.filter(|f| f.town == *town);
                let added = (creatures.number(*creature), *count);
                (fired.into_iter()).for_each(|fired| fired.added.push(added));
            }
            _ => {}
        }
    }
    out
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

/// Whether `event` is what a building of `roles` gives a hero that visits it: which building gave an
/// event of another seat's, which is told no build (a town has at most one of each kind).
fn gift(roles: &BuildingRoles, event: &GameEvent) -> bool {
    match event {
        GameEvent::HeroChanged { change, .. } => match change {
            HeroChange::GainPrimary { .. } => roles.visit_primary.is_some(),
            HeroChange::GainExperience { .. } => roles.visit_experience.is_some(),
            _ => false,
        },
        _ => roles.stables && mark(event),
    }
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

/// The garrison hero and the visitor (the hero on its entrance on `map`, the viewer's or an ally's)
/// of the town `town` in `seen`, by id ([`super::played::heroes`]).
fn town_heroes(seen: &GameObservation, map: &MapArt, town: u16) -> [Option<u16>; 2] {
    let listed = Listed {
        town,
        name: String::new(),
        entrance: (seen.towns.iter())
            .find(|t| t.town == town)
            .and_then(|t| entrance(map, t)),
        frame: 0,
    };
    heroes(seen, &listed, &[])
}
