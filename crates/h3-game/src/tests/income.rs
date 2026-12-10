//! Tests of the day's income's factors (E10 T15b; increment 3's design note §47, §48): a computer's
//! gold factor (GAM-DIF-002) and resource raise (GAM-DIF-001) by the game's difficulty, read each
//! day from its seat (a hand-over changes them), the handicap's cut (GAM-HCP-002), and the
//! Treasuries' interest outside both (TD-33, `TWN-STUB-24` lifted), each against the original's
//! 53-bit doubles (survey `E10-bonus.md` §1.4, §1.6). The rules: the towns' test core with the
//! original's seven resources in its order (wood 0 to gems 5, gold 6), red's town a silo of 6 wood
//! and 6 ore and a Treasury, the base pack's five difficulty rows and the start's parameters.

use h3_adventure::{AdventurePack, StartParamsDef, StartingResourcesDef, Weekday};
use h3_content::{ArtifactClass, ResourceDef, ResourceId};
use h3_kernel::arith::X87;
use h3_towns::{BuildingDef, BuildingRoles, BuildingsSetup, SlotSet};
use proptest::prelude::*;

use super::*;
use crate::Handicap;
use crate::start::share;
use crate::state::income::{left_out, scale};
use crate::town::tests::{
    rules_with_adventure, town_pack, towns_core_pack, towns_rules, towns_setup,
};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const WOOD: ResourceId = ResourceId::from_raw(0);
const ORE: ResourceId = ResourceId::from_raw(2);
const GOLD: ResourceId = ResourceId::from_raw(6);
/// The map slots of the towns' test pack's silo (`town_pack`'s `b10`) and of the Treasury added
/// here (the Rampart's 22).
const SILO_SLOT: u8 = 15;
const TREASURY_SLOT: u8 = 22;
/// The difficulties: Easy 0, Normal 1, Hard 2, Expert 3, Impossible 4; 5 a test row of the
/// quarter alone.
const EASY: u8 = 0;
const EXPERT: u8 = 3;
const IMPOSSIBLE: u8 = 4;
const QUARTER_ONLY: u8 = 5;

/// The towns' test core with the original's six other resources before its gold.
fn core() -> ContentPack {
    let mut pack = towns_core_pack(false);
    let others = [
        "t:wood",
        "t:mercury",
        "t:ore",
        "t:sulfur",
        "t:crystal",
        "t:gems",
    ];
    pack.resources.splice(
        0..0,
        others.map(|k| ResourceDef {
            key: key(k),
            name: k.into(),
        }),
    );
    pack
}

/// A difficulty row: a human's and a computer's 1 000 gold, the computer's gold factor, quarter
/// and sevenths.
fn row(gold: [u16; 2], quarter: &[&str], sevenths: u8) -> StartingResourcesDef {
    StartingResourcesDef {
        human: vec![(key("t:gold"), 1000)],
        computer: vec![(key("t:gold"), 1000)],
        computer_gold: gold,
        computer_quarter: quarter.iter().map(|k| key(k)).collect(),
        computer_sevenths: sevenths,
        computer_movement: Vec::new(),
    }
}

/// The base pack's computer factors (Easy × 3/4, Normal and Hard none, Expert × 5/4 with the
/// quarter on wood and ore and one seventh, Impossible × 3/2 with two) and a sixth row of the
/// quarter alone; the start's parameters (85 and 70 percent kept); without the test pack's
/// abandoned mine, which wants a mine of every core resource.
fn with_rows(pack: &mut AdventurePack) {
    pack.object_types.retain(|t| t.key != key("t:abandoned"));
    if let Some(params) = pack.params.as_mut() {
        params.start = Some(StartParamsDef {
            gold: key("t:gold"),
            gold_unit: 100,
            gold_range: [5, 10],
            artifact: ArtifactClass::Treasure,
            handicaps: [85, 70],
        });
    }
    let both = ["t:wood", "t:ore"];
    pack.starting_resources = vec![
        row([3, 4], &[], 0),
        row([1, 1], &[], 0),
        row([1, 1], &[], 0),
        row([5, 4], &both, 1),
        row([3, 2], &both, 2),
        row([1, 1], &both, 0),
    ];
}

