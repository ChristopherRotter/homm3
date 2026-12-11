//! The boxes of a hero's visit of a town's buildings (E24 M7 T3a2; `docs/epics/E24-design-m7.md`
//! §7.21): `town_visit_buildings` 0x5BD8E0's seven `message_box` calls, each an OK box (style 1)
//! centred (x and y −1), shown after the load's fade in (`town_screen_init`'s end, 0x5C65C5) for
//! the garrison hero, then the visitor, each hero's in the function's branch order: the Mana
//! Vortex (GENRLTXT 580, no picture, to the town's owner when human here), the Stables (581, no
//! picture), then the building visited once (582 to 586, to the hero's owner when human here):
//! the Wall of Knowledge's 582 (picture type 34, Knowledge, subtype 1), the Order of Fire's 583
//! (33, Spell Power), the Academy of Battle Scholars' 584 (17, the experience, its points), the
//! Hall of Valhalla's 585 (31, Attack) and the Cage of Warlords' 586 (32, Defense).
//!
//! [`boxes`] reads them from the engine's events of the visit (the opening's `TownCommand::Open`,
//! a hero's entry's walk): the Vortex's `SetSpellPoints`, the Stables' week mark taken
//! (`TimedMarkChanged` of the engine's Stables object type, [`stables`]: the engine tells it at the
//! command's end, so the events' order is not the boxes'), the building's `GainPrimary` or
//! `GainExperience`.

use alloc::vec::Vec;

use h3_adventure::ObjectKind;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, HeroChange};
use h3_towns::BuildingRoles;
use h3_ui::text::{Args, Catalogue};

use crate::finds::Told;

/// The string catalogue's keys of the visit's boxes (`clients/text/keys.toml`), in
/// [`Visited::key`]'s order.
pub const KEYS: [&str; 7] = [
    "map.town.visit.vortex",
    "map.town.visit.stables",
    "map.town.visit.attack",
    "map.town.visit.defense",
    "map.town.visit.power",
    "map.town.visit.knowledge",
    "map.town.visit.scholars",
];

/// The experience's picture type (`message_box_picture`'s 17).
const EXPERIENCE: u32 = 17;
/// Attack's picture type; Defense's, Spell Power's and Knowledge's follow (31 to 34).
const ATTACK: u32 = 31;

/// One box of the visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visited {
    /// The Mana Vortex's (GENRLTXT 580): the hero's spell points doubled.
    Vortex,
    /// The Stables' (581): the week's movement.
    Stables,
    /// A primary skill raised by one (its index: Attack, Defense, Spell Power, Knowledge): the
    /// Hall of Valhalla's 585, the Cage of Warlords' 586, the Order of Fire's 583, the Wall of
    /// Knowledge's 582.
    Primary(u8),
    /// The Academy of Battle Scholars' (584): its experience points (the hero's Learning's).
    Scholars(u32),
}

impl Visited {
    /// Its text's key ([`KEYS`]).
    #[must_use]
    pub fn key(self) -> &'static str {
        let index = match self {
            Self::Vortex => 0,
            Self::Stables => 1,
            Self::Primary(skill) => 2 + usize::from(skill.min(3)),
            Self::Scholars(_) => 6,
        };
        KEYS[index]
    }

    /// Its picture's type and subtype (`message_box_picture`'s), none for the Vortex's and the
    /// Stables'.
    #[must_use]
    pub fn picture(self) -> Option<(u32, i32)> {
        match self {
            Self::Vortex | Self::Stables => None,
            Self::Primary(skill) => Some((ATTACK + u32::from(skill.min(3)), 1)),
            Self::Scholars(points) => Some((EXPERIENCE, i32::try_from(points).unwrap_or(i32::MAX))),
        }
    }
}

