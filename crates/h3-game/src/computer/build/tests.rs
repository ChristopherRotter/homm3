//! Tests of the build choice (E31 T3c) on the town fixtures (`towns::tests::rules_edited`) with a
//! market: the gold (resource 0) and the wood (1), the imp (AI 10, 10 gold, growth 15) and the gog
//! (AI 40, 10 gold and 3 wood, growth 8) of `t:town`'s levels 1 and 2 (the imp's horde grows 3),
//! the imp's upgrade (the
//! core's fourth creature, keyed `t:elf` for the battle part's row; AI 30, 20 gold); `t:town`'s buildings carry the original's ids ([`IDS_OF`]) and gain the
//! Marketplace (14), the imps' upgraded dwelling (37), their horde (18) and upgraded horde (19) and
//! two specials (21, 22);
//! the factions 2 to 7 (no records), the hero classes up to the Necromancer's 9 and its hero
//! `t:necro`. Red's T0 at (1, 1) holds the three
//! guilds, the University and both dwellings; blue's T1 at (3, 0) the Silo and the imps' dwelling;
//! the setup builds each town's Village Hall and forbids its Shipyard (no water).
//! A record with its means equal to its demand weighs the gold 1 and the wood 250 exactly
//! ([`even`]), so a cost's worth is its gold plus 250 times its wood; every number is worked by
//! hand from the reading.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{MarketParamsDef, Pos, SearchFog};
use h3_content::{ContentPack, FactionDef, HeroClassDef, HeroTypeDef};
use h3_kernel::{Rng, StreamId};
use h3_towns::{BuildingDef, BuildingRoles, Dwelling, Horde, TownCommand, TownPack};

use super::*;
use crate::computer::errand::tests::TAIL;
use crate::computer::errand::{Errand, Routine};
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::towns::tests::{built, game, rules_edited};
use crate::computer::trades::tests::{RED, T0, drive, run};
use crate::tests::key;
use crate::{GameCommand, GameSetup};

const T1: TownId = TownId::new(1);
const BLUE: PlayerId = PlayerId::new(1);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// `t:town`'s buildings' original ids by index (the University, 16, has none), then the added
/// Marketplace (17), upgraded dwelling (18), horde (19), upgraded horde (20) and specials (21, 22).
const IDS_OF: [Option<u8>; 23] = [
    Some(10),
    Some(11),
    Some(12),
    Some(13),
    Some(7),
    Some(8),
    Some(9),
    Some(30),
    Some(31),
    Some(26),
    Some(15),
    Some(17),
    Some(6),
    Some(0),
    Some(1),
    Some(2),
    None,
    Some(14),
    Some(37),
    Some(18),
    Some(19),
    Some(21),
    Some(22),
];

/// The record's building of index `at`.
pub(in crate::computer) fn b(at: usize) -> BuildingId {
    BuildingId::from_index(at).unwrap()
}

/// The fixture's rules with `more` made to the packs after the fixture's own edits.
pub(in crate::computer) fn rules_with(
    more: impl FnOnce(&mut ContentPack, &mut TownPack),
) -> GameRuleset {
    let edit = |core: &mut ContentPack, towns: &mut TownPack| {
        core.creatures[0].info.cost = vec![(key("t:gold"), 10)];
        core.creatures[1].info.cost = vec![(key("t:gold"), 10), (key("t:wood"), 3)];
        // The imp's upgrade is the core's fourth creature, `t:elf` (the battle part's row).
        let mut imp2 = core.creatures[0].clone();
        imp2.key = key("t:elf");
        imp2.info.ai_value = 30;
        imp2.info.cost = vec![(key("t:gold"), 20)];
        imp2.info.upgrades = vec![];
        core.creatures.push(imp2);
        core.creatures[0].info.upgrades = vec![key("t:elf")];
        core.creatures[0].info.horde_growth = 3;
        for f in 2..=7 {
            core.factions.push(FactionDef {
                key: key(&alloc::format!("t:f{f}")),
                name: "Faction".into(),
                native_terrain: None,
            });
        }
        for c in core.hero_classes.len()..=9 {
            core.hero_classes.push(HeroClassDef {
                key: key(&alloc::format!("t:class{c}")),
                ..core.hero_classes[0].clone()
            });
        }
        core.heroes.push(HeroTypeDef {
            class: key("t:class9"),
            ..core.heroes[1].clone()
        });
        let last = core.heroes.len() - 1;
        core.heroes[last].key = key("t:necro");
        let record = &mut towns.towns[0];
        record.creatures[0].creatures.push(key("t:elf"));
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
        let marketplace = BuildingRoles {
            marketplace: true,
            ..BuildingRoles::default()
        };
        record.buildings.push(building("market", 14, marketplace));
        let upgraded = BuildingRoles {
            dwelling: Some(Dwelling { line: 1, step: 1 }),
            ..BuildingRoles::default()
        };
        record.buildings.push(building("imps2", 37, upgraded));
        let horde = |upgraded| BuildingRoles {
            horde: Some(Horde {
                line: 1,
                step: u8::from(upgraded),
            }),
            ..BuildingRoles::default()
        };
        record.buildings.push(building("horde", 18, horde(false)));
        record.buildings.push(building("horde2", 19, horde(true)));
        record
            .buildings
            .push(building("s21", 23, BuildingRoles::default()));
        record
            .buildings
            .push(building("s22", 24, BuildingRoles::default()));
        for (building, id) in record.buildings.iter_mut().zip(IDS_OF) {
            building.original_id = id;
        }
        for (at, slot) in [(0, 10), (1, 11), (2, 12), (4, 7), (5, 8), (6, 9)] {
            record.buildings[at].slot = Some(slot);
        }
        let gold = |g| (key("t:gold"), g);
        let wood = |w| (key("t:wood"), w);
        let costs: [(usize, Vec<_>); 13] = [
            (0, vec![gold(500)]),
            (1, vec![gold(1000)]),
            (2, vec![gold(2000)]),
            (3, vec![gold(4000)]),
            (4, vec![gold(100), wood(2)]),
            (5, vec![gold(200), wood(2)]),
            (6, vec![gold(300)]),
            (10, vec![gold(30), wood(1)]),
            (11, vec![gold(2000), wood(2)]),
            (17, vec![gold(1000), wood(1)]),
            (18, vec![gold(50)]),
            (19, vec![gold(40)]),
            (20, vec![gold(60)]),
        ];
        for (at, cost) in costs {
            record.buildings[at].cost = cost;
        }
        let requires: [(usize, &[&str]); 9] = [
            (1, &["b0"]),
            (2, &["b1"]),
            (3, &["b2"]),
            (5, &["b4"]),
            (6, &["b5"]),
            (10, &["market"]),
            (18, &["b7"]),
            (19, &["b7"]),
            (20, &["imps2"]),
        ];
        for (at, keys) in requires {
            record.buildings[at].requires = keys.iter().map(|&k| k.into()).collect();
        }
        let upgraded_horde = &mut record.buildings[20];
        upgraded_horde.supersedes = vec!["horde".into()];
        upgraded_horde.forbidden_with = Some("horde".into());
        upgraded_horde.auto_with = vec!["horde".into(), "imps2".into()];
        more(core, towns);
    };
    rules_edited((40, 8), edit, |part| {
        // The five difficulties' starting resources (none): Hard and above too.
        while part.starting_resources.len() < 5 {
            let row = part.starting_resources[0].clone();
            part.starting_resources.push(row);
        }
        let params = part.params.as_mut().unwrap();
        params.army_slots = core::num::NonZeroU8::new(7).unwrap();
        params.market = Some(MarketParamsDef {
            cost: key("t:gold"),
            values: vec![(key("t:gold"), 1), (key("t:wood"), 250)],
            artifact_values: vec![(key("t:gold"), 1), (key("t:wood"), 125)],
            resources: vec![10, 15, 20, 25, 30, 35, 40, 45, 50, 50],
            artifacts: vec![10; 10],
            creatures: vec![10; 10],
        });
    })
}

