//! The derivations' and the setup's test part (E09 T6b, T6c), built in code (a domain crate takes
//! no pack adapter as a dev-dependency): a core of three resources and three factions, a town part
//! with the Keep's full record (every role of increment 1, the Castle's and the Rampart's roles
//! side by side, map slots, four levels of creatures, a horde and its upgrade; increment 2's
//! requirements, costs and Shipyard, E09 T17b; increment 3's horde roles, Portal and week's
//! building, E09 T25a), the Marsh's small one (a silo that pays gold, one level of creatures, free
//! buildings without requirements, not a Restoration of Erathia record) and no record for the
//! Wild; the core's creatures by handle, with the Keep's and the Marsh's growths and AI values;
//! increment 5's guild (E09 T47a1): a core with spells of every level ([`guild_core`]) and the
//! Keep's Mage Guilds, Library and Aurora Borealis with its guild weights ([`guild_keep`]).

extern crate std;

use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_content::{
    ArtifactClass, ArtifactDef, ArtifactSlotDef, ArtifactTypeId, ContentKey, ContentPack,
    CreatureDef, CreatureInfoDef, CreatureTypeId, FactionDef, FactionId, HeroClassDef, HeroEffect,
    HeroParamsDef, HeroTypeDef, HeroTypeId, PackManifest, ProfileDef, ResourceDef, ResourceId,
    Ruleset, SecondarySkillDef, SkillId, SpellCategory, SpellDef, SpellId, SpellSchoolDef,
    StartingStackDef,
};
use h3_contracts::Moat;
use h3_heroes::{ArtifactInstance, HeroDetails, OfferLevels};

use crate::building::{BuildingId, BuildingSet};
use crate::record::Town;
use crate::ruleset::{
    Building, BuildingRoles, CreatureLine, DefenderBonus, Dwelling, GarrisonRow,
    GarrisonWeekParams, Horde, Puzzle, PuzzleParams, PuzzlePiece, Reveal, TownParams, TownRecord,
    TownRuleset, WeekParams,
};
use crate::setup::SlotSet;

/// The core's resources, in its order.
pub(crate) const WOOD: ResourceId = ResourceId::from_raw(0);
pub(crate) const ORE: ResourceId = ResourceId::from_raw(1);
pub(crate) const GOLD: ResourceId = ResourceId::from_raw(2);

/// The core's factions, in its order: the Keep and the Marsh have records, the Wild none.
pub(crate) const KEEP: FactionId = FactionId::from_raw(0);
pub(crate) const MARSH: FactionId = FactionId::from_raw(1);
pub(crate) const WILD: FactionId = FactionId::from_raw(2);

/// The Keep's buildings by index.
pub(crate) const VILLAGE_HALL: usize = 0;
pub(crate) const TOWN_HALL: usize = 1;
pub(crate) const CITY_HALL: usize = 2;
pub(crate) const CAPITOL: usize = 3;
pub(crate) const FORT: usize = 4;
pub(crate) const CITADEL: usize = 5;
pub(crate) const CASTLE: usize = 6;
/// The Tavern: `tavern`, morale +1.
pub(crate) const TAVERN: usize = 7;
/// The Brotherhood of the Sword: `tavern`, morale +2, superseding the Tavern.
pub(crate) const BROTHERHOOD: usize = 8;
pub(crate) const SILO: usize = 9;
/// The Grail: `grail`, the defender's attack and defense +10 and mana +150, reveals all; every
/// week level 1's (`week_of`, E09 T25a).
pub(crate) const GRAIL: usize = 10;
/// The Lookout Tower: reveals 20.
pub(crate) const LOOKOUT: usize = 11;
/// The Fountain of Fortune: luck +2, superseding the Mystic Pond.
pub(crate) const FOUNTAIN: usize = 12;
/// The Mystic Pond: luck +1 (no original's pond has one: the fixture's, so that a superseded
/// luck building is read over the ever-built set).
pub(crate) const MYSTIC_POND: usize = 13;
pub(crate) const ESCAPE_TUNNEL: usize = 14;
/// The Blood Obelisk: the defender's attack +2.
pub(crate) const OBELISK: usize = 15;
/// The Glyphs of Fear: the defender's defense +2.
pub(crate) const GLYPHS: usize = 16;
pub(crate) const DWELLING_1: usize = 17;
/// The upgraded level-1 dwelling, superseding the dwelling.
pub(crate) const UPG_DWELLING_1: usize = 18;
pub(crate) const DWELLING_2: usize = 19;
/// The level-1 horde, superseding the level-1 dwelling: `horde = [1, 0]`.
pub(crate) const HORDE_1: usize = 20;
/// The upgraded level-1 horde (no slot): forbidden with the horde, built once the horde and the
/// upgraded dwelling are, superseding both (and the dwelling): `horde = [1, 1]`.
pub(crate) const UPG_HORDE_1: usize = 21;
/// The fixture's own shrine (no slot; no original's building is one): forbidden with the upgraded
/// horde and built once it is, so that both closures take two steps; automatic with the upgraded
/// horde without superseding it, so the hall never offers it in the upgraded horde's place. The
/// Portal of Summoning (E09 T25a).
pub(crate) const SHRINE: usize = 22;
/// The Shipyard: `shipyard`, requiring nothing (as the original's, E09 survey
/// `E09-construction.md` §6).
pub(crate) const SHIPYARD: usize = 23;
/// The level-1 dwelling of step 2 in [`part_three_steps`]'s Keep alone (E09 T91d2), after the
/// Shipyard: superseding the dwelling and the upgraded one, `dwelling = [1, 2]`.
pub(crate) const UPG2_DWELLING_1: usize = 24;
/// Line 8's dwelling in [`part_eight_lines`]'s Keep alone (E09 T91d2b), after the Shipyard:
/// `dwelling = [8, 0]`.
pub(crate) const DWELLING_8: usize = 24;
/// Line 8's upgraded dwelling in [`part_eight_lines`]'s Keep alone, superseding
/// [`DWELLING_8`]: `dwelling = [8, 1]`.
pub(crate) const UPG_DWELLING_8: usize = 25;
/// Line 3's dwelling in [`part_two_lines`]'s Keep alone (E09 T91d2b), after the Shipyard: the
/// second line of level 2, `dwelling = [3, 0]`.
pub(crate) const DWELLING_3: usize = 24;
/// Line 3's upgraded dwelling in [`part_two_lines`]'s Keep alone, superseding [`DWELLING_3`]:
/// `dwelling = [3, 1]`.
pub(crate) const UPG_DWELLING_3: usize = 25;