/// The boxes one hero takes from a building of `roles` just built (E24 M7 T6c3b, design-m7 §7.48:
/// `town_build_effects` with the visit, `town_visit_buildings` 0x5BD8E0's branches for it; the
/// Stables' recorded, `turn-town-visit`), in the function's order: the Mana Vortex's, the
/// Stables', the building visited once's (*provisional*: the hero's marks and spell points are the
/// caller's to weigh; the Academy's experience its record's, the hero's Learning not applied).
#[must_use]
pub fn of_building(roles: &BuildingRoles) -> Vec<Visited> {
    let mut out = Vec::new();
    if roles.mana_vortex {
        out.push(Visited::Vortex);
    }
    if roles.stables {
        out.push(Visited::Stables);
    }
    if let Some(primary) = roles.visit_primary {
        out.push(Visited::Primary(
            u8::try_from(primary.skill.index()).unwrap_or(0),
        ));
    }
    if let Some(points) = roles.visit_experience {
        out.push(Visited::Scholars(points));
    }
    out
}

/// `visited`'s box as a message's (E24 M7 T6c3b): its text ([`Visited::key`]) and its picture
/// ([`Visited::picture`], `finds::picture`'s types 17 and 31 to 34), none for the Vortex's and the
/// Stables'.
#[must_use]
pub fn told(visited: Visited, texts: &Catalogue) -> Told {
    Told {
        text: texts.text(visited.key(), &Args::new()),
        pictures: visited.picture().into_iter().collect(),
    }
}

/// The engine's object type of the Stables in `rules` (the first of its kind, as the town's
/// Stables take it: `h3_adventure`'s `town_stables`), whose week mark the town's Stables give (the
/// hero's +0x105 bit 1 in the original); none in rules without one.
#[must_use]
pub fn stables(rules: &GameRuleset) -> Option<u16> {
    let types = rules.adventure().object_types();
    types
        .iter()
        .position(|t| matches!(t.kind, ObjectKind::Stables { .. }))
        .and_then(|index| u16::try_from(index).ok())
}

/// The movement points the town's Stables give in `rules` (E24 M7 T6c3b: the first object type of
/// the Stables' kind, as [`stables`]'s; TWN-STB-001); none in rules without one.
#[must_use]
pub fn stables_points(rules: &GameRuleset) -> Option<u32> {
    let types = rules.adventure().object_types();
    types.iter().find_map(|t| match t.kind {
        ObjectKind::Stables { points, .. } => Some(points),
        _ => None,
    })
}

/// The boxes `events` tell of the visit of the heroes `heroes` (the garrison hero's id, then the
/// visitor's, each none without one), in the original's order: each hero's Vortex, Stables (the
/// week mark of the object type `stables`, [`stables`]) and building visited once. A hero's own
/// boxes alone are told it (the events name its owner: the view's), so another player's hero shows
/// none (*provisional*: the original's "human here").
#[must_use]
pub fn boxes(events: &[GameEvent], heroes: [Option<u16>; 2], stables: Option<u16>) -> Vec<Visited> {
    let mut out = Vec::new();
    for hero in heroes.into_iter().flatten() {
        let changes = || {
            events.iter().filter_map(move |e| match e {
                GameEvent::HeroChanged {
                    hero: changed,
                    change,
                    ..
                } if *changed == hero => Some(change),
                _ => None,
            })
        };
        if changes().any(|c| matches!(c, HeroChange::SetSpellPoints { .. })) {
            out.push(Visited::Vortex);
        }
        let stables = events.iter().any(|e| {
            matches!(
                e,
                GameEvent::Adventure {
                    event: AdventureEvent::TimedMarkChanged {
                        hero: marked,
                        object_type,
                        held: true,
                    },
                } if *marked == hero && Some(*object_type) == stables
            )
        });
        if stables {
            out.push(Visited::Stables);
        }
        for change in changes() {
            match change {
                HeroChange::GainPrimary { primary } => {
                    if let Some(skill) = primary.iter().position(|&raised| raised > 0) {
                        out.push(Visited::Primary(u8::try_from(skill).unwrap_or(0)));
                    }
                }
                HeroChange::GainExperience { amount } => out.push(Visited::Scholars(*amount)),
                _ => {}
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