/// The fixture's rules.
fn rules() -> GameRuleset {
    rules_with(|_, _| {})
}

/// A record weighing the gold 1 and the wood 250 exactly (its means its demand: a factor of 1),
/// with no reserve and the mean weight 50.
pub(in crate::computer) fn even() -> Record {
    Record {
        reserve: vec![0, 0],
        means: vec![1_000, 10],
        demand: vec![1_000, 10],
        markets: 1,
        mean: 50,
        ..Record::default()
    }
}

/// The game on `rules` on `day` (from 1), red given `gold` and `wood`, `edit` made to its setup.
pub(in crate::computer) fn on_day(
    rules: &GameRuleset,
    day: u32,
    (gold, wood): (u32, u32),
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut state = game(rules, gold, edit);
    let mut events: Vec<crate::GameEvent> = Vec::new();
    state.gain(RED, &[(ResourceId::from_raw(1), wood)], &mut events);
    while state.day() < day {
        end_day(&mut state, rules);
    }
    state
}

/// Both players end their turns: the next day starts.
pub(in crate::computer) fn end_day(state: &mut GameState, rules: &GameRuleset) {
    for player in [RED, BLUE] {
        let mut events: Vec<crate::GameEvent> = Vec::new();
        let end = GameCommand::EndTurn;
        crate::apply(state, rules, crate::Actor::Player(player), end, &mut events).unwrap();
    }
}

/// A site of `town` (red's T0 in the state, `t:town`'s record) with `weights` and `excluded`.
fn site<'s>(
    (state, rules): (&'s GameState, &'s GameRuleset),
    town: &'s Town,
    (weights, excluded): (&'s [SignedX87], &'s [bool]),
    threatened: bool,
) -> Site<'s> {
    Site {
        state,
        rules,
        player: RED,
        id: T0,
        town,
        record: &rules.towns().towns()[0],
        inputs: GrowthInputs::NEUTRAL,
        threatened,
        weights,
        mean: 50,
        excluded,
    }
}

/// `t:town`'s town with the buildings of indexes `at` built.
fn town_with(at: &[usize]) -> Town {
    let built = at.iter().fold(BuildingSet::EMPTY, |set, &i| set.with(b(i)));
    Town::new(FactionId::from_raw(0), built, BuildingSet::EMPTY)
}

/// The weights [1, 250].
fn weights(rules: &GameRuleset) -> Vec<SignedX87> {
    even().weights(rules)
}

/// The setup's players: red computer, blue human, on two teams; `difficulty` the game's.
pub(in crate::computer) fn players(difficulty: u8) -> impl FnOnce(&mut GameSetup) {
    move |s: &mut GameSetup| {
        s.difficulty = difficulty;
        s.players[0].human = false;
        s.players[1].human = true;
        s.players[0].team = 0;
        s.players[1].team = 1;
    }
}

// covers: CPU-TWN-007
#[test]
fn a_creature_whose_resource_nets_nothing_in_a_week_is_left_out() {
    let rules = rules();
    let state = on_day(&rules, 1, (0, 0), players(1));
    // No wood income: the gog's 3 wood times its dwelling's 8 nets −24; the gold never counts.
    assert_eq!(trades::income(&state, &rules, RED)[1], 0);
    assert_eq!(excluded(&state, &rules, RED), [false, true, false, false]);
}

// covers: CPU-TWN-007
#[test]
fn on_easy_a_computer_only_team_leaves_out_the_top_level_and_what_passes_the_humans_growth() {
    let rules = rules_with(|core, _| core.creatures[2].info.level = 7);
    // Red's weekly value: 15 imps × 10 + 8 gogs × 40 = 470; blue's with both dwellings too.
    let both = |s: &mut GameSetup| {
        players(0)(s);
        s.towns[1].buildings = built(&[15, 30, 31]);
    };
    let state = on_day(&rules, 1, (0, 0), both);
    assert_eq!(weekly(&state, &rules, RED), 470);
    assert_eq!(weekly(&state, &rules, BLUE), 470);
    // The imp (150 more) and its upgrade (450) pass 470; the cart is of level 7; the gog nets no
    // wood.
    assert_eq!(excluded(&state, &rules, RED), [true, true, true, true]);
    // A human on red's team, or Normal: no handicap.
    let teamed = on_day(&rules, 1, (0, 0), |s| {
        both(s);
        s.players[1].team = 0;
    });
    assert_eq!(excluded(&teamed, &rules, RED), [false, true, false, false]);
    let normal = on_day(&rules, 1, (0, 0), |s| {
        both(s);
        s.difficulty = 1;
    });
    assert_eq!(excluded(&normal, &rules, RED), [false, true, false, false]);
    // Blue's weekly value higher than red's with the imp: the imp stays (150 + 470 ≤ 620).
    let strong = on_day(&rules, 1, (0, 0), |s| {
        both(s);
        s.towns[1].buildings = built(&[15, 30, 31, 37]);
    });
    assert!(
        weekly(&strong, &rules, BLUE) >= 620,
        "{}",
        weekly(&strong, &rules, BLUE)
    );
    assert!(!excluded(&strong, &rules, RED)[0]);
}

