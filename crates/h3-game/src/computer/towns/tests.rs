//! Tests of the dwelling and town values (E31 T2g) on the town fixtures: the core's imp (10) and
//! gog (`GOG_AI`, else 40) of `t:town`, a second resource (wood: the Silo's 4), the Alliance at
//! 129; red's T0 at (1, 1) with both dwellings, three guild levels and a University (the part's
//! one skill), blue's T1 at (3, 0) with a Silo and the imps' dwelling; a dwelling of both
//! creatures (its gogs its guards from level 2: 24) at (0, 2). The weights are set by hand (gold,
//! wood) and red's gold too (no starting resources). The imp's and the gog's fight values are
//! their AI values. Where a value adds the fight estimate (T2c), a spell's gain (T2e), a University's value
//! (T2e) or an artifact's (T2f), the test asks that tested function for its part; every number of
//! this task's own comes from an IEEE double model (`E31-log.md` T2g) or is worked by hand.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{
    AdventurePack, DwellingParams, HeroOnMap, Holds, ObjectKindDef, ObjectSetup, ObjectTypeDef,
    SearchFog, TileMask, Visit,
};
use h3_content::{ArtifactClass, ArtifactDef, ContentPack, HeroEffectDef, ResourceDef, ResourceId};
use h3_heroes::{HeroDetails, PrimarySkill};
use h3_kernel::arith::{DOUBLE_BITS, X87};
use h3_towns::{
    BuildingDef, BuildingRoles, BuildingsSetup, GarrisonCreature, GarrisonStack, GuildSlots,
    SlotSet, TownCommand, TownHeroChange, TownPack,
};

use super::*;
use crate::tests::key;
use crate::town::tests::{town_pack, towns_core_pack, towns_setup};
use crate::{Actor, GameCommand, GameEvent, GameRuleset, GameSetup, apply};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T0: TownId = TownId::new(0);
const T1: TownId = TownId::new(1);
/// The dwelling's object index (after the two towns) and its tile.
const HUT: usize = 2;
pub(in crate::computer) const HUT_AT: Pos = Pos::new(0, 2, 0);

/// The fixture's rules, the gog's AI value `gog`.
pub(in crate::computer) fn rules_with(gog: u32) -> GameRuleset {
    rules_sized(gog, 4)
}

/// [`rules_with`] for maps of `side` tiles at most (E31 T2i: the planning's unexplored tiles).
pub(in crate::computer) fn rules_sized(gog: u32, side: u16) -> GameRuleset {
    rules_edited((gog, side), |_, _| {}, |_| {})
}

/// [`rules_sized`] with `edit` made to the core and the town packs and `part` to the adventure
/// pack (E31 T3a: the trades' Marketplace and market, a shooter).
pub(in crate::computer) fn rules_edited(
    (gog, side): (u32, u16),
    edit: impl FnOnce(&mut ContentPack, &mut TownPack),
    part: impl FnOnce(&mut AdventurePack),
) -> GameRuleset {
    rules_edited_with((gog, side), edit, part, |_| {})
}

/// [`rules_edited`] with `fields` made to the battle pack last (AI-Q102: a ground that raises a
/// school, a spell's AI values).
pub(in crate::computer) fn rules_edited_with(
    (gog, side): (u32, u16),
    edit: impl FnOnce(&mut ContentPack, &mut TownPack),
    part: impl FnOnce(&mut AdventurePack),
    fields: impl FnOnce(&mut h3_content_battle::BattlePack),
) -> GameRuleset {
    let mut core = towns_core_pack(false);
    for (creature, ai) in core.creatures.iter_mut().zip([10, gog]) {
        creature.info.ai_value = ai;
        creature.info.fight_value = ai;
    }
    core.resources.push(ResourceDef {
        key: key("t:wood"),
        name: "Wood".into(),
    });
    for i in core.artifacts.len()..130 {
        core.artifacts.push(ArtifactDef {
            key: key(&alloc::format!("t:a{i}")),
            name: "Artifact".into(),
            class: ArtifactClass::Treasure,
            cost: vec![],
            slot: Some(key("t:ring_slot")),
            war_machine: None,
            needs_skill: None,
            effects: vec![],
            parts: vec![],
            grail: false,
        });
    }
    core.artifacts[129].effects = vec![HeroEffectDef::AlignmentGroup {
        factions: vec![key("t:town"), key("t:other")],
    }];
    let mut towns = town_pack(false);
    let record = &mut towns.towns[0];
    record.silo = vec![(key("t:wood"), 4)];
    for (at, slot) in [(7, 30), (8, 31)] {
        record.buildings[at].slot = Some(slot);
    }
    let building = |k: &str, slot, roles| BuildingDef {
        key: k.into(),
        name: "Building".into(),
        slot: Some(slot),
        original_id: None,
        supersedes: vec![],
        forbidden_with: None,
        auto_with: vec![],
        requires: vec![],
        cost: vec![],
        roles,
        war_machine: None,
    };
    for level in 1..=3 {
        let roles = BuildingRoles {
            guild: Some(level),
            ..BuildingRoles::default()
        };
        record
            .buildings
            .push(building(&alloc::format!("guild{level}"), level - 1, roles));
    }
    let university = BuildingRoles {
        university: true,
        ..BuildingRoles::default()
    };
    record
        .buildings
        .push(building("university", 22, university));
    // AI-QUIRK-1 on in `t:faithful` (an edit may take it off: `without_slips`).
    crate::computer::tests::with_slips(&mut core);
    edit(&mut core, &mut towns);
    let adventure = part;
    let core = h3_content::Ruleset::compile(&[core], "t:faithful").unwrap();
    let edit = |part: &mut AdventurePack| {
        let params = part.params.as_mut().unwrap();
        params.max_map_size = core::num::NonZeroU16::new(side).unwrap();
        // No starting resources: each test gives red its gold.
        for row in &mut part.starting_resources {
            row.human = vec![];
            row.computer = vec![];
        }
        // The abandoned mine needs a mine of each resource.
        part.object_types.push(ObjectTypeDef {
            key: key("t:wood_mine"),
            name: "Mine".into(),
            visit: Visit::Enter,
            from_above: true,
            kind_mark: false,
            kind: ObjectKindDef::Mine {
                resource: key("t:wood"),
                daily: 1,
                battle_terrain: None,
            },
        });
        part.object_types.push(ObjectTypeDef {
            key: key("t:hut"),
            name: "Hut".into(),
            visit: Visit::Enter,
            from_above: false,
            kind_mark: false,
            kind: ObjectKindDef::Dwelling {
                creatures: vec![key("t:imp"), key("t:gog")],
                blocked: vec![(0, 0)],
                visitable: vec![(0, 0)],
            },
        });
        part.params.as_mut().unwrap().dwellings = Some(DwellingParams {
            guard_level: 2,
            guard_factor: core::num::NonZeroU16::new(3).unwrap(),
            free_level: 1,
        });
        adventure(part);
    };
    crate::town::tests::rules_edited_with(core, &towns, (false, 4), edit, fields)
}

