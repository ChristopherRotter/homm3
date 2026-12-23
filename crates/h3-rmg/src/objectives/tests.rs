//! The configuration's checks, the cost, the bounds and the choice between layouts, a preset
//! resolved. Whole objective maps are `h3-pack-rmg`'s tests.

extern crate std;

use alloc::vec;
use std::string::ToString;

use super::*;
use crate::objective::LayoutObjective as Aim;
use crate::settings::{MapSize, Settings};
use crate::tests::settings;

/// Weights 1 for `size`, nothing else on.
fn plain() -> Objectives {
    let mut weights = [0; AIMS];
    weights[Aim::Size as usize] = 1;
    Objectives {
        template: None,
        weights,
        bounds: [None; AIMS],
        sea_chance: [6_000, 10_000],
        sea_least: [2_000, 5_000],
        sea: [2_000, 5_000],
        gate_room: 60,
        work: 1_000,
        tries: 4,
        attempts: 1,
        redraws: 0,
        recounts: 0,
        passages_hold: false,
        moves: 0,
        fairness: Fairness::default(),
        look: None,
    }
}

/// `value` of `of` per objective named, nothing to measure for the others.
fn layout(measures: &[(Aim, u64, u64)]) -> LayoutMeasure {
    let mut out = LayoutMeasure::default();
    for &(objective, value, of) in measures {
        out.measured[objective as usize] = Measured { value, of };
    }
    out
}