// covers: CPU-TWN-008
#[test]
fn the_citadel_and_the_castle_count_one_creature_per_growing_index_from_the_fifth_day() {
    let rules = rules();
    let weights = weights(&rules);
    for (day, value, cost) in [(4, 0, [0, 0]), (5, 50, [20, 3])] {
        let state = on_day(&rules, day, (0, 0), |_| {});
        let town = state.towns().get(T0).unwrap();
        let mut sum = vec![0, 0];
        let at = site((&state, &rules), town, (&weights, &[]), false);
        // Both alike: the imp (10, 10 gold) and the gog (40, 10 gold and 3 wood), one each.
        assert_eq!(value_of(&at, CASTLE, b(6), &mut sum), value, "{day}");
        assert_eq!(sum, cost);
        assert_eq!(castle_value(&at, b(6), &mut [0, 0]), value);
    }
}

// covers: CPU-TWN-008
#[test]
fn without_ai_quirk_1_the_citadel_and_the_castle_count_the_growth_each_adds() {
    // Survey §5.5 #23, the user's fixed side (AI-Q56): the imp grows 15 and the gog 8, the
    // Citadel adds half of each (7, 4), the Castle the rest (8, 4); each from its requirements
    // standing, so a Castle over a bare Fort adds what the Citadel leaves.
    let rules = rules_with(|core, _| crate::computer::tests::without_slips(core));
    let weights = weights(&rules);
    let early = on_day(&rules, 4, (0, 0), |_| {});
    let late = on_day(&rules, 5, (0, 0), |_| {});
    let fort = town_with(&[4, 7, 8]);
    let at = site((&early, &rules), &fort, (&weights, &[]), false);
    assert_eq!(castle_value(&at, b(5), &mut [0, 0]), 0);
    let at = site((&late, &rules), &fort, (&weights, &[]), false);
    let mut cost = vec![0, 0];
    assert_eq!(value_of(&at, CITADEL, b(5), &mut cost), 7 * 10 + 4 * 40);
    assert_eq!(cost, [7 * 10 + 4 * 10, 4 * 3]);
    let mut cost = vec![0, 0];
    assert_eq!(value_of(&at, CASTLE, b(6), &mut cost), 8 * 10 + 4 * 40);
    assert_eq!(cost, [8 * 10 + 4 * 10, 4 * 3]);
    let citadel = town_with(&[4, 5, 7, 8]);
    let at = site((&late, &rules), &citadel, (&weights, &[]), false);
    assert_eq!(castle_value(&at, b(6), &mut [0, 0]), 8 * 10 + 4 * 40);
}

/// [`value`] of `original` (the record's `building`) at `site`, its cost into `cost`.
fn value_of(site: &Site<'_>, original: u8, building: BuildingId, cost: &mut [i32]) -> i32 {
    value(site, original, building, cost)
}

// covers: CPU-TWN-008
#[test]
fn a_halls_value_is_a_week_of_its_gold_unless_threatened() {
    let rules = rules();
    let weights = weights(&rules);
    let state = on_day(&rules, 1, (0, 0), |_| {});
    let town = state.towns().get(T0).unwrap();
    let calm = site((&state, &rules), town, (&weights, &[]), false);
    let week = |original, at| value_of(&calm, original, b(at), &mut [0, 0]);
    assert_eq!(
        [week(10, 0), week(11, 1), week(12, 2), week(13, 3)],
        [3_500, 3_500, 7_000, 14_000]
    );
    // Threatened: the halls, the Silo, the hordes and the dwellings −1; the Citadel not.
    let under = site((&state, &rules), town, (&weights, &[]), true);
    let threatened = |original, at| value_of(&under, original, b(at), &mut [0, 0]);
    assert_eq!(
        [
            threatened(10, 0),
            threatened(15, 10),
            threatened(18, 19),
            threatened(19, 20)
        ],
        [-1; 4]
    );
    assert_eq!(
        [threatened(31, 8), threatened(37, 18), threatened(8, 5)],
        [-1, -1, 0]
    );
    // The Silo: seven days of its 4 wood at 250.
    assert_eq!(week(15, 10), 7_000);
}

/// The special goal to upgrade `town` to the hall and fort codes `hall` and `fort`.
fn upgrade(town: TownId, (hall, fort): (u8, u8)) -> impl FnOnce(&mut GameSetup) {
    move |s: &mut GameSetup| {
        s.victory = crate::conditions::Victory::Special {
            goal: Goal::Upgrade { town, hall, fort },
            standard_also: true,
            computers_too: false,
        };
    }
}

