//! The object generators on small tables (RMG-OBJ-001 to -008): the list built from the part's
//! table (the loops by creature, dwelling subtype, tent and seer hut prototype; the counts by
//! format), the creature rewards' counts and rounding, every kind's value (the towns' share, the
//! seer huts' and tents' conditions, RMG-QUIRK-18's both halves), the constant test, every
//! kind's creation with its draws (the prison's hero, the scroll's spell, the seer hut's quest
//! artifact) and the faults. The packs' tables are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use super::*;
use crate::generate::StepState;
use crate::objects::tests::{line, settings};
use crate::part::CREATURE_LEVELS;

#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
}

/// A generator entry.
const fn g(kind: GeneratorKind, object_type: i32, value: i32, density: i32) -> ObjectGenerator {
    ObjectGenerator {
        kind,
        object_type,
        subtype: 0,
        value,
        density,
        extra: [0; 3],
    }
}

/// A creature of `faction`, `level`, AI value `ai` and growth `growth`.
const fn creature(faction: i32, level: i32, ai: i32, growth: i32) -> GuardCreature {
    GuardCreature {
        faction,
        level,
        ai_value: ai,
        growth,
        counts: [1, 1],
    }
}

/// Seven creatures, each a rounding's case: 714 to tens (710), 38 to fives (40), 7 up to even
/// (8), 2 kept; a level -1, AI value 0 and a level past the budgets (both counting 0, faults).
fn creatures() -> Vec<GuardCreature> {
    vec![
        creature(0, 0, 7, 10),
        creature(1, 0, 130, 4),
        creature(-1, 1, 1000, 2),
        creature(2, 0, 2000, 1),
        creature(3, -1, 1, 1),
        creature(4, 0, 0, 1),
        creature(5, 9, 1, 1),
    ]
}

/// The tables: the original's budgets, rounding and offset; RoE's and the expansions' counts
/// (3 or 5 creatures, 1 or 2 dwelling subtypes, 2 or 3 heroes).
fn tables(generators: Vec<ObjectGenerator>) -> ObjectGeneratorTables {
    ObjectGeneratorTables {
        generators,
        reward_budget: [5000, 7000, 9000, 12_000, 16_000, 21_000, 27_000],
        reward_rounding: [50, 12, 5],
        seer_reward_offset: 4000,
        reward_creatures: [3, 5],
        dwelling_subtypes: [1, 2],
        prison_heroes: [2, 3],
        dwelling_creatures: vec![2, 0],
    }
}

/// Spells by id: 0 level 1 air, 1 level 1 fire and water, 2 level 2 earth, 3 level 1 by name
/// only, 4 level 1 without a school, 5 level 3 all four.
fn spells() -> Vec<GeneratorSpell> {
    let s = |level, schools, by_name_only| GeneratorSpell {
        level,
        schools,
        by_name_only,
    };
    vec![
        s(1, 1, false),
        s(1, 6, false),
        s(2, 8, false),
        s(1, 1, true),
        s(1, 0, false),
        s(3, 15, false),
    ]
}

/// Objects with two Keymaster's Tent prototypes, two seer huts, a quest artifact when `artifact`,
/// and a prison, a Pandora's Box and a scroll.
fn objects(artifact: bool) -> Objects {
    let mut lines = vec![
        line(10, 0),
        line(10, 1),
        line(83, 0),
        line(83, 0),
        line(62, 0),
        line(6, 0),
        line(93, 0),
    ];
    if artifact {
        lines.push(line(65, 0));
    }
    Objects::new(&lines, &settings(), MapFormat::SoD, 1)
}

fn build(
    list: Vec<ObjectGenerator>,
    format: MapFormat,
    neutral: bool,
    objects: &mut Objects,
) -> ObjectGenerators {
    let (creatures, spells) = (creatures(), spells());
    ObjectGenerators::new(
        &tables(list),
        &GeneratorInput {
            format,
            creatures: &creatures,
            spells: &spells,
            neutral_town_value: neutral,
        },
        objects,
    )
}

