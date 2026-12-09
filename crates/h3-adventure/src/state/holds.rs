//! What the map puts in an object of increment 7's kinds (E08 T61a; increment 7's design note §7 in
//! `E08-log.md`): checked against the object's kind when the game is built, and
//! written into the static map's hash. The visits that read it come with T62.

use alloc::collections::BTreeSet;

use h3_content::{ArtifactTypeId, CreatureFlag, Formation, Ruleset, SpellCategory, SpellId};
use h3_contracts::ArmyStack;
use h3_heroes::{ArtifactInstance, ScholarGift, validate_artifact};
use h3_kernel::{CanonicalHash, StateHasher};

use super::check_army;
use crate::ruleset::{AdventureRuleset, DWELLING_LEVELS, ObjectKind};
use crate::setup::{EventSetup, Holds, Mission, QuestSetup, RewardRecord};

/// Whether `holds` fits `kind`, an object's (none for a blocker), and is valid (ADV-OBJ-002):
/// a placed artifact holds an artifact without a spell, a scroll the Spell Scroll with one, each
/// one a hero may hold; a Shrine a hero spell or none; a Witch Hut distinct skills or none; a
/// Scholar a gift of the ruleset or none; Pandora's Box and an event a valid record
/// ([`check_record`]); since E08 T83a an abandoned mine at least one resource of the ruleset, in
/// the core's order without repeats; since E08 T93b a random dwelling at least one faction with a
/// `[[random_dwelling]]` table, in the core's order without repeats, and levels within 1 to
/// [`DWELLING_LEVELS`], the lowest not above the highest; since E09 T11 a random dwelling tied to a
/// town such levels (its town is checked against the map's towns as the static map is built);
/// since E09 T8a1 a town its garrison's formation; since E08 T113b a map garrison its troops, none
/// or valid as an army with no war machine ([`check_troops`]), and its removable flag; since E12
/// T14a a Seer's Hut or a Quest Guard a valid quest or nothing ([`check_quest`]); every other
/// kind nothing.
pub(super) fn check_holds(
    core: &Ruleset,
    part: &AdventureRuleset,
    kind: Option<&ObjectKind>,
    holds: &Holds,
) -> bool {
    match (kind, holds) {
        (Some(ObjectKind::Artifact { classes: None }), Holds::Artifact(item)) => {
            item.spell.is_none() && validate_artifact(*item, core).is_ok()
        }
        (Some(ObjectKind::Scroll), Holds::Artifact(item)) => {
            item.spell.is_some() && validate_artifact(*item, core).is_ok()
        }
        (Some(ObjectKind::Shrine { .. }), Holds::Spell(spell)) => {
            spell.is_none_or(|spell| hero_spell(core, spell))
        }
        (Some(ObjectKind::WitchHut { .. }), Holds::Skills(skills)) => {
            skills.as_ref().is_none_or(|skills| {
                skills.iter().all(|&skill| core.skill(skill).is_some())
                    && skills.iter().collect::<BTreeSet<_>>().len() == skills.len()
            })
        }
        (Some(ObjectKind::Scholar), Holds::Gift(gift)) => gift.is_none_or(|gift| match gift {
            ScholarGift::Primary(_) => true,
            ScholarGift::Skill(skill) => core.skill(skill).is_some(),
            ScholarGift::Spell(spell) => hero_spell(core, spell),
        }),
        (Some(ObjectKind::PandoraBox), Holds::Record(record)) => check_record(core, part, record),
        (Some(ObjectKind::Event), Holds::Event(event)) => check_record(core, part, &event.record),
        // rule: ADV-MIN-003
        (Some(ObjectKind::AbandonedMine { .. }), Holds::Resources(resources)) => {
            !resources.is_empty()
                && resources.windows(2).all(|pair| pair[0] < pair[1])
                && resources
                    .iter()
                    .all(|&r| usize::from(r.raw()) < core.resources().len())
        }
        // rule: ADV-DWL-005
        (Some(ObjectKind::RandomDwelling), Holds::RandomDwelling { factions, levels }) => {
            !factions.is_empty()
                && factions.windows(2).all(|pair| pair[0] < pair[1])
                && factions
                    .iter()
                    .all(|&faction| part.random_dwelling(faction).is_some())
                && levels_fit(*levels)
        }
        (Some(ObjectKind::RandomDwelling), Holds::LinkedDwelling { levels, .. }) => {
            levels_fit(*levels)
        }
        (Some(ObjectKind::Town { .. }), Holds::Town { .. }) => true,
        // rule: ADV-GAR-001
        (Some(ObjectKind::Garrison { .. }), Holds::Garrison { army, .. }) => {
            check_troops(core, part, army)
        }
        // rule: ADV-QST-001
        (Some(ObjectKind::SeerHut), Holds::Quest(quest)) => check_quest(core, part, quest, true),
        (Some(ObjectKind::QuestGuard), Holds::Quest(quest)) => {
            check_quest(core, part, quest, false)
        }
        (
            Some(
                ObjectKind::Artifact { classes: None }
                | ObjectKind::Scroll
                | ObjectKind::Shrine { .. }
                | ObjectKind::WitchHut { .. }
                | ObjectKind::Scholar
                | ObjectKind::PandoraBox
                | ObjectKind::Event
                | ObjectKind::AbandonedMine { .. }
                | ObjectKind::RandomDwelling
                | ObjectKind::Town { .. }
                | ObjectKind::Garrison { .. },
            ),
            _,
        ) => false,
        (_, holds) => *holds == Holds::Nothing,
    }
}