/// The rules: [`core`], red's faction's silo 6 wood and 6 ore, a Treasury of 10 percent on map
/// slot 22, [`with_rows`].
fn rules() -> GameRuleset {
    let mut towns = town_pack(false);
    towns.towns[0].silo = vec![(key("t:wood"), 6), (key("t:ore"), 6)];
    towns.towns[0].buildings.push(BuildingDef {
        key: "treasury".into(),
        name: "Treasury".into(),
        slot: Some(TREASURY_SLOT),
        original_id: None,
        supersedes: Vec::new(),
        forbidden_with: None,
        auto_with: Vec::new(),
        requires: Vec::new(),
        cost: Vec::new(),
        roles: BuildingRoles {
            treasury: Some(10),
            ..BuildingRoles::default()
        },
        war_machine: None,
    });
    rules_with_adventure(core(), &towns, with_rows)
}

/// The towns' game at `difficulty`, red's town (its Village Hall's 500 gold) with the silo and the
/// Treasury, blue's its Village Hall alone; red human or not.
fn game(rules: &GameRuleset, difficulty: u8, red_human: bool) -> GameState {
    let mut setup = towns_setup(rules);
    setup.difficulty = difficulty;
    setup.players[0].human = red_human;
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY.with(SILO_SLOT).with(TREASURY_SLOT),
        forbidden: SlotSet::EMPTY,
    };
    setup.towns[1].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    GameState::new(rules, &setup, 7).unwrap()
}

/// Red's and blue's turns ended: each player's treasury's change by the next day's income.
fn next_day(rules: &GameRuleset, game: &mut GameState) -> [Vec<u32>; 2] {
    let before = [RED, BLUE].map(|p| game.treasury(p).unwrap().to_vec());
    for player in [RED, BLUE] {
        game.end_turn(rules, player, &mut Vec::new()).unwrap();
    }
    let mut gains = before;
    for (gain, player) in gains.iter_mut().zip([RED, BLUE]) {
        let after = game.treasury(player).unwrap();
        for (amount, now) in gain.iter_mut().zip(after) {
            *amount = now - *amount;
        }
    }
    gains
}

/// The base pack's shape of a day's income: wood, mercury, ore, sulfur, crystal, gems, gold.
fn income(amounts: [u32; 7]) -> Vec<u32> {
    amounts.to_vec()
}

/// `amounts` scaled for a computer at `difficulty` (none: a human) with `handicap` on `weekday`.
fn scaled(
    rules: &GameRuleset,
    amounts: &[u32],
    (difficulty, handicap): (Option<u8>, Handicap),
    weekday: u8,
) -> Vec<u32> {
    let part = rules.adventure();
    let row = difficulty.map(|d| &part.starting_resources()[usize::from(d)]);
    let mut income = amounts.to_vec();
    let day = Weekday::new(weekday).unwrap();
    scale(
        &mut income,
        part.params().start().unwrap(),
        (row, handicap),
        day,
    );
    income
}

// covers: GAM-DIF-001, GAM-DIF-002
#[test]
fn an_impossible_computer_s_wood_and_ore_follow_the_week_as_row_gam_3_6() {
    // Survey `E10-bonus.md` §6, row GAM-3-6: three sawmills and three ore pits (6 each a day) on
    // Impossible give wood 11, 11, 10, 9, 9, 9, 9 and ore 9, 9, 11, 11, 10, 9, 9 by the day of the
    // week, 68 each a week (the wiki's and VCMI's sum: 64; D-94 the reading's, decision 55).
    let rules = rules();
    let mut game = game(&rules, IMPOSSIBLE, false);
    let (wood, ore) = ([11, 11, 10, 9, 9, 9, 9], [9, 9, 11, 11, 10, 9, 9]);
    let mut week = [0, 0];
    for day in 2..=8_u32 {
        let held = game.treasury(RED).unwrap()[GOLD.index()];
        let [red, blue] = next_day(&rules, &mut game);
        let weekday = usize::try_from((day - 1) % 7).unwrap();
        assert_eq!(red[WOOD.index()], wood[weekday], "day {day}");
        assert_eq!(red[ORE.index()], ore[weekday], "day {day}");
        week = [week[0] + red[WOOD.index()], week[1] + red[ORE.index()]];
        // The rare resources' income is 0, so are their sevenths; the hall's 500 gold × 3/2, the
        // Treasury's tenth on day 8 (a week's first) outside it (TD-33).
        assert_eq!([1, 3, 4, 5].map(|at| red[at]), [0; 4]);
        let interest = if day == 8 { held / 10 } else { 0 };
        assert_eq!(red[GOLD.index()], 750 + interest, "day {day}");
        // Blue, a human: its Village Hall alone, unraised.
        assert_eq!(blue, income([0, 0, 0, 0, 0, 0, 500]));
    }
    assert_eq!(week, [68, 68]);
}