/// The kind, subtype and extra fields of each generator built.
fn shape(o: &ObjectGenerators) -> Vec<(GeneratorKind, i32, [i32; 3])> {
    o.generators()
        .iter()
        .map(|g| (g.kind, g.subtype, g.extra))
        .collect()
}

// covers: RMG-OBJ-001, RMG-OBJ-002
/// The part's entries in order: a creature reward per creature from the format's count down,
/// those of level -1 skipped, the counts rounded (tens, fives, even, kept; 0 with a fault for AI
/// value 0 and a level past the budgets); the tents' two entries per tent prototype from the
/// last; a dwelling per subtype from the top; the seer huts' entries per seer hut prototype from
/// the first, their creature reward per creature; an entry after a block once.
#[test]
fn the_generators_are_the_tables_entries_with_their_loops() {
    use GeneratorKind as K;
    let mut extra = g(K::Experience, 6, 6000, 20);
    extra.extra = [5000, 0, 0];
    let list = vec![
        g(K::Plain, 2, 100, 20),
        g(K::Creature, 6, -1, 3),
        g(K::Tent, 10, 5000, 10),
        g(K::Tent, 10, 7500, 10),
        g(K::Dwelling, 17, -1, 40),
        g(K::SeerCreature, 83, -1, 3),
        g(K::SeerGold, 83, 2000, 10),
        extra,
    ];
    let mut o = objects(false);
    let built = build(list.clone(), MapFormat::SoD, true, &mut o);
    // The faults of creatures 5 (AI value 0) and 6 (past the budgets) are not walked: SoD's 5.
    assert_eq!(o.take_fault(), None);
    let rewards = |kind, subtype| {
        [(3, 2), (2, 8), (1, 40), (0, 710)]
            .map(|(c, n)| (kind, subtype, [c, n, 0]))
            .to_vec()
    };
    let mut want = vec![(K::Plain, 0, [0; 3])];
    want.extend(rewards(K::Creature, 0));
    want.extend([
        (K::Tent, 1, [0; 3]),
        (K::Tent, 1, [0; 3]),
        (K::Tent, 0, [0; 3]),
        (K::Tent, 0, [0; 3]),
        (K::Dwelling, 1, [0; 3]),
        (K::Dwelling, 0, [0; 3]),
    ]);
    for p in 0..2 {
        want.extend(rewards(K::SeerCreature, p));
        want.push((K::SeerGold, p, [0; 3]));
    }
    want.push((K::Experience, 0, [5000, 0, 0]));
    assert_eq!(shape(&built), want);
    let tents = &built.generators()[5..9];
    assert_eq!(
        tents.iter().map(|t| t.value).collect::<Vec<_>>(),
        [5000, 7500, 5000, 7500]
    );
    // RoE: three creatures (creature 3 not walked, three rewards fewer), one dwelling subtype.
    let roe = build(list, MapFormat::RoE, true, &mut objects(false));
    assert_eq!(roe.generators().len(), want.len() - 4);
    // The table's seven creatures walked: creature 5 and 6 count 0, the first fault kept.
    let mut t = tables(vec![g(K::Creature, 6, -1, 3)]);
    t.reward_creatures = [7, 7];
    let (creatures, spells) = (creatures(), spells());
    let mut o = objects(false);
    let seven = ObjectGenerators::new(
        &t,
        &GeneratorInput {
            format: MapFormat::AB,
            creatures: &creatures,
            spells: &spells,
            neutral_town_value: false,
        },
        &mut o,
    );
    assert_eq!(
        shape(&seven)[..2],
        [(K::Creature, 0, [6, 0, 0]), (K::Creature, 0, [5, 0, 0])]
    );
    assert_eq!(o.take_fault(), Some(ObjectFault::Creature));
    // A creature past the table: none, as one without a creature.
    t.reward_creatures = [9, 9];
    let nine = ObjectGenerators::new(
        &t,
        &GeneratorInput {
            format: MapFormat::SoD,
            creatures: &creatures,
            spells: &spells,
            neutral_town_value: false,
        },
        &mut objects(false),
    );
    assert_eq!(nine.generators().len(), 6);
}

