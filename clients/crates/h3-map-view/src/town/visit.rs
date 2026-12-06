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
//! (`TimedMarkChanged` of the Stables' object type: the engine tells it at the command's end, so
//! the events' order is not the boxes'), the building's `GainPrimary` or `GainExperience`.

use alloc::vec::Vec;

use h3_protocol::wire::game::{AdventureEvent, GameEvent, HeroChange};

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

/// The Stables' object type (the map's class 94): the town's Stables give its week mark
/// (`give_town_stables`, the hero's +0x105 bit 1 in the original).
const STABLES: u16 = 94;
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

/// The boxes `events` tell of the visit of the heroes `heroes` (the garrison hero's id, then the
/// visitor's, each none without one), in the original's order: each hero's Vortex, Stables and
/// building visited once. A hero's own boxes alone are told it (the events name its owner: the
/// view's), so another player's hero shows none (*provisional*: the original's "human here").
#[must_use]
pub fn boxes(events: &[GameEvent], heroes: [Option<u16>; 2]) -> Vec<Visited> {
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
                        object_type: STABLES,
                        held: true,
                    },
                } if *marked == hero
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