// covers: GAM-DIF-002
#[test]
fn a_computer_s_gold_is_its_difficulty_s_share_and_a_human_s_whole() {
    let rules = rules();
    for (difficulty, gold) in [(0, 375), (1, 500), (2, 500), (3, 625), (4, 750)] {
        let mut computer = game(&rules, difficulty, false);
        assert_eq!(next_day(&rules, &mut computer)[0][GOLD.index()], gold);
        let mut human = game(&rules, difficulty, true);
        assert_eq!(
            next_day(&rules, &mut human)[0],
            income([6, 0, 6, 0, 0, 0, 500])
        );
    }
    // Expert: the quarter on wood and ore and one seventh of each after it (day 2, weekday 2).
    let mut expert = game(&rules, EXPERT, false);
    assert_eq!(
        next_day(&rules, &mut expert)[0],
        income([9, 0, 8, 0, 0, 0, 625])
    );
}

// covers: GAM-DIF-001, GAM-DIF-002
#[test]
fn a_hand_over_makes_the_colour_s_income_a_computer_s_from_the_next_day() {
    let rules = rules();
    let mut game = game(&rules, EASY, true);
    assert_eq!(next_day(&rules, &mut game)[0][GOLD.index()], 500);
    // Red handed to the computer (GAM-END-008): read at the next day's income.
    game.hand_over(RED, &mut Vec::new()).unwrap();
    assert_eq!(game.human(RED), Some(false));
    assert_eq!(next_day(&rules, &mut game)[0][GOLD.index()], 375);
    // The projections read the same income (the Thieves' Guild's row, the computer's weights).
    assert_eq!(game.day_income(&rules, RED, false)[GOLD.index()], 375);
}

// covers: GAM-DIF-002, GAM-END-009
#[test]
fn a_take_over_makes_the_colour_s_income_a_human_s_from_the_next_day() {
    let rules = rules();
    let mut game = game(&rules, EASY, false);
    assert_eq!(next_day(&rules, &mut game)[0][GOLD.index()], 375);
    // Red taken over by a person (E12 T9b): read at the next day's income.
    game.take_over(RED, &mut Vec::new()).unwrap();
    assert_eq!(game.human(RED), Some(true));
    assert_eq!(next_day(&rules, &mut game)[0][GOLD.index()], 500);
    assert_eq!(game.day_income(&rules, RED, false)[GOLD.index()], 500);
}

// covers: GAM-HCP-002
#[test]
fn the_handicap_cuts_each_day_s_resources_and_gold_but_not_the_treasury() {
    let rules = rules();
    for (handicap, wood, gold) in [(Handicap::Mild, 5, 425), (Handicap::Severe, 4, 350)] {
        let mut game = game(&rules, 1, true);
        game.set_start_choices(RED, handicap, None);
        for day in 2..=8_u32 {
            let held = game.treasury(RED).unwrap()[GOLD.index()];
            let red = next_day(&rules, &mut game)[0].clone();
            let interest = if day == 8 { held / 10 } else { 0 };
            assert_eq!(red, income([wood, 0, wood, 0, 0, 0, gold + interest]));
        }
    }
    // A handicapped computer loses its share of the raise too (Impossible, weekday 2: wood 11
    // raised, 11 − fl(11 × 0.3) = 7.7 kept as 7; gold 750 × 0.7).
    let mut game = game(&rules, IMPOSSIBLE, false);
    game.set_start_choices(RED, Handicap::Severe, None);
    assert_eq!(
        next_day(&rules, &mut game)[0],
        income([7, 0, 6, 0, 0, 0, 525])
    );
}