// covers: CPU-TWN-008, CPU-SIM-013
#[test]
fn the_upgrade_goal_makes_its_fort_and_its_halls_a_must() {
    let rules = rules();
    let weights = weights(&rules);
    let fort = town_with(&[4, 7, 8]);
    let castle = |day, goal: (TownId, (u8, u8)), town: &Town| {
        let state = on_day(&rules, day, (0, 0), upgrade(goal.0, goal.1));
        let at = site((&state, &rules), town, (&weights, &[]), false);
        castle_value(&at, b(6), &mut [0, 0])
    };
    // The Castle asked over a bare Fort: before the fifth day the must alone, then with the
    // creatures' 50.
    assert_eq!(castle(4, (T0, (0, 2)), &fort), MUST);
    assert_eq!(castle(5, (T0, (0, 2)), &fort), MUST + 50);
    // The Fort asked and built, or another town: nothing.
    assert_eq!(castle(4, (T0, (0, 0)), &fort), 0);
    assert_eq!(castle(4, (T1, (0, 2)), &fort), 0);
    // A code past the Castle names the original's building 7 + code: 3 the Village Hall, not
    // built here; a code whose building is none (−56: −49) never built either.
    assert_eq!(castle(4, (T0, (0, 3)), &fort), MUST);
    assert_eq!(castle(4, (T0, (0, 200)), &fort), MUST);
    assert_eq!(castle(4, (T0, (0, 3)), &town_with(&[0, 4])), 0);
    // The halls from the one the code asks: the City Hall (1) and up; −1 from the Village Hall.
    let halls = |hall| {
        let state = on_day(&rules, 1, (0, 0), upgrade(T0, (hall, 0)));
        let town = state.towns().get(T0).unwrap();
        let calm = site((&state, &rules), town, (&weights, &[]), false);
        let week = |original, at| value_of(&calm, original, b(at), &mut [0, 0]);
        [week(10, 0), week(11, 1), week(12, 2), week(13, 3)]
    };
    assert_eq!(halls(1), [3_500, 3_500, 7_000 + MUST, 14_000 + MUST]);
    assert_eq!(
        halls(255),
        [3_500 + MUST, 3_500 + MUST, 7_000 + MUST, 14_000 + MUST]
    );
    assert_eq!(halls(3), [3_500, 3_500, 7_000, 14_000]);
    // Threatened: −1 still.
    let state = on_day(&rules, 1, (0, 0), upgrade(T0, (0, 0)));
    let town = state.towns().get(T0).unwrap();
    let under = site((&state, &rules), town, (&weights, &[]), true);
    assert_eq!(value_of(&under, 13, b(3), &mut [0, 0]), -1);
}

// covers: CPU-TWN-008
#[test]
fn a_hordes_value_is_its_growth_of_its_creature_the_upgrades_while_the_horde_does_not_stand() {
    let rules = rules();
    let weights = weights(&rules);
    let state = on_day(&rules, 1, (0, 0), |_| {});
    let town = state.towns().get(T0).unwrap();
    let at = site((&state, &rules), town, (&weights, &[]), false);
    let mut cost = vec![0, 0];
    // Three imps (10 each, 10 gold), three upgraded imps (30, 20 gold).
    assert_eq!(value_of(&at, 18, b(19), &mut cost), 30);
    assert_eq!(cost, [30, 0]);
    let mut cost = vec![0, 0];
    assert_eq!(value_of(&at, 19, b(20), &mut cost), 90);
    assert_eq!(cost, [60, 0]);
    // The horde standing: its upgrade −1; an excluded creature −1.
    let standing = town_with(&[7, 19]);
    let at = site((&state, &rules), &standing, (&weights, &[]), false);
    assert_eq!(value_of(&at, 19, b(20), &mut [0, 0]), -1);
    let out = [true, false, false, true];
    let at = site((&state, &rules), town, (&weights, &out), false);
    assert_eq!(value_of(&at, 18, b(19), &mut [0, 0]), -1);
    assert_eq!(value_of(&at, 19, b(20), &mut [0, 0]), -1);
    // A building of a horde's id without a horde role: −1.
    assert_eq!(horde_value(&at, b(0), false, &mut [0, 0]), -1);
}

// covers: CPU-TWN-008
#[test]
fn a_dwellings_value_is_its_growth_doubled_with_the_castles_part_from_the_fifth_day() {
    let rules = rules();
    let weights = weights(&rules);
    let early = on_day(&rules, 1, (0, 0), |_| {});
    let late = on_day(&rules, 5, (0, 0), |_| {});
    // The imp grows 15: 150 and 150 gold before the fifth day.
    let bare = town_with(&[]);
    let mut cost = vec![0, 0];
    let at = site((&early, &rules), &bare, (&weights, &[]), false);
    assert_eq!(value_of(&at, 30, b(7), &mut cost), 150);
    assert_eq!(cost, [150, 0]);
    // From it 2 × 15 plus the castle's part: none with a Fort, 7 with a Citadel, 15 with a Castle.
    for (built, g) in [(&[4][..], 30), (&[4, 5], 37), (&[4, 5, 6], 45)] {
        let town = town_with(built);
        let at = site((&late, &rules), &town, (&weights, &[]), false);
        let mut cost = vec![0, 0];
        assert_eq!(value_of(&at, 30, b(7), &mut cost), 10 * g, "{built:?}");
        assert_eq!(cost, [10 * g, 0]);
    }
    // The gog (40, 3 wood) left out: −1.
    let out = [false, true, false, false];
    let at = site((&early, &rules), &bare, (&weights, &out), false);
    assert_eq!(value_of(&at, 31, b(8), &mut [0, 0]), -1);
}

// covers: CPU-TWN-008
#[test]
fn an_upgrades_value_is_the_difference_times_the_available_and_from_the_fifth_day_the_growth() {
    let rules = rules();
    let weights = weights(&rules);
    let early = on_day(&rules, 1, (0, 0), |_| {});
    let late = on_day(&rules, 5, (0, 0), |_| {});
    for (state, n) in [(&early, 15), (&late, 30)] {
        let town = state.towns().get(T0).unwrap();
        assert_eq!(town.available(0), 15);
        let at = site((state, &rules), town, (&weights, &[]), false);
        let mut cost = vec![0, 0];
        // 30 − 10 a creature, 20 − 10 gold.
        assert_eq!(value_of(&at, 37, b(18), &mut cost), 20 * n);
        assert_eq!(cost, [10 * n, 0]);
        // The gog has no upgrade: nothing.
        let mut cost = vec![0, 0];
        assert_eq!(upgrade_value(&at, 1, &mut cost), 0);
        assert_eq!(cost, [0, 0]);
    }
}

/// [`special_value`] of `original` in a town of `faction` (red's T0's reads), threatened or not.
fn special(
    state: &GameState,
    rules: &GameRuleset,
    faction: u16,
    original: u8,
    threatened: bool,
) -> i32 {
    let weights = weights(rules);
    let town = Town::new(
        FactionId::from_raw(faction),
        BuildingSet::EMPTY,
        BuildingSet::EMPTY,
    );
    let at = site((state, rules), &town, (&weights, &[]), threatened);
    special_value(&at, original)
}

