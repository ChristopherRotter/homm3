//! The object generators (survey `docs/rules/surveys/E14-generator.md` §2.1, "The object
//! generators"; RMG-OBJ-001 to -008; E14 T5c): the list `rmg_object_generators_create` 0x538B10
//! builds from the part's table ([`ObjectGenerators::new`]), each generator's value for a zone
//! generator (its vtable's slot 1, [`ObjectGenerators::value`]), the constant test (slot 2,
//! [`ObjectGenerators::constant`]) and the object it creates (slot 0, with its draws through the
//! generation's stream). Step 10 (`rmg_object_choose` and its callers) chooses among them.

use alloc::vec::Vec;

use h3_content::Ruleset;

use crate::generate::{Stream, Trace};
use crate::guards::GuardCreature;
use crate::objects::{ObjectFault, Objects, SEER_HUTS, TENTS, draw_prototype};
use crate::part::{GeneratorKind, ObjectGenerator, ObjectGeneratorTables};
use crate::settings::MapFormat;
use crate::towns::TownCounts;

/// The class of a seer hut's quest artifact (65, `rmg_seer_creature_create` 0x534C00), drawn for
/// dirt (terrain 0) and subtype 0.
const QUEST_ARTIFACTS: usize = 65;

/// The spells the scrolls and Pandora's Boxes read: the spell table's first 70, the heroes'
/// (`rmg_scroll_generator_create`'s 0x46, `rmg_spell_pandora_create`'s 70 × 0x88).
pub const GENERATOR_SPELLS: usize = 70;

/// The call site of a spell scroll's spell draw (`rmg_scroll_spell_draw`): `rand() %` the
/// scroll's level's spells.
pub const SITE_SCROLL_SPELL: u32 = 0x0053_4F06;

/// The call site of a prison's hero draw (`rmg_prison_hero_draw`): `rand() %` the heroes not
/// banned.
pub const SITE_PRISON_HERO: u32 = 0x0054_B136;

/// The packs' spell keys by the original's spell id, 0 to 69 (`h3_map`'s import codes, the packs'
/// `# original id`).
const SPELL_KEYS: [&str; GENERATOR_SPELLS] = [
    "base:summon_boat",
    "base:scuttle_boat",
    "base:visions",
    "base:view_earth",
    "base:disguise",
    "base:view_air",
    "base:fly",
    "base:water_walk",
    "base:dimension_door",
    "base:town_portal",
    "base:quicksand",
    "base:land_mine",
    "base:force_field",
    "base:fire_wall",
    "base:earthquake",
    "base:magic_arrow",
    "base:ice_bolt",
    "base:lightning_bolt",
    "base:implosion",
    "base:chain_lightning",
    "base:frost_ring",
    "base:fireball",
    "base:inferno",
    "base:meteor_shower",
    "base:death_ripple",
    "base:destroy_undead",
    "base:armageddon",
    "base:shield",
    "base:air_shield",
    "base:fire_shield",
    "base:protection_from_air",
    "base:protection_from_fire",
    "base:prot_from_water",
    "base:prot_from_earth",
    "base:anti_magic",
    "base:dispel",
    "base:magic_mirror",
    "base:cure",
    "base:resurrection",
    "base:animate_dead",
    "base:sacrifice",
    "base:bless",
    "base:curse",
    "base:bloodlust",
    "base:precision",
    "base:weakness",
    "base:stone_skin",
    "base:disrupting_ray",
    "base:prayer",
    "base:mirth",
    "base:sorrow",
    "base:fortune",
    "base:misfortune",
    "base:haste",
    "base:slow",
    "base:slayer",
    "base:frenzy",
    "sod:titans_lightning_bolt",
    "base:counterstrike",
    "base:berserk",
    "base:hypnotize",
    "base:forgetfulness",
    "base:blind",
    "base:teleport",
    "base:remove_obstacle",
    "base:clone",
    "base:fire_elemental",
    "base:earth_elemental",
    "base:water_elemental",
    "base:air_elemental",
];

/// The spell schools by their bit in the spell table's +0x1C: air 1, fire 2, water 4, earth 8.
const SCHOOL_KEYS: [&str; 4] = ["base:air", "base:fire", "base:water", "base:earth"];

