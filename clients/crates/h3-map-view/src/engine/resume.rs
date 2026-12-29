//! A visit that goes on once what it waited for is over (E24 L4, `docs/epics/E24-design-last.md`
//! §9.41; the engine's rests, GAM-DEC-007): a hero that enters an object in a monster's zone meets
//! the monster first, its offer or its battle, then visits the object (ADV-MON-006), and an event on
//! the tile fires after it (ADV-OBJ-007). The record tells where the second begins
//! (`GameEvent::VisitResumed`, protocol v172): it is a visit of its own here, with its own box,
//! question, battle and gains, played at the end of the one before it ([`super::played::follow`]).

use alloc::borrow::Cow;
use alloc::vec::Vec;

use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{GameEvent, GameObservation, VisitRest};

use super::creatures::Creatures;
use super::played::{OPENED, Visit, follow, held, tile};

/// The hero whose object's visit or event `event` tells goes on.
const fn goes_on(event: &GameEvent) -> Option<u16> {
    match event {
        GameEvent::VisitResumed {
            hero,
            rest: VisitRest::Object | VisitRest::Event,
            ..
        } => Some(*hero),
        _ => None,
    }
}

/// A record's `messages`, each with its place, the batches of events cut where a visit goes on, so
/// that each part's first event tells it.
pub(super) fn parts(messages: &[ServerMessage]) -> Vec<(usize, Cow<'_, ServerMessage>)> {
    let mut out = Vec::with_capacity(messages.len());
    for (i, message) in messages.iter().enumerate() {
        let ServerMessage::GameEvents { n, events } = message else {
            out.push((i, Cow::Borrowed(message)));
            continue;
        };
        let cuts: Vec<usize> = (1..events.len())
            .filter(|&k| goes_on(&events[k]).is_some())
            .collect();
        if cuts.is_empty() {
            out.push((i, Cow::Borrowed(message)));
            continue;
        }
        let ends = cuts.iter().copied().chain([events.len()]);
        let mut from = 0;
        for to in ends {
            let part = ServerMessage::GameEvents {
                n: *n,
                events: events[from..to].to_vec(),
            };
            out.push((i, Cow::Owned(part)));
            from = to;
        }
    }
    out
}

/// Whether `visit` met a guard: a battle or an offer of its own, which an altar's (it opens again
/// after a sacrifice's level-ups, the same visit) has not; one whose decision was open as the record
/// starts is taken for a guard's, whose battle or offer lies before it.
// stub: MCL-STUB-165 (what the guards of a battle before the record left is told by no box)
fn guarded(visit: &Visit) -> bool {
    let offered = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::OfferOpened { .. } | GameEvent::OfferRefused { .. }
        )
    };
    visit.walk == OPENED || visit.battle.is_some() || visit.events.iter().any(offered)
}

/// The visit that goes on where `events` (a batch's part, [`parts`]) begin with it, after the last of
/// `visits` where its hero met a guard there, on the tile the hero stands on in `observation`.
pub(super) fn next(
    events: &[GameEvent],
    visits: &[Visit],
    (observation, creatures): (&GameObservation, &Creatures),
) -> Option<Visit> {
    let hero = events.first().and_then(goes_on)?;
    let mut heroes = observation.adventure.heroes.iter();
    let stands = heroes.find(|h| h.id == hero).map(|h| h.pos);
    let at = stands.and_then(|p| tile(p.x, p.y, p.level));
    let met = visits.last().filter(|v| v.hero == hero && guarded(v));
    let (met, at) = met.zip(at)?;
    let (hero_type, held) = held(observation, hero, creatures);
    Some(Visit {
        at,
        walk: follow(met.walk),
        hero,
        hero_type,
        held,
        levels: Vec::new(),
        events: Vec::new(),
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        scholar: None,
        decision: None,
        errand: None,
    })
}