/// The Keep's buildings' map slots by index (the Mystic Pond, the upgraded horde and the shrine
/// have none): not their indices, so that a slot and a building's index are told apart.
const KEEP_SLOTS: [(usize, u8); 21] = [
    (SHIPYARD, 6),
    (VILLAGE_HALL, 10),
    (TOWN_HALL, 11),
    (CITY_HALL, 12),
    (CAPITOL, 13),
    (FORT, 7),
    (CITADEL, 8),
    (CASTLE, 9),
    (TAVERN, 5),
    (BROTHERHOOD, 22),
    (SILO, 15),
    (GRAIL, 26),
    (LOOKOUT, 21),
    (FOUNTAIN, 20),
    (ESCAPE_TUNNEL, 17),
    (OBELISK, 23),
    (GLYPHS, 24),
    (DWELLING_1, 30),
    (UPG_DWELLING_1, 37),
    (DWELLING_2, 31),
    (HORDE_1, 18),
];

/// The Keep's requirements (E09 design §24), each the closure as the compiler gives it: the halls'
/// chain to the Capitol through the Tavern and the Castle, the forts', the dwellings' from the
/// Fort, the hordes' from their dwellings, the upgraded horde's from the upgraded dwelling alone
/// (the original's, survey `E09-construction.md` §6); the Village Hall, the Grail, the Tavern, the
/// Mystic Pond, the Fort and the Shipyard require nothing.
const KEEP_REQUIRES: [(usize, &[usize]); 18] = [
    (TOWN_HALL, &[TAVERN]),
    (CITY_HALL, &[TOWN_HALL, TAVERN]),
    (
        CAPITOL,
        &[CITY_HALL, TOWN_HALL, TAVERN, CASTLE, CITADEL, FORT],
    ),
    (CITADEL, &[FORT]),
    (CASTLE, &[CITADEL, FORT]),
    (BROTHERHOOD, &[TAVERN]),
    (SILO, &[TAVERN]),
    (LOOKOUT, &[FORT]),
    (FOUNTAIN, &[MYSTIC_POND]),
    (ESCAPE_TUNNEL, &[FORT]),
    (OBELISK, &[FORT]),
    (GLYPHS, &[FORT]),
    (DWELLING_1, &[FORT]),
    (UPG_DWELLING_1, &[DWELLING_1, FORT]),
    (DWELLING_2, &[DWELLING_1, FORT]),
    (HORDE_1, &[DWELLING_1, FORT]),
    (UPG_HORDE_1, &[UPG_DWELLING_1, DWELLING_1, FORT]),
    (SHRINE, &[UPG_HORDE_1, UPG_DWELLING_1, DWELLING_1, FORT]),
];

/// The Keep's costs in the core's resource order (wood, ore, gold): every building but the Village
/// Hall and the Grail, which are free.
const KEEP_COSTS: [(usize, &[(ResourceId, u32)]); 22] = [
    (TOWN_HALL, &[(GOLD, 2500)]),
    (CITY_HALL, &[(WOOD, 5), (GOLD, 5000)]),
    (CAPITOL, &[(GOLD, 10_000)]),
    (FORT, &[(WOOD, 20), (ORE, 20), (GOLD, 5000)]),
    (CITADEL, &[(ORE, 5), (GOLD, 2500)]),
    (CASTLE, &[(WOOD, 10), (ORE, 10), (GOLD, 5000)]),
    (TAVERN, &[(WOOD, 5), (GOLD, 500)]),
    (BROTHERHOOD, &[(GOLD, 500)]),
    (SILO, &[(ORE, 5), (GOLD, 5000)]),
    (LOOKOUT, &[(WOOD, 5), (GOLD, 1000)]),
    (FOUNTAIN, &[(GOLD, 1500)]),
    (MYSTIC_POND, &[(GOLD, 2000)]),
    (ESCAPE_TUNNEL, &[(GOLD, 2000)]),
    (OBELISK, &[(GOLD, 1000)]),
    (GLYPHS, &[(GOLD, 1000)]),
    (DWELLING_1, &[(ORE, 10), (GOLD, 500)]),
    (UPG_DWELLING_1, &[(ORE, 5), (GOLD, 1000)]),
    (DWELLING_2, &[(WOOD, 5), (ORE, 5), (GOLD, 1000)]),
    (HORDE_1, &[(GOLD, 1000)]),
    (UPG_HORDE_1, &[(GOLD, 1000)]),
    (SHRINE, &[(GOLD, 100)]),
    (SHIPYARD, &[(WOOD, 20), (GOLD, 2000)]),
];

