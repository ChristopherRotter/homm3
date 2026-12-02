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

use h3_adventure::{MarketParamsDef, Pos};
use h3_content::{ContentPack, CreatureDef, FactionDef, HeroClassDef, HeroTypeDef};
use h3_contracts::FortLevel;
use h3_towns::{BuildingDef, BuildingRoles, Dwelling, Horde, TownCommand, TownFaction, TownPack};

use super::*;
use crate::computer::errand::{Errand, Routine};
use crate::computer::towns::tests::{built, game, rules_edited};
use crate::computer::trades::tests::{RED, T0, drive, run};
use crate::tests::key;
use crate::{GameCommand, GameSetup};

const T1: TownId = TownId::new(1);
const BLUE: PlayerId = PlayerId::new(1);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const CART: CreatureTypeId = CreatureTypeId::from_raw(2);
const IMP2: CreatureTypeId = CreatureTypeId::from_raw(3);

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
fn b(at: usize) -> BuildingId {
    BuildingId::from_index(at).unwrap()
}

/// The fixture's rules with `more` made to the packs after the fixture's own edits.
fn rules_with(more: impl FnOnce(&mut ContentPack, &mut TownPack)) -> GameRuleset {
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
        record.creatures[0].upgrade = Some(key("t:elf"));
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
            dwelling: Some(Dwelling {
                level: 1,
                upgraded: true,
            }),
            ..BuildingRoles::default()
        };
        record.buildings.push(building("imps2", 37, upgraded));
        let horde = |upgraded| BuildingRoles {
            horde: Some(Horde { level: 1, upgraded }),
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
fn even() -> Record {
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
fn on_day(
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
fn end_day(state: &mut GameState, rules: &GameRuleset) {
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
fn players(difficulty: u8) -> impl FnOnce(&mut GameSetup) {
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
    assert_eq!(excluded(&strong, &rules, RED)[0], false);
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
        assert_eq!(castle_value(&at, &mut vec![0, 0]), value);
    }
}

/// [`value`] of `original` (the record's `building`) at `site`, its cost into `cost`.
fn value_of(site: &Site<'_>, original: u8, building: BuildingId, cost: &mut Vec<i32>) -> i32 {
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
    let week = |original, at| value_of(&calm, original, b(at), &mut vec![0, 0]);
    assert_eq!(
        [week(10, 0), week(11, 1), week(12, 2), week(13, 3)],
        [3_500, 3_500, 7_000, 14_000]
    );
    // Threatened: the halls, the Silo, the hordes and the dwellings −1; the Citadel not.
    let under = site((&state, &rules), town, (&weights, &[]), true);
    let threatened = |original, at| value_of(&under, original, b(at), &mut vec![0, 0]);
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
    assert_eq!(value_of(&at, 19, b(20), &mut vec![0, 0]), -1);
    let out = [true, false, false, true];
    let at = site((&state, &rules), town, (&weights, &out), false);
    assert_eq!(value_of(&at, 18, b(19), &mut vec![0, 0]), -1);
    assert_eq!(value_of(&at, 19, b(20), &mut vec![0, 0]), -1);
    // A building of a horde's id without a horde role: −1.
    assert_eq!(horde_value(&at, b(0), false, &mut vec![0, 0]), -1);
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
    assert_eq!(value_of(&at, 31, b(8), &mut vec![0, 0]), -1);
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
    assert_eq!(value_of(&at, 21, b(21), &mut vec![0, 0]), 100);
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
    // 6 wood lacking with no wood income: the market's balance has no surplus (the means less the
    // demand 0), −1; with a surplus of gold and a Marketplace standing, the trades pay it.
    assert_eq!(trades::income(&state, &rules, RED)[1], 0);
    assert_eq!(score(&held, &even(), 1_000, &[500, 6]), -1);
    let market = on_day(&rules, 1, (100_000, 5), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 14, 22, 30, 31]);
    });
    let held = purse(&market, &rules);
    let rich = crate::computer::trades::tests::rich();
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