/// The towns counted: three in all, two of Rampart (1).
fn towns() -> TownCounts {
    let mut by_type = [0; 9];
    by_type[1] = 2;
    TownCounts { all: 3, by_type }
}

fn input(town_type: i32, towns: &TownCounts) -> ValueInput<'_> {
    ValueInput {
        town_type,
        towns,
        seer_prototype: 1,
        seers_blocked: false,
        keymaster: Some(1),
    }
}

// covers: RMG-OBJ-003, RMG-OBJ-004
/// The values: a creature reward of the zone's town AI × count raised by its towns' share,
/// another town's refused; a dwelling's from its creature with growth and the half share;
/// RMG-QUIRK-18: a zone of town type -1 values the neutral creatures as its own only with the
/// flag; a seer hut's only while +0xF58 is its prototype and +0x10B4 clear, its creature reward
/// (2v − 4000) / 3 (−1334 refused); a tent's only of the Keymaster colour; the rest their value.
#[test]
fn each_kind_values_itself_for_a_zone() {
    use GeneratorKind as K;
    let list = vec![
        g(K::Creature, 6, -1, 3),
        g(K::Dwelling, 17, -1, 40),
        g(K::SeerCreature, 83, -1, 3),
        g(K::SeerExperience, 83, 2000, 10),
        g(K::Tent, 10, 5000, 10),
        g(K::Plain, 2, 100, 20),
    ];
    let (on, off) = (
        build(list.clone(), MapFormat::SoD, true, &mut objects(false)),
        build(list, MapFormat::SoD, false, &mut objects(false)),
    );
    let gens = on.generators();
    let find = |kind, extra0: i32, subtype| {
        gens.iter()
            .find(|g| g.kind == kind && g.extra[0] == extra0 && g.subtype == subtype)
            .copied()
            .unwrap()
    };
    let t = towns();
    let none = TownCounts::default();
    // Rampart's creature 1: 130 × 40 = 5200, + 2 × 5200 / 3 = 8666.
    let rampart = find(K::Creature, 1, 0);
    assert_eq!(on.value(&rampart, &input(1, &t)), 8666);
    assert_eq!(on.value(&rampart, &input(1, &none)), 5200);
    assert_eq!(on.value(&rampart, &input(0, &t)), -1);
    // The neutral creature 2 (1000 × 8): its own town -1 adds no share.
    let neutral = find(K::Creature, 2, 0);
    assert_eq!(on.value(&neutral, &input(-1, &t)), 8000);
    assert_eq!(off.value(&neutral, &input(-1, &t)), -1);
    assert_eq!(on.value(&neutral, &input(1, &t)), -1);
    // Dwelling subtype 1's creature 0 (Castle: 7 × 10 = 70); subtype 0's creature 2 (neutral).
    let castle = find(K::Dwelling, 0, 1);
    assert_eq!(on.value(&castle, &input(0, &t)), 70);
    let mut rampart_towns = t;
    rampart_towns.by_type[0] = 3;
    // 70 + 3 × 70 / 3 = 140, + 7 × 3 / 2 = 10.
    assert_eq!(on.value(&castle, &input(0, &rampart_towns)), 150);
    assert_eq!(on.value(&castle, &input(1, &t)), -1);
    let wild = find(K::Dwelling, 0, 0);
    assert_eq!(on.value(&wild, &input(-1, &t)), 2000);
    assert_eq!(off.value(&wild, &input(-1, &t)), -1);
    // A seer hut's creature reward (Rampart's at prototype 1): (2 × 8666 − 4000) / 3; refused:
    // (−2 − 4000) / 3; another prototype or blocked: −1.
    let seer = find(K::SeerCreature, 1, 1);
    assert_eq!(on.value(&seer, &input(1, &t)), 4444);
    assert_eq!(on.value(&seer, &input(0, &t)), -1334);
    assert_eq!(on.value(&find(K::SeerCreature, 1, 0), &input(1, &t)), -1);
    let blocked = ValueInput {
        seers_blocked: true,
        ..input(1, &t)
    };
    assert_eq!(on.value(&seer, &blocked), -1);
    let experience = find(K::SeerExperience, 0, 1);
    assert_eq!(on.value(&experience, &input(1, &t)), 2000);
    assert_eq!(on.value(&experience, &blocked), -1);
    // A tent: of the Keymaster colour (subtype 1) only; none while the colour is unset.
    assert_eq!(on.value(&find(K::Tent, 0, 1), &input(0, &t)), 5000);
    assert_eq!(on.value(&find(K::Tent, 0, 0), &input(0, &t)), -1);
    let unset = ValueInput {
        keymaster: None,
        ..input(0, &t)
    };
    assert_eq!(on.value(&find(K::Tent, 0, 1), &unset), -1);
    assert_eq!(on.value(&find(K::Plain, 0, 0), &input(5, &t)), 100);
    // The constant test: the seer huts' and the tents'.
    assert!(ObjectGenerators::constant(&seer) && ObjectGenerators::constant(&experience));
    assert!(ObjectGenerators::constant(&find(K::Tent, 0, 0)));
    assert!(!ObjectGenerators::constant(&rampart));
}