#[test]
fn a_configuration_no_search_could_work_with_is_refused() {
    let ok = plain();
    // The settings' map, 72 x 72 on one level.
    let cells = 5_184;
    assert_eq!(settings().size.cells(settings().two_levels), cells);
    assert_eq!(ok.check(cells), Ok(()));
    // The cap's share of an attempt less 16 tries, the rest, 6 redraws with the two more
    // of a layout whose maps are all refused, and 10 recounts, and of the moves of the one map kept.
    let most = MAX_WORK / u64::from(MAX_ATTEMPTS) - u64::from(cells) * (17_000 + 12_000 + 160 + 16);
    let edge = Objectives {
        template: Some(u16::MAX),
        weights: [MAX_WEIGHT; AIMS],
        bounds: [Some(10_000); AIMS],
        sea_chance: [10_000; 2],
        sea_least: [10_000; 2],
        sea: [0, 10_000],
        gate_room: MAX_GATE_ROOM,
        work: most,
        tries: MAX_TRIES,
        attempts: MAX_ATTEMPTS,
        redraws: 6,
        recounts: 10,
        passages_hold: false,
        moves: 8,
        fairness: Fairness {
            weights: [MAX_WEIGHT.into(); 7],
            bounds: [Some(10_000); 7],
            ..Fairness::default()
        },
        look: Some(10_000),
    };
    assert_eq!(edge.run_work(cells), MAX_WORK);
    assert_eq!(edge.check(cells), Ok(()));
    let idle = Objectives {
        work: 0,
        tries: 1,
        ..ok
    };
    assert_eq!(idle.check(cells), Ok(()));
    let mut heavy = ok;
    heavy.weights[Aim::Pieces as usize] = MAX_WEIGHT + 1;
    let mut loose = ok;
    loose.bounds[Aim::Levels as usize] = Some(10_001);
    // A bound alone leaves the cost with nothing to weigh.
    let mut bare = Objectives {
        weights: [0; AIMS],
        ..ok
    };
    bare.bounds[Aim::Size as usize] = Some(1);
    let refused = [
        (
            heavy,
            SettingsError::Weight {
                objective: Aim::Pieces,
                weight: 1_001,
            },
            "the weight 1001 of `pieces`: 0 to 1000",
        ),
        (
            bare,
            SettingsError::NoObjective,
            "no objective has a weight",
        ),
        (
            loose,
            SettingsError::Bound {
                objective: Aim::Levels,
                bound: 10_001,
            },
            "the bound 10001 of `levels`: 0 to 10000 ten-thousandths",
        ),
        (
            Objectives {
                sea: [0, 10_001],
                ..ok
            },
            SettingsError::Sea(10_001),
            "the sea's target 10001: 0 to 10000 ten-thousandths",
        ),
        (
            Objectives {
                sea_least: [0, 10_002],
                ..ok
            },
            SettingsError::Sea(10_002),
            "the sea's target 10002: 0 to 10000 ten-thousandths",
        ),
        (
            Objectives {
                sea_chance: [10_000, 10_001],
                ..ok
            },
            SettingsError::SeaChance(10_001),
            "the chance of a sea 10001: 0 to 10000 ten-thousandths",
        ),
        (
            Objectives {
                gate_room: MAX_GATE_ROOM + 1,
                ..ok
            },
            SettingsError::GateRoom(401),
            "the gates' room 401: at most 400 cells",
        ),
        (
            Objectives {
                work: MAX_WORK + 1,
                ..ok
            },
            SettingsError::Work(MAX_WORK + 25_920_001),
            "the attempts, tries, redraws, recounts, moves and work come to 4025920001 site pairs: at most 4000000000",
        ),
        (
            Objectives {
                work: MAX_WORK / 2,
                attempts: 3,
                ..ok
            },
            SettingsError::Work(6_077_760_000),
            "the attempts, tries, redraws, recounts, moves and work come to 6077760000 site pairs: at most 4000000000",
        ),
        (
            Objectives {
                work: most + 1,
                ..edge
            },
            SettingsError::Work(MAX_WORK + 8),
            "the attempts, tries, redraws, recounts, moves and work come to 4000000008 site pairs: at most 4000000000",
        ),
        (
            Objectives { attempts: 0, ..ok },
            SettingsError::Attempts(0),
            "0 attempts: 1 to 8",
        ),
        (
            Objectives { attempts: 9, ..ok },
            SettingsError::Attempts(9),
            "9 attempts: 1 to 8",
        ),
        (
            Objectives { tries: 0, ..ok },
            SettingsError::Tries(0),
            "0 tries: 1 to 16",
        ),
        (
            Objectives { tries: 17, ..ok },
            SettingsError::Tries(17),
            "17 tries: 1 to 16",
        ),
        (
            Objectives {
                moves: u16::MAX,
                ..ok
            },
            SettingsError::Work(5_461_656_040),
            "the attempts, tries, redraws, recounts, moves and work come to 5461656040 site pairs: at most 4000000000",
        ),
        (
            Objectives {
                recounts: u16::MAX,
                ..ok
            },
            SettingsError::Work(5_461_656_040),
            "the attempts, tries, redraws, recounts, moves and work come to 5461656040 site pairs: at most 4000000000",
        ),
        (
            Objectives {
                attempts: MAX_ATTEMPTS,
                redraws: u8::MAX,
                recounts: u16::MAX,
                ..ok
            },
            SettingsError::Work(59_556_288_320),
            "the attempts, tries, redraws, recounts, moves and work come to 59556288320 site pairs: at most 4000000000",
        ),
        (
            Objectives {
                look: Some(10_001),
                ..ok
            },
            SettingsError::Look(10_001),
            "the look's limit 10001: at most 10000",
        ),
    ];
    for (objectives, error, message) in refused {
        // The settings' check ends with it.
        let with = Settings {
            generator: Generator::Objective(objectives),
            ..settings()
        };
        assert_eq!(with.check(), Err(error));
        assert_eq!(error.to_string(), message);
    }
    assert_eq!(settings().generator, Generator::Original);
    assert_eq!(Generator::default(), Generator::Original);
}

/// The attempts, the tries of each and the work have one cap: the most tries at the most attempts are too
/// much on the largest map without any work, about a minute's run, and not on one of half its cells. Four
/// attempts of six times the original's run each leave half the cap.
#[test]
fn whatever_makes_a_run_long_has_one_cap() {
    let most = Objectives {
        work: 0,
        tries: MAX_TRIES,
        attempts: MAX_ATTEMPTS,
        ..plain()
    };
    let largest = MapSize::ExtraLarge.cells(true);
    let too_much = SettingsError::Work(5_640_192_000);
    assert_eq!(most.check(largest), Err(too_much));
    assert_eq!(most.check(MapSize::ExtraLarge.cells(false)), Ok(()));
    let with = Settings {
        size: MapSize::ExtraLarge,
        two_levels: true,
        generator: Generator::Objective(most),
        ..settings()
    };
    assert_eq!(with.check(), Err(too_much));
    let fewer = Objectives {
        attempts: 5,
        ..most
    };
    assert_eq!(fewer.check(largest), Ok(()));
    // A run of the original's is a try and what comes after it.
    let original = Objectives {
        tries: 1,
        attempts: 1,
        ..most
    };
    assert!(4 * 6 * original.run_work(largest) <= MAX_WORK / 2);
    // So may two dozen redraws and a hundred recounts, once, and four times 11 of the one and 100 of the
    // other.
    let again = |attempts, redraws| Objectives {
        attempts,
        redraws,
        recounts: 100,
        ..original
    };
    assert_eq!(again(1, 24).run_work(largest), 1_766_707_200);
    assert_eq!(again(4, 11).check(largest), Ok(()));
    assert!(again(4, 14).check(largest).is_err());
    let endless = Objectives {
        work: u64::MAX,
        ..most
    };
    assert_eq!(endless.run_work(u32::MAX), u64::MAX);
}