/// A map slot no building of the Keep's has.
pub(crate) const NO_BUILDING_SLOT: u8 = 40;

/// The creature of handle `raw`: the Keep's level `n` is `10 n`, its upgrade `10 n + 1` (none at
/// level 3); the Marsh's one level 50, without an upgrade.
pub(crate) const fn creature(raw: u16) -> CreatureTypeId {
    CreatureTypeId::from_raw(raw)
}

/// The core's creatures' handles: `0` to `CREATURES - 1`.
const CREATURES: u16 = 52;

/// The core's weekly growth and horde growth of the creature of handle `raw` (E09 T25a): the
/// Keep's level 1 14 (its horde 8, for the base and the upgrade; 16 for [`part_three_steps`]'s
/// step 2, handle 12, E09 T91d2), level 2 9, level 3 7, level 4 4 (each upgrade as its base), the
/// Marsh's 6; [`part_two_lines`]'s second level-2 line (22, 23) 5, [`part_eight_lines`]' lines 5
/// to 8 (42 to 49, each upgrade as its base) 3, 2, 2 and 6 (E09 T91d2b); every other creature 0.
pub(crate) const fn growths(raw: u16) -> (u16, u16) {
    match raw {
        10 | 11 => (14, 8),
        12 => (16, 8),
        20 | 21 => (9, 0),
        22 | 23 => (5, 0),
        30 => (7, 0),
        40 | 41 => (4, 0),
        42 | 43 => (3, 0),
        44..=47 => (2, 0),
        48 | 49 => (6, 0),
        50 => (6, 0),
        _ => (0, 0),
    }
}

/// The core's AI value of the creature of handle `raw` (E09 T25b2, the garrison week's room): ten
/// times its handle (the Keep's level-1 creature 100, its upgrade 110, level 2 200).
pub(crate) const fn ai_value(raw: u16) -> u32 {
    raw as u32 * 10
}

/// The set of the Keep's buildings at `indices`.
pub(crate) fn set(indices: &[usize]) -> BuildingSet {
    indices.iter().fold(BuildingSet::EMPTY, |set, &i| {
        set.with(BuildingId::from_index(i).unwrap())
    })
}

/// The slots of the Keep's buildings at `indices` (each has one).
pub(crate) fn slots(indices: &[usize]) -> SlotSet {
    indices.iter().fold(SlotSet::EMPTY, |set, &i| {
        set.with(KEEP_SLOTS.iter().find(|&&(b, _)| b == i).unwrap().1)
    })
}

/// A town of `faction` with the buildings at `built` ever built, none forbidden.
pub(crate) fn town_of(faction: FactionId, built: &[usize]) -> Town {
    Town::new(faction, set(built), BuildingSet::EMPTY)
}

/// A Keep town with the buildings at `built` ever built, none forbidden.
pub(crate) fn town(built: &[usize]) -> Town {
    town_of(KEEP, built)
}

fn key(text: &str) -> ContentKey {
    ContentKey::parse(text).unwrap()
}

/// The core: the resources `t:wood`, `t:ore`, `t:gold`, the factions `t:keep`, `t:marsh`,
/// `t:wild` and the creatures `t:c0` to `t:c51` (handles 0 to 51), with [`growths`] and
/// [`ai_value`]; its profile enables no quirk flag.
pub(crate) fn core() -> Ruleset {
    core_with(&[])
}

/// [`core`] with its profile enabling the quirk flags named in `quirks` (E09 T25b1).
pub(crate) fn core_with(quirks: &[&str]) -> Ruleset {
    core_edited(quirks, |_| {})
}

/// The guild's spells (E09 T47a1), by handle in [`guild_core`]: level 1 `L1_A`, `L1_ZERO`, `L1_B`,
/// `ABILITY` (a creature ability of level 1) and `L1_C`; level 2 `L2_A`, `L2_B`; level 3 `L3`;
/// level 4 `L4_ZERO`; level 5 `BOLT` (granted by name only), `L5_A`, `L5_B`. Their weights in
/// [`guild_keep`]'s record: 10, 0, 30, 50, 60; 40, 60; 100; 0; 100, 50, 50.
pub(crate) const L1_A: SpellId = SpellId::from_raw(0);
pub(crate) const L1_ZERO: SpellId = SpellId::from_raw(1);
pub(crate) const L1_B: SpellId = SpellId::from_raw(2);
pub(crate) const ABILITY: SpellId = SpellId::from_raw(3);
pub(crate) const L1_C: SpellId = SpellId::from_raw(4);
pub(crate) const L2_A: SpellId = SpellId::from_raw(5);
pub(crate) const L2_B: SpellId = SpellId::from_raw(6);
pub(crate) const L3: SpellId = SpellId::from_raw(7);
pub(crate) const L4_ZERO: SpellId = SpellId::from_raw(8);
pub(crate) const BOLT: SpellId = SpellId::from_raw(9);
pub(crate) const L5_A: SpellId = SpellId::from_raw(10);
pub(crate) const L5_B: SpellId = SpellId::from_raw(11);

/// The guild's spells' weights in [`guild_keep`]'s record, by handle (the ability's and the
/// bolt's given here, where the compiler would refuse or the packs give none, so that the draw's
/// exclusion of both is seen).
const GUILD_WEIGHTS: [u16; 12] = [10, 0, 30, 50, 60, 40, 60, 100, 0, 100, 50, 50];

