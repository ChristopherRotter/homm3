//! A town building's description box (E24 M7 T2c2b; `docs/epics/E24-design-m7.md` §7.3, §7.18):
//! the held message box a right press on a building shows (`town_screen_proc` 0x5D3F53, the
//! hall's and the fort's icons 0x5D43EB and 0x5D44C9): `town_building_description` 0x5D2A40's
//! text with its title and the Mystic Pond's lines, `message_box` style 4 centred, and one picture,
//! `message_box_picture`'s type 22 + faction: the faction's hall icons at the building's frame,
//! captioned with `town_building_name` 0x4610E0. [`press`] says what a right press on a building
//! of the view shows, [`name`] and [`text`] the box's words. *Provisional* (M7's review list).

use alloc::format;
use alloc::string::String;

use h3_ui::text::{Args, Catalogue};

use super::hover::FACTIONS;

/// The string catalogue's keys the box shows texts by (`clients/text/keys.toml`; the special
/// buildings' names are [`super::hover::KEYS`]' `map.town.special`).
pub const KEYS: [&str; 10] = [
    "map.town.neutral-name",
    "map.town.neutral-text",
    "map.town.blacksmith-text",
    "map.town.silo-name",
    "map.town.silo-text",
    "map.town.special-text",
    "map.town.title",
    "map.town.paragraph",
    "map.town.pond-none",
    "map.town.pond",
];

/// The neutral buildings' contexts of `map.town.neutral-name` and `map.town.neutral-text` by
/// building (0 to 16; the Silo's, 15, unused: its faction's own keys name it).
pub(super) const NEUTRAL: [&str; 17] = [
    "mage-guild-1",
    "mage-guild-2",
    "mage-guild-3",
    "mage-guild-4",
    "mage-guild-5",
    "tavern",
    "shipyard",
    "fort",
    "citadel",
    "castle",
    "village-hall",
    "town-hall",
    "city-hall",
    "capitol",
    "marketplace",
    "silo",
    "blacksmith",
];

/// The Resource Silo.
const SILO: u8 = 15;
/// The Blacksmith.
const BLACKSMITH: u8 = 16;
/// The first special building.
const SPECIAL: u8 = 17;
/// The Rampart, whose Mystic Pond (17) and Fountain of Fortune (21) tell the pond's week.
const RAMPART: u8 = 1;
/// The Mystic Pond.
const POND: u8 = 17;
/// The Fountain of Fortune, which adds the Mystic Pond's text.
const FOUNTAIN: u8 = 21;

/// What a right press on a building of the view shows (`town_screen_proc`'s switches by the click
/// map's word: 0x5D34DA, 0x5D3EBD).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// The building's description box.
    Describe(u8),
    /// The dwelling's popup of the creature at the faction's index (`dwelling_popup_town`
    /// 0x551750: 0 to 6 the levels, 7 to 13 their upgrades), a horde's by its hire level.
    Dwelling(u8),
}

/// What a right press on `building` of a town of `faction` shows: the description box for the
/// guilds, the Tavern, the Shipyard, the forts, the halls, the Marketplace, the Silo, the
/// Blacksmith, 17, 21, 22 and the Grail's 26, for 23 only in the Tower, the Inferno, the Dungeon and
/// the Stronghold (the switch 0x5D3C65); a dwelling's popup for a dwelling (30 to 43: its index
/// the building − 30) and a horde (18, 19, 24, 25: its index `hordes`' hire level of it,
/// `horde1_hire_levels` 0x68A364 and `horde2_hire_levels` 0x68A378's); nothing for the ship (20),
/// 27 to 29 and a horde `hordes` lacks.
#[must_use]
pub fn press(faction: u8, building: u8, hordes: &[(u8, u8)]) -> Option<Press> {
    match building {
        0..=17 | 21 | 22 | 26 => Some(Press::Describe(building)),
        23 if matches!(faction, 2 | 3 | 5 | 6) => Some(Press::Describe(building)),
        18 | 19 | 24 | 25 => hordes
            .iter()
            .find(|&&(b, _)| b == building)
            .map(|&(_, index)| Press::Dwelling(index)),
        30..=43 => Some(Press::Dwelling(building - 30)),
        _ => None,
    }
}