/// [`rules_with`] the gog at 40.
fn rules() -> GameRuleset {
    rules_with(40)
}

/// [`rules`] without AI-QUIRK-1 (each slip's fixed side).
fn fixed() -> GameRuleset {
    rules_edited(
        (40, 4),
        |core, _| crate::computer::tests::without_slips(core),
        |_| {},
    )
}

/// Buildings by their slots.
pub(in crate::computer) fn built(slots: &[u8]) -> BuildingsSetup {
    BuildingsSetup::Custom {
        built: slots.iter().fold(SlotSet::EMPTY, |set, &s| set.with(s)),
        forbidden: SlotSet::EMPTY,
    }
}

/// The fixture's game with `edit` made to its setup, red given `gold`.
pub(in crate::computer) fn game(
    rules: &GameRuleset,
    gold: u32,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup: GameSetup = towns_setup(rules);
    setup.towns[0].buildings = built(&[0, 1, 2, 22, 30, 31]);
    setup.towns[1].buildings = built(&[15, 30]);
    setup.map.objects.push(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: HUT_AT,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:hut"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    });
    edit(&mut setup);
    let mut state = GameState::new(rules, &setup, 3).unwrap();
    let mut events: Vec<GameEvent> = Vec::new();
    state.gain(RED, &[(ResourceId::from_raw(0), gold)], &mut events);
    state
}

/// Red's hero on the map with its details.
fn red(state: &GameState) -> (HeroOnMap, HeroDetails) {
    let on_map = state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == RED)
        .unwrap()
        .clone();
    let details = state.hero(on_map.id).unwrap().clone();
    (on_map, details)
}

/// `n` tenths as a double.
fn tenths(n: u32) -> SignedX87 {
    SignedX87::from(X87::ratio(n, 10, DOUBLE_BITS).unwrap())
}

/// `stacks` (creature, count) in slots 0 up.
fn army(stacks: &[(u16, u32)]) -> Vec<ArmyStack> {
    (0..)
        .zip(stacks)
        .map(|(slot, &(raw, count))| ArmyStack {
            slot,
            creature: CreatureTypeId::from_raw(raw),
            count,
        })
        .collect()
}

/// Asks `f` of red's hero `(on_map, details)` with `record` and `weights`.
fn ask<T>(
    state: &GameState,
    rules: &GameRuleset,
    (on_map, details): &(HeroOnMap, HeroDetails),
    (record, weights): (&Record, &[SignedX87]),
    f: impl FnOnce(Asked<'_, '_>) -> T,
) -> T {
    let hero = Fighter { on_map, details };
    let v = Valued::new(state, rules, (record, weights), hero);
    f(Asked { hero: &v, record })
}

// covers: CPU-TWN-001
#[test]
fn a_dwellings_value_is_its_guards_fight_and_its_purchase() {
    let rules = rules();
    let weights = [tenths(3), SignedX87::ZERO];
    let record = Record::default();
    // Red's own: no fight; the 15 free imps whole (150) into its 30 imps; no gold for the gogs.
    let state = game(&rules, 0, |s| s.map.objects[HUT].owner = Some(RED));
    let (mut on_map, details) = red(&state);
    on_map.army = army(&[(0, 30)]);
    let hero = (on_map, details);
    let value = |hero: &(HeroOnMap, HeroDetails), cost| {
        ask(&state, &rules, hero, (&record, &weights), |a| {
            dwelling_value(a, HUT, (cost, HUT_AT))
        })
    };
    assert_eq!(value(&hero, 0), 150);
    // Far (400): the 150 put in is a third of the army's 300: kept; of 3 000: dropped.
    assert_eq!(value(&hero, 400), 150);
    let mut big = hero.clone();
    big.0.army = army(&[(0, 300)]);
    assert_eq!(value(&big, 399), 150);
    assert_eq!(value(&big, 400), 0);
    // An object that is no dwelling (red's T0): nothing to buy.
    let town = ask(&state, &rules, &hero, (&record, &weights), |a| {
        dwelling_value(a, 0, (0, HUT_AT))
    });
    assert_eq!(town, 0);
    // A neutral one: the fight against its 24 gogs first, then the purchase; another's far
    // purchase is never dropped.
    let state = game(&rules, 0, |_| {});
    let guards = state.adventure().dwelling_guards(HUT);
    assert_eq!(guards, army(&[(1, 24)]));
    let fought = |hero: &(HeroOnMap, HeroDetails)| {
        let fighter = Fighter {
            on_map: &hero.0,
            details: &hero.1,
        };
        let opponent = Opponent {
            hero: None,
            army: &guards,
            town: None,
        };
        fight::fight(
            &state,
            &rules,
            (fighter, &Factors::default()),
            opponent,
            Some(HUT_AT),
        )
    };
    let strong = (big.0.clone(), big.1.clone());
    let won = fought(&strong);
    assert!(won > LOST);
    let neutral = |hero: &(HeroOnMap, HeroDetails), cost| {
        ask(&state, &rules, hero, (&record, &weights), |a| {
            dwelling_value(a, HUT, (cost, HUT_AT))
        })
    };
    assert_eq!(neutral(&strong, 400), won + 150);
    // Lost: the fight's value alone.
    let mut weak = hero.clone();
    weak.0.army = army(&[(0, 1)]);
    assert_eq!(fought(&weak), fight::LOST);
    assert_eq!(neutral(&weak, 0), fight::LOST);
}

