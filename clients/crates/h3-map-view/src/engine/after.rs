//! A town screen's moves as the map learns them at the screen's close (E24 M7 T3b2b,
//! `docs/epics/E24-design-m7.md` §7.24, *provisional*): [`town_after`] makes the close's
//! [`TownAfter`] (§7.23) from the engine's views before the screen and after it, as play's host
//! gives it to `crate::reach::Closing::after`.
//!
//! - **The heroes gone** into a garrison: the viewer's heroes on the map before and not after, by
//!   their types (the records' indexes the map's model finds them by).
//! - **The heroes come out** of one onto its entrance: the viewer's heroes on the map after and not
//!   before, each drawn as a reveal draws a hero it never saw turn (its type's class, its owner's
//!   colour, facing right: the view holds no facing; `crate::timeline::Loop` keeps the facing of a
//!   hero it drew before it went in), with the mouse-over's facts.
//! - **The kingdom's heroes** in the view's hero list's order and **the towns' windows** in the
//!   town list's, as a turn's panels are made (`super::panels::lists`): each hero's row (its
//!   portrait, points, mana; never asleep: the engine has no sleep, the model keeps a standing
//!   hero's) and status window (its army after the screen's stacks' moves too), each town's.

use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_protocol::wire::game::GameObservation;
use toml::Table;

use super::{Creatures, panels, played};
use crate::art::MapArt;
use crate::live::{Chosen, Kingdom};
use crate::reach::TownAfter;

/// What the screen's moves changed between the views `before` (at its opening) and `after` (at
/// its close) of the same viewer, on the map of the art `art` with the client's picks' seed
/// `picks` under `rules` (the module's documentation).
#[must_use]
pub fn town_after(
    (before, after): (&GameObservation, &GameObservation),
    art: &MapArt,
    picks: Option<u64>,
    (rules, creatures): (&GameRuleset, &Creatures),
) -> TownAfter {
    let viewer = before.adventure.viewer;
    let mine = |o: &GameObservation, id: u16| {
        o.adventure
            .heroes
            .iter()
            .any(|h| h.id == id && h.owner == viewer)
    };
    let type_of = |o: &GameObservation, id: u16| {
        o.heroes
            .iter()
            .find(|i| i.id == id)
            .map(|i| u8::try_from(i.hero_type).unwrap_or(u8::MAX))
    };
    let gone = before
        .adventure
        .heroes
        .iter()
        .filter(|h| h.owner == viewer && !mine(after, h.id))
        .filter_map(|h| type_of(before, h.id))
        .collect();
    // Every hero the view before showed is known: those it did not are the come ones.
    let mut known: Vec<u16> = before.adventure.heroes.iter().map(|h| h.id).collect();
    let own: Vec<_> = after
        .adventure
        .heroes
        .iter()
        .filter(|h| h.owner == viewer)
        .cloned()
        .collect();
    let came = played::seen_heroes(&own, after, &mut known, rules);
    let mut table = Table::new();
    panels::lists(&mut table, after, picks, art, (rules, creatures));
    let kingdom = table
        .get("kingdom")
        .and_then(Kingdom::read)
        .unwrap_or_default();
    let chosen = table
        .get("chosen")
        .and_then(Chosen::read)
        .unwrap_or_default();
    let heroes = panels::kingdom_heroes(after)
        .into_iter()
        .map(|(_, _, info)| u8::try_from(info.hero_type).unwrap_or(u8::MAX))
        .zip(kingdom.heroes)
        .zip(chosen.heroes.into_iter().flatten())
        .map(|((id, row), chosen)| (id, row, chosen.status))
        .collect();
    let towns = chosen
        .towns
        .into_iter()
        .map(|town| town.map(|t| t.status))
        .collect();
    TownAfter {
        gone,
        came,
        heroes,
        towns,
        dismissed: None,
    }
}