// covers: CPU-TWN-008
#[test]
fn the_faction_specials_by_their_town() {
    let rules = rules();
    // Red's hero a Necromancer; a second hero of red's with 10 gogs at T0's gate, sent into its
    // garrison.
    let necro = rules.core().hero_type_by_key("t:necro");
    let mut state = on_day(&rules, 1, (1_234, 0), |s| {
        s.heroes[0].hero_type = necro;
        let mut guard = s.heroes[0].clone();
        guard.hero_type = rules.core().hero_type_by_key("t:sage");
        guard.pos = Pos::new(1, 1, 0);
        guard.army = crate::HeroArmy::Custom(vec![h3_contracts::ArmyStack {
            slot: 0,
            creature: GOG,
            count: 10,
        }]);
        s.heroes.push(guard);
    });
    // The Rampart's Mystic Pond twice the mean (50), its Treasury 0 but on the seventh day; the
    // Tower's Lookout 100; the Necropolis's Amplifier 1 000 a Necromancer, its Cover 10; the
    // Castle's 17 nothing.
    let calm = |f, o| special(&state, &rules, f, o, false);
    assert_eq!(
        [
            calm(1, 17),
            calm(1, 22),
            calm(2, 21),
            calm(4, 21),
            calm(4, 17)
        ],
        [100, 0, 100, 1_000, 10]
    );
    assert_eq!([calm(0, 17), calm(6, 17), calm(7, 21), calm(7, 22)], [0; 4]);
    // Under threat with a garrison hero: the Stronghold's Escape Tunnel 5 000, the Fortress's
    // Glyphs and Obelisk the upper bar's 400 over 20.
    assert_eq!(special(&state, &rules, 6, 17, true), 0);
    run(
        &mut state,
        &rules,
        GameCommand::Town(TownCommand::Heroes {
            town: T0,
            change: h3_towns::TownHeroChange::Enter,
        }),
    );
    let threatened = |f, o| special(&state, &rules, f, o, true);
    assert_eq!(
        [threatened(6, 17), threatened(7, 21), threatened(7, 22)],
        [5_000, 20, 20]
    );
    // The Treasury on the seventh day: the gold times its weight (1) over 10.
    let seventh = on_day(&rules, 7, (1_234, 0), |_| {});
    let gold = trades::treasury(&seventh, RED)[0];
    assert_eq!(special(&seventh, &rules, 1, 22, false), gold / 10);
    // Through the value's switch: a special's id falls to it.
    let weights = weights(&rules);
    let tower = Town::new(
        FactionId::from_raw(2),
        BuildingSet::EMPTY,
        BuildingSet::EMPTY,
    );
    let at = site((&state, &rules), &tower, (&weights, &[]), false);
    assert_eq!(value_of(&at, 21, b(21), &mut [0, 0]), 100);
}

// covers: CPU-TWN-008
#[test]
fn without_ai_quirk_1_the_amplifier_counts_the_heroes_with_necromancy() {
    // Survey §5.5 #24, the user's fixed side (AI-Q56): red's Necromancer without the skill and two
    // sages with Necromancy (the original's skill 12): one Necromancer by the class, two by the
    // skill.
    let skills = |core: &mut ContentPack| {
        for n in core.skills.len()..13 {
            let mut skill = core.skills[0].clone();
            skill.key = key(&alloc::format!("t:s{n}"));
            core.skills.push(skill);
        }
    };
    let slips = rules_with(|core, _| skills(core));
    let fixed = rules_with(|core, _| {
        skills(core);
        crate::computer::tests::without_slips(core);
    });
    for (rules, value) in [(&slips, 1_000), (&fixed, 2_000)] {
        let necromancy = SkillId::from_raw(12);
        let state = on_day(rules, 1, (0, 0), |s| {
            s.heroes[0].hero_type = rules.core().hero_type_by_key("t:necro");
            s.heroes[0].details.skills = Some(vec![]);
            for (x, y) in [(2, 0), (0, 3)] {
                let mut sage = s.heroes[0].clone();
                sage.hero_type = rules.core().hero_type_by_key("t:sage");
                sage.pos = Pos::new(x, y, 0);
                sage.details.skills = Some(vec![(necromancy, 1)]);
                s.heroes.push(sage);
            }
        });
        assert_eq!(special(&state, rules, 4, 21, false), value);
    }
}

/// A purse of red's on `state` with the weights [1, 250] and no kept marks.
fn purse<'p>(state: &'p GameState, rules: &'p GameRuleset) -> Purse<'p> {
    Purse {
        stock: trades::treasury(state, RED),
        income: trades::income(state, rules, RED),
        weights: weights(rules),
        who: (state, rules, RED, &[]),
    }
}

// covers: CPU-TWN-009
#[test]
fn a_score_is_the_value_per_thousand_of_the_costs_worth_when_the_market_can_pay_a_lack() {
    let rules = rules();
    let state = on_day(&rules, 1, (1_000, 5), |_| {});
    let held = purse(&state, &rules);
    // 1 000 for 500 gold and 2 wood (worth 1 000): 1 000.
    assert_eq!(score(&held, &even(), 1_000, &[500, 2]), 1_000);
    // A free chain divides by 0: 0; 5 000 000 × 1 000 wraps in 32 bits.
    assert_eq!(score(&held, &even(), 7, &[0, 0]), 0);
    assert_eq!(score(&held, &even(), 5_000_000, &[1, 0]), 705_032_704);
    assert_eq!(score(&held, &even(), 5_000_000, &[500, 2]), 705_032);
    // Without AI-QUIRK-1 (survey §5.5 #22) in 64 bits, the quotient held to 32.
    let fixed = rules_with(|core, _| crate::computer::tests::without_slips(core));
    let state_fixed = on_day(&fixed, 1, (1_000, 5), |_| {});
    let unwrapped = purse(&state_fixed, &fixed);
    assert_eq!(score(&unwrapped, &even(), 5_000_000, &[500, 2]), 5_000_000);
    assert_eq!(score(&unwrapped, &even(), 5_000_000, &[1, 0]), i32::MAX);
    assert_eq!(score(&unwrapped, &even(), -5_000_000, &[1, 0]), i32::MIN);
    assert_eq!(score(&unwrapped, &even(), 7, &[0, 0]), 0);
    // 6 wood lacking with no wood income: the market's balance has no surplus (the means less the
    // demand 0), −1; with a surplus of gold and a Marketplace standing, the trades pay it.
    assert_eq!(trades::income(&state, &rules, RED)[1], 0);
    assert_eq!(score(&held, &even(), 1_000, &[500, 6]), -1);
    let market = on_day(&rules, 1, (100_000, 5), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 14, 22, 30, 31]);
    });
    let held = purse(&market, &rules);
    let rich = trades::tests::rich();
    assert_eq!(score(&held, &rich, 1_000, &[500, 6]), 1_000_000 / 2_000);
    // A gold lack with a gold income does not ask the market.
    let poor = on_day(&rules, 1, (0, 5), |_| {});
    assert!(trades::income(&poor, &rules, RED)[0] > 0);
    assert_eq!(
        score(&purse(&poor, &rules), &even(), 1_000, &[500, 2]),
        1_000
    );
}

