//! The Castle Gate's town list as its hosts lay it out (E24 M7 T6e4, `docs/epics/E24-design-m7.md`
//! §7.78 to §7.81; `town_castle_gate` 0x5D8480, its dialog M6's `h3_ui::town_gate` with
//! `Caller::CastleGate`):
//!
//! - **The towns** ([`targets`]): the screen player's own (never an ally's), in its town list's
//!   order, but the town shown, each the engine's destination by its buildings
//!   (`h3_towns::castle_gate_built`: building 22 ever built) without a hero on its entrance, read
//!   of the view; every one of them takes the hero (the rows' own test is the same). The engine
//!   judges the jump again (`TownCommand::CastleGate`, TWN-CGT-001).
//! - **The visitor** ([`sends`]): whoever owns it in the original (no owner test: `TWN-QUIRK-29`);
//!   the engine sends the actor's own, and an ally's from the actor's own town with the quirk's
//!   flag on. One it refuses gets the box of a town without a visitor (the user's, E09 decision
//!   279; the original has no such case).
//! - **The texts** ([`list`]): JKTEXT 40 and 41, the dialog's static texts of kind 0x18.
//!
//! *Provisional* (M7's review list): the functions' shapes.

use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{CASTLE_GATE_ANY_VISITOR, FactionId};
use h3_game::GameRuleset;
use h3_protocol::wire::game::GameObservation;
use h3_ui::text::{Args, Catalogue};
use h3_ui::town_gate::{Caller, Gate, Town};

use super::played::{self, Listed};
use super::sequence::GATE_NO_VISITOR;

/// The string catalogue's keys: the box without a visitor (GENRLTXT 127, the screen's own:
/// [`GATE_NO_VISITOR`]), the list's title (JKTEXT 40) and its line (41).
pub const KEYS: [&str; 3] = [
    GATE_NO_VISITOR,
    "map.town.gate.title",
    "map.town.gate.choose",
];

/// The places in the viewer's town list `own` of the towns the Castle Gate of the town `from`
/// leads to in `observation` by `rules` (the module's documentation), in the list's order.
#[must_use]
pub fn targets(
    observation: &GameObservation,
    (own, from): (&[Listed], u16),
    rules: &GameRuleset,
) -> Vec<usize> {
    let gated = |id: u16| {
        let town = observation.towns.iter().find(|t| t.town == id);
        town.and_then(|t| Some(t).zip(t.buildings.as_ref()))
            .is_some_and(|(town, shown)| {
                let engine = h3_towns::Town::new(
                    FactionId::from_raw(town.faction),
                    played::set_of(shown.built.0),
                    played::set_of(shown.forbidden.0),
                );
                h3_towns::castle_gate_built(&engine, rules.towns())
            })
    };
    own.iter()
        .enumerate()
        .filter(|(_, l)| l.town != from && gated(l.town))
        .filter(|(_, l)| played::heroes(observation, l, &[])[1].is_none())
        .map(|(place, _)| place)
        .collect()
}

/// Whether the engine takes the visitor of the town `listed` through its Castle Gate for the
/// viewer of `observation` under `rules` (TWN-CGT-001's owner tests, the module's documentation):
/// the viewer's own hero, or an ally's in the viewer's own town with `TWN-QUIRK-29`'s flag on.
#[must_use]
pub fn sends(observation: &GameObservation, listed: &Listed, rules: &GameRuleset) -> bool {
    let viewer = observation.adventure.viewer;
    let owner = played::heroes(observation, listed, &[])[1]
        .and_then(|id| observation.adventure.heroes.iter().find(|h| h.id == id))
        .map(|h| h.owner);
    let own_town =
        (observation.towns.iter()).any(|t| t.town == listed.town && t.owner == Some(viewer));
    let any = own_town && rules.core().quirks().is_enabled(CASTLE_GATE_ANY_VISITOR);
    owner.is_some_and(|owner| owner == viewer || any)
}

/// The town list's dialog of the towns named `towns` (each taking the hero), its texts from
/// `texts`.
#[must_use]
pub fn list(texts: &Catalogue, towns: impl Iterator<Item = String>) -> Gate {
    let [_, title, choose] = KEYS;
    Gate {
        caller: Caller::CastleGate,
        title: texts.text(title, &Args::new()),
        subtitle: texts.text(choose, &Args::new()),
        towns: towns.map(|name| Town { name, takes: true }).collect(),
    }
}