#[test]
fn the_sea_has_a_target_with_water_alone() {
    let o = plain();
    let targets = [Water::None, Water::Normal, Water::Islands, Water::Random];
    assert_eq!(
        targets.map(|w| o.sea_target(w)),
        [None, Some(2_000), Some(5_000), None]
    );
}

/// The weighted mean of what has something to measure, finer than the scores: 1/3 and 1/4 weighted
/// 2 and 1 are 11/36, 30.555 555 6 %.
#[test]
fn the_cost_is_the_weighted_mean_of_the_scores() {
    let mut o = plain();
    o.weights[Aim::Size as usize] = 2;
    o.weights[Aim::Spread as usize] = 1;
    o.weights[Aim::Teleports as usize] = 4;
    let both = layout(&[(Aim::Size, 1, 3), (Aim::Spread, 1, 4), (Aim::NoZone, 9, 9)]);
    assert_eq!(o.cost(&both), 30_555_555);
    // A measure of 0 counts, none at all does not.
    let none = layout(&[
        (Aim::Size, 1, 3),
        (Aim::Spread, 1, 4),
        (Aim::Teleports, 0, 5),
    ]);
    assert_eq!(o.cost(&none), 13_095_238);
    assert_eq!(o.cost(&layout(&[])), 0);
    assert_eq!(o.cost(&layout(&[(Aim::Teleports, 7, 7)])), COST_WHOLE);
    // Never past a whole, the largest weights included.
    let worst = Objectives {
        weights: [MAX_WEIGHT; AIMS],
        ..o
    };
    let all = Aim::ALL.map(|aim| (aim, u64::MAX, 1));
    assert_eq!(worst.cost(&layout(&all)), COST_WHOLE);
    // Two layouts of one rounded score still differ.
    let close = [(33_336, 100_000), (10_001, 30_000)].map(|(v, of)| layout(&[(Aim::Size, v, of)]));
    assert_eq!(
        close.each_ref().map(|l| l.get(Aim::Size).score()),
        [3_334; 2]
    );
    let costs = close.each_ref().map(|l| plain().cost(l));
    assert_eq!(costs, [33_336_000, 33_336_667]);
}

#[test]
fn a_missed_bound_is_reported_and_weighs_more_than_the_cost() {
    let mut o = plain();
    o.bounds[Aim::Size as usize] = Some(2_500);
    o.bounds[Aim::Spread as usize] = Some(0);
    o.bounds[Aim::Levels as usize] = Some(0);
    let report = |measures, number| o.report(layout(measures), number);
    // A score on its bound keeps it, and nothing to measure misses none.
    let kept = report(&[(Aim::Size, 1, 4), (Aim::Spread, 0, 4)], 3);
    assert_eq!((kept.missed.len(), kept.excess(), kept.number), (0, 0, 3));
    assert_eq!((kept.cost, kept.lost, kept.sea), (25_000_000, 0, None));
    let missed = report(&[(Aim::Size, 1, 2), (Aim::Spread, 1, 10)], 0);
    assert_eq!(
        missed.missed,
        vec![
            MissedBound {
                objective: Aim::Size,
                bound: 2_500,
                score: 5_000,
            },
            MissedBound {
                objective: Aim::Spread,
                bound: 0,
                score: 1_000,
            },
        ]
    );
    assert_eq!(missed.excess(), 3_500);
    // Less excess first, whatever the cost; then less cost; an equal one is not better.
    let cheap = report(&[(Aim::Size, 0, 1), (Aim::Spread, 1, 10)], 1);
    let dear = report(&[(Aim::Size, 1, 4), (Aim::Spread, 0, 1)], 2);
    assert!(cheap.cost < dear.cost && cheap.excess() > dear.excess());
    assert!(dear.better_than(&cheap) && !cheap.better_than(&dear));
    assert!(cheap.better_than(&missed));
    let less = report(&[(Aim::Size, 1, 5), (Aim::Spread, 0, 1)], 5);
    assert!(less.better_than(&dear) && !dear.better_than(&less));
    assert!(!dear.better_than(&dear.clone()));
}