// covers: CPU-TWN-010
#[test]
fn a_chain_is_the_building_and_its_requirements_not_built_each_known_and_allowed() {
    let rules = rules();
    let record = &rules.towns().towns()[0];
    let ids = |chain: Option<Vec<(u8, BuildingId)>>| {
        chain.map(|c| c.into_iter().map(|(o, _)| o).collect::<Vec<_>>())
    };
    assert_eq!(
        ids(chain(&town_with(&[]), record, b(3))),
        Some(vec![10, 11, 12, 13])
    );
    assert_eq!(
        ids(chain(&town_with(&[0, 1]), record, b(3))),
        Some(vec![12, 13])
    );
    let forbidden = Town::new(
        FactionId::from_raw(0),
        BuildingSet::EMPTY,
        BuildingSet::EMPTY.with(b(0)),
    );
    assert_eq!(ids(chain(&forbidden, record, b(2))), None);
    // The University has no original id: a chain through it is none.
    assert_eq!(ids(chain(&town_with(&[]), record, b(16))), None);
    // The record's buildings by id: the University left out.
    let by = by_original(record);
    assert_eq!(by.len(), 22);
    assert_eq!(by.first(), Some(&(0, b(13))));
    assert_eq!(by.last(), Some(&(37, b(18))));
}

// covers: CPU-STA-003, CPU-TWN-010
#[test]
fn buildable_now_holds_the_grail_and_a_horde_whose_upgraded_dwelling_stands() {
    let rules = rules();
    let state = on_day(&rules, 1, (0, 0), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 22, 30, 31, 37]);
    });
    let town = state.towns().get(T0).unwrap();
    let now = buildable_now(&state, &rules, RED, (T0, town));
    // The setup built the Village Hall (0) and forbade the Shipyard (12, no water). The Grail's
    // (9) and the horde (19, the hall offers 20) beside 20; the Silo needs the Marketplace, the
    // City Hall the Town Hall.
    assert!(town.built().contains(b(0)) && town.forbidden().contains(b(12)));
    for at in [1, 4, 9, 11, 17, 19, 20, 21, 22] {
        assert!(now.contains(b(at)), "{at}");
    }
    for at in [0, 2, 7, 10, 12, 18] {
        assert!(!now.contains(b(at)), "{at}");
    }
    let offer = state.town_offer(&rules, RED, T0).unwrap();
    assert!(!offer.buildable.contains(b(19)) && !offer.buildable.contains(b(9)));
    // Blue's town is not red's: nothing.
    let blue = state.towns().get(T1).unwrap();
    assert_eq!(
        buildable_now(&state, &rules, RED, (T1, blue)),
        BuildingSet::EMPTY
    );
}

/// [`choice`] for red on `state` with `record`, `kept` the towns it keeps marked.
fn choose_build(
    state: &GameState,
    rules: &GameRuleset,
    record: &mut Record,
    kept: &[TownId],
) -> Option<Choice> {
    let ctx = Ctx {
        state,
        rules,
        player: RED,
        record,
        kept,
        fog: SearchFog::Computer,
    };
    let excluded = excluded(state, rules, RED);
    choice(&ctx, &excluded)
}

/// The fixture's red rich in gold and wood, `edit` made to its setup.
pub(in crate::computer) fn rich(
    rules: &GameRuleset,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    on_day(rules, 1, (100_000, 100), edit)
}

/// Blue's T1 red's too.
fn both(s: &mut GameSetup) {
    s.map.objects[1].owner = Some(RED);
}

// covers: CPU-TWN-010
#[test]
fn the_best_buildable_building_by_the_scores_its_chains_add() {
    let rules = rules();
    let state = rich(&rules, |_| {});
    // T0's chains (W the gold plus 250 the wood): the Town Hall 3 500 × 1 000 / 1 000 = 3 500,
    // the City Hall 7 000 000 / 3 000 = 2 333 and the Capitol 14 000 000 / 7 000 = 2 000 into it:
    // 7 833; the Silo 4 575 into the Marketplace, the upgraded dwelling 1 500 and 529 of the
    // upgraded horde's, the horde 428.
    let hall = Choice {
        town: T0,
        building: b(1),
        original: 11,
        cost: vec![1_000, 0],
    };
    assert_eq!(
        choose_build(&state, &rules, &mut even(), &[]),
        Some(hall.clone())
    );
    // Both towns red's: T1's Town Hall scores the same, the first town's wins; T0 kept marked,
    // T1's.
    let two = rich(&rules, both);
    assert_eq!(
        choose_build(&two, &rules, &mut even(), &[]),
        Some(hall.clone())
    );
    let second = Choice {
        town: T1,
        ..hall.clone()
    };
    assert_eq!(choose_build(&two, &rules, &mut even(), &[T0]), Some(second));
    assert_eq!(choose_build(&state, &rules, &mut even(), &[T0]), None);
    // Threatened, T0's halls, Silo, dwellings and hordes −1, the rest 0: nothing.
    let mut threatened = Record {
        towns: vec![(T0, 1)],
        ..even()
    };
    assert_eq!(choose_build(&state, &rules, &mut threatened, &[]), None);
    // The Town Hall forbidden: its chains are dropped; the Marketplace's 4 575 is the best.
    let forbidden = rich(&rules, |s| {
        s.towns[0].buildings = h3_towns::BuildingsSetup::Custom {
            built: h3_towns::SlotSet::EMPTY
                .with(0)
                .with(1)
                .with(2)
                .with(22)
                .with(30)
                .with(31),
            forbidden: h3_towns::SlotSet::EMPTY.with(11),
        };
    });
    let market = choose_build(&forbidden, &rules, &mut even(), &[]).unwrap();
    assert_eq!((market.building, market.original), (b(17), 14));
    // No wood: the Silo's chain lacks 2 with no income and no surplus, −1; the Town Hall still.
    let poor = on_day(&rules, 1, (100_000, 0), |_| {});
    assert_eq!(choose_build(&poor, &rules, &mut even(), &[]), Some(hall));
}