/// A spell as the object generators read the spell table (`spell_table_pointer` 0x687F58's
/// records of 0x88 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneratorSpell {
    /// +0x18: its level.
    pub level: i32,
    /// +0x1C: its schools (air 1, fire 2, water 4, earth 8).
    pub schools: i32,
    /// +0xC's flag 0x2000 (Titan's Lightning Bolt): never offered.
    pub by_name_only: bool,
}

impl GeneratorSpell {
    /// An id whose key the ruleset lacks: never offered.
    pub const UNUSED: Self = Self {
        level: 0,
        schools: 0,
        by_name_only: true,
    };
}

/// The spell table the object generators read, by the original's spell id, 0 to 69, from
/// `core`'s spells (`SPELL_KEYS`): the level, the schools' bits, the flag 0x2000 (a spell only a
/// grant naming it gives).
// rule: RMG-OBJ-005
pub fn generator_spells(core: &Ruleset) -> Vec<GeneratorSpell> {
    SPELL_KEYS
        .iter()
        .map(|key| {
            core.spell_by_key(key).and_then(|id| core.spell(id)).map_or(
                GeneratorSpell::UNUSED,
                |s| GeneratorSpell {
                    level: i32::from(s.level),
                    schools: s
                        .schools
                        .iter()
                        .filter_map(|school| core.spell_schools().get(school.index()))
                        .filter_map(|school| {
                            SCHOOL_KEYS.iter().position(|k| *k == school.key.as_str())
                        })
                        .fold(0, |bits, bit| bits | 1 << bit),
                    by_name_only: s.granted_by_name_only,
                },
            )
        })
        .collect()
}

/// What building the object generators reads besides the part's table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GeneratorInput<'a> {
    /// The map's format (the generator's +0x8): the creature rewards', dwellings' and prisons'
    /// counts by it.
    pub format: MapFormat,
    /// The creature table by the original's id ([`crate::guard_creatures`]).
    pub creatures: &'a [GuardCreature],
    /// The spell table by the original's id ([`generator_spells`]).
    pub spells: &'a [GeneratorSpell],
    /// `quirk.rmg.neutral_town_value` (RMG-QUIRK-18): a zone generator of town type -1 values
    /// the neutral creatures as its own town's.
    pub neutral_town_value: bool,
}

/// What a generator's value reads of the generation (its slot 1's arguments).
#[derive(Debug, Clone, Copy)]
pub struct ValueInput<'a> {
    /// The zone generator's +0x8 town type ([`crate::ZoneGenerator::town_type_2`]), -1 none.
    pub town_type: i32,
    /// The towns counted (+0xF60, +0xF64).
    pub towns: &'a TownCounts,
    /// The generator's +0xF58: the seer hut prototype whose generators are valued now
    /// ([`Objects::seer_prototype`]).
    pub seer_prototype: i32,
    /// +0x10B4: the seer huts blocked (fewer than 20 treasure artifacts left;
    /// [`Objects::seers_blocked`]).
    pub seers_blocked: bool,
    /// +0xF5C: the Keymaster colour ([`Objects::keymaster`]; none unset, RMG-QUIRK-27).
    pub keymaster: Option<u32>,
}

/// A Pandora's Box's or seer hut's reward.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reward {
    /// A creature (+0x3C; a seer hut's +0x2C) and its count (+0x40; +0x30).
    Creature {
        /// The original's creature id.
        creature: i32,
        /// Its count.
        count: i32,
    },
    /// Experience (+0x1C; a seer hut's +0x20).
    Experience(i32),
    /// Gold (the seventh resource, +0x38; a seer hut's +0x24 = 6, +0x28).
    Gold(i32),
    /// Spells (+0x44): the levels from the greatest down, each its spells by id.
    Spells(Vec<i32>),
}

/// What a created object holds besides its prototype (its object vtable's kind).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// A plain object (0x640A74) or a random artifact, resource, dwelling, Scholar, shrine or
    /// Witch Hut, as its generator's kind (their writers' vtables).
    Plain(GeneratorKind),
    /// A Pandora's Box (0x640AD4).
    Pandora(Reward),
    /// A Keymaster's Tent (0x640AE4): +0x20 its generator's value.
    Tent {
        /// The generator's value.
        value: i32,
    },
    /// A prison (0x640B14): its hero, the serial (+0xF44) it took, its hero's experience.
    Prison {
        /// The hero's id.
        hero: i32,
        /// The generator's serial when it was created.
        serial: i32,
        /// The experience.
        experience: i32,
    },
    /// A spell scroll (0x640B44): its spell.
    Scroll {
        /// The original's spell id.
        spell: i32,
    },
    /// A seer hut's quest artifact (0x640AF4, the object returned), the seer hut (0x640B04)
    /// hanging on it.
    Seer {
        /// The seer hut's prototype.
        hut: usize,
        /// Its reward.
        reward: Reward,
    },
}