// covers: GAM-HCP-002
#[test]
fn severes_day_gold_truncates_one_below_seventy_percent_for_some_sums() {
    // A-65 accepted (`ADV-QUIRK-69`; survey §1.6): 350, 650, 700, 1 350 (a mine and a gold
    // specialist: 944) short one; a town's 500 to 4 000 and a mine's 1 000 multiples exact; the
    // resources never.
    let rules = rules();
    let severe = |gold: u32| {
        let amounts = income([90, 170, 180, 330, 1350, 7, gold]);
        scaled(&rules, &amounts, (None, Handicap::Severe), 1)
    };
    for (gold, kept) in [(350, 244), (650, 454), (700, 489), (1350, 944)] {
        assert_eq!(severe(gold)[GOLD.index()], kept);
    }
    for gold in [500, 1000, 2000, 3000, 4000, 5000] {
        assert_eq!(severe(gold)[GOLD.index()], gold * 7 / 10);
    }
    assert_eq!(severe(0)[..6], [63, 119, 126, 231, 945, 4]);
}

// covers: GAM-HCP-002
#[test]
fn the_left_out_shares_are_the_originals_doubles() {
    // `handicap_factors` 0x677998: 0.15 (0x3FC3333333333333, in [1/8, 1/4): its mantissa over
    // 2⁵⁵) and 0.3 (0x3FD3333333333333, in [1/4, 1/2): over 2⁵⁴); multiplying by the power of
    // two is exact in the x87's 53 bits.
    let mantissa = |kept, bits| left_out(kept).times(X87::int(1_u64 << bits)).trunc();
    assert_eq!(mantissa(85, 55), 0x0013_3333_3333_3333);
    assert_eq!(mantissa(70, 54), 0x0013_3333_3333_3333);
    assert_eq!(left_out(100), X87::ZERO);
}

// covers: GAM-DIF-002
#[test]
fn the_computer_s_gold_factors_are_the_originals_doubles() {
    // `player_gold_income` 0x4C7AE0 to 0x4C7B93: 0.75 (0x3FE8000000000000), 1.25
    // (0x3FF4000000000000) and 1.5 (0x3FF8000000000000): each exact.
    let rules = rules();
    let rows = rules.adventure().starting_resources();
    let factor = |d: usize| {
        let [num, den] = rows[d].computer_gold();
        X87::ratio(u32::from(num), u32::from(den), 53).unwrap()
    };
    let mantissa = |d, bits| factor(d).times(X87::int(1_u64 << bits)).trunc();
    assert_eq!(mantissa(0, 53), 0x0018_0000_0000_0000);
    assert_eq!(mantissa(3, 52), 0x0014_0000_0000_0000);
    assert_eq!(mantissa(4, 52), 0x0018_0000_0000_0000);
}