/// A quest (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, §19, §28): its mission valid
/// ([`check_mission`]); a Seer's Hut's (`hut`) reward none or a valid record of exactly one part
/// ([`RewardRecord::parts`]), a Quest Guard's none. The deadline takes any day. Whether a defeat
/// mission's identifier names a placed hero or a wandering monster, and a player mission's player
/// one of the game's, is checked where the game's heroes and players are known (the player in
/// [`crate::AdventureState::new`], the identifiers by E12 T14b).
fn check_quest(core: &Ruleset, part: &AdventureRuleset, quest: &QuestSetup, hut: bool) -> bool {
    let reward = match &quest.reward {
        None => true,
        Some(record) => hut && record.parts() == 1 && check_record(core, part, record),
    };
    reward && check_mission(core, &quest.mission)
}

/// A mission's contents (ADV-QST-002; E12's increment 2 design note §19, §28; E12 decision 47):
/// a level and every count or amount within the original's signed reads (at most `i32::MAX`), a
/// primary skill at most 127; an artifacts list of distinct types of the ruleset a hero may hold
/// without a spell (so never the Spell Scroll) and none a war machine; a creatures list of
/// distinct creatures of the ruleset, none a war machine, each count from 1; a resources list of
/// distinct resources of the ruleset in the core's order, each amount from 1; a hero type the
/// ruleset's. The defeat missions' identifiers and the player are checked elsewhere
/// ([`check_quest`]).
fn check_mission(core: &Ruleset, mission: &Mission) -> bool {
    const SIGNED: u32 = i32::MAX.unsigned_abs();
    let amount = |amount: u32| (1..=SIGNED).contains(&amount);
    match mission {
        Mission::Level(level) => *level <= SIGNED,
        Mission::Primary(skills) => skills.iter().all(|&skill| skill <= 127),
        Mission::DefeatHero(_) | Mission::DefeatMonster(_) | Mission::Player(_) => true,
        Mission::Artifacts(artifacts) => {
            artifacts.iter().collect::<BTreeSet<_>>().len() == artifacts.len()
                && artifacts.iter().all(|&artifact| {
                    check_treasure_artifact(core, Some(artifact))
                        && core
                            .artifact(artifact)
                            .is_some_and(|ty| ty.war_machine.is_none())
                })
        }
        Mission::Creatures(creatures) => {
            let types = creatures.iter().map(|&(creature, _)| creature);
            types.collect::<BTreeSet<_>>().len() == creatures.len()
                && creatures.iter().all(|&(creature, count)| {
                    amount(count)
                        && core
                            .creature(creature)
                            .is_some_and(|c| !c.flags.contains(CreatureFlag::WarMachine))
                })
        }
        Mission::Resources(resources) => {
            resources.windows(2).all(|pair| pair[0].0 < pair[1].0)
                && resources.iter().all(|&(resource, value)| {
                    usize::from(resource.raw()) < core.resources().len() && amount(value)
                })
        }
        Mission::Hero(hero_type) => core.hero_type(*hero_type).is_some(),
    }
}

/// Creatures an object holds as the map gives them, a reward's or a garrison's (ADV-RWD-001,
/// ADV-GAR-001): none at all, or valid as an army with no war machine.
fn check_troops(core: &Ruleset, part: &AdventureRuleset, troops: &[ArmyStack]) -> bool {
    troops.is_empty()
        || check_army(core, part, troops).is_ok_and(|army| {
            army.iter().all(|stack| {
                core.creature(stack.creature)
                    .is_some_and(|c| !c.flags.contains(CreatureFlag::WarMachine))
            })
        })
}