/// An object a generator created, not yet placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewObject {
    /// Its prototype (a seer hut's: its quest artifact's), its use count raised.
    pub prototype: usize,
    /// What it holds.
    pub content: Content,
}

/// The object generators (the generator's +0x10F0) and what their methods read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectGenerators {
    generators: Vec<ObjectGenerator>,
    creatures: Vec<GuardCreature>,
    spells: Vec<GeneratorSpell>,
    dwelling_creatures: Vec<i32>,
    seer_reward_offset: i32,
    prison_heroes: i32,
    neutral_town_value: bool,
}

/// The block a looped kind's entries form: the tents' (per tent prototype, 1), the seer huts'
/// (per seer hut prototype, 2); none (0).
const fn block(kind: GeneratorKind) -> u8 {
    match kind {
        GeneratorKind::Tent => 1,
        GeneratorKind::SeerCreature | GeneratorKind::SeerExperience | GeneratorKind::SeerGold => 2,
        _ => 0,
    }
}

impl ObjectGenerators {
    /// `rmg_object_generators_create` 0x538B10 for `objects`' prototypes (RMG-OBJ-001): the part's
    /// table in order, each entry once but a looped kind's: a creature reward once per creature
    /// ([`ObjectGenerators::creature_rewards`]); a dwelling once per subtype from the format's
    /// count less 1 down to 0; the tents' consecutive entries once per Keymaster's Tent
    /// prototype (class group 10), its index from the last down as their subtype; the seer huts'
    /// consecutive entries once per seer hut prototype (class group 83) from the first, its index
    /// as their subtype, their creature reward once per creature. No draw.
    ///
    /// A creature reward of a level past the budgets or of AI value 0 (the original reads past
    /// its table, RMG-QUIRK-4, or divides by zero, RMG-QUIRK-3) counts 0, the fault recorded in
    /// `objects` ([`ObjectFault::Creature`]).
    // rule: RMG-OBJ-001
    pub(crate) fn new(
        tables: &ObjectGeneratorTables,
        input: &GeneratorInput<'_>,
        objects: &mut Objects,
    ) -> Self {
        let mut out = Self {
            generators: Vec::new(),
            creatures: input.creatures.to_vec(),
            spells: input.spells.to_vec(),
            dwelling_creatures: tables.dwelling_creatures.clone(),
            seer_reward_offset: tables.seer_reward_offset,
            prison_heroes: ObjectGeneratorTables::by_format(tables.prison_heroes, input.format),
            neutral_town_value: input.neutral_town_value,
        };
        let creatures = ObjectGeneratorTables::by_format(tables.reward_creatures, input.format);
        let dwellings = ObjectGeneratorTables::by_format(tables.dwelling_subtypes, input.format);
        let list = &tables.generators;
        let mut list_out = Vec::new();
        let mut i = 0;
        while i < list.len() {
            let kind = block(list[i].kind);
            let n = if kind == 0 {
                1
            } else {
                list[i..]
                    .iter()
                    .take_while(|g| block(g.kind) == kind)
                    .count()
            };
            let entries = &list[i..i + n];
            let passes: Vec<i32> = match kind {
                0 => alloc::vec![0],
                1 => (0..objects.group(TENTS).len() as i32).rev().collect(),
                _ => (0..objects.group(SEER_HUTS).len() as i32).collect(),
            };
            for p in passes {
                for g in entries {
                    let mut g = *g;
                    if kind != 0 {
                        g.subtype = p;
                    }
                    match g.kind {
                        GeneratorKind::Creature | GeneratorKind::SeerCreature => {
                            out.creature_rewards(tables, creatures, g, objects, &mut list_out);
                        }
                        GeneratorKind::Dwelling => list_out.extend((0..dwellings).rev().map(|s| {
                            let mut d = g;
                            d.subtype = s;
                            d
                        })),
                        _ => list_out.push(g),
                    }
                }
            }
            i += n;
        }
        out.generators = list_out;
        out
    }

