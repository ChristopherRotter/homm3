//! What a cast without a target shows after the spell book's close (E24 M6 T5d1, design-m6
//! §6.23, *provisional*): the boxes of the original's `adventure_cast_open` 0x41C2F0 (the
//! ground's refusals), `adventure_spell` 0x41C490's Fly and `summon_boat_cast` 0x41C8A0, each an
//! OK box of `message_box` 0x4F6570 with no picture, the hero's name in 334 and 337; since E24 M6
//! T5d2a (design-m6 §6.24) Town Portal's four refusals below Advanced (`hero_relocate_spell`
//! 0x41D360: 126, 125, 136, 124, free, none naming the hero); since E24 M6 T5e (design-m6 §6.27)
//! the casts with a target: Dimension Door's (`adventure_spell_cast` 0x41D090: 126 and 339 before
//! its dialog, free; 71 after a target of the wrong kind, charged) and Scuttle Boat's
//! (`scuttle_boat_cast` 0x41CDF0: 338 after its failed draw, charged), and either's dialog
//! cancelled (732, free); and the engine's answers mapped to the same boxes, for play's casts (T5f;
//! the casts without a target since T5f1, [`played`]): a refusal (`CastReject`) or an accepted
//! cast's failure (`CastFailure`), as the session tells them. Since T5e part B (design-m6 §6.28) Town Portal's town list from Advanced
//! from the engine's destinations ([`portal_list`]; the dialog is `h3_ui::town_gate`). Since E24
//! M6 T5f1 (design-m6 §6.29) Visions' GENRLTXT 66 (`adventure_spell` 0x41C490's case 2: the
//! spell's sound, the box to a human, the cost spent at its close) and play's casts without a
//! target: the engine's answer turned into the loop's cast as a recording's table gives it
//! ([`played`]). Since E24 M6 T5f2 (design-m6 §6.30) play's casts with a target: the cast the
//! book's close gives with the engine's targets ([`targeting`]) and the engine's answer at the
//! target chosen ([`answered`]).

use alloc::string::String;

use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AdventureEvent, CastFailure, CastReject, GameEvent, GameObservation, Pos as WirePos,
    SpellReject,
};
use h3_ui::text::{Args, Catalogue};

use crate::live::{Cast, Facing, GateTown, LiveBoat, Summoned, TownName};
use crate::tables::CastArt;
use crate::timeline::CastSeen;

/// Summon Boat (the original's spell 0).
pub const SUMMON_BOAT: u8 = 0;
/// Scuttle Boat (the original's spell 1).
pub const SCUTTLE_BOAT: u8 = 1;
/// Visions (the original's spell 2; E24 M6 T5f1).
pub const VISIONS: u8 = 2;
/// View Earth (the original's spell 3; since E24 M6 T6g, design-m6 §6.46, its view of the world,
/// `crate::world`).
pub const VIEW_EARTH: u8 = 3;
/// Disguise (the original's spell 4; E24 M6 T5f1).
pub const DISGUISE: u8 = 4;
/// View Air (the original's spell 5; since E24 M6 T6g as View Earth).
pub const VIEW_AIR: u8 = 5;
/// Fly (the original's spell 6).
pub const FLY: u8 = 6;
/// Water Walk (the original's spell 7).
pub const WATER_WALK: u8 = 7;
/// Dimension Door (the original's spell 8).
pub const DIMENSION_DOOR: u8 = 8;
/// Town Portal (the original's spell 9).
pub const TOWN_PORTAL: u8 = 9;
/// The book closed with no spell (E24 M6 T5f1, design-m6 §6.29: the harness's `spell = -1`, the
/// window manager's 0x7801; Escape, Enter or the book's close), a [`Cast`]'s `spell` past the 70.
pub const CLOSED: u8 = u8::MAX;