/// The builds of red's middle on `state` with `record`, driven to their end: the commands.
fn build_all(state: &mut GameState, rules: &GameRuleset, record: &mut Record) -> Vec<GameCommand> {
    let builds = Errand::of(Routine::Build(Builds::new(state, rules, RED)));
    drive(state, rules, record, builds)
}

// covers: CPU-TWN-010, CPU-STA-003
#[test]
fn the_builds_buy_the_best_of_each_town_once_then_end() {
    let rules = rules();
    let mut state = rich(&rules, both);
    let mut record = even();
    let before = state.clone();
    let commands = build_all(&mut state, &rules, &mut record);
    // T0's Town Hall; then, the weights recomputed on the state it made (CPU-STA-003), T1's best
    // at them (T0 built in today).
    let mut after = before;
    run(&mut after, &rules, Step::Build(T0, b(1)).command());
    let mut reweighed = even();
    start::reweigh(&mut reweighed, &after, &rules, RED);
    let next = choose_build(&after, &rules, &mut reweighed, &[]).unwrap();
    assert_eq!(next.town, T1);
    let steps = [Step::Build(T0, b(1)), Step::Build(T1, next.building)];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(record.means, start::weights(&state, &rules, RED).means);
    // Each town built in today: nothing more.
    assert_eq!(build_all(&mut state, &rules, &mut even()), []);
}

// covers: CPU-TWN-010
#[test]
fn a_build_the_treasury_cannot_pay_is_paid_with_trades_first() {
    let rules = rules();
    // No gold and 100 wood with T0's Marketplace standing; the record's means 100 wood above its
    // demand: a surplus. The best's gold short: wood at 25 gold each, then its build.
    let mut state = on_day(&rules, 1, (0, 100), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 14, 22, 30, 31]);
    });
    let record = Record {
        means: vec![1_000, 100],
        demand: vec![1_000, 0],
        ..even()
    };
    let best = choose_build(&state, &rules, &mut record.clone(), &[]).unwrap();
    let short = best.cost[0] - trades::treasury(&state, RED)[0];
    assert!(short > 0 && best.cost[1] < 80, "{best:?}");
    let commands = build_all(&mut state, &rules, &mut record.clone());
    let lots = u32::try_from(short).unwrap().div_ceil(25);
    let wood = ResourceId::from_raw(1);
    let steps = [
        Step::Market(T0),
        Step::Trade(wood, ResourceId::from_raw(0), lots),
        Step::Leave,
        Step::Build(T0, best.building),
    ];
    assert_eq!(commands, steps.map(Step::command));
}

// covers: CPU-TWN-010
#[test]
fn a_purchase_keeps_the_reserve_but_for_the_halls_market_and_silo_and_never_in_a_marked_town() {
    let rules = rules();
    let mut state = rich(&rules, |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 22, 30, 31, 37]);
    });
    let gold = trades::treasury(&state, RED)[0];
    let choice = |building, original, cost: i32| Choice {
        town: T0,
        building: b(building),
        original,
        cost: vec![cost, 0],
    };
    let ask = |state: &GameState, record: &mut Record, kept: &[TownId], c: &Choice| {
        let ctx = Ctx {
            state,
            rules: &rules,
            player: RED,
            record,
            kept,
            fog: SearchFog::Computer,
        };
        buys(&ctx, c)
    };
    // The horde, which the hall offers as its upgraded horde (the imps' upgraded dwelling
    // stands), built as that; with a reserve of all but 39 gold, not.
    let horde = choice(19, 18, 40);
    assert_eq!(ask(&state, &mut even(), &[], &horde), Some(b(20)));
    let mut kept = Record {
        reserve: vec![gold - 39, 0],
        ..even()
    };
    assert_eq!(ask(&state, &mut kept, &[], &horde), None);
    // The Town Hall pays from the whole treasury.
    let hall = choice(1, 11, 1_000);
    assert_eq!(ask(&state, &mut kept, &[], &hall), Some(b(1)));
    // Marked: kept by the policy, or built in today.
    assert_eq!(ask(&state, &mut even(), &[T0], &hall), None);
    run(&mut state, &rules, Step::Build(T0, b(4)).command());
    assert_eq!(ask(&state, &mut even(), &[], &hall), None);
}

/// A memory holding red's turn of `state`'s day in its second pass with `errand`.
fn holding(state: &GameState, errand: Errand) -> Memory {
    let turn = Turn {
        day: state.day(),
        pass: Pass::Second,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: even(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: Some(errand),
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    memory
}

// covers: CPU-TRN-005, CPU-TWN-010
#[test]
fn the_memory_holds_the_builds_in_each_phase_and_refuses_any_other_bytes() {
    let rules = rules();
    let state = on_day(&rules, 1, (0, 100), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 14, 22, 30, 31]);
    });
    let hall = Choice {
        town: T0,
        building: b(1),
        original: 11,
        cost: vec![1_000, -2],
    };
    let mut record = Record {
        means: vec![1_000, 100],
        demand: vec![1_000, 0],
        ..even()
    };
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let payment = Payment::start(&ctx, vec![1_000, 0], 1).unwrap();
    let excluded = vec![false, true, false, true];
    let phases = [
        Phase::Choose,
        Phase::Pay(hall.clone(), payment),
        Phase::Buy(hall),
        Phase::Weigh,
    ];
    for phase in phases {
        let errand = Errand::of(Routine::Build(Builds {
            excluded: excluded.clone(),
            phase,
        }));
        let memory = holding(&state, errand.clone());
        let bytes = memory.encode();
        assert_eq!(Memory::decode(&bytes), Ok(memory), "{errand:?}");
        for end in 0..bytes.len() {
            assert!(Memory::decode(&bytes[..end]).is_err(), "{end}");
        }
        // The errand's queue (4) and tag (1), the count (4), four flags, the phase's tag; a
        // choice's town (2), building and original id.
        let mut out = Vec::new();
        errand.encode(&mut out);
        let at = bytes.len() - TAIL - out.len();
        let refused = |offset: usize, value: u8| {
            let mut edited = bytes.clone();
            edited[at + offset] = value;
            assert!(Memory::decode(&edited).is_err(), "{offset}: {value}");
        };
        refused(9, 2);
        refused(13, 4);
        if matches!(bytes[at + 13], 1 | 2) {
            refused(16, 64);
            refused(17, IDS);
        }
    }
}

