//! The heroes' looks the map gives them (GAM-HER-006; E24 M6 T3a, MCL-Q61): a hero's own name and
//! portrait, public map text that never changes after the build.
//!
//! The original loads them onto its hero records: SoD's disposed heroes (the map header's list,
//! each a hero type with its portrait, `0xFF` the type's own, and its name, empty the type's own)
//! by type, then each placed hero's and prisoner's body (AB and SoD: a name and a portrait each
//! behind its own flag) over its record; the client's map art read them so (E24 design §5.29) and
//! its recordings matched. The game keeps both lists as the map gives them, and every observation
//! carries them whole ([`crate::GameObservation::hero_looks`]): an event cannot carry a string
//! (`GameEvent` is `Copy`), so a fold learns a hero's own name from the table it got first, not
//! from the event that brings the hero into sight (the user's choice at E24 M6 T3a). The table
//! names no hero by a drawn type: a random hero's own look is its body's, by its hero id.

use alloc::string::String;
use alloc::vec::Vec;

use h3_adventure::Mission;
use h3_content::HeroTypeId;
use h3_contracts::HeroId;
use h3_heroes::HeroDetails;
use h3_kernel::{CanonicalHash, StateHasher};

/// A hero's look the map gives it (GAM-HER-006): its own name and portrait, each none for its
/// hero type's own (the client's catalogue and portraits).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeroLook {
    /// Its own name as the map writes it (decoded as Windows-1252, as a town's name); none: the
    /// hero type's.
    pub name: Option<String>,
    /// Its own portrait, the map's portrait code (the original's portrait number: a hero type's
    /// own portrait by its number, or another's); none: the hero type's.
    pub portrait: Option<u8>,
}

impl HeroLook {
    /// Whether the map gives nothing of its own (the hero type's name and portrait).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.name.is_none() && self.portrait.is_none()
    }

    /// This look over `under`: each field this one gives, else `under`'s.
    #[must_use]
    pub fn over(&self, under: &Self) -> Self {
        Self {
            name: self.name.clone().or_else(|| under.name.clone()),
            portrait: self.portrait.or(under.portrait),
        }
    }
}

impl CanonicalHash for HeroLook {
    /// The name (0 for none, else 1, its length and its UTF-8 bytes), then the portrait (0 for
    /// none, else 1 and the code).
    fn hash_into(&self, h: &mut StateHasher) {
        match &self.name {
            None => h.write_u8(0),
            Some(name) => {
                h.write_u8(1);
                h.write_len(name.len());
                h.write_bytes(name.as_bytes());
            }
        }
        match self.portrait {
            None => h.write_u8(0),
            Some(code) => {
                h.write_u8(1);
                h.write_u8(code);
            }
        }
    }
}

/// The heroes' looks of a game (GAM-HER-006): what the map gives, public, constant from the build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeroLooks {
    /// The map's disposed heroes' looks by hero type (SoD), in the map's order, none of them
    /// empty: any hero of the type takes them under its own.
    pub types: Vec<(HeroTypeId, HeroLook)>,
    /// Each hero's own look its body gives (a placed hero's or a prisoner's, AB and SoD), by hero
    /// id in id order, none of them empty.
    pub heroes: Vec<(HeroId, HeroLook)>,
}

impl HeroLooks {
    /// Whether the map gives no hero a look of its own.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.types.is_empty() && self.heroes.is_empty()
    }

    /// The hero a quest's `mission` names (a hero to defeat, or to be by its type), where the map
    /// gives it a look of its own (ADV-QST-011, E24 L9: the original's texts name it by its
    /// record's name, `quest_hero_text` 0x56E240 and `quest_be_hero_text` 0x572060, the map's own
    /// where it has one); `heroes` the game's by id as built. No other hero is told: its type is
    /// all its name needs.
    #[must_use]
    pub fn named(&self, heroes: &[HeroDetails], mission: &Mission) -> Option<HeroId> {
        let hero = match mission {
            Mission::DefeatHero(target) => *target,
            Mission::Hero(hero_type) => (heroes.iter().zip(0..=u16::MAX))
                .find(|(details, _)| details.hero_type == *hero_type)
                .map(|(_, id)| HeroId::new(id)),
            _ => None,
        };
        hero.filter(|hero| self.heroes.iter().any(|(own, _)| own == hero))
    }

    /// The look of `hero`, of type `hero_type` (GAM-HER-006): its own over its type's, field by
    /// field (the original's body loaded over the disposed hero's record); the first entry of a
    /// type or hero counts.
    #[must_use]
    pub fn of(&self, hero: HeroId, hero_type: HeroTypeId) -> HeroLook {
        let own = self
            .heroes
            .iter()
            .find(|(id, _)| *id == hero)
            .map(|(_, l)| l);
        let by_type = self
            .types
            .iter()
            .find(|(t, _)| *t == hero_type)
            .map(|(_, l)| l);
        match (own, by_type) {
            (Some(own), Some(by_type)) => own.over(by_type),
            (Some(look), None) | (None, Some(look)) => look.clone(),
            (None, None) => HeroLook::default(),
        }
    }
}

impl CanonicalHash for HeroLooks {
    /// The types' looks (length, then each type and its look), then the heroes' (length, then
    /// each hero id and its look; [`HeroLook`]'s encoding).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_len(self.types.len());
        for (hero_type, look) in &self.types {
            hero_type.hash_into(h);
            look.hash_into(h);
        }
        h.write_len(self.heroes.len());
        for (hero, look) in &self.heroes {
            h.write_u16(hero.raw());
            look.hash_into(h);
        }
    }
}