// covers: CPU-TWN-002
#[test]
fn a_captures_value_is_the_fight_the_income_and_the_recruits() {
    let rules = rules();
    // Gold 0.1, wood 2.5 (the model: 500 × 0.1 × 3.0 = 150; the Silo 3 × trunc(4 × 2.5) = 30;
    // an imp 10 − trunc(50 × 0.1) = 5 a creature).
    let weights = [tenths(1), tenths(25)];
    let record = Record::default();
    let state = game(&rules, 0, |_| {});
    let (mut on_map, details) = red(&state);
    on_map.army = army(&[(0, 300)]);
    on_map.movement = 1000;
    on_map.max_movement = 1500;
    let hero = (on_map, details);
    let fighter = Fighter {
        on_map: &hero.0,
        details: &hero.1,
    };
    let tile = state.adventure().map().town_entrance(T1).unwrap();
    let opponent = Opponent {
        hero: None,
        army: state.adventure().upper_bar(T1),
        town: Some(T1),
    };
    let r = fight::fight(
        &state,
        &rules,
        (fighter, &Factors::default()),
        opponent,
        Some(tile),
    );
    let available = i32::from(state.towns().get(T1).unwrap().available(0));
    assert_eq!(available, 15);
    let town = state.towns().get(T1).unwrap();
    let inputs = state.growth_inputs(&rules)[1];
    let growth = i32::from(h3_towns::growth(
        town,
        rules.towns(),
        rules.core(),
        0,
        &inputs,
    ));
    assert_eq!(growth, 15);
    let value = |cost| {
        ask(&state, &rules, &hero, (&record, &weights), |a| {
            capture_value(a, T1, (cost, tile))
        })
    };
    // Blue is human, the difficulty 1: the weight (1 + 1) / 4. V = 150 + 30 + 15 × 5 = 255,
    // trunc(1.5 × 255) = 382; 5 000 000 over the two towns.
    assert_eq!(value(0), r + 382 + 2_500_000);
    // Arriving in six more days (9 000 / 1 500 + day 1 = 7): a week's growth, 30 imps:
    // trunc(1.5 × 330) = 495.
    assert_eq!(value(10_000), r + 495 + 2_500_000);
    assert_eq!(value(9_999), r + 382 + 2_500_000);
}

// covers: CPU-TWN-002
#[test]
fn without_ai_quirk_1_a_capture_counts_a_weeks_growth_only_past_its_seventh_day() {
    // Survey §5.5 #19: the arrival on the week's seventh day counts its growth with the flag (the
    // test above), not without it; an arrival past it in both.
    let weights = [tenths(1), tenths(25)];
    let record = Record::default();
    for (rules, seventh) in [(rules(), 495), (fixed(), 382)] {
        let state = game(&rules, 0, |_| {});
        let (mut on_map, details) = red(&state);
        on_map.army = army(&[(0, 300)]);
        on_map.movement = 1000;
        on_map.max_movement = 1500;
        let hero = (on_map, details);
        let tile = state.adventure().map().town_entrance(T1).unwrap();
        let fighter = Fighter {
            on_map: &hero.0,
            details: &hero.1,
        };
        let opponent = Opponent {
            hero: None,
            army: state.adventure().upper_bar(T1),
            town: Some(T1),
        };
        let r = fight::fight(
            &state,
            &rules,
            (fighter, &Factors::default()),
            opponent,
            Some(tile),
        );
        let value = |cost| {
            ask(&state, &rules, &hero, (&record, &weights), |a| {
                capture_value(a, T1, (cost, tile))
            })
        };
        // Day 1 and six more days: the seventh; seven more (10 500 / 1 500): the next week's first.
        assert_eq!(value(10_000), r + seventh + 2_500_000);
        assert_eq!(value(11_500), r + 495 + 2_500_000);
    }
}

// covers: CPU-TWN-002
#[test]
fn a_lost_capture_is_worth_its_fight_or_less_without_a_town() {
    let rules = rules();
    let weights = [tenths(1), tenths(25)];
    let record = Record::default();
    let guarded = |s: &mut GameSetup| {
        s.towns[1].garrison = Some(vec![GarrisonStack {
            slot: 0,
            creature: GarrisonCreature::Creature(CreatureTypeId::from_raw(1)),
            count: 500,
        }]);
    };
    let state = game(&rules, 0, guarded);
    let hero = red(&state);
    let tile = state.adventure().map().town_entrance(T1).unwrap();
    let value = |state: &GameState| {
        ask(state, &rules, &hero, (&record, &weights), |a| {
            capture_value(a, T1, (0, tile))
        })
    };
    assert_eq!(value(&state), fight::LOST);
    // Without a town of red's: −2 500 000 + V + 5 000 000.
    let state = game(&rules, 0, |s| {
        guarded(s);
        s.map.objects[0].owner = None;
        s.players[0].start.main_town = None;
    });
    assert_eq!(value(&state), -2_500_000 + 382 + 5_000_000);
}

// covers: CPU-TWN-003
#[test]
fn an_own_towns_army_value_is_half_the_exchange_and_the_purchase() {
    let rules = rules();
    let weights = [tenths(3), SignedX87::ZERO];
    let record = Record::default();
    let state = game(&rules, 1000, |_| {});
    let t0 = state.towns().get(T0).unwrap();
    assert_eq!((t0.available(0), t0.available(1)), (15, 8));
    let (mut on_map, details) = red(&state);
    on_map.army = army(&[(0, 10)]);
    let hero = (on_map, details);
    let value = |hero: &(HeroOnMap, HeroDetails), cost| {
        ask(&state, &rules, hero, (&record, &weights), |a| {
            own_army_value(a, T0, cost)
        })
    };
    // No garrison: no exchange. The gogs first: 320 − 28 (their speed: 1 430 × 600 / 1 500 −
    // 600) less 240 capped at 219: 73; then four imps for the 200 left, 40 less 30: 10.
    assert_eq!(value(&hero, 0), 83);
    // 1 000 imps: the 15 imps (150 less 112: 38), then no gogs worth a place (their speed); far,
    // the 150 put in is below a third of 10 150: 0.
    let mut big = hero.clone();
    big.0.army = army(&[(0, 1000)]);
    assert_eq!(value(&big, 399), 38);
    assert_eq!(value(&big, 400), 0);
    // A cost's word: 65 936 is 400.
    assert_eq!(value(&big, 65_936), 0);
}