// covers: CPU-STA-003
#[test]
fn the_grails_building_costs_the_next_factions_17_or_past_the_last_row() {
    use crate::town::tests::{town_pack, towns_core_pack};
    let mut towns = town_pack(true);
    for record in &mut towns.towns {
        record.buildings[9].original_id = Some(26);
        record.buildings[11].original_id = Some(17);
    }
    towns.towns[1].buildings[11].cost = vec![(key("t:gold"), 2_000)];
    let core = Ruleset::compile(&[towns_core_pack(true)], "t:faithful").unwrap();
    let part = TownRuleset::compile(&core, &[towns]).unwrap();
    let (town, other) = (&part.towns()[0], &part.towns()[1]);
    let grail = |record: &TownRecord| cost_of((&core, &part), record.faction, &record.buildings[9]);
    // `t:town`'s reads `t:other`'s building 17; `t:other`'s, the last, the row past the table
    // (its gold, the first resource here, 0).
    assert_eq!(grail(town), [2_000]);
    assert_eq!(grail(other), [0]);
    let own = cost_of((&core, &part), other.faction, &other.buildings[11]);
    assert_eq!(own, [2_000]);
    // The main fixture's `t:town` has no next record: the row past the table, for two resources.
    let main = rules();
    let town = &main.towns().towns()[0];
    let past = cost_of(
        (main.core(), main.towns()),
        town.faction,
        &town.buildings[9],
    );
    assert_eq!(past, [0, 0]);
}

/// Red's hero.
pub(in crate::computer) fn red_hero(state: &GameState) -> h3_contracts::HeroId {
    state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == RED)
        .unwrap()
        .id
}

/// Red's turn from its first pass's end (its hero done) with `record`: the commands to its
/// `EndTurn`, each applied, and the memory.
pub(in crate::computer) fn middle_on(
    state: &mut GameState,
    rules: &GameRuleset,
    record: Record,
) -> (Vec<GameCommand>, Memory) {
    let turn = Turn {
        day: state.day(),
        pass: Pass::First,
        flag: true,
        next: None,
        visit: None,
        asleep: vec![red_hero(state)],
        record,
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let mut commands = Vec::new();
    loop {
        let command = crate::computer::choose(state, rules, RED, &mut memory, &mut rng);
        let command = command.unwrap();
        run(state, rules, command.clone());
        commands.push(command.clone());
        if command == GameCommand::EndTurn || commands.len() > 20 {
            return (commands, memory);
        }
    }
}

// covers: CPU-TWN-010, CPU-TWN-011, CPU-TRN-002
#[test]
fn the_middle_builds_and_a_computer_only_team_keeps_the_mark_a_second_day_below_hard() {
    let rules = rules();
    let mut state = rich(&rules, players(1));
    let (commands, mut memory) = middle_on(&mut state, &rules, even());
    // The middle's defence recruits (blue's hero would take T0's empty garrison), its build once
    // the threat fold finds T0 held, then the second pass (the hero done) and the end.
    let (recruits, rest) = commands.split_at(commands.len() - 2);
    assert_eq!(
        rest,
        [Step::Build(T0, b(1)).command(), GameCommand::EndTurn]
    );
    assert_eq!(recruits.len(), 4);
    let hiring = |c: &GameCommand| {
        matches!(
            c,
            GameCommand::Town(TownCommand::Recruit { .. })
                | GameCommand::Answer(crate::Answer::Hire(_))
        )
    };
    assert!(recruits.iter().all(hiring), "{recruits:?}");
    let day = state.day();
    assert_eq!(memory.today(day).unwrap().marks.next, [T0]);
    // The next day's turn keeps T0 marked; it builds nothing there (the hero walks or not).
    end_day_for_blue(&mut state, &rules);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let _ = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(memory.today(day + 1).unwrap().marks.kept, [T0]);
    // Hard, or a human on red's team: no mark kept.
    let mut hard = rich(&rules, players(2));
    let (_, mut memory) = middle_on(&mut hard, &rules, even());
    assert_eq!(memory.today(hard.day()).unwrap().marks.next, []);
    // A human on red's team (the game's one team: its verdict ends it at once, so read directly).
    let mut teamed = rich(&rules, |s| {
        players(1)(s);
        s.players[1].team = 0;
    });
    run(&mut teamed, &rules, Step::Build(T0, b(1)).command());
    assert_eq!(marks(&teamed, RED), []);
}

/// Blue ends its turn: the next day starts (red's ended).
pub(in crate::computer) fn end_day_for_blue(state: &mut GameState, rules: &GameRuleset) {
    let mut events: Vec<crate::GameEvent> = Vec::new();
    let end = GameCommand::EndTurn;
    crate::apply(state, rules, crate::Actor::Player(BLUE), end, &mut events).unwrap();
}

// covers: CPU-TWN-011
#[test]
fn a_mark_is_kept_only_on_the_day_after_and_read_by_the_trades() {
    let rules = rules();
    let mut state = rich(&rules, players(1));
    let mut last = Turn {
        day: state.day(),
        pass: Pass::Over,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: even(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks {
            kept: vec![],
            next: vec![T0],
        },
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    // Two days later: none kept.
    end_day(&mut state, &rules);
    end_day(&mut state, &rules);
    let mut rng = Rng::for_stream(1, StreamId::AGENT);
    let skipped = crate::computer::turn::start(&state, &rules, RED, Some(last.clone()), &mut rng);
    assert_eq!(skipped.marks.kept, []);
    last.day = state.day() - 1;
    let kept = crate::computer::turn::start(&state, &rules, RED, Some(last), &mut rng);
    assert_eq!(kept.marks.kept, [T0]);
    assert!(marked(&state, &[T0], T0) && !marked(&state, &[], T0));
}