/// The Keep's guild buildings, after its record's 24 (E09 T47a1): the Mage Guilds of levels 1 to
/// 5 (role `guild`, each superseding the lower ones), the Library (`library`) and the Aurora
/// Borealis (`aurora`).
pub(crate) const MAGE_GUILD_1: usize = 24;
pub(crate) const MAGE_GUILD_2: usize = 25;
pub(crate) const MAGE_GUILD_3: usize = 26;
pub(crate) const MAGE_GUILD_4: usize = 27;
pub(crate) const MAGE_GUILD_5: usize = 28;
pub(crate) const LIBRARY: usize = 29;
pub(crate) const AURORA: usize = 30;
/// The Keep's Mana Vortex (role `mana_vortex`), after [`AURORA`] in [`vortex_keep`]'s record (E09
/// T49a1).
pub(crate) const VORTEX: usize = 31;

/// [`core_with`] with a school `t:fire` and the guild's spells (E09 T47a1; `L1_A` and the others
/// above): each of `cost` 5, power 10, the school's but the ability.
pub(crate) fn guild_core(quirks: &[&str]) -> Ruleset {
    core_edited(quirks, |pack| {
        pack.spell_schools = vec![SpellSchoolDef {
            key: key("t:fire"),
            name: "Fire".into(),
            protection_rank: 0,
        }];
        let spell = |k: &str, category, level, by_name| SpellDef {
            key: key(k),
            name: "Spell".into(),
            category,
            level,
            schools: if category == SpellCategory::Ability {
                vec![]
            } else {
                vec![key("t:fire")]
            },
            cost: [5; 4],
            power: 10,
            effect: [10; 4],
            granted_by_name_only: by_name,
        };
        let (combat, adventure) = (SpellCategory::Combat, SpellCategory::Adventure);
        pack.spells = vec![
            spell("t:l1_a", combat, 1, false),
            spell("t:l1_zero", combat, 1, false),
            spell("t:l1_b", adventure, 1, false),
            spell("t:ability", SpellCategory::Ability, 1, false),
            spell("t:l1_c", combat, 1, false),
            spell("t:l2_a", combat, 2, false),
            spell("t:l2_b", adventure, 2, false),
            spell("t:l3", combat, 3, false),
            spell("t:l4_zero", combat, 4, false),
            spell("t:bolt", combat, 5, true),
            spell("t:l5_a", combat, 5, false),
            spell("t:l5_b", adventure, 5, false),
        ];
        guild_heroes(pack);
    })
}

/// The war machines of [`smith_core`] (E09 T59a, TWN-SMT-001): the Ballista's and the cart's
/// artifacts, each in a position of its own, and a ring that is none.
pub(crate) const BALLISTA: ArtifactTypeId = ArtifactTypeId::from_raw(0);
pub(crate) const CART: ArtifactTypeId = ArtifactTypeId::from_raw(1);
pub(crate) const RING: ArtifactTypeId = ArtifactTypeId::from_raw(2);

/// [`core`] with two war machines (E09 T59a, TWN-SMT-001): the creatures `t:ballista` (2 wood and
/// 2 500 gold) and `t:cart` (1 000 gold), handles 52 and 53, their artifacts [`BALLISTA`] and
/// [`CART`] in positions of their own, and [`RING`], no war machine.
pub(crate) fn smith_core() -> Ruleset {
    core_edited(&[], |pack| {
        let machine = |k: &str, cost: Vec<(ContentKey, u32)>| CreatureDef {
            key: key(k),
            speed: 0,
            info: CreatureInfoDef {
                flags: vec!["war_machine".into()],
                cost,
                ..CreatureInfoDef::default()
            },
        };
        pack.creatures.extend([
            machine(
                "t:ballista",
                vec![(key("t:wood"), 2), (key("t:gold"), 2500)],
            ),
            machine("t:cart", vec![(key("t:gold"), 1000)]),
        ]);
        let artifact = |k: &str, war_machine: Option<&str>| ArtifactDef {
            key: key(k),
            name: "Artifact".into(),
            class: ArtifactClass::Treasure,
            cost: vec![],
            slot: Some(key(k)),
            war_machine: war_machine.map(key),
            needs_skill: None,
            effects: vec![],
            parts: vec![],
            grail: false,
        };
        pack.artifact_slots = ["t:ballista", "t:cart", "t:ring"]
            .map(|k| ArtifactSlotDef {
                key: key(k),
                name: "Slot".into(),
                count: 1,
                backpack: false,
            })
            .into();
        pack.artifacts = vec![
            artifact("t:ballista", Some("t:ballista")),
            artifact("t:cart", Some("t:cart")),
            artifact("t:ring", None),
        ];
    })
}

/// [`core`] with the costs the town's upgrade reads (E09 T70, TWN-UPG-001): the Keep's level 1
/// `t:c10` 60 gold and its upgrade `t:c11` 75; level 2 `t:c20` 1 ore and 3 000 gold, its upgrade
/// `t:c21` 3 ore and 5 000 gold (the original's Angels and Archangels in ore for gems); level 4
/// `t:c40` 100 gold, its upgrade `t:c41` 1 wood and 50 gold.
pub(crate) fn upgrade_core() -> Ruleset {
    core_edited(&[], upgrade_costs)
}