/// The sound the original plays as `spell` is cast (the spell table's +0x4, `art`'s name of it):
/// where a cast has one, after its refusals; none for View Earth and View Air, whose `view.wav`
/// comes with their window, for another spell and where the tables name none. The cast waits for
/// its end (E24 M6 T9, design-m6 §6.58).
#[must_use]
pub fn sound(art: &CastArt, spell: u8) -> Option<&str> {
    let name = match spell {
        SUMMON_BOAT => &art.summon_boat,
        SCUTTLE_BOAT => &art.scuttle_boat,
        VISIONS => &art.visions,
        DISGUISE => &art.disguise,
        FLY => &art.fly,
        WATER_WALK => &art.water_walk,
        DIMENSION_DOOR => &art.dimension_door,
        TOWN_PORTAL => &art.town_portal,
        _ => return None,
    };
    Some(name.as_str()).filter(|name| !name.is_empty())
}

/// The string catalogue's keys the boxes show (`clients/text/keys.toml`; 685 and 748 the battle
/// book's, the same records; since E24 M6 T5f1 Visions', design-m6 §6.29), and since E24 M6 T5e
/// part B Town Portal's town list's line (design-m6 §6.28).
pub const KEYS: [&str; 17] = [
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
    "map.cast.doors-used",
    "map.cast.door-failed",
    "map.cast.scuttle-failed",
    "map.cast.cancelled",
    "map.cast.visions",
    "map.cast.portal-choose",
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
    /// Dimension Door cast today as often as the mastery allows (339, the hero's name), free.
    DoorsUsed,
    /// Dimension Door's target of the wrong kind: water from land, land from a boat (71), charged
    /// (the points, the cost and the day's door spent after it).
    DoorFailed,
    /// Scuttle Boat's draw failed (338, the hero's name), charged.
    ScuttleFailed,
    /// A target dialog cancelled (732: the right button, Escape), free.
    Cancelled,
    /// Visions cast (66, E24 M6 T5f1: `adventure_spell` 0x41C551 on, to a human after the
    /// spell's sound), charged at its close.
    Visions,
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
            339 => Self::DoorsUsed,
            71 => Self::DoorFailed,
            338 => Self::ScuttleFailed,
            732 => Self::Cancelled,
            66 => Self::Visions,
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
            Self::DoorsUsed => 339,
            Self::DoorFailed => 71,
            Self::ScuttleFailed => 338,
            Self::Cancelled => 732,
            Self::Visions => 66,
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
            Self::DoorsUsed => "map.cast.doors-used",
            Self::DoorFailed => "map.cast.door-failed",
            Self::ScuttleFailed => "map.cast.scuttle-failed",
            Self::Cancelled => "map.cast.cancelled",
            Self::Visions => "map.cast.visions",
        }
    }

    /// Whether the cast's cost is spent with it, at its close (337, 71, 338; since E24 M6 T5f1
    /// Visions' 66).
    #[must_use]
    pub const fn charged(self) -> bool {
        matches!(
            self,
            Self::Failed | Self::DoorFailed | Self::ScuttleFailed | Self::Visions
        )
    }

    /// Its text, `hero` the caster's name where the record has one (334, 337, 338, 339).
    #[must_use]
    pub fn text(self, texts: &Catalogue, hero: &str) -> String {
        let args = match self {
            Self::Afloat | Self::Failed | Self::ScuttleFailed | Self::DoorsUsed => {
                Args::new().text("hero", hero)
            }
            _ => Args::new(),
        };
        texts.text(self.key(), &args)
    }
}