// covers: CPU-TWN-004
#[test]
fn a_visit_values_the_university_and_the_guilds_spells() {
    let rules = rules();
    let weights = [tenths(3), SignedX87::ZERO];
    let record = Record::default();
    let mut state = game(&rules, 2500, |_| {});
    let gust = rules.core().spell_by_key("t:gust").unwrap();
    let gate = rules.core().spell_by_key("t:gate").unwrap();
    let t0 = state.towns().get(T0).unwrap();
    let slots = GuildSlots::EMPTY.with(0, 0, gust).with(2, 0, gate);
    let written = t0.with_guild(slots);
    state.towns_mut().write(T0, written);
    let (on_map, mut details) = red(&state);
    let book = rules.core().artifact_by_key("t:book").unwrap();
    details.worn[0] = Some(book.into());
    let mut hero = (on_map, details);
    let spells = |hero: &(HeroOnMap, HeroDetails)| {
        ask(&state, &rules, hero, (&record, &weights), |a| {
            guild_spells(a, state.towns().get(T0).unwrap())
        })
    };
    // Levels 1 and 2 without Wisdom; with Basic Wisdom 3 too; a learned spell not.
    assert_eq!(spells(&hero), [gust]);
    hero.1.skills.push((WISDOM, 1));
    let reads = |hero: &(HeroOnMap, HeroDetails)| {
        let fighter = Fighter {
            on_map: &hero.0,
            details: &hero.1,
        };
        let reads = skills::reads(
            &state,
            &rules,
            fighter,
            &spells::SpellGains::default(),
            &record,
        );
        let offered = &rules.towns().params().unwrap().university_skills;
        let university =
            skills::university_tested(&state, &rules, fighter, &reads, (offered, true));
        let caster = spells::record(&state, &rules, fighter);
        (university, caster)
    };
    assert_eq!(spells(&hero), [gust, gate]);
    hero.1.spells.push(gust);
    assert_eq!(spells(&hero), [gate]);
    let (university, caster) = reads(&hero);
    let value = |hero: &(HeroOnMap, HeroDetails)| {
        ask(&state, &rules, hero, (&record, &weights), |a| {
            visit_value(a, T0)
        })
    };
    assert_eq!(
        value(&hero),
        university + spells::gain(&rules, &caster, gate)
    );
    // No spell book: 1 000 for the 500 gold.
    hero.1.worn[0] = None;
    let (university, _) = reads(&hero);
    assert_eq!(value(&hero), university + 1000);
    let poor = game(&rules, 499, |_| {});
    let value_poor = ask(&poor, &rules, &hero, (&record, &weights), |a| {
        visit_value(a, T0)
    });
    let (university_poor, _) = {
        let fighter = Fighter {
            on_map: &hero.0,
            details: &hero.1,
        };
        let reads = skills::reads(
            &poor,
            &rules,
            fighter,
            &spells::SpellGains::default(),
            &record,
        );
        let offered = &rules.towns().params().unwrap().university_skills;
        (
            skills::university_tested(&poor, &rules, fighter, &reads, (offered, true)),
            (),
        )
    };
    assert_eq!(value_poor, university_poor);
    // The record's spell gains for the hero are the University's reads.
    let gains = spells::SpellGains {
        power: 7,
        knowledge: 9,
        ..spells::SpellGains::default()
    };
    let listed = Record {
        heroes: vec![(
            hero.0.id,
            super::super::start::HeroValues {
                experience: 0,
                spells: gains,
            },
        )],
        ..Record::default()
    };
    let fighter = Fighter {
        on_map: &hero.0,
        details: &hero.1,
    };
    let reads = skills::reads(&state, &rules, fighter, &gains, &listed);
    let offered = &rules.towns().params().unwrap().university_skills;
    let university = skills::university_tested(&state, &rules, fighter, &reads, (offered, true));
    let listed_value = ask(&state, &rules, &hero, (&listed, &weights), |a| {
        visit_value(a, T0)
    });
    assert_eq!(listed_value, university + 1000);
    // T1: neither; a town the map lacks: 0.
    let t1 = ask(&state, &rules, &hero, (&record, &weights), |a| {
        visit_value(a, T1)
    });
    assert_eq!(t1, 0);
    let lacked = ask(&state, &rules, &hero, (&record, &weights), |a| {
        visit_value(a, TownId::new(9))
    });
    assert_eq!(lacked, 0);
}

/// The map slot of the building a hero visits once [`once_rules`] adds.
const ONCE_SLOT: u8 = 40;

/// The fixture's rules with a building of `roles` added to `t:town` at map slot [`ONCE_SLOT`].
fn once_rules(roles: BuildingRoles) -> GameRuleset {
    rules_edited(
        (40, 4),
        |_, towns| {
            towns.towns[0].buildings.push(BuildingDef {
                key: "once".into(),
                name: "Once".into(),
                slot: Some(ONCE_SLOT),
                original_id: None,
                supersedes: vec![],
                forbidden_with: None,
                auto_with: vec![],
                requires: vec![],
                cost: vec![],
                roles,
                war_machine: None,
            });
        },
        |_| {},
    )
}

