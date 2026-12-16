//! Tests of Visions' monster query (ADV-INF-006; E12 T31, increment 3's design note §44, E12
//! decisions 17 and 18): the hero's own, a monster the viewer sees on the tile, the hero's reach
//! holding it at each level, strictly and on its level; the count as it stands and the visit's
//! first answer with its price, the Easy raise left out under `ADV-QUIRK-82` in `faithful` and
//! kept off it.

use h3_content::{ContentPack, SpellCategory, SpellDef, SpellId, SpellSchoolDef};
use h3_heroes::PrimarySkill;

use core::num::NonZeroU16;
use std::vec;

use super::answers::{diplomat, monster_at, priced, set_aggression, set_never_flees, store, walk};
use super::*;
use crate::command::AdventureEvent;
use crate::ruleset::{AdventurePack, AdventureSpell, AdventureSpellDef, SpellParams};
use crate::state::Cast;
use crate::testing::{PEASANT, PIKEMAN, WOLF, hero_at, key, movement_rules_with, stream, world};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(1);

/// The hero's tile.
const SEER: Pos = Pos::new(5, 5, 0);
/// A tile beside it, held by every reach of radius 3.
const NEAR: Pos = Pos::new(6, 4, 0);

/// [`priced`]'s creatures and Diplomacy under `faithful` (`ADV-QUIRK-82` on) or `strict`, Visions
/// bound to the core's one spell (its effect the original's 1, 1, 2, 3; a least radius of 3) and
/// the wolf its Visions creature (the Rogue's part; its AI value 0).
fn rules(faithful: bool) -> Rules {
    movement_rules_with(
        faithful,
        16,
        |core: &mut ContentPack| {
            priced(core);
            core.spell_schools = vec![SpellSchoolDef {
                key: key("t:air"),
                name: "Air".into(),
                protection_rank: 0,
            }];
            core.spells = vec![SpellDef {
                key: key("t:visions"),
                name: "Visions".into(),
                category: SpellCategory::Adventure,
                level: 2,
                schools: vec![key("t:air")],
                cost: [4, 4, 4, 4],
                power: 0,
                effect: [1, 1, 2, 3],
                granted_by_name_only: false,
            }];
        },
        |part: &mut AdventurePack| {
            part.spells = vec![AdventureSpellDef {
                spell: key("t:visions"),
                effect: AdventureSpell::Visions,
            }];
            part.visions = vec![key("t:wolf")];
            part.params.as_mut().unwrap().spells = Some(SpellParams {
                door_points: [300, 300, 300, 200],
                portal_points: [300, 300, 300, 200],
                target_range: [9, 8],
                boats_most: NonZeroU16::new(64).unwrap(),
                visions_min_radius: 3,
            });
        },
    )
}

/// Ten pikemen on `at` (blocking and visited there), with a treasure of 500 gold.
fn pikemen_on(at: Pos) -> ObjectSetup {
    ObjectSetup {
        anchor: at,
        ..monster_at(0, 0, PIKEMAN, 10)
    }
}