/// A random dwelling's levels (ADV-DWL-005): from 1 to [`DWELLING_LEVELS`], the lowest not above
/// the highest.
fn levels_fit((low, high): (u8, u8)) -> bool {
    1 <= low && low <= high && usize::from(high) <= DWELLING_LEVELS
}

/// A monster's treasure artifact (ADV-MON-011): one a hero may hold, without a spell.
pub(super) fn check_treasure_artifact(core: &Ruleset, artifact: Option<ArtifactTypeId>) -> bool {
    artifact
        .is_none_or(|artifact| validate_artifact(ArtifactInstance::from(artifact), core).is_ok())
}

/// A spell of the ruleset that is no creature ability.
fn hero_spell(core: &Ruleset, spell: SpellId) -> bool {
    core.spell(spell)
        .is_some_and(|s| s.category != SpellCategory::Ability)
}

/// A reward record's parts (ADV-RWD-001): its skills the ruleset's at Basic to Expert, its
/// artifacts the ruleset's, its spells hero spells; its resources distinct and the ruleset's,
/// none 0; its creatures, if any, valid as an army with no war machine.
fn check_record(core: &Ruleset, part: &AdventureRuleset, record: &RewardRecord) -> bool {
    let hero = &record.hero;
    let resources = record
        .resources
        .iter()
        .map(|(resource, _)| resource)
        .collect::<BTreeSet<_>>();
    let creatures = check_troops(core, part, &record.creatures);
    hero.skills
        .iter()
        .all(|&(skill, level)| core.skill(skill).is_some() && (1..=3).contains(&level))
        && hero
            .artifacts
            .iter()
            .all(|&artifact| core.artifact(artifact).is_some())
        && hero.spells.iter().all(|&spell| hero_spell(core, spell))
        && resources.len() == record.resources.len()
        && record.resources.iter().all(|&(resource, amount)| {
            usize::from(resource.raw()) < core.resources().len() && amount != 0
        })
        && creatures
}

impl CanonicalHash for Holds {
    /// Its tag (0 nothing, 1 an artifact: the artifact and its spell; 2 a spell, 3 skills, 4 a
    /// Scholar's gift, each 0 for none or 1 and it; 5 a record; 6 an event: the record, the
    /// colours, the computer and removal flags; since adventure state hash v17, E08 T83a, 7 an
    /// abandoned mine's resources as length and handles; since E08 T93b, 8 a random dwelling's
    /// factions as length and handles, then its lowest and highest level: since E08 T94a no
    /// built object holds it, a random dwelling holding nothing once it resolved; since adventure
    /// state hash v21, E09 T8a1, 9 a town's formation, 0 loose, 1 tight; 10 a random dwelling tied
    /// to a town, its town and levels; since adventure state hash v22, E08 T113b, 11 a map
    /// garrison's troops as length and slot, creature and count each, then its removable flag;
    /// since adventure state hash v34, E12 T14a, 12 a quest: [`QuestSetup`]'s encoding).
    fn hash_into(&self, h: &mut StateHasher) {
        match self {
            Self::Nothing => h.write_u8(0),
            Self::Artifact(item) => {
                h.write_u8(1);
                item.artifact.hash_into(h);
                item.spell.hash_into(h);
            }
            Self::Spell(spell) => {
                h.write_u8(2);
                spell.hash_into(h);
            }
            Self::Skills(skills) => {
                h.write_u8(3);
                match skills {
                    None => h.write_u8(0),
                    Some(skills) => {
                        h.write_u8(1);
                        skills.hash_into(h);
                    }
                }
            }
            Self::Gift(gift) => {
                h.write_u8(4);
                match gift {
                    None => h.write_u8(0),
                    Some(ScholarGift::Primary(skill)) => {
                        h.write_u8(1);
                        h.write_u8(*skill as u8);
                    }
                    Some(ScholarGift::Skill(skill)) => {
                        h.write_u8(2);
                        skill.hash_into(h);
                    }
                    Some(ScholarGift::Spell(spell)) => {
                        h.write_u8(3);
                        spell.hash_into(h);
                    }
                }
            }
            Self::Record(record) => {
                h.write_u8(5);
                record.hash_into(h);
            }
            Self::Event(event) => {
                h.write_u8(6);
                event.hash_into(h);
            }
            Self::Resources(resources) => {
                h.write_u8(7);
                resources.hash_into(h);
            }
            Self::RandomDwelling { factions, levels } => {
                h.write_u8(8);
                factions.hash_into(h);
                h.write_u8(levels.0);
                h.write_u8(levels.1);
            }
            Self::Town { formation } => {
                h.write_u8(9);
                h.write_bool(*formation == Formation::Tight);
            }
            // E09 T11: no built state holds it (resolved as the static map is built, or refused).
            Self::LinkedDwelling { town, levels } => {
                h.write_u8(10);
                h.write_u16(town.raw());
                h.write_u8(levels.0);
                h.write_u8(levels.1);
            }
            Self::Garrison { army, removable } => {
                h.write_u8(11);
                h.write_len(army.len());
                for stack in army {
                    h.write_u8(stack.slot);
                    stack.creature.hash_into(h);
                    h.write_u32(stack.count);
                }
                h.write_bool(*removable);
            }
            Self::Quest(quest) => {
                h.write_u8(12);
                quest.hash_into(h);
            }
        }
    }
}