// covers: CPU-TWN-004
#[test]
fn a_visit_values_the_building_a_hero_visits_once_by_its_role_until_its_mark() {
    let weights = [tenths(3), SignedX87::ZERO];
    let gains = spells::SpellGains {
        power: 7,
        knowledge: 9,
        ..spells::SpellGains::default()
    };
    let primary = |skill| BuildingRoles {
        visit_primary: Some(h3_towns::VisitPrimary { skill, amount: 1 }),
        ..BuildingRoles::default()
    };
    let experience = BuildingRoles {
        visit_experience: Some(1000),
        ..BuildingRoles::default()
    };
    // At the experience weight 0.5: its 1 000 experience 500, a level's (1 000 on level 1) 500.
    let cases = [
        (primary(PrimarySkill::Knowledge), 9),
        (primary(PrimarySkill::Power), 7),
        (primary(PrimarySkill::Attack), 500),
        (primary(PrimarySkill::Defense), 500),
        (experience, 500),
    ];
    for (roles, added) in cases {
        let rules = once_rules(roles);
        let mut state = game(&rules, 2500, |s| {
            s.towns[0].buildings = built(&[0, 1, 2, 22, 30, 31, ONCE_SLOT]);
        });
        let hero = red(&state);
        let record = Record {
            heroes: vec![(
                hero.0.id,
                super::super::start::HeroValues {
                    experience: 0.5_f32.to_bits(),
                    spells: gains,
                },
            )],
            ..Record::default()
        };
        assert_eq!(
            h3_heroes::next_level_experience(&hero.1, rules.core()),
            1000
        );
        let value = |state: &GameState| {
            ask(state, &rules, &hero, (&record, &weights), |a| {
                visit_value(a, T0)
            })
        };
        // Not built: the University's and the guild's alone.
        let base = value(&game(&rules, 2500, |_| {}));
        assert_eq!(value(&state), base + added);
        // The hero's mark of the town: nothing.
        assert!(state.adventure_with_heroes().0.mark_town(T0, hero.0.id));
        assert_eq!(value(&state), base);
    }
}

// covers: CPU-TWN-004, CPU-TWN-028
#[test]
fn a_once_worths_product_adds_to_the_value_and_compares_with_a_cost_each_stored_as_an_f32() {
    // 2^24 + 1 is 2^24 as an f32.
    let real = OnceWorth::Real(SignedX87::int(500));
    assert_eq!(real.added(16_777_217), 16_777_716);
    assert_eq!(OnceWorth::Points(500).added(16_777_217), 16_777_717);
    let edge = OnceWorth::Real(SignedX87::int(16_777_216));
    assert!(!edge.above(16_777_217));
    assert!(!edge.above(16_777_216));
    assert!(edge.above(16_777_215));
    assert!(OnceWorth::Points(10).above(9));
    assert!(!OnceWorth::Points(10).above(10));
    // A building of no visit role is worth nothing to a hero.
    let rules = rules();
    let state = game(&rules, 0, |_| {});
    let hero = red(&state);
    let record = Record::default();
    let none = ask(&state, &rules, &hero, (&record, &[]), |a| {
        once_worth(a, &BuildingRoles::default())
    });
    assert_eq!(none, None);
}

// covers: CPU-TWN-005
#[test]
fn a_towns_value_by_its_owner() {
    let rules = rules();
    let weights = [tenths(3), SignedX87::ZERO];
    let grail = ArtifactInstance::from(GRAIL);
    let part = ArtifactInstance::from(ArtifactTypeId::from_raw(118));
    // The sage at T0's gate goes into its garrison.
    let mut state = game(&rules, 1000, |s| {
        let mut sage = s.heroes[0].clone();
        sage.hero_type = rules.core().hero_type_by_key("t:sage");
        sage.pos = Pos::new(1, 1, 0);
        sage.army = h3_game_army(&army(&[(1, 2)]));
        s.heroes.push(sage);
    });
    let enter = GameCommand::Town(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    let mut events: Vec<GameEvent> = Vec::new();
    apply(&mut state, &rules, Actor::Player(RED), enter, &mut events).unwrap();
    assert!(state.adventure().town_hero(T0).is_some());
    let (mut on_map, mut details) = red(&state);
    on_map.army = army(&[(0, 10)]);
    details.backpack = vec![grail, part];
    let hero = (on_map, details);
    let tile = Pos::new(1, 1, 0);
    // Another's: the capture's value.
    let none = Record::default();
    let asked = |record: &Record, town, cost| {
        ask(&state, &rules, &hero, (record, &weights), |a| {
            town_value(a, town, (cost, tile))
        })
    };
    let capture = ask(&state, &rules, &hero, (&none, &weights), |a| {
        capture_value(a, T1, (0, tile))
    });
    assert_eq!(asked(&none, T1, 0), capture);
    // Its own: the army's and the visit's, the Grail's value to red (its building free), 5 000
    // 000 over two towns while threatened, the Legion's part to the garrison hero, counted.
    let threatened = Record {
        towns: vec![(T0, 1)],
        ..Record::default()
    };
    let parts = ask(&state, &rules, &hero, (&threatened, &weights), |a| {
        let own = own_army_value(a, T0, 0).wrapping_add(visit_value(a, T0));
        let heroes = artifacts::players_heroes(&state, &rules, (&threatened, &weights), (RED, &[]));
        let grail = artifacts::value_to_player(&heroes, grail);
        let garrison = state.adventure().town_hero(T0).unwrap();
        let details = state.hero(garrison.id).unwrap();
        let g = Fighter {
            on_map: garrison,
            details,
        };
        let reads = Valued::new(&state, &rules, (&threatened, &weights), g);
        (own, grail, artifacts::value_to_hero(&reads, part, true))
    });
    let (own, grail_value, part_value) = parts;
    assert!(grail_value >= 10);
    assert_eq!(
        asked(&threatened, T0, 0),
        own + grail_value + 2_500_000 + part_value
    );
    assert_eq!(asked(&none, T0, 0), own + grail_value + part_value);
    // A town the map lacks: 0.
    assert_eq!(asked(&none, TownId::new(9), 0), 0);
    // The capture's fight is against a garrison hero too (T0's sage, as if T0 were another's):
    // V = trunc(500 × 0.3 × 3.0) = 450, no Silo, the gogs 8 × (40 − 30); trunc(1.5 × 530) = 795.
    let sage = state.adventure().town_hero(T0).unwrap();
    let sage_details = state.hero(sage.id).unwrap();
    let opponent = Opponent {
        hero: Some(Fighter {
            on_map: sage,
            details: sage_details,
        }),
        army: state.adventure().upper_bar(T0),
        town: Some(T0),
    };
    let fighter = Fighter {
        on_map: &hero.0,
        details: &hero.1,
    };
    let r = fight::fight(
        &state,
        &rules,
        (fighter, &Factors::default()),
        opponent,
        Some(tile),
    );
    let capture = ask(&state, &rules, &hero, (&none, &weights), |a| {
        capture_value(a, T0, (0, tile))
    });
    assert_eq!(capture, r + 795 + 2_500_000);
}

/// An army setup of `stacks`.
fn h3_game_army(stacks: &[ArmyStack]) -> crate::HeroArmy {
    crate::HeroArmy::Custom(stacks.to_vec())
}

// covers: CPU-TWN-002, CPU-TWN-003
#[test]
fn the_grails_gold_and_the_alliances_flag() {
    let rules = rules();
    // A town with the Grail's building ever built: its hall's 500 and the Grail's 5 000.
    let state = game(&rules, 0, |_| {});
    let t0 = state.towns().get(T0).unwrap();
    let grail = h3_towns::BuildingId::from_index(9).unwrap();
    let with_grail = Town::new(t0.faction(), t0.built().with(grail), t0.forbidden());
    let record = rules.towns().town(t0.faction());
    assert_eq!(town_gold(record, &with_grail, &rules), 5500);
    assert_eq!(town_gold(record, t0, &rules), 500);
    // Red's hero wearing the Alliance: its factions join; else none.
    let factions = armies::alliance_factions(&rules);
    assert_eq!(factions.len(), 2);
    let record = Record::default();
    let hero = red(&state);
    let none = ask(&state, &rules, &hero, (&record, &[]), |a| {
        a.join(&factions).len()
    });
    assert_eq!(none, 0);
    let alliance = ArtifactInstance::from(armies::ANGELIC_ALLIANCE);
    let state = game(&rules, 0, |s| {
        s.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
            worn: vec![None, None, Some(alliance), None],
            backpack: vec![],
        });
    });
    let hero = red(&state);
    let joined = ask(&state, &rules, &hero, (&record, &[]), |a| {
        a.join(&factions).len()
    });
    assert_eq!(joined, 2);
}