    /// A creature reward entry `g` once per creature from `n` − 1 down to 0 whose level is 0 or
    /// more (`rmg_creature_generator_init` 0x534250, RMG-OBJ-002): +0x14 the creature, +0x18 its
    /// count, the budget of its level divided by its AI value; over the first rounding threshold
    /// (50) rounded to tens ((n + 5) / 10 × 10), over the second (12) to fives ((n + 2) / 5 × 5),
    /// over the third (5) up to even ((n + 1) / 2 × 2).
    // rule: RMG-OBJ-002
    fn creature_rewards(
        &self,
        tables: &ObjectGeneratorTables,
        n: i32,
        g: ObjectGenerator,
        objects: &mut Objects,
        out: &mut Vec<ObjectGenerator>,
    ) {
        for c in (0..n).rev() {
            let k = self.creature(c);
            if k.level < 0 {
                continue;
            }
            let budget = usize::try_from(k.level)
                .ok()
                .and_then(|l| tables.reward_budget.get(l));
            let count = budget.and_then(|b| b.checked_div(k.ai_value)).map(|n| {
                let [tens, fives, even] = tables.reward_rounding;
                if n > tens {
                    n.wrapping_add(5) / 10 * 10
                } else if n > fives {
                    n.wrapping_add(2) / 5 * 5
                } else if n > even {
                    n.wrapping_add(1) / 2 * 2
                } else {
                    n
                }
            });
            if count.is_none() {
                objects.fail(ObjectFault::Creature);
            }
            let mut r = g;
            r.extra = [c, count.unwrap_or(0), 0];
            out.push(r);
        }
    }

    /// The generators in their order (+0x10F0).
    pub fn generators(&self) -> &[ObjectGenerator] {
        &self.generators
    }

    /// `count` creatures of id `creature` by their AI value (E30, RMG-AIM-020); 0 without one.
    pub(crate) fn worth(&self, creature: u32, count: i32) -> u32 {
        let value = self.creature(creature.cast_signed()).ai_value.max(0);
        value
            .cast_unsigned()
            .saturating_mul(count.max(0).cast_unsigned())
    }

    /// A class 17 dwelling's week by its subtype (E30, RMG-AIM-020): its creature's AI value times
    /// its growth.
    pub(crate) fn dwelling_worth(&self, subtype: u32) -> u32 {
        let creature = self.dwelling_creatures.get(subtype as usize).copied();
        let creature = creature.unwrap_or(-1).cast_unsigned();
        self.worth(creature, self.creature(creature.cast_signed()).growth)
    }

    /// The creature of id `c`; past the table one without a creature.
    fn creature(&self, c: i32) -> GuardCreature {
        usize::try_from(c)
            .ok()
            .and_then(|c| self.creatures.get(c))
            .copied()
            .unwrap_or(GuardCreature::UNUSED)
    }

    /// Whether a creature of `town` is refused by a zone generator of town type `town_type`
    /// (`rmg_creature_generator_value`'s test): another town; with the fix of RMG-QUIRK-18
    /// (`neutral_town_value` off), a neutral one too.
    fn refused(&self, town: i32, town_type: i32) -> bool {
        town != town_type || (town == -1 && !self.neutral_town_value)
    }

    /// The towns of type `town` (+0xF64 + 4 × town; none for -1) and `v` raised by their share
    /// of all towns (+0xF60) when there are towns: v + s × v / all (32-bit).
    fn town_share(v: i32, town: i32, towns: &TownCounts) -> (i32, i32) {
        let s = usize::try_from(town)
            .ok()
            .and_then(|t| towns.by_type.get(t))
            .copied()
            .unwrap_or(0);
        if towns.all > 0 {
            (v.wrapping_add(s.wrapping_mul(v) / towns.all), s)
        } else {
            (v, s)
        }
    }

    /// A creature reward's value (`rmg_creature_generator_value` 0x534310): -1 when refused,
    /// else AI value × count raised by the town's share.
    fn creature_value(&self, g: &ObjectGenerator, input: &ValueInput<'_>) -> i32 {
        let k = self.creature(g.extra[0]);
        if self.refused(k.faction, input.town_type) {
            return -1;
        }
        Self::town_share(k.ai_value.wrapping_mul(g.extra[1]), k.faction, input.towns).0
    }