/// Whether a left click on `building` of a town of `faction` shows its description as an OK box
/// (E24 M7 T6a3, design §7.37: `town_screen_proc`'s left cases of the buildings that open nothing):
/// the Silo; 17 but the Tower's, the Dungeon's and the Conflux's (the Artifact Merchants, M6's
/// market); 21 but the Stronghold's (the Freelancer's Guild) and the Conflux's (the University);
/// 22 of the Rampart, the Tower and the Fortress; 23 of the Tower, the Inferno, the Dungeon and the
/// Stronghold; the Grail's 26.
#[must_use]
pub const fn left(faction: u8, building: u8) -> bool {
    match building {
        SILO | 26 => true,
        17 => !matches!(faction, 2 | 5 | 8),
        21 => !matches!(faction, 6 | 8),
        22 => matches!(faction, 1 | 2 | 7),
        23 => matches!(faction, 2 | 3 | 5 | 6),
        _ => false,
    }
}

/// Whether a left click on `building` of a town of `faction` does nothing (E24 M7 T8b, K9:
/// `town_screen_proc` 0x5D3240's cases that go straight to its end, 0x5D4217): the ship 20 and the
/// halls' companions 27 to 29 (no case); 22 of the Conflux; 23 of the Castle, the Rampart, the
/// Necropolis, the Fortress and the Conflux (the sub-switch 0x5D3C65 on the faction − 2).
#[must_use]
pub const fn left_nothing(faction: u8, building: u8) -> bool {
    match building {
        20 | 27..=29 => true,
        22 => faction == 8,
        23 => matches!(faction, 0 | 1 | 4 | 7 | 8),
        _ => false,
    }
}

/// The faction's context word (the catalogue's `<faction>-…` forms), empty past the nine.
pub(super) fn faction_word(faction: u8) -> &'static str {
    FACTIONS
        .get(usize::from(faction))
        .copied()
        .unwrap_or_default()
}

/// The name of `building` in a town of `faction` (`town_building_name` 0x4610E0, as the box's
/// title and its picture's caption): below 17 the neutral building's, the Silo its faction's own;
/// from 17 the special building's (`map.town.special`, BLDGSPEC's record 11 f + b − 17).
#[must_use]
pub fn name(faction: u8, building: u8, texts: &Catalogue) -> String {
    let faction_word = faction_word(faction);
    match building {
        SILO => texts.text(KEYS[3], &Args::new().context(faction_word)),
        b if b < SPECIAL => texts.text(KEYS[0], &Args::new().context(NEUTRAL[usize::from(b)])),
        b => texts.text(
            super::hover::KEYS[1],
            &Args::new().context(&format!("{faction_word}-{b}")),
        ),
    }
}

/// The description box's text of `building` in a town of `faction` whose Mystic Pond drew
/// `pond` this week ([amount, resource]; `town_building_description` 0x5D2A40 with its title and
/// its extras, as every right press asks): the title ("{%s}\n\n" with [`name`]), then below 17
/// the neutral building's description (the Silo's and the Blacksmith's its faction's own), from 17
/// the special building's; a Rampart's Fountain of Fortune adds a paragraph break and the Mystic
/// Pond's description, and both add a break and the pond's week: nothing (GENRLTXT 678) with an
/// amount of 0, else the amount and the resource's name (GENRLTXT 679).
#[must_use]
pub fn text(faction: u8, building: u8, pond: [i32; 2], texts: &Catalogue) -> String {
    let faction_word = faction_word(faction);
    let own = |key: &str, context: &str| texts.text(key, &Args::new().context(context));
    let special = |b: u8| own(KEYS[5], &format!("{faction_word}-{b}"));
    let mut out = texts.text(
        KEYS[6],
        &Args::new().text("name", &name(faction, building, texts)),
    );
    out.push_str(&match building {
        SILO => own(KEYS[4], faction_word),
        BLACKSMITH => own(KEYS[2], faction_word),
        b if b < SPECIAL => own(KEYS[1], NEUTRAL[usize::from(b)]),
        b => special(b),
    });
    if faction == RAMPART && matches!(building, POND | FOUNTAIN) {
        let paragraph = texts.text(KEYS[7], &Args::new());
        if building == FOUNTAIN {
            out.push_str(&paragraph);
            out.push_str(&special(POND));
        }
        out.push_str(&paragraph);
        let [amount, resource] = pond;
        out.push_str(&if amount == 0 {
            texts.text(KEYS[8], &Args::new())
        } else {
            let name = texts.text(&format!("resource.{resource}"), &Args::new());
            texts.text(
                KEYS[9],
                &Args::new()
                    .number("amount", i64::from(amount))
                    .text("resource", &name),
            )
        });
    }
    out
}

#[cfg(test)]
mod tests;