// covers: CPU-TWN-005
#[test]
fn an_own_towns_value_is_at_most_5_000_000() {
    // Gogs worth 400 each: 30 000 in T0's garrison, a hero of primary sum 160 over no garrison
    // hero: the exchange's 48 000 000 or so, half of it far above the cap.
    let rules = rules_with(400);
    let weights = [tenths(3), SignedX87::ZERO];
    let record = Record::default();
    let state = game(&rules, 0, |s| {
        s.towns[0].garrison = Some(vec![GarrisonStack {
            slot: 0,
            creature: GarrisonCreature::Creature(CreatureTypeId::from_raw(1)),
            count: 30_000,
        }]);
    });
    let (mut on_map, mut details) = red(&state);
    on_map.army = army(&[(0, 10)]);
    details.primary = [40, 40, 40, 40];
    let hero = (on_map, details);
    let tile = Pos::new(1, 1, 0);
    let own = ask(&state, &rules, &hero, (&record, &weights), |a| {
        own_army_value(a, T0, 0)
    });
    assert!(own > MOST);
    let value = ask(&state, &rules, &hero, (&record, &weights), |a| {
        town_value(a, T0, (0, tile))
    });
    assert_eq!(value, MOST);
}

/// The special goal `goal`, without the computers' flag.
fn special(goal: Goal) -> crate::conditions::Victory {
    crate::conditions::Victory::Special {
        goal,
        standard_also: true,
        computers_too: false,
    }
}

// covers: CPU-TWN-001, CPU-SIM-013
#[test]
fn an_allys_dwelling_is_worth_nothing_and_the_goal_shares_5_000_000_over_the_dwellings() {
    let rules = rules();
    let weights = [tenths(3), SignedX87::ZERO];
    let record = Record::default();
    let value = |state: &GameState, imps| {
        let (mut on_map, details) = red(state);
        on_map.army = army(&[(0, imps)]);
        let hero = (on_map, details);
        ask(state, &rules, &hero, (&record, &weights), |a| {
            dwelling_value(a, HUT, (0, HUT_AT))
        })
    };
    // Blue's own on red's team: 0; on its own team, the fight and the purchase.
    let ally = game(&rules, 0, |s| {
        s.map.objects[HUT].owner = Some(BLUE);
        s.players[1].team = 0;
    });
    assert_eq!(value(&ally, 300), 0);
    let enemy = game(&rules, 0, |s| s.map.objects[HUT].owner = Some(BLUE));
    let plain = value(&enemy, 300);
    assert!(plain > 0);
    // To flag every dwelling, the map's one (its imps of `t:town`): the whole must, for red (a
    // human) and not for a computer alone on its team; an own one none.
    let goal = |edit: fn(&mut GameSetup)| {
        game(&rules, 0, |s| {
            s.map.objects[HUT].owner = Some(BLUE);
            s.victory = special(Goal::Dwellings);
            edit(s);
        })
    };
    assert_eq!(value(&goal(|_| {}), 300), plain + MUST);
    assert_eq!(value(&goal(|s| s.players[0].human = false), 300), plain);
    let own = goal(|s| s.map.objects[HUT].owner = Some(RED));
    let bought = value(
        &game(&rules, 0, |s| s.map.objects[HUT].owner = Some(RED)),
        300,
    );
    assert_eq!(value(&own, 300), bought);
    // A second dwelling halves the share; a dwelling of factionless creatures has none.
    let two = goal(|s| {
        let mut second = s.map.objects[HUT].clone();
        second.anchor = Pos::new(3, 3, 0);
        s.map.objects.push(second);
    });
    assert_eq!(value(&two, 300), plain + MUST / 2);
    let neutral = rules_edited(
        (40, 4),
        |core, _| {
            // A creature without a faction, keyed for the battle part's fourth row.
            let mut wisp = core.creatures[0].clone();
            wisp.key = key("t:elf");
            wisp.info.faction = None;
            core.creatures.push(wisp);
        },
        |part| {
            let hut = part.object_types.iter_mut().find(|t| t.key == key("t:hut"));
            if let Some(ObjectKindDef::Dwelling { creatures, .. }) = hut.map(|t| &mut t.kind) {
                creatures[0] = key("t:elf");
            }
        },
    );
    let state = game(&neutral, 0, |s| {
        s.map.objects[HUT].owner = Some(BLUE);
        s.victory = special(Goal::Dwellings);
    });
    let (mut on_map, details) = red(&state);
    on_map.army = army(&[(0, 300)]);
    let hero = (on_map, details);
    let factionless = ask(&state, &neutral, &hero, (&record, &weights), |a| {
        dwelling_value(a, HUT, (0, HUT_AT))
    });
    let state = game(&neutral, 0, |s| s.map.objects[HUT].owner = Some(BLUE));
    let plain = ask(&state, &neutral, &hero, (&record, &weights), |a| {
        dwelling_value(a, HUT, (0, HUT_AT))
    });
    assert_eq!(factionless, plain);
}