/// The prototypes' use counts.
fn used(o: &Objects) -> Vec<i32> {
    o.prototypes().iter().map(|p| p.used).collect()
}

// covers: RMG-OBJ-005, RMG-OBJ-006, RMG-OBJ-007, RMG-OBJ-008
/// The objects created: a Pandora's Box of a creature, experience, gold or its levels' spells
/// (the greatest level first, by id, the schools met, not by name only); a tent its value; a
/// plain object; a prison the r-th hero not banned from the top (banned then, the serial taken),
/// none when every hero is banned; a scroll the r-th spell of its level with a school; a seer
/// hut its reward and a quest artifact drawn for dirt (the hut's prototype counted, the
/// artifact's the object's), none without an artifact (a fault); each prototype counted.
#[test]
fn each_kind_creates_its_object() {
    use GeneratorKind as K;
    let mut spells_box = g(K::Spells, 6, 5000, 2);
    spells_box.extra = [1, 3, 9];
    let mut gold = g(K::Gold, 6, 5000, 5);
    gold.extra = [5000, 0, 0];
    let mut experience = g(K::Experience, 6, 6000, 20);
    experience.extra = [5000, 0, 0];
    let mut prison = g(K::Prison, 62, 5000, 30);
    prison.extra = [5000, 0, 0];
    let mut scroll = g(K::Scroll, 93, 500, 30);
    scroll.extra = [1, 0, 0];
    let mut seer_gold = g(K::SeerGold, 83, 2000, 10);
    seer_gold.extra = [5000, 0, 0];
    let list = vec![
        g(K::Creature, 6, -1, 3),
        spells_box,
        gold,
        experience,
        g(K::Tent, 10, 7500, 10),
        g(K::Resource, 79, 1400, 300),
        prison,
        scroll,
        seer_gold,
    ];
    let mut o = objects(true);
    let gens = build(list, MapFormat::SoD, true, &mut o);
    let all = gens.generators().to_vec();
    let mut log = Log::default();
    let mut stream = Stream::new(7, &mut log);
    let mut banned = vec![false, true, false, false];
    let mut create = |o: &mut Objects, g: &ObjectGenerator, p, banned: &mut [bool]| {
        gens.create(&mut stream, g, p, o, banned)
    };
    let new = |prototype, content| Some(NewObject { prototype, content });
    // Pandora's Boxes (prototype 5).
    assert_eq!(
        create(&mut o, &all[0], 5, &mut banned),
        new(
            5,
            Content::Pandora(Reward::Creature {
                creature: 3,
                count: 2
            })
        )
    );
    let spells = all.iter().find(|g| g.kind == K::Spells).unwrap();
    // Levels 3 down to 1 of air or earth: 5, then 2, then 0 (3 by name only, 1 fire and water).
    assert_eq!(
        create(&mut o, spells, 5, &mut banned),
        new(5, Content::Pandora(Reward::Spells(vec![5, 2, 0])))
    );
    let gold = all.iter().find(|g| g.kind == K::Gold).unwrap();
    assert_eq!(
        create(&mut o, gold, 5, &mut banned),
        new(5, Content::Pandora(Reward::Gold(5000)))
    );
    let experience = all.iter().find(|g| g.kind == K::Experience).unwrap();
    assert_eq!(
        create(&mut o, experience, 5, &mut banned),
        new(5, Content::Pandora(Reward::Experience(5000)))
    );
    let tent = all.iter().find(|g| g.kind == K::Tent).unwrap();
    assert_eq!(
        create(&mut o, tent, 0, &mut banned),
        new(0, Content::Tent { value: 7500 })
    );
    let resource = all.iter().find(|g| g.kind == K::Resource).unwrap();
    assert_eq!(
        create(&mut o, resource, 6, &mut banned),
        new(6, Content::Plain(K::Resource))
    );
    assert_eq!(used(&o), [1, 0, 0, 0, 0, 4, 1, 0]);
    // Prisons (prototype 4): heroes 2, 1 banned, 0 from the top; then none, no count.
    let prison = all.iter().find(|g| g.kind == K::Prison).unwrap();
    let serial = o.serial();
    let first = create(&mut o, prison, 4, &mut banned).unwrap();
    let second = create(&mut o, prison, 4, &mut banned).unwrap();
    let heroes = [first.content, second.content].map(|c| match c {
        Content::Prison {
            hero,
            serial: s,
            experience: 5000,
        } => (hero, s - serial),
        _ => (-1, -1),
    });
    let mut drawn = [heroes[0].0, heroes[1].0];
    drawn.sort_unstable();
    assert_eq!(drawn, [0, 2]);
    assert_eq!([heroes[0].1, heroes[1].1], [0, 1]);
    assert_eq!(banned, [true, true, true, false]);
    assert_eq!(create(&mut o, prison, 4, &mut banned), None);
    assert_eq!(used(&o)[4], 2);
    // Scrolls (prototype 6): level 1's spells with a school, 0 and 1; level 9's none, a fault.
    let scroll = all.iter().find(|g| g.kind == K::Scroll).unwrap();
    let Some(NewObject {
        content: Content::Scroll { spell },
        ..
    }) = create(&mut o, scroll, 6, &mut banned)
    else {
        panic!("a scroll");
    };
    assert!(spell == 0 || spell == 1);
    let mut nine = *scroll;
    nine.extra[0] = 9;
    assert_eq!(create(&mut o, &nine, 6, &mut banned), None);
    assert_eq!(o.take_fault(), Some(ObjectFault::NoSpell));
    // A seer hut (prototype 2): the artifact (7) the object, the hut hanging on it.
    let seer = all.iter().find(|g| g.kind == K::SeerGold).unwrap();
    assert_eq!(
        create(&mut o, seer, 2, &mut banned),
        new(
            7,
            Content::Seer {
                hut: 2,
                reward: Reward::Gold(5000)
            }
        )
    );
    assert_eq!(used(&o)[2..8], [1, 0, 2, 4, 2, 1]);
    // The draws: the prisons' two, the scrolls' two, the artifact's.
    let sites: Vec<u32> = log.draws.iter().map(|&(s, _)| s).collect();
    assert_eq!(
        sites,
        [
            SITE_PRISON_HERO,
            SITE_PRISON_HERO,
            SITE_SCROLL_SPELL,
            SITE_SCROLL_SPELL,
            crate::objects::SITE_PROTOTYPE_CHOICE
        ]
    );
    let mut rand = CrtRand::new(7);
    let r = rand.rand() as usize % 2;
    assert_eq!(heroes[0].0, [2, 0][r]);
    // Without a quest artifact prototype: the hut counted, no object, a fault.
    let mut bare = objects(false);
    let gens = build(vec![seer_gold], MapFormat::SoD, true, &mut bare);
    let mut log = Log::default();
    let seer = gens.generators()[0];
    assert_eq!(
        gens.create(&mut Stream::new(1, &mut log), &seer, 2, &mut bare, &mut []),
        None
    );
    assert_eq!(bare.take_fault(), Some(ObjectFault::NoPrototype));
    assert_eq!(used(&bare)[2], 1);
    assert!(log.draws.is_empty());
    assert_eq!(CREATURE_LEVELS, 7);
}