/// [`upgrade_core`]'s costs.
fn upgrade_costs(pack: &mut ContentPack) {
    let costs: [(usize, &[(&str, u32)]); 6] = [
        (10, &[("t:gold", 60)]),
        (11, &[("t:gold", 75)]),
        (20, &[("t:ore", 1), ("t:gold", 3000)]),
        (21, &[("t:ore", 3), ("t:gold", 5000)]),
        (40, &[("t:gold", 100)]),
        (41, &[("t:wood", 1), ("t:gold", 50)]),
    ];
    for (at, cost) in costs {
        pack.creatures[at].info.cost = cost.iter().map(|&(k, n)| (key(k), n)).collect();
    }
}

/// [`upgrade_core`] with [`guild_core`]'s hero type [`SAGE`] an upgrade specialist (E09 T92d,
/// HER-ADV-010): `t:c10` and its direct upgrade `t:c11` into `to` (a creature's key).
pub(crate) fn specialist_core(to: &str) -> Ruleset {
    core_edited(&[], |pack| {
        upgrade_costs(pack);
        pack.creatures[10].info.upgrades = vec![key("t:c11")];
        guild_heroes(pack);
        pack.heroes[0].specialty = vec![HeroEffect::CreatureUpgrade {
            from: vec![key("t:c10")],
            to: key(to),
        }];
    })
}

/// What a hero needs to learn in a guild (E09 T48a, TWN-GLD-004): the hero parameters (spell level
/// 2 learnable without Wisdom), Wisdom `t:wisdom` raising it by its level, a class and one hero
/// type ([`SAGE`]), and a spell book ([`BOOK`], the `spell_book` effect) on a slot of its own.
fn guild_heroes(pack: &mut ContentPack) {
    pack.skills = vec![SecondarySkillDef {
        key: key("t:wisdom"),
        name: "Wisdom".into(),
        levels: [1, 2, 3].map(|levels| vec![HeroEffect::LearnLevel { levels }]),
    }];
    pack.hero_classes = vec![HeroClassDef {
        key: key("t:mage"),
        name: "Mage".into(),
        faction: key("t:keep"),
        primary: [0, 0, 2, 2],
        primary_gain: [[25, 25, 25, 25], [25, 25, 25, 25]],
        skill_weights: vec![],
        offer_intervals: [6, 4],
    }];
    pack.heroes = vec![HeroTypeDef {
        key: key("t:sage"),
        name: "Sage".into(),
        class: key("t:mage"),
        skills: vec![],
        spell_book: false,
        spells: vec![],
        army: vec![StartingStackDef {
            creature: key("t:c0"),
            count: [1, 2],
        }],
        war_machines: vec![],
        specialty: vec![],
    }];
    pack.artifact_slots = vec![ArtifactSlotDef {
        key: key("t:book"),
        name: "Book".into(),
        count: 1,
        backpack: false,
    }];
    pack.artifacts = vec![ArtifactDef {
        key: key("t:book"),
        name: "Spell Book".into(),
        class: ArtifactClass::Treasure,
        cost: vec![],
        slot: Some(key("t:book")),
        war_machine: None,
        needs_skill: None,
        effects: vec![HeroEffect::SpellBook],
        parts: vec![],
        grail: false,
    }];
    pack.hero_params = Some(HeroParamsDef {
        primary_min: [0, 0, 1, 1],
        primary_max: 99,
        backpack: 64,
        learn_level: 2,
        experience: vec![
            0, 1000, 2000, 3200, 4600, 6200, 8000, 10000, 12200, 14700, 17500, 20600,
        ],
        max_level: 74,
        wisdom: key("t:wisdom"),
        schools: vec![],
        mana_ceiling: 999,
        base_mana_regain: 1,
        regain_specialist_bonus: 1,
    });
}

/// [`guild_core`]'s hero type, Wisdom and spell book (E09 T48a).
pub(crate) const SAGE: HeroTypeId = HeroTypeId::from_raw(0);
pub(crate) const WISDOM: SkillId = SkillId::from_raw(0);
pub(crate) const BOOK: ArtifactTypeId = ArtifactTypeId::from_raw(0);

/// A hero of [`SAGE`] in [`guild_core`] (E09 T48a): with the spell book worn when `book`, Wisdom at
/// `wisdom` (0: none) and the spells `known` learned.
pub(crate) fn sage(core: &Ruleset, book: bool, wisdom: u8, known: &[SpellId]) -> HeroDetails {
    let worn: &[ArtifactInstance] = if book {
        &[ArtifactInstance::from(BOOK)]
    } else {
        &[]
    };
    HeroDetails {
        hero_type: SAGE,
        level: 1,
        experience: 0,
        offered: OfferLevels::default(),
        primary: [0, 0, 2, 2],
        skills: if wisdom > 0 {
            vec![(WISDOM, wisdom)]
        } else {
            vec![]
        },
        worn: h3_heroes::wearing(core, worn),
        backpack: vec![],
        spells: known.to_vec(),
        mana: 0,
    }
}

/// The Keep's record with its guild (E09 T47a1): the buildings from [`MAGE_GUILD_1`] to
/// [`AURORA`] and the guild's weights of [`guild_core`]'s spells.
pub(crate) fn guild_keep(keep: &mut TownRecord) {
    let guild = |level: u8| roles(|r| r.guild = Some(level));
    keep.buildings.extend([
        building("mage_guild_1", &[], guild(1)),
        building("mage_guild_2", &[MAGE_GUILD_1], guild(2)),
        building("mage_guild_3", &[MAGE_GUILD_1, MAGE_GUILD_2], guild(3)),
        building(
            "mage_guild_4",
            &[MAGE_GUILD_1, MAGE_GUILD_2, MAGE_GUILD_3],
            guild(4),
        ),
        building(
            "mage_guild_5",
            &[MAGE_GUILD_1, MAGE_GUILD_2, MAGE_GUILD_3, MAGE_GUILD_4],
            guild(5),
        ),
        building("library", &[], roles(|r| r.library = true)),
        building("aurora", &[], roles(|r| r.aurora = true)),
    ]);
    keep.guild = GUILD_WEIGHTS.to_vec();
}