/// Two 12 × 12 levels of grass with `objects`, red's hero 1 on [`SEER`] with `army` (by slot from
/// 0), on `difficulty`; the hero explores the tiles within 5 of it.
fn state(
    rules: &Rules,
    objects: Vec<ObjectSetup>,
    army: &[(CreatureTypeId, u32)],
    difficulty: u8,
) -> AdventureState {
    let rows = vec!["gggggggggggg"; 24];
    let mut setup = world(&rows, 2, vec![hero_at(1, 0, SEER, &[PEASANT])]);
    setup.heroes[0].army = army
        .iter()
        .zip(0..)
        .map(|(&(creature, count), slot)| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect();
    setup.map.objects = objects;
    setup.difficulty = difficulty;
    crate::testing::started(rules, &setup).unwrap()
}

/// Ten pikemen on [`NEAR`] (object index 0) with `aggression`, the hero with `army` and a wolf
/// (Expert, a Rogue without a cast), on Normal.
fn beside(rules: &Rules, army: &[(CreatureTypeId, u32)], aggression: i8) -> AdventureState {
    let mut army = army.to_vec();
    army.push((WOLF, 1));
    let mut s = state(rules, vec![pikemen_on(NEAR)], &army, 1);
    set_aggression(&mut s, 0, aggression);
    s
}

/// What `viewer` is shown of the monster on `at` by [`HERO`] with the store `heroes`.
fn glance(
    rules: &Rules,
    s: &AdventureState,
    heroes: &[Arc<HeroDetails>],
    (viewer, at): (PlayerId, Pos),
) -> Option<MonsterGlance> {
    s.monster_glance((&rules.0, &rules.1, heroes), viewer, (HERO, at))
}

/// Red's hero 1 casts Visions at `mastery`, as the game does after its checks.
fn cast(rules: &Rules, s: &mut AdventureState, heroes: &[Arc<HeroDetails>], mastery: u8) {
    let cast = Cast {
        spell: SpellId::from_raw(0),
        effect: AdventureSpell::Visions,
        mastery,
        target: None,
    };
    let made = s.apply_cast(
        (&rules.0, &rules.1, heroes),
        (RED, HERO),
        cast,
        &mut stream(),
        &mut Vec::<AdventureEvent>::new(),
    );
    assert_eq!(made, Ok(()));
}

/// The store with [`HERO`]'s Power at `power` and no Diplomacy.
fn powerful(power: u8) -> Vec<Arc<HeroDetails>> {
    let mut details = (*diplomat(0)).clone();
    details.primary[PrimarySkill::Power.index()] = power;
    store(Arc::new(details))
}

// covers: ADV-INF-006, ADV-INF-005
#[test]
fn a_monster_in_reach_is_shown_at_each_level_and_without_one_not() {
    // `monster_popup` 0x417150: the selected hero with a level (0 to 3) and the monster in its
    // reach. 100 peasants against ten pikemen of aggression 0 on Normal: C = 0, so they join.
    let rules = rules(true);
    let heroes = store(diplomat(0));
    let shown = Some(MonsterGlance {
        count: 10,
        answer: GlanceAnswer::Join,
    });
    let mut s = state(&rules, vec![pikemen_on(NEAR)], &[(PEASANT, 100)], 1);
    set_aggression(&mut s, 0, 0);
    // No cast and no Visions creature: no level, nothing shown.
    assert_eq!(glance(&rules, &s, &heroes, (RED, NEAR)), None);
    for mastery in 0..4 {
        cast(&rules, &mut s, &heroes, mastery);
        assert_eq!(glance(&rules, &s, &heroes, (RED, NEAR)), shown, "{mastery}");
    }
    // The wolf stands for the Rogue: Expert without a cast.
    let s = beside(&rules, &[(PEASANT, 100)], 0);
    assert_eq!(glance(&rules, &s, &heroes, (RED, NEAR)), shown);
}

// covers: ADV-INF-006
#[test]
fn the_reach_holds_the_monster_strictly_on_the_heros_level() {
    // `hero_visions_reach` 0x4E5E10: radius 3 (Power 1, the least radius), dx² + dy² strictly
    // below 9, on the hero's level; every tile here explored but the far one.
    let rules = rules(true);
    let heroes = store(diplomat(0));
    let shown = |at: Pos| {
        let mut s = state(
            &rules,
            vec![pikemen_on(at)],
            &[(PEASANT, 100), (WOLF, 1)],
            1,
        );
        set_aggression(&mut s, 0, 0);
        let (grid, _) = s.explored_mut(RED);
        grid.set(at, true);
        glance(&rules, &s, &heroes, (RED, at)).is_some()
    };
    assert!(shown(Pos::new(7, 7, 0)));
    assert!(shown(Pos::new(3, 6, 0)));
    // On the radius, either side: not held.
    assert!(!shown(Pos::new(8, 5, 0)));
    assert!(!shown(Pos::new(5, 2, 0)));
    // The other level, under the hero and beside it, explored by hand: not held.
    assert!(!shown(Pos::new(5, 5, 1)));
    assert!(!shown(Pos::new(6, 4, 1)));
}

// covers: ADV-INF-006, ADV-FOG-006
#[test]
fn only_a_monster_the_viewer_sees_on_the_tile_by_its_own_hero_is_shown() {
    // Power 10 at Expert: a radius of 30 holds the whole level. A monster on (11, 11) is neither
    // explored nor on the fringe: not shown; on the fringe (a neighbour explored) or explored,
    // shown, as the viewer's observation shows a monster (E08 decision 40).
    let rules = rules(true);
    let heroes = powerful(10);
    let far = Pos::new(11, 11, 0);
    let mut s = state(
        &rules,
        vec![pikemen_on(far)],
        &[(PEASANT, 100), (WOLF, 1)],
        1,
    );
    set_aggression(&mut s, 0, 0);
    assert!(!s.is_explored(RED, far) && !s.is_explored(RED, Pos::new(10, 10, 0)));
    assert_eq!(glance(&rules, &s, &heroes, (RED, far)), None);
    s.explored_mut(RED).0.set(Pos::new(10, 10, 0), true);
    assert!(glance(&rules, &s, &heroes, (RED, far)).is_some());
    s.explored_mut(RED).0.set(far, true);
    assert!(glance(&rules, &s, &heroes, (RED, far)).is_some());
    // Another viewer's query by red's hero, a hero not on the map, a tile without a monster (an
    // explored one, in reach), a tile with another object visited there and a tile off the map:
    // none alike.
    assert_eq!(glance(&rules, &s, &heroes, (BLUE, far)), None);
    let other = s.monster_glance((&rules.0, &rules.1, &heroes), RED, (HeroId::new(7), far));
    assert_eq!(other, None);
    assert_eq!(glance(&rules, &s, &heroes, (RED, NEAR)), None);
    assert_eq!(glance(&rules, &s, &heroes, (RED, Pos::new(12, 0, 0))), None);
    let pile = ObjectSetup {
        anchor: NEAR,
        object_type: Some(GOLD_PILE),
        monster: None,
        ..monster_at(0, 0, PIKEMAN, 1)
    };
    let s = state(&rules, vec![pile], &[(PEASANT, 100), (WOLF, 1)], 1);
    assert_eq!(s.tile_index(NEAR), Some(0));
    assert_eq!(glance(&rules, &s, &heroes, (RED, NEAR)), None);
}

// covers: ADV-INF-006, ADV-MON-007
#[test]
fn the_answer_is_the_visits_first_with_its_price() {
    // The visit's thresholds (survey E08-battles.md §3.2), as `the_answer_follows_the_aggression_
    // against_the_charisma`: each answer of the query is the offer the visit then makes (a fight
    // none), off Easy.
    let rules = rules(true);
    let check = |army: &[(CreatureTypeId, u32)], aggression, details, never_flees: bool| {
        let heroes = store(details);
        let mut s = beside(&rules, army, aggression);
        if never_flees {
            set_never_flees(&mut s, 0);
        }
        let shown = glance(&rules, &s, &heroes, (RED, NEAR)).unwrap();
        assert_eq!(shown.count, 10);
        let offer = walk(&rules, &mut s, &heroes, &[(6, 4)])
            .0
            .offer
            .map(|o| o.kind);
        let visit = match shown.answer {
            GlanceAnswer::Fight => None,
            GlanceAnswer::Flee => Some(OfferKind::Pursue),
            GlanceAnswer::Join => Some(OfferKind::Join),
            GlanceAnswer::JoinForGold { price } => Some(OfferKind::JoinForGold {
                price: vec![(ResourceId::from_raw(1), price)],
            }),
        };
        assert_eq!(offer, visit);
        shown.answer
    };
    // C = 0: M = 1 fights, M = 0 = C joins.
    assert_eq!(
        check(&[(PEASANT, 100)], 1, diplomat(0), false),
        GlanceAnswer::Fight
    );
    assert_eq!(
        check(&[(PEASANT, 100)], 0, diplomat(0), false),
        GlanceAnswer::Join
    );
    // Power 3 000: C = 4; M = 1 joins, M = 2 flees or fights when it never flees, M = 4 = C
    // fights.
    assert_eq!(
        check(&[(PEASANT, 300)], 1, diplomat(0), false),
        GlanceAnswer::Join
    );
    assert_eq!(
        check(&[(PEASANT, 300)], 2, diplomat(0), false),
        GlanceAnswer::Flee
    );
    assert_eq!(
        check(&[(PEASANT, 300)], 2, diplomat(0), true),
        GlanceAnswer::Fight
    );
    assert_eq!(
        check(&[(PEASANT, 300)], 4, diplomat(0), false),
        GlanceAnswer::Fight
    );
    // Power 2 000 with Basic Diplomacy: C = 3, M = 3 joins for 20 gold × 10.
    assert_eq!(
        check(&[(PEASANT, 200)], 3, diplomat(1), false),
        GlanceAnswer::JoinForGold { price: 200 }
    );
}

// covers: ADV-INF-006
#[test]
fn the_count_and_the_price_are_the_monsters_as_it_stands() {
    // A battle left four pikemen on it: the count 4, the price 20 gold × 4; a creature without
    // the price resource joins for 0 (the gnoll's cost is wood).
    let rules = rules(true);
    let heroes = store(diplomat(1));
    let mut s = beside(&rules, &[(PEASANT, 80)], 3);
    s.set_army_left(
        0,
        vec![ArmyStack {
            slot: 0,
            creature: PIKEMAN,
            count: 4,
        }],
    );
    assert_eq!(
        glance(&rules, &s, &heroes, (RED, NEAR)),
        Some(MonsterGlance {
            count: 4,
            answer: GlanceAnswer::JoinForGold { price: 80 },
        })
    );
    let gnolls = ObjectSetup {
        anchor: NEAR,
        ..monster_at(0, 0, crate::testing::GNOLL, 20)
    };
    let mut s = state(&rules, vec![gnolls], &[(PEASANT, 200), (WOLF, 1)], 1);
    set_aggression(&mut s, 0, 3);
    assert_eq!(
        glance(&rules, &s, &heroes, (RED, NEAR)).map(|g| g.answer),
        Some(GlanceAnswer::JoinForGold { price: 0 })
    );
}

// covers: ADV-INF-006
#[test]
fn on_easy_the_answer_leaves_out_the_visits_raise_under_the_quirk() {
    // ADV-QUIRK-82 (A-70, batch MOB-1's row 5): Power 2 000 against ten pikemen (St 2) on Easy.
    // Without Diplomacy: faithful L 0, C 2, so M = 2 = C fights and M = 3 fights; off, the
    // visit's raise L 1, C 3: M = 2 joins and M = 3 joins for gold. With Basic Diplomacy, M = 3:
    // faithful L 1, C 3, for gold; off, L 2, C 4, it joins, as the visit offers either way.
    let answer = |faithful: bool, aggression, details: Arc<HeroDetails>| {
        let rules = rules(faithful);
        let heroes = store(details);
        let mut s = state(
            &rules,
            vec![pikemen_on(NEAR)],
            &[(PEASANT, 200), (WOLF, 1)],
            0,
        );
        set_aggression(&mut s, 0, aggression);
        let shown = glance(&rules, &s, &heroes, (RED, NEAR)).unwrap().answer;
        let offer = walk(&rules, &mut s, &heroes, &[(6, 4)])
            .0
            .offer
            .map(|o| o.kind);
        (shown, offer)
    };
    let gold = GlanceAnswer::JoinForGold { price: 200 };
    let joins = Some(OfferKind::Join);
    let priced = Some(OfferKind::JoinForGold {
        price: vec![(ResourceId::from_raw(1), 200)],
    });
    assert_eq!(
        answer(true, 2, diplomat(0)),
        (GlanceAnswer::Fight, joins.clone())
    );
    assert_eq!(
        answer(false, 2, diplomat(0)),
        (GlanceAnswer::Join, joins.clone())
    );
    assert_eq!(
        answer(true, 3, diplomat(0)),
        (GlanceAnswer::Fight, priced.clone())
    );
    assert_eq!(answer(false, 3, diplomat(0)), (gold, priced));
    assert_eq!(answer(true, 3, diplomat(1)), (gold, joins.clone()));
    assert_eq!(answer(false, 3, diplomat(1)), (GlanceAnswer::Join, joins));
}