    /// Generator `g`'s value for a zone generator (its vtable's slot 1; −1 refuses; RMG-OBJ-003,
    /// RMG-OBJ-004): a creature reward's computed ([`ObjectGenerators::creature_value`]); a
    /// dwelling's from its creature (`dwelling_creatures` by its subtype,
    /// `rmg_dwelling_generator_value` 0x5347F0): -1 when refused, else v = AI value × growth
    /// raised by the town's share s, plus AI value × s / 2; a seer hut's only while +0xF58 is
    /// its prototype (its subtype) and +0x10B4 is clear, a creature reward (2v − 4000) / 3 with
    /// v the creature reward's value (−1334 when refused; `rmg_seer_creature_value` 0x534AF0),
    /// the others their value (0x534C80); a Keymaster's Tent's only while +0xF5C is its colour
    /// (its subtype; 0x534FA0); every other its value (0x534190).
    // rule: RMG-OBJ-003, RMG-OBJ-004
    pub fn value(&self, g: &ObjectGenerator, input: &ValueInput<'_>) -> i32 {
        let seer_open = input.seer_prototype == g.subtype && !input.seers_blocked;
        match g.kind {
            GeneratorKind::Creature => self.creature_value(g, input),
            GeneratorKind::Dwelling => {
                let k = self.creature(
                    usize::try_from(g.subtype)
                        .ok()
                        .and_then(|s| self.dwelling_creatures.get(s))
                        .copied()
                        .unwrap_or(-1),
                );
                if self.refused(k.faction, input.town_type) {
                    return -1;
                }
                let (v, s) =
                    Self::town_share(k.ai_value.wrapping_mul(k.growth), k.faction, input.towns);
                v.wrapping_add(k.ai_value.wrapping_mul(s) / 2)
            }
            GeneratorKind::SeerCreature if seer_open => {
                let v = self.creature_value(g, input);
                v.wrapping_mul(2).wrapping_sub(self.seer_reward_offset) / 3
            }
            GeneratorKind::SeerExperience | GeneratorKind::SeerGold if seer_open => g.value,
            GeneratorKind::SeerCreature
            | GeneratorKind::SeerExperience
            | GeneratorKind::SeerGold => -1,
            GeneratorKind::Tent => {
                if input
                    .keymaster
                    .is_some_and(|k| u32::try_from(g.subtype) == Ok(k))
                {
                    g.value
                } else {
                    -1
                }
            }
            _ => g.value,
        }
    }

    /// The vtables' slot 2, the constant test: true for the seer huts and Keymaster's Tents,
    /// false for the rest (`rmg_object_choose` refuses those when its caller asks).
    // rule: RMG-OBJ-004
    pub const fn constant(g: &ObjectGenerator) -> bool {
        matches!(
            g.kind,
            GeneratorKind::Tent
                | GeneratorKind::SeerCreature
                | GeneratorKind::SeerExperience
                | GeneratorKind::SeerGold
        )
    }