/// [`guild_keep`]'s record with the Mana Vortex at [`VORTEX`] (E09 T49a1).
pub(crate) fn vortex_keep(keep: &mut TownRecord) {
    guild_keep(keep);
    keep.buildings.push(building(
        "mana_vortex",
        &[],
        roles(|r| r.mana_vortex = true),
    ));
}

/// The fixture's core pack changed by `edit`, its profile enabling `quirks`.
fn core_edited(quirks: &[&str], edit: impl FnOnce(&mut ContentPack)) -> Ruleset {
    let resource = |k: &str| ResourceDef {
        key: key(k),
        name: "Resource".into(),
    };
    let faction = |k: &str| FactionDef {
        key: key(k),
        name: "Faction".into(),
        native_terrain: None,
    };
    let creature = |raw: u16| {
        let (growth, horde_growth) = growths(raw);
        CreatureDef {
            key: key(&std::format!("t:c{raw}")),
            speed: 1,
            info: CreatureInfoDef {
                growth,
                horde_growth,
                ai_value: ai_value(raw),
                ..CreatureInfoDef::default()
            },
        }
    };
    let mut pack = ContentPack {
        resources: vec![resource("t:wood"), resource("t:ore"), resource("t:gold")],
        factions: vec![faction("t:keep"), faction("t:marsh"), faction("t:wild")],
        creatures: (0..CREATURES).map(creature).collect(),
        profiles: vec![ProfileDef {
            key: key("t:faithful"),
            quirks: quirks.iter().map(|q| ((*q).into(), true)).collect(),
        }],
        ..ContentPack::new(PackManifest {
            id: "t".into(),
            version: "1".into(),
            depends: vec![],
        })
    };
    edit(&mut pack);
    Ruleset::compile(&[pack], "t:faithful").unwrap()
}

pub(crate) fn building(key: &str, supersedes: &[usize], roles: BuildingRoles) -> Building {
    Building {
        key: key.into(),
        name: key.into(),
        slot: None,
        original_id: None,
        supersedes: set(supersedes),
        forbidden_with: None,
        auto_with: BuildingSet::EMPTY,
        requires: BuildingSet::EMPTY,
        cost: Vec::new(),
        roles,
        war_machine: None,
    }
}

pub(crate) fn roles(change: impl FnOnce(&mut BuildingRoles)) -> BuildingRoles {
    let mut roles = BuildingRoles::default();
    change(&mut roles);
    roles
}

/// The Keep's record: the buildings above at their slots, a damaging moat, the natural obstacles,
/// a silo of 1 wood and 1 ore, four levels of creatures, its demoted Capitol the City Hall.
fn keep() -> TownRecord {
    let mut buildings: Vec<Building> = vec![
        building("village_hall", &[], roles(|r| r.hall = Some(1))),
        building("town_hall", &[0], roles(|r| r.hall = Some(2))),
        building("city_hall", &[0, 1], roles(|r| r.hall = Some(3))),
        building("capitol", &[0, 1, 2], roles(|r| r.hall = Some(4))),
        building("fort", &[], roles(|r| r.fort = Some(1))),
        building("citadel", &[4], roles(|r| r.fort = Some(2))),
        building("castle", &[4, 5], roles(|r| r.fort = Some(3))),
        building(
            "tavern",
            &[],
            roles(|r| {
                r.tavern = true;
                r.morale = 1;
            }),
        ),
        building(
            "brotherhood",
            &[TAVERN],
            roles(|r| {
                r.tavern = true;
                r.morale = 2;
            }),
        ),
        building("resource_silo", &[], roles(|r| r.silo = true)),
        building(
            "grail",
            &[],
            roles(|r| {
                r.grail = true;
                r.defender = DefenderBonus {
                    attack: 10,
                    defense: 10,
                    power: 0,
                    mana: 150,
                };
                r.reveal = Some(Reveal::All);
                r.week_of = Some(1);
            }),
        ),
        building(
            "lookout",
            &[],
            roles(|r| r.reveal = Some(Reveal::Radius(20))),
        ),
        building("fountain", &[MYSTIC_POND], roles(|r| r.luck = 2)),
        building("mystic_pond", &[], roles(|r| r.luck = 1)),
        building("escape_tunnel", &[], roles(|r| r.escape_tunnel = true)),
        building("obelisk", &[], roles(|r| r.defender.attack = 2)),
        building("glyphs", &[], roles(|r| r.defender.defense = 2)),
        building(
            "dwelling_1",
            &[],
            roles(|r| {
                r.dwelling = Some(Dwelling { line: 1, step: 0 });
            }),
        ),
        building(
            "upg_dwelling_1",
            &[DWELLING_1],
            roles(|r| {
                r.dwelling = Some(Dwelling { line: 1, step: 1 });
            }),
        ),
        building(
            "dwelling_2",
            &[],
            roles(|r| {
                r.dwelling = Some(Dwelling { line: 2, step: 0 });
            }),
        ),
        building(
            "horde_1",
            &[DWELLING_1],
            roles(|r| r.horde = Some(horde(false))),
        ),
        Building {
            forbidden_with: BuildingId::from_index(HORDE_1),
            auto_with: set(&[HORDE_1, UPG_DWELLING_1]),
            ..building(
                "upg_horde_1",
                &[HORDE_1, UPG_DWELLING_1, DWELLING_1],
                roles(|r| r.horde = Some(horde(true))),
            )
        },
        Building {
            forbidden_with: BuildingId::from_index(UPG_HORDE_1),
            auto_with: set(&[UPG_HORDE_1]),
            ..building("shrine", &[], roles(|r| r.portal = true))
        },
        building("shipyard", &[], roles(|r| r.shipyard = true)),
    ];
    for (index, slot) in KEEP_SLOTS {
        buildings[index].slot = Some(slot);
    }
    for (index, requires) in KEEP_REQUIRES {
        buildings[index].requires = set(requires);
    }
    for (index, cost) in KEEP_COSTS {
        buildings[index].cost = cost.to_vec();
    }
    let level = |base: u16, upgrade: Option<u16>| CreatureLine {
        level: u8::try_from(base / 10).unwrap(),
        steps: core::iter::once(base)
            .chain(upgrade)
            .map(creature)
            .collect(),
    };
    TownRecord {
        faction: KEEP,
        moat: Moat::Damaging,
        siege_obstacles: true,
        silo: vec![(WOOD, 1), (ORE, 1)],
        creatures: vec![
            level(10, Some(11)),
            level(20, Some(21)),
            level(30, None),
            level(40, Some(41)),
        ],
        buildings,
        capitol_demoted_to: BuildingId::from_index(CITY_HALL).unwrap(),
        roe: true,
        tavern: Vec::new(),
        guild: Vec::new(),
        puzzle: puzzle(),
        names: Vec::new(),
    }
}