#[test]
fn a_preset_is_resolved_for_the_maps_size() {
    let preset = Preset {
        key: "p:q".into(),
        weights: plain().weights,
        bounds: [Some(7); AIMS],
        seas: [
            Seas {
                chance: [[21, 22], [23, 24], [25, 26], [27, 28]],
                share: [
                    [[21, 22], [23, 24]],
                    [[25, 26], [27, 28]],
                    [[29, 30], [31, 32]],
                    [[33, 34], [35, 36]],
                ],
            },
            Seas {
                chance: [[1, 2], [3, 4], [5, 6], [7, 8]],
                share: [
                    [[1, 2], [3, 4]],
                    [[5, 6], [7, 8]],
                    [[9, 10], [11, 12]],
                    [[13, 14], [15, 16]],
                ],
            },
        ],
        islands: [
            Seas {
                chance: [[51, 52], [53, 54], [55, 56], [57, 58]],
                share: [
                    [[61, 62], [63, 64]],
                    [[65, 66], [67, 68]],
                    [[69, 70], [71, 72]],
                    [[73, 74], [75, 76]],
                ],
            },
            Seas {
                chance: [[31, 32], [33, 34], [35, 36], [37, 38]],
                share: [
                    [[41, 42], [43, 44]],
                    [[45, 46], [47, 48]],
                    [[49, 50], [51, 52]],
                    [[53, 54], [55, 56]],
                ],
            },
        ],
        gate_room: 3,
        work: [
            [[11, 12], [13, 14], [15, 16], [17, 18]],
            [[1, 2], [3, 4], [5, 6], [7, 8]],
        ],
        tries: 5,
        attempts: 6,
        redraws: [
            [[21, 22], [23, 27], [25, 26], [24, 28]],
            [[1, 2], [3, 7], [5, 6], [4, 8]],
        ],
        recounts: [
            [[29, 30], [31, 28], [33, 34], [35, 36]],
            [[9, 10], [11, 8], [13, 14], [15, 16]],
        ],
        passages_hold: false,
        moves: [
            [[30, 40], [50, 60], [70, 80], [90, 100]],
            [[10, 20], [30, 40], [50, 60], [70, 80]],
        ],
        fairness: Fairness {
            horizon: 9,
            ..Fairness::default()
        },
        apart: [1, 2, 3, 4],
        look: Some(9),
    };
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    let [without, with] = [false, true].map(|on| Quirks::default().with(RMG_PARTITION_UNITS, on));
    let all = |quirks| sizes.map(|s| [false, true].map(|two| preset.objectives(quirks, s, two)));
    let both = [without, with].map(all);
    assert_eq!(both.map(|r| r.map(|s| s.map(|o| o.work))), preset.work);
    assert_eq!(
        both.map(|r| r.map(|s| s.map(|o| o.redraws))),
        preset.redraws
    );
    assert_eq!(
        both.map(|r| r.map(|s| s.map(|o| o.recounts))),
        preset.recounts
    );
    assert_eq!(both.map(|r| r.map(|s| s.map(|o| o.moves))), preset.moves);
    let resolved = Objectives {
        template: None,
        bounds: [Some(7); AIMS],
        sea_chance: [4, 34],
        sea_least: [7, 47],
        sea: [8, 48],
        gate_room: 3,
        work: 4,
        tries: 5,
        attempts: 6,
        redraws: 7,
        recounts: 8,
        passages_hold: false,
        moves: 40,
        fairness: Fairness {
            horizon: 9,
            apart: 2,
            ..Fairness::default()
        },
        look: Some(9),
        ..plain()
    };
    assert_eq!(preset.objectives(with, MapSize::Medium, true), resolved);
    // By rules without the flag other seas, another work, other tries on a layout and other moves, all
    // else the same.
    let without = preset.objectives(without, MapSize::Medium, true);
    let other = Objectives {
        sea_chance: [24, 54],
        sea_least: [27, 67],
        sea: [28, 68],
        work: 14,
        redraws: 27,
        recounts: 28,
        moves: 60,
        ..resolved
    };
    assert_eq!(without, other);
    assert_eq!(RMG_OBJECTIVE_VERSION, 5);
}