impl CanonicalHash for QuestSetup {
    /// The mission ([`Mission`]'s encoding), the deadline (0 for none, else 1 and the day), the
    /// reward (0 for none, else 1 and the record).
    fn hash_into(&self, h: &mut StateHasher) {
        self.mission.hash_into(h);
        match self.deadline {
            None => h.write_u8(0),
            Some(day) => {
                h.write_u8(1);
                h.write_u32(day);
            }
        }
        match &self.reward {
            None => h.write_u8(0),
            Some(record) => {
                h.write_u8(1);
                record.hash_into(h);
            }
        }
    }
}

impl CanonicalHash for Mission {
    /// Its code from 1, then: a level; the four primary skills; a defeat mission's identifier, 0
    /// for none or 1 and the hero's id or the object's index; the artifacts; the creatures and the
    /// resources as length and pairs; the hero type; the player.
    fn hash_into(&self, h: &mut StateHasher) {
        let option = |h: &mut StateHasher, value: Option<u32>| match value {
            None => h.write_u8(0),
            Some(value) => {
                h.write_u8(1);
                h.write_u32(value);
            }
        };
        match self {
            Self::Level(level) => {
                h.write_u8(1);
                h.write_u32(*level);
            }
            Self::Primary(skills) => {
                h.write_u8(2);
                skills.iter().for_each(|&skill| h.write_u8(skill));
            }
            Self::DefeatHero(hero) => {
                h.write_u8(3);
                option(h, hero.map(|hero| u32::from(hero.raw())));
            }
            Self::DefeatMonster(object) => {
                h.write_u8(4);
                option(h, *object);
            }
            Self::Artifacts(artifacts) => {
                h.write_u8(5);
                artifacts.hash_into(h);
            }
            Self::Creatures(creatures) => {
                h.write_u8(6);
                h.write_len(creatures.len());
                for &(creature, count) in creatures {
                    creature.hash_into(h);
                    h.write_u32(count);
                }
            }
            Self::Resources(resources) => {
                h.write_u8(7);
                h.write_len(resources.len());
                for &(resource, amount) in resources {
                    resource.hash_into(h);
                    h.write_u32(amount);
                }
            }
            Self::Hero(hero_type) => {
                h.write_u8(8);
                hero_type.hash_into(h);
            }
            Self::Player(player) => {
                h.write_u8(9);
                h.write_u8(player.raw());
            }
        }
    }
}

impl CanonicalHash for RewardRecord {
    /// The experience, the primary skills, the skills as length and pairs, the mana, the morale
    /// and luck, the artifacts, the spells, the resources as length and pairs, the creatures as
    /// length and slot, creature and count each.
    fn hash_into(&self, h: &mut StateHasher) {
        let hero = &self.hero;
        h.write_u32(hero.experience);
        for value in hero.primary {
            h.write_i32(i32::from(value));
        }
        h.write_len(hero.skills.len());
        for &(skill, level) in &hero.skills {
            skill.hash_into(h);
            h.write_u8(level);
        }
        h.write_i32(hero.mana);
        h.write_i32(i32::from(hero.morale));
        h.write_i32(i32::from(hero.luck));
        hero.artifacts.hash_into(h);
        hero.spells.hash_into(h);
        h.write_len(self.resources.len());
        for &(resource, amount) in &self.resources {
            resource.hash_into(h);
            h.write_i32(amount);
        }
        h.write_len(self.creatures.len());
        for stack in &self.creatures {
            h.write_u8(stack.slot);
            stack.creature.hash_into(h);
            h.write_u32(stack.count);
        }
    }
}

impl CanonicalHash for EventSetup {
    fn hash_into(&self, h: &mut StateHasher) {
        self.record.hash_into(h);
        h.write_u8(self.colours);
        h.write_bool(self.computer);
        h.write_bool(self.remove);
    }
}