/// The level-1 horde, upgraded or not.
fn horde(upgraded: bool) -> Horde {
    Horde {
        line: 1,
        step: u8::from(upgraded),
    }
}

/// The Marsh's record: its Village Hall (0), a silo (1) that pays 250 gold and a Citadel (2), no
/// slot, a harmless moat, no natural obstacles, one level of creatures.
fn marsh() -> TownRecord {
    TownRecord {
        faction: MARSH,
        moat: Moat::Harmless,
        siege_obstacles: false,
        silo: vec![(GOLD, 250)],
        creatures: vec![CreatureLine {
            level: 1,
            steps: vec![creature(50)],
        }],
        buildings: vec![
            building("village_hall", &[], roles(|r| r.hall = Some(1))),
            building("resource_silo", &[], roles(|r| r.silo = true)),
            building("citadel", &[], roles(|r| r.fort = Some(2))),
        ],
        capitol_demoted_to: BuildingId::from_index(0).unwrap(),
        roe: false,
        tavern: Vec::new(),
        guild: Vec::new(),
        puzzle: puzzle(),
        names: Vec::new(),
    }
}

/// The parameters: the original's halls and Grail in gold, a reveal radius of 5.
fn params() -> TownParams {
    TownParams {
        gold: GOLD,
        hall_gold: [500, 1000, 2000, 4000],
        grail_gold: 5000,
        reveal_radius: 5,
        level_2_dwelling_chance: 30,
        neutral_garrison: [GarrisonRow {
            chance: 33,
            count: [1, 3],
        }; 4],
        capitol_demoted_to: "city_hall".into(),
        visions_factor: 3,
        visions_min_radius: 3,
        visions_creatures: Vec::new(),
        week: WeekParams {
            creature_chance: [1, 4],
            creature_bonus: 5,
        },
        garrison_week: GarrisonWeekParams {
            odds: [40, 80],
            out_of: 101,
            weights: vec![2, 3, 4, 5, 4, 3],
            weeks: 8,
            upgrade: 5,
        },
        most_heroes: 8,
        hire_price: vec![(GOLD, 2500)],
        guild_resources: [vec![GOLD], vec![WOOD, ORE], vec![]],
        guild_slots: [5, 4, 3, 2, 1],
        spell_book_price: vec![(GOLD, 500)],
        vortex_factor: 2,
        merchants_stock: vec![ArtifactClass::Treasure, ArtifactClass::Major],
        boat_price: vec![(WOOD, 10), (GOLD, 1000)],
        boat_type: 1,
        university_skills: vec![SkillId::from_raw(0)],
        university_price: vec![(GOLD, 2000)],
        transformer_into: creature(50),
        transformer_dragons_into: creature(50),
        transformer_dragons: Vec::new(),
        pond_resources: vec![WOOD, ORE],
        pond_amount: [1, 4],
        puzzle: PuzzleParams {
            pieces: 1,
            tile: 32,
            view: [32, 32],
            grail: [0, 0],
        },
        castle_gate_computer_points: 100,
    }
}

/// A puzzle of the parameters' one piece, the whole view (E09 T77a).
fn puzzle() -> Puzzle {
    Puzzle {
        order: vec![0],
        pieces: vec![PuzzlePiece {
            x: 0,
            y: 0,
            width: 32,
            height: 32,
        }],
        covers: vec![vec![1]],
    }
}

/// The fixture part's creature index of `line` (from 1) and `step` (E09 T91d1: four lines of
/// two steps, `line − 1 + 4 × step`).
pub(crate) fn index(line: u8, step: u8) -> usize {
    part().index_of(line, step).unwrap()
}

