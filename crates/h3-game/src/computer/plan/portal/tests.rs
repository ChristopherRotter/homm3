//! Town Portal's answer (E31 T6c2b, AI-Q80; CPU-PLN-011) on two fixtures: the jumps'
//! (`plan::tests::jump_rules`: no town, `t:portal` bound, Cursed Ground) for the spell's test, the
//! price and the ground; the town fixture's (`town::tests`: a 4 × 4 map, red's T0 on (1, 1),
//! blue's T1 on (3, 0), red's hero on (0, 0)) with `t:portal` bound as Town Portal for the
//! nearest town below Advanced (the walk's node: `walk::tests`). Without AI-QUIRK-1's flag (or
//! for a human seat) the answer is narrowed to the human's cast; with it (E09 T92c, TWN-TPT-004)
//! it is the search's own.

use alloc::vec;
use core::num::NonZeroU16;

use h3_adventure::search::SearchPortal;
use h3_adventure::{
    AdventureSpell, AdventureSpellDef, ObjectSetup, Pos, Scenery, SearchFog, SearchMode,
    SpellParams, TileMask,
};
use h3_content::{HeroEffectDef, SecondarySkillDef, SpellCategory, SpellDef, SpellId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{HeroChange, HeroDetails};
use h3_kernel::{Rng, StreamId};

use super::{answer, destination};
use crate::computer::fight::Fighter;
use crate::computer::plan::reach::jumps;
use crate::computer::plan::tests::{jump_rules, spell};
use crate::computer::turn::{self, planning};
use crate::tests::{key, setup};
use crate::{GameRuleset, GameSetup, GameState};

pub(in crate::computer) const RED: PlayerId = PlayerId::new(0);
pub(in crate::computer) const BLUE: PlayerId = PlayerId::new(1);
pub(in crate::computer) const HERO: HeroId = HeroId::new(0);
pub(in crate::computer) const T0: TownId = TownId::new(0);
pub(in crate::computer) const T1: TownId = TownId::new(1);
/// T0's and T1's entrances.
pub(in crate::computer) const T0_ENTRANCE: Pos = Pos::new(1, 1, 0);
pub(in crate::computer) const T1_ENTRANCE: Pos = Pos::new(3, 0, 0);
/// Beside T1's entrance: T1 nearer than T0 (1 against 4).
pub(in crate::computer) const BESIDE_T1: Pos = Pos::new(3, 1, 0);

/// The town fixture's rules with `t:portal` (an adventure spell of air, level 4, 3 spell points,
/// 2 at Expert) bound as Town Portal with the original's points (300, 200 at Expert) and
/// `t:air_magic` (the air school's mastery, 1 to 3); AI-QUIRK-1's flag off (the fixed side: the
/// engine's cast the human's).
pub(in crate::computer) fn portal_rules() -> GameRuleset {
    portal_rules_with(false)
}

/// [`portal_rules`] with AI-QUIRK-1's flag on when `slips` (`computer::tests::with_slips`): a
/// computer red's cast the original computer's jump (TWN-TPT-004, E09 T92c).
pub(in crate::computer) fn portal_rules_with(slips: bool) -> GameRuleset {
    let mut core = crate::town::tests::towns_core_pack(false);
    if slips {
        crate::computer::tests::with_slips(&mut core);
    }
    core.spells.push(SpellDef {
        key: key("t:portal"),
        name: "Portal".into(),
        category: SpellCategory::Adventure,
        level: 4,
        schools: vec![key("t:air")],
        cost: [3, 3, 3, 2],
        power: 0,
        effect: [0; 4],
        granted_by_name_only: false,
    });
    core.skills.push(SecondarySkillDef {
        key: key("t:air_magic"),
        name: "Air".into(),
        levels: [1, 2, 3].map(|level| {
            vec![HeroEffectDef::SchoolMastery {
                school: key("t:air"),
                level,
            }]
        }),
    });
    let towns = crate::town::tests::town_pack(false);
    crate::town::tests::rules_with_adventure(core, &towns, |pack| {
        pack.spells = vec![AdventureSpellDef {
            spell: key("t:portal"),
            effect: AdventureSpell::TownPortal,
        }];
        pack.params.as_mut().unwrap().spells = Some(SpellParams {
            door_points: [300, 300, 300, 200],
            portal_points: [300, 300, 300, 200],
            target_range: [9, 8],
            boats_most: NonZeroU16::new(64).unwrap(),
            visions_min_radius: 3,
        });
    })
}

/// The spell `t:portal` of `rules`.
pub(in crate::computer) fn portal(rules: &GameRuleset) -> SpellId {
    spell(rules, "t:portal")
}

/// The town fixture on `rules` with `edit` made to the setup: red a computer player, its hero
/// knowing Town Portal at `mastery` (0 without Air Magic) with 100 spell points.
pub(in crate::computer) fn portal_game(
    rules: &GameRuleset,
    mastery: u8,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = crate::town::tests::towns_setup(rules);
    setup.players[0].human = false;
    let air = rules.core().skill_by_key("t:air_magic").unwrap();
    let details = &mut setup.heroes[0].details;
    details.spells = Some(vec![portal(rules)]);
    details.skills = Some(if mastery == 0 {
        vec![]
    } else {
        vec![(air, mastery)]
    });
    edit(&mut setup);
    let mut state = GameState::new(rules, &setup, 9).unwrap();
    let points = HeroChange::SetSpellPoints(100);
    state.change_hero(rules.core(), HERO, None, points, &mut crate::NoopSink);
    state
}

/// A second level, the first's copy, with T1 red's on it at (3, 0).
pub(in crate::computer) fn two_levels(setup: &mut GameSetup) {
    setup.map.levels = 2;
    let level = setup.map.tiles.clone();
    setup.map.tiles.extend(level);
    setup.map.objects[1].anchor = Pos::new(3, 0, 1);
    setup.map.objects[1].owner = Some(RED);
}

/// Town Portal's answer for red's hero on `state` with its details `edit`ed, as the planner's
/// jumps give it.
fn portal_of(
    state: &GameState,
    rules: &GameRuleset,
    edit: impl FnOnce(&mut HeroDetails),
) -> Option<SearchPortal> {
    let on_map = state.adventure().hero(HERO).unwrap();
    let mut details = state.hero(HERO).unwrap().clone();
    edit(&mut details);
    let hero = Fighter {
        on_map,
        details: &details,
    };
    jumps(state, rules, (hero, false)).portal
}

/// A ground of type `k` lying on `tile`.
fn ground(rules: &GameRuleset, k: &str, tile: Pos) -> ObjectSetup {
    ObjectSetup {
        blocked: TileMask::default(),
        visitable: TileMask::default(),
        drawn: TileMask::from_bits(1),
        scenery: Scenery::Other,
        ..crate::computer::objects::tests::object(rules, k, tile)
    }
}

// covers: CPU-PLN-007, CPU-PLN-011
#[test]
fn town_portal_is_a_jump_castable_as_the_search_tests_it_priced_by_its_mastery() {
    let rules = jump_rules(64);
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    let air = rules.core().skill_by_key("t:air_magic").unwrap();
    let knows = |mana: u16, level: u8| {
        let spells = vec![spell(&rules, "t:portal")];
        move |d: &mut HeroDetails| {
            d.spells = spells;
            d.mana = mana;
            d.skills = if level == 0 {
                vec![]
            } else {
                vec![(air, level)]
            };
        }
    };
    let offered = |mastery, price| Some(SearchPortal { mastery, price });
    // Not known: none.
    assert_eq!(portal_of(&state, &rules, |_| {}), None);
    // Its cost (3) plus 20 within the mana; a point short, none.
    assert_eq!(portal_of(&state, &rules, knows(23, 0)), offered(0, 300));
    assert_eq!(portal_of(&state, &rules, knows(22, 0)), None);
    // From Advanced 300 points too; at Expert 200, for 2 + 20 spell points.
    assert_eq!(portal_of(&state, &rules, knows(23, 2)), offered(2, 300));
    assert_eq!(portal_of(&state, &rules, knows(22, 3)), offered(3, 200));
    // On Cursed Ground (spells to level 1; the portal's 4) a human red's cast is refused whatever
    // the points, where the original's walk jumps: none at any mastery (AI-Q80). A computer red's
    // is the walk's jump under AI-QUIRK-1's flag (TWN-TPT-004): offered.
    let mut cursed = setup();
    cursed
        .map
        .objects
        .push(ground(&rules, "t:cursed_ground", Pos::new(0, 0, 0)));
    let mut computer = cursed.clone();
    let cursed = GameState::new(&rules, &cursed, 7).unwrap();
    assert_eq!(portal_of(&cursed, &rules, knows(23, 0)), None);
    assert_eq!(portal_of(&cursed, &rules, knows(22, 3)), None);
    computer.players[0].human = false;
    let computer = GameState::new(&rules, &computer, 7).unwrap();
    assert_eq!(portal_of(&computer, &rules, knows(23, 0)), offered(0, 300));
    assert_eq!(portal_of(&computer, &rules, knows(22, 3)), offered(3, 200));
}

// covers: CPU-PLN-011
#[test]
fn below_advanced_the_jump_is_offered_where_the_engine_s_nearest_town_is_the_search_s() {
    let rules = portal_rules();
    let at = |state: &GameState, mastery: u8| {
        let hero = state.adventure().hero(HERO).unwrap();
        answer(state, &rules, (hero, false), (portal(&rules), mastery))
    };
    let offered = |mastery| {
        Some(SearchPortal {
            mastery,
            price: 300,
        })
    };
    // Red's T0 the nearest town of its team for both.
    let own = portal_game(&rules, 0, |_| {});
    assert_eq!(at(&own, 0), offered(0));
    assert_eq!(
        destination(&own, &rules, RED, Pos::new(0, 0, 0)),
        Some((T0, T0_ENTRANCE))
    );
    // Beside blue's T1, an enemy's town: T0 still the engine's.
    let beside = portal_game(&rules, 0, |s| s.heroes[0].pos = BESIDE_T1);
    assert_eq!(at(&beside, 1), offered(1));
    // Blue red's ally: the engine's nearest town of the team is T1, the search's T0 (the owner's
    // alone): none below Advanced; from Advanced the cast names T0.
    let allied = portal_game(&rules, 0, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    assert_eq!(
        destination(&allied, &rules, RED, BESIDE_T1),
        Some((T1, T1_ENTRANCE))
    );
    assert_eq!(
        destination(&allied, &rules, BLUE, BESIDE_T1),
        Some((T1, T1_ENTRANCE))
    );
    assert_eq!(at(&allied, 1), None);
    assert_eq!(at(&allied, 2), offered(2));
    // T1 red's on the level below, nearer by dx² + dy²: the engine's (the level ignored), not the
    // search's (the hero's level alone): none below Advanced.
    let below = portal_game(&rules, 0, |s| {
        two_levels(s);
        s.heroes[0].pos = BESIDE_T1;
    });
    let under = Pos::new(3, 0, 1);
    assert_eq!(
        destination(&below, &rules, RED, BESIDE_T1),
        Some((T1, under))
    );
    assert_eq!(at(&below, 0), None);
    assert_eq!(
        at(&below, 3),
        Some(SearchPortal {
            mastery: 3,
            price: 200
        })
    );
    // Both towns red's, from (2, 1): T0 the nearer (1 against 2) for both.
    let both = portal_game(&rules, 0, |s| {
        s.map.objects[1].owner = Some(RED);
        s.heroes[0].pos = Pos::new(2, 1, 0);
    });
    assert_eq!(
        destination(&both, &rules, RED, Pos::new(2, 1, 0)),
        Some((T0, T0_ENTRANCE))
    );
    assert_eq!(at(&both, 0), offered(0));
}

// covers: CPU-PLN-011, TWN-TPT-004
#[test]
fn the_fair_variant_is_offered_a_jump_only_where_a_human_s_cast_goes_there() {
    // AI-Q101: with or without the slips, on a computer's seat or a human's, the fair variant's
    // answer is the human's cast's: none on Cursed Ground, none out of an anti-magic garrison,
    // none below Advanced where the team's nearest town (an ally's, or red's on the other level)
    // is not the search's; the points are the walk's. The faithful one's on a computer's seat with
    // the slips is every jump.
    for (slips, human) in [(true, false), (true, true), (false, false), (false, true)] {
        let rules = portal_rules_with(slips);
        let state = |edit: &dyn Fn(&mut GameSetup)| {
            portal_game(&rules, 0, |s| {
                s.players[0].human = human;
                s.heroes[0].pos = BESIDE_T1;
                edit(s);
            })
        };
        let at = |state: &GameState, fair: bool, mastery: u8| {
            let hero = state.adventure().hero(HERO).unwrap();
            answer(state, &rules, (hero, fair), (portal(&rules), mastery)).map(|jump| jump.price)
        };
        let open = slips && !human;
        let faithful = |none: bool| (open || !none).then_some(300);
        // T0 the nearest town of red's team: offered to both at every mastery.
        let own = state(&|_| {});
        for fair in [false, true] {
            let prices = [0, 1, 2, 3].map(|mastery| at(&own, fair, mastery));
            assert_eq!(prices, [Some(300), Some(300), Some(300), Some(200)]);
        }
        let allied = state(&|s| s.players[1].team = 0);
        let below = state(&two_levels);
        for elsewhere in [&allied, &below] {
            for (mastery, none) in [(0, true), (1, true), (2, false)] {
                let case = (slips, human, mastery);
                let price = at(elsewhere, true, mastery);
                assert_eq!(price, (!none).then_some(300), "{case:?}");
                assert_eq!(at(elsewhere, false, mastery), faithful(none), "{case:?}");
            }
        }
    }
    // The hero's ground, at any mastery (the jumps' rules: they hold both grounds).
    let rules = jump_rules(64);
    let on = |object: ObjectSetup| {
        let mut computer = setup();
        computer.players[0].human = false;
        computer.map.objects.push(object);
        GameState::new(&rules, &computer, 7).unwrap()
    };
    let here = Pos::new(0, 0, 0);
    let cursed = on(ground(&rules, "t:cursed_ground", here));
    let garrison = on(ObjectSetup {
        holds: h3_adventure::Holds::Garrison {
            army: vec![],
            removable: true,
        },
        owner: Some(RED),
        ..crate::computer::objects::tests::object(&rules, "t:anti_garrison", here)
    });
    for state in [&cursed, &garrison] {
        let hero = state.adventure().hero(HERO).unwrap();
        let spell = spell(&rules, "t:portal");
        for mastery in 0..=3 {
            assert_eq!(answer(state, &rules, (hero, true), (spell, mastery)), None);
            assert!(answer(state, &rules, (hero, false), (spell, mastery)).is_some());
        }
    }
}

// covers: CPU-PLN-011, CPU-TWN-005, CPU-TRN-007
#[test]
fn a_hero_s_planning_searches_with_its_variant_s_jumps() {
    // An ally's town the team's nearest: the turn's planning and the walk's replan offer the jump
    // to the faithful variant alone (AI-Q101).
    let rules = portal_rules_with(true);
    let state = portal_game(&rules, 1, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    let hero = state.adventure().hero(HERO).unwrap();
    let mut rng = Rng::for_stream(9, StreamId::seat(0));
    let turn = turn::start(&state, &rules, RED, None, &mut rng);
    for mode in [SearchMode::Plan, SearchMode::Replan] {
        for (fog, offered) in [(SearchFog::Computer, true), (SearchFog::Human, false)] {
            let marks = (&[][..], mode, fog);
            let jump = planning(&state, &rules, &turn, hero, marks, |p| {
                p.jumps.portal.is_some()
            });
            assert_eq!(jump, Some(offered), "{mode:?} {fog:?}");
        }
    }
}

// covers: CPU-PLN-011, TWN-TPT-004
#[test]
fn with_the_slips_a_computer_s_jump_is_the_search_s_wherever_it_lands() {
    // E09 T92c: under AI-QUIRK-1's flag the engine's cast for a computer red is the original
    // computer's jump to its own nearest town on the hero's level: every jump the search offers.
    // The cases the fixed side leaves out (an ally's town nearer, red's town on the other level
    // nearer) are offered, the engine's destination the search's T0; a human red keeps the human's.
    let rules = portal_rules_with(true);
    let at = |state: &GameState, mastery: u8| {
        let hero = state.adventure().hero(HERO).unwrap();
        answer(state, &rules, (hero, false), (portal(&rules), mastery))
    };
    let offered = |mastery| {
        Some(SearchPortal {
            mastery,
            price: 300,
        })
    };
    let allied = portal_game(&rules, 0, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    assert_eq!(at(&allied, 1), offered(1));
    assert_eq!(
        destination(&allied, &rules, RED, BESIDE_T1),
        Some((T0, T0_ENTRANCE))
    );
    let below = portal_game(&rules, 0, |s| {
        two_levels(s);
        s.heroes[0].pos = BESIDE_T1;
    });
    assert_eq!(at(&below, 0), offered(0));
    assert_eq!(
        destination(&below, &rules, RED, BESIDE_T1),
        Some((T0, T0_ENTRANCE))
    );
    let human = portal_game(&rules, 0, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
        s.players[0].human = true;
    });
    assert_eq!(at(&human, 1), None);
    assert_eq!(
        destination(&human, &rules, RED, BESIDE_T1),
        Some((T1, T1_ENTRANCE))
    );
}