    /// Generator `g`'s object of `prototype` (its vtable's slot 0, RMG-OBJ-005), its prototype's
    /// use count raised: a Pandora's Box its creature and count, experience, gold or every spell
    /// of its levels (the greatest first) and schools in id order, none with the flag 0x2000
    /// (`rmg_spell_pandora_create` 0x534520); a Keymaster's Tent its generator's value; a prison
    /// a hero drawn ([`ObjectGenerators::draw_hero`]; none when every hero is banned: no object,
    /// no count) and the serial (+0xF44) it takes, its experience; a scroll a spell drawn
    /// ([`ObjectGenerators::draw_spell`]); a seer hut its reward, its quest artifact's prototype
    /// drawn for dirt (class 65, subtype 0, [`draw_prototype`]), the artifact the object returned
    /// (RMG-OBJ-008: the original uses a null prototype unchecked, RMG-QUIRK-4: no object,
    /// [`ObjectFault::NoPrototype`]); every other a plain object.
    // rule: RMG-OBJ-005
    pub(crate) fn create<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        g: &ObjectGenerator,
        prototype: usize,
        objects: &mut Objects,
        banned: &mut [bool],
    ) -> Option<NewObject> {
        let [a, b, c] = g.extra;
        let reward = match g.kind {
            GeneratorKind::Creature | GeneratorKind::SeerCreature => Some(Reward::Creature {
                creature: a,
                count: b,
            }),
            GeneratorKind::Experience | GeneratorKind::SeerExperience => {
                Some(Reward::Experience(a))
            }
            GeneratorKind::Gold | GeneratorKind::SeerGold => Some(Reward::Gold(a)),
            GeneratorKind::Spells => Some(Reward::Spells(self.spells_of(a, b, c))),
            _ => None,
        };
        let content = match (g.kind, reward) {
            (GeneratorKind::Prison, _) => {
                let hero = self.draw_hero(stream, banned)?;
                Content::Prison {
                    hero,
                    serial: objects.take_serial(),
                    experience: a,
                }
            }
            (GeneratorKind::Scroll, _) => Content::Scroll {
                spell: self.draw_spell(stream, a, objects)?,
            },
            (GeneratorKind::Tent, _) => Content::Tent { value: g.value },
            (
                GeneratorKind::SeerCreature
                | GeneratorKind::SeerExperience
                | GeneratorKind::SeerGold,
                Some(reward),
            ) => {
                objects.created(prototype);
                let Some(artifact) = draw_prototype(stream, objects, 0, QUEST_ARTIFACTS, 0) else {
                    objects.fail(ObjectFault::NoPrototype);
                    return None;
                };
                objects.created(artifact);
                return Some(NewObject {
                    prototype: artifact,
                    content: Content::Seer {
                        hut: prototype,
                        reward,
                    },
                });
            }
            (_, Some(reward)) => Content::Pandora(reward),
            (kind, None) => Content::Plain(kind),
        };
        objects.created(prototype);
        Some(NewObject { prototype, content })
    }

    /// The spells of levels `high` down to `low`, each level's by id, whose schools meet
    /// `schools` and without the flag 0x2000.
    fn spells_of(&self, low: i32, high: i32, schools: i32) -> Vec<i32> {
        (low..=high)
            .rev()
            .flat_map(|level| {
                self.spells.iter().zip(0..).filter_map(move |(s, id)| {
                    (!s.by_name_only && s.level == level && s.schools & schools != 0).then_some(id)
                })
            })
            .collect()
    }

    /// `rmg_hero_draw` 0x54B100 (RMG-OBJ-006): the heroes below the format's count (128 RoE,
    /// 145 else) not banned (+0xF88; past `banned` banned); none: no draw. Else `rand() %` them
    /// (0x54B136) r, the hero the r-th not banned from the top, now banned. SoD's heroes 145 to
    /// 155 are never drawn.
    // rule: RMG-OBJ-006
    fn draw_hero<T: Trace>(&self, stream: &mut Stream<'_, T>, banned: &mut [bool]) -> Option<i32> {
        let open: Vec<usize> = (0..usize::try_from(self.prison_heroes).unwrap_or(0))
            .rev()
            .filter(|&h| banned.get(h).is_some_and(|&b| !b))
            .collect();
        if open.is_empty() {
            return None;
        }
        // `rand()` is at most 0x7FFF: the signed remainder is the unsigned one.
        let hero = open[stream.draw(SITE_PRISON_HERO) as usize % open.len()];
        banned[hero] = true;
        Some(hero as i32)
    }

    /// `rmg_scroll_generator_create` 0x534ED0 (RMG-OBJ-007): the spells of `level` with a school
    /// and without the flag 0x2000; `rand() %` them (0x534F06), the r-th by id. None of that
    /// level: the original divides by zero after its draw (RMG-QUIRK-3), no object
    /// ([`ObjectFault::NoSpell`]).
    // rule: RMG-OBJ-007
    fn draw_spell<T: Trace>(
        &self,
        stream: &mut Stream<'_, T>,
        level: i32,
        objects: &mut Objects,
    ) -> Option<i32> {
        let spells: Vec<i32> = self
            .spells
            .iter()
            .zip(0..)
            .filter(|(s, _)| !s.by_name_only && s.schools != 0 && s.level == level)
            .map(|(_, id)| id)
            .collect();
        let r = stream.draw(SITE_SCROLL_SPELL) as usize;
        match r.checked_rem(spells.len()) {
            Some(r) => Some(spells[r]),
            None => {
                objects.fail(ObjectFault::NoSpell);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
