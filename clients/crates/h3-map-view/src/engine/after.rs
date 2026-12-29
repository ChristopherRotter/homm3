//! A town screen's moves as the map learns them at the screen's close (E24 M7 T3b2b,
//! `docs/epics/E24-design-m7.md` §7.24, *provisional*): [`town_after`] makes the close's
//! [`TownAfter`] (§7.23) from the engine's views before the screen and after it, as play's host
//! gives it to `crate::reach::Closing::after`.
//!
//! - **The heroes gone** into a garrison: the viewer's heroes on the map before and not after, by
//!   their types (the records' indexes the map's model finds them by).
//! - **The heroes come out** of one onto its entrance: the viewer's heroes on the map after and not
//!   before, each drawn as a reveal draws a hero it never saw turn (its type's class, its owner's
//!   colour, facing right: `hero_place` 0x4D7900 writes it so whatever the hero faced when it went
//!   in, E24 M7 T8b), with the mouse-over's facts.
//! - **The heroes placed again** (E24 M7 T8c, design-m7 §7.64, the hand test of kit `m7b`): a
//!   hero the screen put on the map (a `Leave`'s or a `Swap`'s garrison hero, `placed`) that
//!   stood on it at the opening too went in and came out (`hero_hide` 0x4D76E0, then
//!   `hero_place`): both gone and come, so it faces right.
//! - **The kingdom's heroes** in the view's hero list's order and **the towns' windows** in the
//!   town list's, as a turn's panels are made (`super::panels::lists`): each hero's row (its
//!   portrait, points, mana; never asleep: the engine has no sleep, the model keeps a standing
//!   hero's and one's that went into a garrison asleep) and status window (its army after the screen's stacks' moves too), each town's.
//! - **The town list's rows** (E24 M7 T4d2, §7.30): each town's portrait by its faction, fort and
//!   day's mark, as the view gives them after the screen's builds.
//! - **The towns' pictures** (E24 M7 T4d2, §7.30): each town of the view whose picture by its fort
//!   and Capitol (`super::town_drawn`, a start's) the screen changed, by its object in the art.
//! - **The resources** (E24 M7 T4d2): the kingdom's after the screen (a build's cost spent).
//! - **Whether a visit's window told anything of it** (E24 M6 T8, design-m6 §6.51):
//!   [`others_changed`].
//! - **The heroes sent** (E24 M7 T6e4, §7.81): the heroes both views hold on different tiles (a
//!   town's Castle Gate alone moves one while its screen shows), by their types with the tile the
//!   view after gives, and the tiles explored since the view before.
//! - **The boats** (E24 M7 T6e1): the empty boats the view after holds on tiles the view before
//!   held none (the town's Shipyard's boat on its spot).

use alloc::string::String;
use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_protocol::wire::game::{Boat as WireBoat, GameObservation};
use toml::Table;

use super::{Creatures, panels, played};
use crate::art::MapArt;
use crate::casts::{explored_since, tile};
use crate::live::{
    Chosen, ChosenHero, Drawn, HeroStatus, Kingdom, KingdomHero, LiveBoat, TOWN_CLASS, TownListed,
};
use crate::reach::TownAfter;
use crate::tables::TownArt;
use crate::timeline::SeenHero;

/// What the screen's moves changed between the views `before` (at its opening) and `after` (at
/// its close) of the same viewer, the heroes it `placed` on the map by their ids (since E24 M7
/// T8c), on the map of the art `art` with the towns' pictures `town_art` (`[map.towns]`) and
/// the client's picks' seed `picks` under `rules` (the module's documentation).
#[must_use]
pub fn town_after(
    (before, after, placed): (&GameObservation, &GameObservation, &[u16]),
    (art, town_art): (&MapArt, &TownArt),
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
    // Placed again: on the map before and after, put there by the screen (hidden, then placed).
    let again = |id: u16| placed.contains(&id) && mine(before, id) && mine(after, id);
    let gone = before
        .adventure
        .heroes
        .iter()
        .filter(|h| h.owner == viewer && (!mine(after, h.id) || again(h.id)))
        .filter_map(|h| type_of(before, h.id))
        .collect();
    let came = come((before, after), again, rules);
    let (kingdom, chosen) = lists(after, picks, art, (rules, creatures));
    let heroes = listed(after, kingdom.heroes, chosen.heroes);
    let towns = (kingdom.towns.into_iter().zip(chosen.towns))
        .filter_map(|(row, chosen)| chosen.map(|chosen| TownListed { row, chosen }))
        .collect();
    TownAfter {
        gone,
        came,
        heroes,
        towns,
        pictures: pictures((before, after), art, town_art),
        resources: Some(kingdom.resources),
        dismissed: None,
        boats: boats((before, after)),
        moved: moved((before, after, placed)),
        revealed: explored_since(before, after),
        // The host's to tell (`crate::reach::TownAfter::unshown`).
        unshown: false,
    }
}

/// What a Prison's visit that freed its prisoner changed between the views `before` and `after` of
/// its events (E24 L1, `docs/epics/E24-design-last.md` §9.16): the hero come and the kingdom's
/// heroes after it, as [`town_after`]'s; all else the visit's own.
#[must_use]
pub(super) fn freed(
    (before, after): (&GameObservation, &GameObservation),
    art: &MapArt,
    (rules, creatures): (&GameRuleset, &Creatures),
) -> TownAfter {
    let (kingdom, chosen) = lists(after, None, art, (rules, creatures));
    TownAfter {
        came: come((before, after), |_| false, rules),
        heroes: listed(after, kingdom.heroes, chosen.heroes),
        ..TownAfter::default()
    }
}