/// What the original shows after the book's close for a cast the engine refused or that failed
/// (design-m6 §6.23; play's since E24 M6 T5f1, [`played`]).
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
/// in a boat (193, 334), Summon Boat's without water (335), a level on already nothing (the
/// original's test; under `strict-fixed` a level the cast would not raise: `ADV-QUIRK-54`); Town
/// Portal's (design-m6 §6.24) without its movement points (126), without a town of the team
/// (125), in a boat (136) and with the nearest town occupied (124, at every mastery: play sends
/// no target the dialog from Advanced does not list); Dimension Door's (design-m6 §6.27) without
/// movement points (126) and with the day's doors cast (339), both before its dialog; none for
/// another refusal (the book's own, the spell points, a target's: the target dialog's cursor
/// refuses those, play sends none).
#[must_use]
pub fn refused(spell: u8, reject: &CastReject) -> Option<Shown> {
    match reject {
        CastReject::Ground {} => Some(Shown::Box(CastBox::Cursed)),
        CastReject::AntiMagic {} => Some(Shown::Box(CastBox::Garrison)),
        CastReject::Adventure { error } => match (spell, error) {
            (FLY, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::FlyBoat)),
            (SUMMON_BOAT, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::Afloat)),
            (SUMMON_BOAT, SpellReject::NoWater {}) => Some(Shown::Box(CastBox::NoWater)),
            // (`NotHigher`: `strict-fixed`'s own refusal in the same state, E24 M6 T9.)
            (FLY | WATER_WALK, SpellReject::AlreadyOn {} | SpellReject::NotHigher {}) => {
                Some(Shown::Nothing)
            }
            (TOWN_PORTAL, SpellReject::NoPoints {}) => Some(Shown::Box(CastBox::Tired)),
            (TOWN_PORTAL, SpellReject::NoTown {}) => Some(Shown::Box(CastBox::NoTown)),
            (TOWN_PORTAL, SpellReject::InBoat {}) => Some(Shown::Box(CastBox::OnLand)),
            (TOWN_PORTAL, SpellReject::Occupied {}) => Some(Shown::Box(CastBox::Occupied)),
            (DIMENSION_DOOR, SpellReject::NoPoints {}) => Some(Shown::Box(CastBox::Tired)),
            (DIMENSION_DOOR, SpellReject::NoCastsLeft {}) => Some(Shown::Box(CastBox::DoorsUsed)),
            _ => None,
        },
        _ => None,
    }
}

/// An accepted cast's failure of the original's `spell` mapped to its box: Summon Boat's draw 337
/// and Scuttle Boat's 338 (charged), no boat to bring 336 (free, MCL-Q216), Dimension Door's
/// target of the wrong kind 71 (charged, `ADV-QUIRK-55` on: E24 M6 T5e, design-m6 §6.27); none for
/// another (Scuttle Boat's hidden target revealed empty under `strict-fixed`: the original has no
/// such case).
#[must_use]
pub const fn failed(spell: u8, failure: CastFailure) -> Option<CastBox> {
    match (spell, failure) {
        (SCUTTLE_BOAT, CastFailure::Chance) => Some(CastBox::ScuttleFailed),
        (_, CastFailure::Chance) => Some(CastBox::Failed),
        (_, CastFailure::NoBoat) => Some(CastBox::NoBoat),
        (DIMENSION_DOOR, CastFailure::Target) => Some(CastBox::DoorFailed),
        (_, CastFailure::Target) => None,
    }
}

/// Town Portal's town list from Advanced as play shows it (E24 M6 T5e part B, design-m6 §6.28,
/// for T5f's play): the engine's destinations `targets` (`legal_cast_targets`' `portal_targets`:
/// the entrance of each town of the team no hero but the caster stands on, in town order, the
/// caster's own town listed, MCL-Q218) as the dialog's towns, each named as the view's town of
/// that entrance among `towns`; none when a destination is none of them. The engine's
/// `Occupied` and `NotDestination` answer a town the list does not hold: play sends neither
/// ([`refused`]'s 124 is the nearest town's below Advanced).
#[must_use]
pub fn portal_list(targets: &[Pos], towns: &[(Pos, TownName)]) -> Option<Vec<GateTown>> {
    targets
        .iter()
        .map(|&entrance| {
            let (_, name) = towns.iter().find(|(at, _)| *at == entrance)?;
            Some(GateTown {
                entrance,
                name: name.clone(),
            })
        })
        .collect()
}

