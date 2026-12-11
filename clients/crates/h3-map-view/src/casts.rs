//! What a cast without a target shows after the spell book's close (E24 M6 T5d1, design-m6
//! §6.23, *provisional*): the boxes of the original's `adventure_cast_open` 0x41C2F0 (the
//! ground's refusals), `adventure_spell` 0x41C490's Fly and `summon_boat_cast` 0x41C8A0, each an
//! OK box of `message_box` 0x4F6570 with no picture, the hero's name in 334 and 337; since E24 M6
//! T5d2a (design-m6 §6.24) Town Portal's four refusals below Advanced (`hero_relocate_spell`
//! 0x41D360: 126, 125, 136, 124, free, none naming the hero); and the engine's answers mapped to
//! the same boxes, for play's casts (T5f, `MCL-STUB-107`): a refusal (`CastReject`) or an accepted
//! cast's failure (`CastFailure`), as the session tells them.

use alloc::string::String;

use h3_protocol::wire::game::{CastFailure, CastReject, SpellReject};
use h3_ui::text::{Args, Catalogue};

/// Summon Boat (the original's spell 0).
pub const SUMMON_BOAT: u8 = 0;
/// Fly (the original's spell 6).
pub const FLY: u8 = 6;
/// Water Walk (the original's spell 7).
pub const WATER_WALK: u8 = 7;
/// Town Portal (the original's spell 9).
pub const TOWN_PORTAL: u8 = 9;

/// The string catalogue's keys the boxes show (`clients/text/keys.toml`; 685 and 748 the battle
/// book's, the same records).
pub const KEYS: [&str; 11] = [
    "map.cast.fly-boat",
    "map.cast.afloat",
    "map.cast.no-water",
    "map.cast.no-boat",
    "map.cast.failed",
    "book.garrison",
    "aim.cursed",
    "map.cast.tired",
    "map.cast.no-town",
    "map.cast.on-land",
    "map.cast.occupied",
];

/// A box a cast shows after the book's close, by its GENRLTXT record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastBox {
    /// Fly in a boat (193), free.
    FlyBoat,
    /// Summon Boat in a boat (334, the hero's name), free.
    Afloat,
    /// Summon Boat without free water around the hero (335), free.
    NoWater,
    /// Summon Boat's draw passed with no boat to bring (336), free (MCL-Q216).
    NoBoat,
    /// Summon Boat's draw failed (337, the hero's name), charged.
    Failed,
    /// An anti-magic garrison under the hero (685), free.
    Garrison,
    /// A spell above level 1 on Cursed Ground (748), free.
    Cursed,
    /// Town Portal with fewer movement points than its mastery's (126: the hero too tired),
    /// free.
    Tired,
    /// Town Portal with no town of the hero owner's team (125), free.
    NoTown,
    /// Town Portal in a boat (136: the hero must be on land), free.
    OnLand,
    /// Town Portal below Advanced with a hero visiting the nearest town of the team (124), free.
    Occupied,
}

impl CastBox {
    /// The box of GENRLTXT record `record` (a `[[cast]]` table's `told`); none for another.
    #[must_use]
    pub const fn of_record(record: u16) -> Option<Self> {
        Some(match record {
            193 => Self::FlyBoat,
            334 => Self::Afloat,
            335 => Self::NoWater,
            336 => Self::NoBoat,
            337 => Self::Failed,
            685 => Self::Garrison,
            748 => Self::Cursed,
            126 => Self::Tired,
            125 => Self::NoTown,
            136 => Self::OnLand,
            124 => Self::Occupied,
            _ => return None,
        })
    }

    /// Its GENRLTXT record.
    #[must_use]
    pub const fn record(self) -> u16 {
        match self {
            Self::FlyBoat => 193,
            Self::Afloat => 334,
            Self::NoWater => 335,
            Self::NoBoat => 336,
            Self::Failed => 337,
            Self::Garrison => 685,
            Self::Cursed => 748,
            Self::Tired => 126,
            Self::NoTown => 125,
            Self::OnLand => 136,
            Self::Occupied => 124,
        }
    }