/// The viewer's heroes of `after` that `before` did not show on the map, and those put there
/// `again`: every other hero of the view before is known.
fn come(
    (before, after): (&GameObservation, &GameObservation),
    again: impl Fn(u16) -> bool,
    rules: &GameRuleset,
) -> Vec<SeenHero> {
    let mut known: Vec<u16> = (before.adventure.heroes.iter())
        .map(|h| h.id)
        .filter(|&id| !again(id))
        .collect();
    let own: Vec<_> = (after.adventure.heroes.iter())
        .filter(|h| h.owner == before.adventure.viewer)
        .cloned()
        .collect();
    played::seen_heroes(&own, after, &mut known, rules)
}

/// The kingdom's lists of `after` and their choices, as a turn's panels are made
/// (`panels::lists`).
fn lists(
    after: &GameObservation,
    picks: Option<u64>,
    art: &MapArt,
    numbered: (&GameRuleset, &Creatures),
) -> (Kingdom, Chosen) {
    let mut table = Table::new();
    panels::lists(&mut table, after, picks, art, numbered);
    let kingdom = table.get("kingdom").and_then(Kingdom::read);
    let chosen = table.get("chosen").and_then(Chosen::read);
    (kingdom.unwrap_or_default(), chosen.unwrap_or_default())
}

/// The kingdom's heroes of `after` in the hero list's order, each by its type with its `rows` row
/// and its `chosen` status window.
fn listed(
    after: &GameObservation,
    rows: Vec<KingdomHero>,
    chosen: Vec<Option<ChosenHero>>,
) -> Vec<(u8, KingdomHero, HeroStatus)> {
    panels::kingdom_heroes(after)
        .into_iter()
        .map(|(_, _, info)| u8::try_from(info.hero_type).unwrap_or(u8::MAX))
        .zip(rows)
        .zip(chosen.into_iter().flatten())
        .map(|((id, row), chosen)| (id, row, chosen.status))
        .collect()
}

/// Whether a hosted visit window changed on the map more than its visitor `visitor` (E24 M6 T8,
/// R7-3, design-m6 §6.51): another own hero come (a map Tavern's hire) or its army, details or
/// facts other than before (a meeting's other hero), so that its close tells the map what changed
/// ([`town_after`]) as a hero screen's does. The visitor's own change is the visit's answer's
/// (`crate::finds::Gain`).
#[must_use]
pub fn others_changed(before: &GameObservation, after: &GameObservation, visitor: u16) -> bool {
    let viewer = after.adventure.viewer;
    (after.adventure.heroes.iter())
        .filter(|h| h.owner == viewer && h.id != visitor)
        .any(|h| {
            let was = before.adventure.heroes.iter().find(|w| w.id == h.id);
            let info = |o: &GameObservation| o.heroes.iter().find(|i| i.id == h.id).cloned();
            was.is_none_or(|w| w.owner != viewer || w.own != h.own) || info(before) != info(after)
        })
}

/// The heroes of `before` that `after` holds on another tile (E24 M7 T6e4: a Castle Gate's jump),
/// by their types with that tile, but those the screen `placed` on the map again (gone and come,
/// [`town_after`]).
fn moved((before, after, placed): (&GameObservation, &GameObservation, &[u16])) -> Vec<(u8, Pos)> {
    (before.adventure.heroes.iter())
        .filter(|h| !placed.contains(&h.id))
        .filter_map(|h| {
            let mut now = after.adventure.heroes.iter();
            let now = now.find(|n| n.id == h.id && n.pos != h.pos)?;
            let info = after.heroes.iter().find(|i| i.id == h.id);
            info.and_then(|i| u8::try_from(i.hero_type).ok())
                .zip(tile(now.pos))
        })
        .collect()
}

/// The empty boats of `after` on a tile where `before` had none (E24 M7 T6e1: the town's
/// Shipyard's), as the map draws them.
fn boats((before, after): (&GameObservation, &GameObservation)) -> Vec<LiveBoat> {
    let was = |b: &&WireBoat| before.adventure.boats.iter().any(|o| o.tile == b.tile);
    (after.adventure.boats.iter())
        .filter(|b| !was(b))
        .filter_map(played::live_boat)
        .collect()
}

/// The towns of `after` whose picture (by their fort and Capitol, `town_art`'s) differs from
/// `before`'s (none there: a town not shown before), each by its object in `art` with what it is
/// drawn as now: a town and its faction (`object_template_redraw` 0x4C9990's copy).
fn pictures(
    (before, after): (&GameObservation, &GameObservation),
    art: &MapArt,
    town_art: &TownArt,
) -> Vec<(usize, Drawn)> {
    after
        .towns
        .iter()
        .filter_map(|town| {
            let was = before.towns.iter().find(|t| t.town == town.town);
            let then = was.and_then(|t| super::town_drawn(t, town_art));
            let now = super::town_drawn(town, town_art).filter(|&now| then != Some(now));
            now.zip(panels::town_object(art, town))
                .map(|((def, faction), index)| {
                    let drawn = Drawn {
                        def: String::from(def),
                        own: None,
                        class: TOWN_CLASS,
                        subclass: faction,
                    };
                    (index, drawn)
                })
        })
        .collect()
}