/// The engine's answer to play's cast without a target (E24 M6 T5f1, design-m6 §6.29):
/// `GameCommand::Cast` refused (`GameReject::Cast`), or taken with the events the viewer was told
/// of it, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answered<'a> {
    /// Refused, why.
    Refused(&'a CastReject),
    /// Taken: its events.
    Taken(&'a [GameEvent]),
}

/// The engine's answer `answered` to the viewer's hero `hero` casting the original's `spell` with
/// no target at the book's close at `at`, turned into the loop's cast as a recording's
/// `[[cast]]` table gives it (E24 M6 T5f1, design-m6 §6.29, *provisional*; the views `before`
/// and `after` the command): a refusal's box or nothing ([`refused`], free); a taken cast's
/// failure's box ([`failed`]: 337 charged, 336 free) or Visions' 66 (charged); Summon Boat's boat
/// (`BoatSummoned`, `BoatCreated`: a made one facing right, as the engine's fold); Town Portal's
/// landing (`HeroTeleported`'s `to`, the tiles `after` explored that `before` did not, by level,
/// row and column, and the movement points `after` gives); the hero's spell points `after` gives.
/// Since E24 M6 T5f2 (design-m6 §6.30) the casts with a target too ([`answered`]): Dimension
/// Door's landing as Town Portal's and its failure (71) with its movement points, Scuttle Boat's
/// sunk boat (`BoatScuttled`).
/// Its spending [`Cast::played`]: at the millisecond the drawing reaches. Since E24 M6 T8 (R4-7,
/// design-m6 §6.51) a taken cast's failure no box shows ([`failed`]'s none: `strict-fixed`'s
/// Scuttle Boat on a hidden tile without a boat) charged with no box, the tile it revealed told.
/// None where the original shows no box for the refusal (the book's own, the spell points',
/// another spell's), for a taken cast with no `SpellCast` of the hero, or for a hero `after` does
/// not hold.
#[must_use]
pub fn played(
    (spell, at, hero): (u8, u32, u16),
    answered: Answered<'_>,
    (before, after): (&GameObservation, &GameObservation),
) -> Option<Cast> {
    let info = after.heroes.iter().find(|h| h.id == hero)?;
    let mana = i32::from(info.details.as_ref()?.mana);
    let mut cast = Cast {
        at,
        spell,
        spent: None,
        mana,
        boats: Vec::new(),
        told: None,
        to: None,
        revealed: Vec::new(),
        scuttled: Vec::new(),
        gate: None,
        played: true,
        points: None,
        can_move: false,
        targets: None,
        answered: false,
        seen: CastSeen::default(),
        sample: None,
    };
    let events = match answered {
        Answered::Refused(reject) => {
            if let Shown::Box(shown) = refused(spell, reject)? {
                cast.told = Some(shown.record());
            }
            return Some(cast);
        }
        Answered::Taken(events) => events,
    };
    let mut cast_told = false;
    for event in events {
        match event {
            GameEvent::SpellCast { hero: h, .. } if *h == hero => cast_told = true,
            GameEvent::CastFailed {
                hero: h, reason, ..
            } if *h == hero => match failed(spell, *reason) {
                Some(shown) => cast.told = Some(shown.record()),
                None if spell == SCUTTLE_BOAT => {}
                None => return None,
            },
            GameEvent::Adventure { event } => match *event {
                AdventureEvent::BoatSummoned {
                    boat,
                    from,
                    to: Some(to),
                    facing,
                } => cast.boats.push(Summoned {
                    from: match from {
                        Some(from) => Some(tile(from)?),
                        None => None,
                    },
                    to: LiveBoat {
                        at: tile(to)?,
                        kind: boat,
                        facing: Facing::from_number(facing)?,
                    },
                }),
                AdventureEvent::BoatCreated {
                    tile: at,
                    boat_type,
                } => cast.boats.push(Summoned {
                    from: None,
                    to: LiveBoat {
                        at: tile(at)?,
                        kind: boat_type,
                        facing: Facing::Right,
                    },
                }),
                AdventureEvent::HeroTeleported {
                    hero: h,
                    to: Some(to),
                    ..
                } if h == hero => cast.to = Some(tile(to)?),
                // E24 M6 T5f2: Scuttle Boat's boat sunk.
                AdventureEvent::BoatScuttled { tile: at, .. } => cast.scuttled.push(tile(at)?),
                _ => {}
            },
            _ => {}
        }
    }
    if !cast_told {
        return None;
    }
    if spell == VISIONS && cast.told.is_none() {
        cast.told = Some(CastBox::Visions.record());
    }
    let charged = cast
        .told
        .and_then(CastBox::of_record)
        .is_none_or(CastBox::charged);
    cast.spent = charged.then_some(at);
    // Every tile the cast revealed: a landing's disc, since E24 M6 T8 (R4-7) a miss's own tile.
    cast.revealed = explored_since(before, after);
    // Dimension Door's failure (GENRLTXT 71, E24 M6 T5f2) is charged its movement points too.
    let door_failed = spell == DIMENSION_DOOR && cast.told == Some(CastBox::DoorFailed.record());
    if cast.to.is_some() || door_failed {
        let own = (after.adventure.heroes.iter())
            .find(|h| h.id == hero)
            .and_then(|h| h.own.as_ref());
        cast.points = own.map(|own| own.movement);
        cast.can_move = own.is_some_and(|own| own.can_move);
    }
    Some(cast)
}

/// Play's cast with a target as the book's close gives it to the loop (E24 M6 T5f2, design-m6
/// §6.30, *provisional*): the original's `spell` at the close's millisecond `at`, the hero's
/// spell points `mana` as the view gives them, Dimension Door's or Scuttle Boat's dialog's
/// cursor on the engine's `targets` (`GameQuery::CastTargets`), Town Portal's town list `gate`
/// from Advanced ([`portal_list`]); no fact of its own until the target is chosen
/// ([`answered`]) and none at a cancel (the door's and the scuttle's 732, free; the list's
/// nothing).
#[must_use]
pub fn targeting(
    (spell, at, mana): (u8, u32, i32),
    targets: Option<Vec<Pos>>,
    gate: Option<Vec<GateTown>>,
) -> Cast {
    Cast {
        at,
        spell,
        spent: None,
        mana,
        boats: Vec::new(),
        told: None,
        to: None,
        revealed: Vec::new(),
        scuttled: Vec::new(),
        gate,
        played: true,
        points: None,
        can_move: false,
        targets,
        answered: false,
        seen: CastSeen::default(),
        sample: None,
    }
}

/// The cast `asked` ([`targeting`]) answered by the engine's `answer` to the viewer's hero `hero`
/// casting it at the target chosen in its dialog or list (E24 M6 T5f2, design-m6 §6.30,
/// *provisional*; the views `before` and `after` the command): the facts [`played`] reads (a
/// failure's box, the landing, the boat sunk, the spell points), its targets and list kept for
/// the dialog's cursor; where the answer shows nothing ([`played`]'s none: a refusal the original
/// has no box for) the dialog closed free with no fact, as Town Portal's list's cancel.
#[must_use]
pub fn answered(
    asked: &Cast,
    hero: u16,
    answer: Answered<'_>,
    (before, after): (&GameObservation, &GameObservation),
) -> Cast {
    let played = played((asked.spell, asked.at, hero), answer, (before, after));
    let mut cast = played.unwrap_or_else(|| Cast {
        targets: None,
        ..targeting((asked.spell, asked.at, asked.mana), None, None)
    });
    cast.targets.clone_from(&asked.targets);
    cast.gate.clone_from(&asked.gate);
    cast.answered = true;
    cast
}

/// The engine's targets on the wire (`GameAnswer::CastTargets`, E24 M6 T5f2) as the map's
/// positions, in order; none when one lies past a byte.
#[must_use]
pub fn tiles(targets: &[WirePos]) -> Option<Vec<Pos>> {
    targets.iter().map(|&at| tile(at)).collect()
}

/// A wire tile as the map's position; none past a byte.
#[must_use]
pub fn tile(at: WirePos) -> Option<Pos> {
    Some(Pos {
        x: u8::try_from(at.x).ok()?,
        y: u8::try_from(at.y).ok()?,
        z: at.level,
    })
}

/// The tiles `after`'s viewer explored that `before`'s did not, level by level, row by row (the
/// views' bits, laid out alike).
pub(crate) fn explored_since(before: &GameObservation, after: &GameObservation) -> Vec<Pos> {
    let (old, new) = (&before.adventure, &after.adventure);
    let stride = usize::from(new.stride);
    let mut tiles = Vec::new();
    for z in 0..new.levels {
        for y in 0..new.height {
            let row = (usize::from(z) * usize::from(new.height) + usize::from(y)) * stride;
            for x in 0..new.width {
                let i = row + usize::from(x) / 64;
                let bit = |words: &[WireU64]| words.get(i).map_or(0, |w| w.0) >> (x % 64) & 1;
                if bit(&new.explored) == 1 && bit(&old.explored) == 0 {
                    tiles.extend(
                        u8::try_from(x)
                            .ok()
                            .zip(u8::try_from(y).ok())
                            .map(|(x, y)| Pos { x, y, z }),
                    );
                }
            }
        }
    }
    tiles
}

#[cfg(test)]
mod tests;