    /// Its catalogue key (one of [`KEYS`]).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::FlyBoat => "map.cast.fly-boat",
            Self::Afloat => "map.cast.afloat",
            Self::NoWater => "map.cast.no-water",
            Self::NoBoat => "map.cast.no-boat",
            Self::Failed => "map.cast.failed",
            Self::Garrison => "book.garrison",
            Self::Cursed => "aim.cursed",
            Self::Tired => "map.cast.tired",
            Self::NoTown => "map.cast.no-town",
            Self::OnLand => "map.cast.on-land",
            Self::Occupied => "map.cast.occupied",
        }
    }

    /// Whether the cast's cost is spent with it (337 alone).
    #[must_use]
    pub const fn charged(self) -> bool {
        matches!(self, Self::Failed)
    }

    /// Its text, `hero` the caster's name where the record has one (334, 337).
    #[must_use]
    pub fn text(self, texts: &Catalogue, hero: &str) -> String {
        let args = match self {
            Self::Afloat | Self::Failed => Args::new().text("hero", hero),
            _ => Args::new(),
        };
        texts.text(self.key(), &args)
    }
}

/// What the original shows after the book's close for a cast the engine refused or that failed
/// (design-m6 §6.23, for T5f's play).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Nothing at all, free: Fly or Water Walk on already (`ADV-QUIRK-54` on), or their
    /// artifact worn (the engine's `AlreadyOn`).
    Nothing,
    /// The box.
    Box(CastBox),
}

/// The engine's refusal `reject` of the original's `spell` mapped to what the original shows
/// after the book's close: the ground's (`Ground` 748, `AntiMagic` 685), Fly's and Summon Boat's
/// in a boat (193, 334), Summon Boat's without water (335), a level on already nothing; Town
/// Portal's (design-m6 §6.24) without its movement points (126), without a town of the team
/// (125), in a boat (136) and with the nearest town occupied (124, at every mastery: play sends
/// no target the dialog from Advanced does not list); none for another refusal (the book's own,
/// the spell points, a target's, Dimension Door's: not a box of the book's close).
#[must_use]
pub fn refused(spell: u8, reject: &CastReject) -> Option<Shown> {
    match reject {
        CastReject::Ground {} => Some(Shown::Box(CastBox::Cursed)),
        CastReject::AntiMagic {} => Some(Shown::Box(CastBox::Garrison)),
        CastReject::Adventure { error } => match (spell, error) {
            (FLY, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::FlyBoat)),
            (SUMMON_BOAT, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::Afloat)),
            (SUMMON_BOAT, SpellReject::NoWater {}) => Some(Shown::Box(CastBox::NoWater)),
            (FLY | WATER_WALK, SpellReject::AlreadyOn {}) => Some(Shown::Nothing),
            (TOWN_PORTAL, SpellReject::NoPoints {}) => Some(Shown::Box(CastBox::Tired)),
            (TOWN_PORTAL, SpellReject::NoTown {}) => Some(Shown::Box(CastBox::NoTown)),
            (TOWN_PORTAL, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::OnLand)),
            (TOWN_PORTAL, SpellReject::Occupied {}) => Some(Shown::Box(CastBox::Occupied)),
            _ => None,
        },
        _ => None,
    }
}

/// An accepted cast's failure mapped to its box: the draw's 337 (charged), no boat to bring
/// 336 (free, MCL-Q216); none for a target's (Scuttle Boat's and Dimension Door's, T5e).
#[must_use]
pub const fn failed(failure: CastFailure) -> Option<CastBox> {
    match failure {
        CastFailure::Chance => Some(CastBox::Failed),
        CastFailure::NoBoat => Some(CastBox::NoBoat),
        CastFailure::Target => None,
    }
}

#[cfg(test)]
mod tests;