proptest! {
    // covers: GAM-DIF-002, GAM-HCP-002
    /// The products equal the exact rational ones (survey §1.6): a computer's gold floor(3g/4),
    /// floor(5g/4), floor(3g/2); Mild's floor(85r/100) on every amount; Severe's floor(7r/10) on
    /// the resources and that or one less on the gold; a human without a handicap keeps all.
    #[test]
    fn the_factors_equal_the_exact_rational_products(
        g in 0_u32..2_000_000,
        r in 0_u32..2_000_000,
        weekday in 1_u8..=7,
    ) {
        let rules = rules();
        let amounts = income([0, 0, 0, 0, 0, 0, g]);
        for (d, num, den) in [(0_u8, 3, 4), (1, 1, 1), (3, 5, 4), (4, 3, 2)] {
            let gold = scaled(&rules, &amounts, (Some(d), Handicap::None), weekday)[GOLD.index()];
            prop_assert_eq!(u64::from(gold), u64::from(g) * num / den);
        }
        let amounts = income([r, r, r, r, r, r, r]);
        prop_assert_eq!(scaled(&rules, &amounts, (None, Handicap::None), weekday), amounts.clone());
        let mild = scaled(&rules, &amounts, (None, Handicap::Mild), weekday);
        prop_assert!(mild.iter().all(|&kept| u64::from(kept) == u64::from(r) * 85 / 100));
        let severe = scaled(&rules, &amounts, (None, Handicap::Severe), weekday);
        let exact = r * 7 / 10;
        prop_assert!(severe[..6].iter().all(|&kept| kept == exact));
        prop_assert!(severe[6] == exact || severe[6] + 1 == exact);
        // The gold's share as the start's (GAM-HCP-001: the same double).
        let start = X87::int(u64::from(r)).times(share(70)).trunc();
        prop_assert_eq!(u64::from(severe[6]), start);
    }

    // covers: GAM-DIF-001
    /// A week of an unchanged income: each resource but the gold gains exactly its sevenths of a
    /// day's income (Expert's one, Impossible's two); the quarter alone gives wood and ore
    /// exactly floor(7w / 4) a week; the compounded wood and ore at least the two added (the
    /// wiki's and VCMI's sum, D-94).
    #[test]
    fn a_week_s_raise_sums_to_its_quarter_and_sevenths(
        amounts in proptest::array::uniform7(0_u32..200_000),
    ) {
        let rules = rules();
        let week = |difficulty| {
            let mut sums = [0_u64; 7];
            for weekday in 1..=7 {
                let day = scaled(&rules, &amounts, (Some(difficulty), Handicap::None), weekday);
                for (sum, amount) in sums.iter_mut().zip(day) {
                    *sum += u64::from(amount);
                }
            }
            sums
        };
        let plain = amounts.map(u64::from);
        let quarter = week(QUARTER_ONLY);
        for at in [WOOD.index(), ORE.index()] {
            prop_assert_eq!(quarter[at], 7 * plain[at] + 7 * plain[at] / 4);
        }
        for (difficulty, sevenths) in [(EXPERT, 1), (IMPOSSIBLE, 2)] {
            let sums = week(difficulty);
            for at in [1, 3, 4, 5] {
                prop_assert_eq!(sums[at], (7 + sevenths) * plain[at]);
            }
            for at in [WOOD.index(), ORE.index()] {
                let added = 7 * plain[at] + 7 * plain[at] / 4 + sevenths * plain[at];
                prop_assert!(sums[at] >= added);
            }
        }
    }

    // covers: GAM-HCP-002
    /// A handicapped income never exceeds the same income without (a computer's raised one too).
    #[test]
    fn a_handicapped_income_never_exceeds_the_same_without(
        amounts in proptest::array::uniform7(0_u32..2_000_000),
        difficulty in proptest::option::of(0_u8..=4),
        weekday in 1_u8..=7,
    ) {
        let rules = rules();
        let whole = scaled(&rules, &amounts, (difficulty, Handicap::None), weekday);
        for handicap in [Handicap::Mild, Handicap::Severe] {
            let cut = scaled(&rules, &amounts, (difficulty, handicap), weekday);
            prop_assert!(cut.iter().zip(&whole).all(|(cut, whole)| cut <= whole));
        }
    }
}

// covers: GAM-DIF-001, GAM-DIF-002, GAM-HCP-002
#[test]
fn the_factors_saturate_and_a_part_without_the_start_s_parameters_scales_nothing() {
    let rules = rules();
    let most = income([u32::MAX; 7]);
    assert_eq!(
        scaled(&rules, &most, (Some(IMPOSSIBLE), Handicap::None), 3),
        most
    );
    // The towns' test rules have no start parameters: a computer on Easy keeps a human's income.
    let plain = towns_rules();
    let day_income = |human: bool| {
        let mut setup = towns_setup(&plain);
        setup.players[0].human = human;
        setup.difficulty = EASY;
        let game = GameState::new(&plain, &setup, 7).unwrap();
        game.day_income(&plain, RED, false)
    };
    assert_eq!(day_income(false), day_income(true));
    assert!(day_income(false)[0] > 0);
}