// covers: CPU-TWN-002, CPU-SIM-013
#[test]
fn a_town_whose_loss_is_the_scenarios_is_worth_5_000_000_more_to_capture() {
    let rules = rules();
    let weights = [tenths(1), tenths(25)];
    let record = Record::default();
    let value = |state: &GameState, town| {
        let (mut on_map, details) = red(state);
        on_map.army = army(&[(0, 300)]);
        let hero = (on_map, details);
        let tile = state.adventure().map().town_entrance(town).unwrap();
        ask(state, &rules, &hero, (&record, &weights), |a| {
            capture_value(a, town, (0, tile))
        })
    };
    // Red a computer, blue (human) loses with its T1.
    let plain = game(&rules, 0, |s| s.players[0].human = false);
    let lost = game(&rules, 0, |s| {
        s.players[0].human = false;
        s.loss = Loss::Town(T1);
    });
    assert_eq!(lost.loss(), Loss::Town(T1));
    assert_eq!(value(&lost, T1), value(&plain, T1) + MUST);
}

/// The town tests' game for a town's value: the sage in T0's garrison, red's hero with 10 imps and
/// the Grail and a Legion part in its backpack; `edit` made to the setup.
fn sage_game(rules: &GameRuleset, edit: impl FnOnce(&mut GameSetup)) -> GameState {
    let mut state = game(rules, 1000, |s| {
        let mut sage = s.heroes[0].clone();
        sage.hero_type = rules.core().hero_type_by_key("t:sage");
        sage.pos = Pos::new(1, 1, 0);
        sage.army = h3_game_army(&army(&[(1, 2)]));
        s.heroes.push(sage);
        edit(s);
    });
    let enter = GameCommand::Town(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    let mut events: Vec<GameEvent> = Vec::new();
    apply(&mut state, rules, Actor::Player(RED), enter, &mut events).unwrap();
    state
}

/// `hero`'s town value of `town` with `record`.
fn town_of(
    (state, rules): (&GameState, &GameRuleset),
    hero: &(HeroOnMap, HeroDetails),
    record: &Record,
    town: TownId,
) -> i32 {
    let weights = [tenths(3), SignedX87::ZERO];
    let tile = Pos::new(1, 1, 0);
    ask(state, rules, hero, (record, &weights), |a| {
        town_value(a, town, (0, tile))
    })
}

/// Red's first hero with 10 imps, `backpack` its backpack.
fn carrier(state: &GameState, backpack: &[ArtifactInstance]) -> (HeroOnMap, HeroDetails) {
    let (mut on_map, mut details) = red(state);
    on_map.army = army(&[(0, 10)]);
    details.backpack = backpack.to_vec();
    (on_map, details)
}

// covers: CPU-TWN-005, CPU-SIM-013
#[test]
fn a_towns_value_reads_the_allies_and_the_goals() {
    let rules = rules();
    let none = Record::default();
    let grail = ArtifactInstance::from(GRAIL);
    let part = ArtifactInstance::from(ArtifactTypeId::from_raw(118));
    // An ally's town: its visit value alone.
    let state = sage_game(&rules, |s| s.players[1].team = 0);
    let hero = carrier(&state, &[]);
    let visit = ask(
        &state,
        &rules,
        &hero,
        (&none, &[tenths(3), SignedX87::ZERO]),
        |a| visit_value(a, T1),
    );
    assert_eq!(town_of((&state, &rules), &hero, &none, T1), visit);
    // The Grail carried to T0, its building free: without a goal its value to red, under the
    // goal to build it in T0 the must (the cap), in another town or any town nothing.
    let at = |goal: Option<Goal>, backpack: &[ArtifactInstance]| {
        let state = sage_game(&rules, |s| {
            if let Some(goal) = goal {
                s.victory = special(goal);
            }
        });
        town_of((&state, &rules), &carrier(&state, backpack), &none, T0)
    };
    let plain = at(None, &[]);
    let with_grail = at(None, &[grail]);
    assert!(with_grail > plain && with_grail < MOST);
    assert_eq!(at(Some(Goal::Grail { town: Some(T0) }), &[grail]), MOST);
    assert_eq!(at(Some(Goal::Grail { town: Some(T1) }), &[grail]), plain);
    assert_eq!(at(Some(Goal::Grail { town: None }), &[grail]), plain);
    // To carry an artifact (7) to T0: the must with it, for red (a human); none to T1, none
    // without it, none for a computer alone on its team.
    let ring = ArtifactInstance::from(ArtifactTypeId::from_raw(7));
    let transport = |town| Goal::Transport {
        artifact: ring.artifact,
        town,
    };
    assert_eq!(at(None, &[ring]), plain);
    assert_eq!(at(Some(transport(T0)), &[ring]), MOST);
    assert_eq!(at(Some(transport(T1)), &[ring]), plain);
    assert_eq!(at(Some(transport(T0)), &[]), plain);
    let computer = sage_game(&rules, |s| {
        s.players[0].human = false;
        s.victory = special(transport(T0));
    });
    let alone = sage_game(&rules, |s| s.players[0].human = false);
    assert_eq!(
        town_of((&computer, &rules), &carrier(&computer, &[ring]), &none, T0),
        town_of((&alone, &rules), &carrier(&alone, &[ring]), &none, T0)
    );
    // A Legion part that is the goal's artifact counts its must as the garrison hero's value.
    assert!(at(None, &[part]) < MOST);
    let carry_part = Goal::Transport {
        artifact: part.artifact,
        town: T1,
    };
    assert_eq!(at(Some(carry_part), &[part]), MOST);
}

// covers: CPU-TWN-005
#[test]
fn a_legion_part_s_worth_to_the_garrison_hero_is_not_the_fair_variant_s() {
    // AI-Q101: the fair variant's visit hands the garrison hero nothing (CPU-TWN-026), so its plan
    // counts on nothing there: the part carried to T0 is worth to it what the town is without one.
    let rules = rules();
    let part = ArtifactInstance::from(ArtifactTypeId::from_raw(118));
    let carry_part = Goal::Transport {
        artifact: part.artifact,
        town: T1,
    };
    let state = sage_game(&rules, |s| s.victory = special(carry_part));
    let (record, weights) = (Record::default(), [tenths(3), SignedX87::ZERO]);
    let value = |fog, backpack: &[ArtifactInstance]| {
        let (on_map, details) = &carrier(&state, backpack);
        let hero = Fighter { on_map, details };
        let reads = Valued::new(&state, &rules, (&record, &weights), hero).under(fog);
        let asked = Asked {
            hero: &reads,
            record: &record,
        };
        town_value(asked, T0, (0, Pos::new(1, 1, 0)))
    };
    let plain = value(SearchFog::Computer, &[]);
    assert!(plain < MOST);
    assert_eq!(value(SearchFog::Computer, &[part]), MOST);
    assert_eq!(value(SearchFog::Human, &[part]), plain);
    assert_eq!(value(SearchFog::Human, &[]), plain);
}

// covers: CPU-TWN-005, CPU-SIM-013
#[test]
fn the_town_to_capture_is_a_must_while_threatened_and_for_a_hero_not_the_strongest() {
    let rules = rules();
    let none = Record::default();
    let threatened = Record {
        towns: vec![(T0, 1)],
        ..Record::default()
    };
    // Red (a computer, else the build drops the goal) must keep its T0 from blue; a second hero
    // of red's on (3, 3).
    let state = |difficulty, goal: Goal, second: bool| {
        sage_game(&rules, |s| {
            s.difficulty = difficulty;
            s.players[0].human = false;
            s.victory = special(goal);
            if second {
                let mut other = s.heroes[0].clone();
                other.pos = Pos::new(1, 3, 0);
                s.heroes.push(other);
            }
        })
    };
    let capture = state(1, Goal::Capture(T0), false);
    assert_eq!(capture.victory(), special(Goal::Capture(T0)));
    let other = state(1, Goal::Capture(T1), false);
    let alone = carrier(&capture, &[]);
    let plain = town_of((&other, &rules), &carrier(&other, &[]), &none, T0);
    assert!(plain < MOST);
    // Threatened: the must in place of the share over the towns.
    assert_eq!(town_of((&capture, &rules), &alone, &threatened, T0), MOST);
    let shared = town_of((&other, &rules), &carrier(&other, &[]), &threatened, T0);
    assert_eq!(shared, plain + 2_500_000);
    // Not threatened, one hero: nothing more.
    assert_eq!(town_of((&capture, &rules), &alone, &none, T0), plain);
    // Two heroes above Easy, each asked with its primary skills at 40 (past the sage's sum and a
    // quarter): the must for the one not the strongest (the state's sums equal: the later in the
    // list), none for the strongest, none on Easy, none for another goal.
    let strong = |state: &GameState, id: HeroId| {
        let on_map = state.adventure().hero(id).unwrap().clone();
        let mut details = state.hero(id).unwrap().clone();
        details.primary = [40, 40, 40, 40];
        (on_map, details)
    };
    let pair = state(1, Goal::Capture(T0), true);
    let list = pair.adventure().hero_list(RED);
    assert_eq!(list.len(), 2);
    assert_eq!(
        town_of((&pair, &rules), &strong(&pair, list[0]), &none, T0),
        MOST
    );
    let strongest = town_of((&pair, &rules), &strong(&pair, list[1]), &none, T0);
    assert!(strongest < MOST);
    let easy = state(0, Goal::Capture(T0), true);
    let first = easy.adventure().hero_list(RED)[0];
    assert!(town_of((&easy, &rules), &strong(&easy, first), &none, T0) < MOST);
    let elsewhere = state(1, Goal::Capture(T1), true);
    let first = elsewhere.adventure().hero_list(RED)[0];
    assert!(town_of((&elsewhere, &rules), &strong(&elsewhere, first), &none, T0) < MOST);
    // The first hero the stronger in the state: it is the strongest, the later one not.
    let first_strong = sage_game(&rules, |s| {
        s.players[0].human = false;
        s.victory = special(Goal::Capture(T0));
        s.heroes[0].details.primary = Some([20, 20, 20, 20]);
        let mut other = s.heroes[0].clone();
        other.pos = Pos::new(1, 3, 0);
        other.details.primary = Some([1, 1, 1, 1]);
        s.heroes.push(other);
    });
    let list = first_strong.adventure().hero_list(RED);
    let asked = |at: usize| {
        town_of(
            (&first_strong, &rules),
            &strong(&first_strong, list[at]),
            &none,
            T0,
        )
    };
    assert!(asked(0) < MOST);
    assert_eq!(asked(1), MOST);
    // A garrison hero whose primary sum and a quarter reaches the hero's holds it: none.
    let list = pair.adventure().hero_list(RED);
    let sage = pair.adventure().town_hero(T0).unwrap();
    let sage_sum = i32::from(primary_sum_of(pair.hero(sage.id).unwrap(), rules.core()));
    let mut weak = strong(&pair, list[0]);
    weak.1.primary = [0, 0, 1, 1];
    let own = i32::from(primary_sum_of(&weak.1, rules.core()));
    assert!(sage_sum * 5 / 4 >= own, "{sage_sum} {own}");
    assert!(town_of((&pair, &rules), &weak, &none, T0) < MOST);
}