/// The part: the Keep's and the Marsh's records, the parameters.
pub(crate) fn part() -> TownRuleset {
    part_with(|_| {})
}

/// The part with the Keep's line 1 of three steps (E09 T91d2, design §169): its upgrade's
/// upgrade, handle 12, and that step's dwelling [`UPG2_DWELLING_1`] (requiring the upgraded
/// dwelling); the part's indexes `line − 1 + 4 × step`, twelve.
pub(crate) fn part_three_steps() -> TownRuleset {
    part_three_steps_with(|_| {})
}

/// [`part_three_steps`] with the Keep's record changed by `change` after.
pub(crate) fn part_three_steps_with(change: impl FnOnce(&mut TownRecord)) -> TownRuleset {
    part_with_keep(|keep| {
        keep.creatures[0].steps.push(creature(12));
        keep.buildings.push(Building {
            requires: set(&[UPG_DWELLING_1, DWELLING_1, FORT]),
            ..building(
                "upg2_dwelling_1",
                &[UPG_DWELLING_1, DWELLING_1],
                roles(|r| r.dwelling = Some(Dwelling { line: 1, step: 2 })),
            )
        });
        change(keep);
    })
}

/// A creature line of level `level` of the creature of handle `base` and its upgrade, handle
/// `base + 1` (E09 T91d2b).
fn line_of(level: u8, base: u16) -> CreatureLine {
    CreatureLine {
        level,
        steps: vec![creature(base), creature(base + 1)],
    }
}

/// The Keep's dwelling of `line` and `step` (no slot, no requirement), superseding `supersedes`
/// (E09 T91d2b).
fn line_dwelling(key: &str, supersedes: &[usize], (line, step): (u8, u8)) -> Building {
    building(
        key,
        supersedes,
        roles(|r| r.dwelling = Some(Dwelling { line, step })),
    )
}

/// The part with the Keep's eight lines (E09 T91d2b, design §169): lines 5 to 8 of levels 5 to 8
/// after its four, each a base and its upgrade (handles 42 to 49), and line 8's dwelling
/// [`DWELLING_8`] and upgraded dwelling [`UPG_DWELLING_8`]; the part's indexes `line − 1 + 8 ×
/// step`, sixteen.
pub(crate) fn part_eight_lines() -> TownRuleset {
    part_eight_lines_with(|_| {})
}

/// [`part_eight_lines`] with the Keep's record changed by `change` after.
pub(crate) fn part_eight_lines_with(change: impl FnOnce(&mut TownRecord)) -> TownRuleset {
    part_with_keep(|keep| {
        let more = [(5, 42), (6, 44), (7, 46), (8, 48)];
        (keep.creatures).extend(more.map(|(level, base)| line_of(level, base)));
        keep.buildings.extend([
            line_dwelling("dwelling_8", &[], (8, 0)),
            line_dwelling("upg_dwelling_8", &[DWELLING_8], (8, 1)),
        ]);
        change(keep);
    })
}

/// The part with two lines of level 2 in the Keep (E09 T91d2b, design §169): a line of handles 22
/// and 23 inserted as line 3, the Keep's lines 3 and 4 (levels 3 and 4) then lines 4 and 5, and
/// line 3's dwelling [`DWELLING_3`] and upgraded dwelling [`UPG_DWELLING_3`]; the part's indexes
/// `line − 1 + 5 × step`, ten. Level 2's first line is line 2, level 3's line 4, level 4's line 5.
pub(crate) fn part_two_lines() -> TownRuleset {
    part_two_lines_with(|_| {})
}

/// [`part_two_lines`] with the Keep's record changed by `change` after.
pub(crate) fn part_two_lines_with(change: impl FnOnce(&mut TownRecord)) -> TownRuleset {
    part_with_keep(|keep| {
        keep.creatures.insert(2, line_of(2, 22));
        keep.buildings.extend([
            line_dwelling("dwelling_3", &[], (3, 0)),
            line_dwelling("upg_dwelling_3", &[DWELLING_3], (3, 1)),
        ]);
        change(keep);
    })
}

/// The part with its parameters changed by `change`.
pub(crate) fn part_with(change: impl FnOnce(&mut TownParams)) -> TownRuleset {
    part_changed(change, |_| {})
}

/// The part with the Keep's record changed by `change`.
pub(crate) fn part_with_keep(change: impl FnOnce(&mut TownRecord)) -> TownRuleset {
    part_changed(|_| {}, change)
}

/// The part with its parameters changed by `params_change` and the Keep's record by
/// `keep_change` (E09 T25b2).
pub(crate) fn part_changed(
    params_change: impl FnOnce(&mut TownParams),
    keep_change: impl FnOnce(&mut TownRecord),
) -> TownRuleset {
    let (mut params, mut keep) = (params(), keep());
    params_change(&mut params);
    keep_change(&mut keep);
    TownRuleset::new(&core(), Some(params), vec![keep, marsh()])
}

/// The part with the Keep's and the Marsh's lists of names (E09 T88).
pub(crate) fn part_named(keep_names: &[&str], marsh_names: &[&str]) -> TownRuleset {
    let names = |list: &[&str]| list.iter().map(|&n| String::from(n)).collect();
    let (mut keep, mut marsh) = (keep(), marsh());
    keep.names = names(keep_names);
    marsh.names = names(marsh_names);
    TownRuleset::new(&core(), Some(params()), vec![keep, marsh])
}

/// The part without towns (no parameters, no record).
pub(crate) fn empty_part() -> TownRuleset {
    TownRuleset::empty(&core())
}
