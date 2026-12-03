//! The battle as a seat on a server sees it (E17 M5 T6b1; design §11.2): no engine runs where the
//! window plays a seat on a server, so the mouse, the panel and the book of the turn the server
//! asks the seat to play take the battle from the seat's record and the timeline drawn from it.

use alloc::collections::BTreeMap;

use h3_protocol::wire::{Event, Observation, Side};

use crate::anim::Timeline;

/// The battle as the seat sees it at `t` of its `timeline`: the record's opening `snapshot` (the
/// seat's own view) with the `events` since applied as far as the mouse, the panel and the book
/// read them. The turn's active stack, the round, its wait phase and the tactics phase as the
/// panel's turns fold them ([`crate::panel::turns`]); the heroes' casts this round by every event
/// (E24 M5 T10c: a hero's cast starts no turn, so the turn served again after it counts it, as the
/// panel's turns fold it only at the next turn's start); the stacks the
/// battle created, as the timeline shows them by `t`; each stack's hex by its moves and teleports
/// and where it was created, in order; its count and its life as the timeline shows them at `t`;
/// the heroes' mana by their casts (`cost` of a side's spell), and the mana channelled and drained;
/// the gate open or closed. *Provisional* (the M5 review list): a shooter's shots, the stacks'
/// spell effects, the walls' hexes and the wall parts stay the opening's.
#[must_use]
pub fn seen(
    snapshot: &Observation,
    events: &[Event],
    timeline: &Timeline,
    t: u32,
    cost: impl Fn(Side, u16) -> u16,
) -> Observation {
    seen_by(snapshot, events, timeline, t, &cost)
}

/// [`seen`]'s work, one function whatever the caller's `cost` (E24 M5 T10c's coverage): a generic
/// body is one instantiation per caller's closure, and the coverage gate counts a generic
/// function's regions by its best-covered instantiation alone, not by all of them together.
fn seen_by(
    snapshot: &Observation,
    events: &[Event],
    timeline: &Timeline,
    t: u32,
    cost: &dyn Fn(Side, u16) -> u16,
) -> Observation {
    let mut now = crate::panel::turns(snapshot, events)
        .pop()
        .unwrap_or_else(|| snapshot.clone());
    let mut hexes = BTreeMap::new();
    let mut mana = [0i32; 2];
    let mut casts = snapshot.sides.each_ref().map(|s| s.hero.map(|h| h.casts));
    let side = |side: Side| usize::from(side == Side::Defender);
    for event in events {
        match *event {
            Event::RoundStarted { .. } => casts.iter_mut().flatten().for_each(|c| *c = 0),
            Event::Moved { stack, to, .. } | Event::Teleported { stack, to, .. } => {
                hexes.insert(stack, to);
            }
            Event::StackCreated { stack, hex, .. } | Event::RoseFromCorpse { stack, hex, .. } => {
                hexes.insert(stack, hex);
            }
            // Saturating (E17 M5 review R1-6): a hostile server's many casts, channels or drains
            // overflow no sum (overflow checks panic in release too).
            Event::SpellCast {
                side: by, spell, ..
            } => {
                let at = side(by);
                mana[at] = mana[at].saturating_sub(i32::from(cost(by, spell)));
                if let Some(c) = casts[at].as_mut() {
                    *c = c.saturating_add(1);
                }
            }
            Event::ManaChanneled { side: to, mana: m } => {
                let at = side(to);
                mana[at] = mana[at].saturating_add(i32::from(m));
            }
            Event::ManaDrained {
                side: from,
                mana: m,
                ..
            } => {
                let at = side(from);
                mana[at] = mana[at].saturating_sub(i32::from(m));
            }
            Event::GateOpened {} | Event::GateClosed {} => {
                if let Some(siege) = now.siege.as_mut() {
                    siege.gate_open = matches!(event, Event::GateOpened {});
                }
            }
            _ => {}
        }
    }
    for (view, (change, cast)) in now.sides.iter_mut().zip(mana.into_iter().zip(casts)) {
        if let Some(hero) = view.hero.as_mut() {
            let left = i32::from(hero.mana)
                .saturating_add(change)
                .clamp(0, i32::from(u16::MAX));
            hero.mana = u16::try_from(left).unwrap_or(0);
            hero.casts = cast.unwrap_or(hero.casts);
        }
    }
    for (id, stack) in timeline.created_at(t) {
        match now.stacks.iter_mut().find(|s| s.id == id) {
            Some(s) => *s = stack,
            None => now.stacks.push(stack),
        }
    }
    let (counts, poses) = (timeline.counts(t), timeline.at(t));
    for stack in &mut now.stacks {
        if let Some(&hex) = hexes.get(&stack.id) {
            stack.hex = hex;
        }
        if let Some(&count) = counts.get(&stack.id) {
            stack.count = count;
        }
        if let Some(pose) = poses.get(&stack.id) {
            stack.alive = !pose.dead();
        }
    }
    now
}
