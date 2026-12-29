//! The objective generator over the packs' tables (E30 T2b, ADR-0032): its presets' file; maps from
//! a preset, by hand and with a named template; the tries' independence, the best one kept, the
//! lost ones; the refusals; arbitrary configurations.

use h3_content::Quirks;
use h3_rmg::{
    AIMS, BalanceMeasure, BalanceObjective, COST_WHOLE, Cells, Choices, CrtRand, Fairness, Fit,
    GenerateError, GeneratedMap, Generator, LayoutMeasure, LayoutObjective, LayoutReport,
    LookMeasure, MAX_ATTEMPTS, MAX_GATE_ROOM, MAX_TRIES, MAX_WEIGHT, MAX_WORK, MapFormat, MapSize,
    NoTrace, Objectives, Pace, Placement, Preset, Probe, Refusal, SEA_TARGETS, SITE_TEMPLATE,
    SITE_ZONE_POSITION, Seas, Settings, SettingsError, StepState, Trace, WORST, Water,
    ZoneGenerator, generate, kept_templates, resolve_random,
};
use proptest::prelude::*;

use super::fairest::guards_as_drawn;
use super::generate::{
    any_choices, choices, lone, one_template, original, settings, with_town, zone_row,
};
use super::look::flipped;
use super::*;

/// What a run tells its trace, of its last attempt; the draws are all attempts'.
#[derive(Debug, Default)]
pub(super) struct Tries {
    /// The attempts before it.
    pub(super) earlier: Vec<Tries>,
    /// The draws before it.
    pub(super) from: usize,
    pub(super) draws: Vec<(u32, u32)>,
    /// The tries begun, each with the draws before it, the steps' ends, the zones after its step 1
    /// and its layout after step 6.
    pub(super) tries: Vec<Try>,
    /// The kept try's report, and the steps' ends after it.
    pub(super) kept: Option<LayoutReport>,
    pub(super) after: Vec<u8>,
    /// The redraws begun of its layout, as the tries, their steps from 4 on.
    pub(super) redraws: Vec<Try>,
    stop: Option<u8>,
    /// The sea's target.
    sea: Option<u16>,
    /// The tries' layouts measured against no sea: which target is a map's is said with the kept one.
    dry: Vec<Option<LayoutMeasure>>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Try {
    pub(super) number: u8,
    pub(super) from: usize,
    pub(super) steps: Vec<u8>,
    pub(super) zones: Vec<ZoneGenerator>,
    pub(super) layout: Option<LayoutMeasure>,
}

impl Tries {
    /// Attempt `number`'s part.
    pub(super) fn attempt(&self, number: u8) -> &Self {
        self.earlier.get(usize::from(number)).unwrap_or(self)
    }
}

impl Trace for Tries {
    fn attempt_begins(&mut self, number: u8) {
        if number > 0 {
            let before = Self {
                tries: std::mem::take(&mut self.tries),
                kept: self.kept.take(),
                after: std::mem::take(&mut self.after),
                redraws: std::mem::take(&mut self.redraws),
                from: self.from,
                ..Self::default()
            };
            self.dry.clear();
            self.from = self.draws.len();
            self.earlier.push(before);
        }
        assert_eq!(self.earlier.len(), usize::from(number));
    }

    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn try_begins(&mut self, number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {
        self.dry.push(None);
        self.tries.push(Try {
            number,
            from: self.draws.len(),
            ..Try::default()
        });
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        if report.sea == Some(0) {
            let dry = self.dry.drain(..);
            (self.tries.iter_mut().zip(dry)).for_each(|(t, dry)| t.layout = dry);
        }
        self.kept = Some(report.clone());
    }

    fn redraw_begins(&mut self, number: u8) {
        self.redraws.push(Try {
            number,
            from: self.draws.len(),
            ..Try::default()
        });
        assert_eq!(self.redraws.len(), usize::from(number));
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if let (Some(redraw), Some(kept)) = (self.redraws.last_mut(), &self.kept) {
            redraw.steps.push(step);
            if step == 6 {
                redraw.layout = LayoutMeasure::new(&state, kept.sea);
            }
            return;
        }
        match (self.tries.last_mut(), &self.kept) {
            (Some(t), None) => {
                t.steps.push(step);
                match step {
                    1 => t.zones = state.zones.to_vec(),
                    6 => {
                        t.layout = LayoutMeasure::new(&state, self.sea);
                        self.dry[usize::from(t.number)] = LayoutMeasure::new(&state, Some(0));
                    }
                    _ => {}
                }
            }
            _ => self.after.push(step),
        }
    }

    fn stop_after(&self) -> Option<u8> {
        self.stop
    }
}

pub(super) fn default_preset() -> Preset {
    let known = presets(&ORIGINAL_PRESETS).unwrap();
    known.into_iter().find(|p| p.key == DEFAULT_PRESET).unwrap()
}

pub(super) fn with(objectives: Objectives, s: Settings) -> Settings {
    Settings {
        generator: Generator::Objective(objectives),
        ..s
    }
}

/// `s` with the default preset's objectives, but a part of its work: the search's whole one takes
/// long without the optimiser, and nothing here hangs on how good a layout is. No limit on the look
/// either: a made table's maps have none to be compared with.
pub(super) fn by_default(s: Settings) -> (Objectives, Settings) {
    by_rules(&original("base:faithful").0, s)
}

/// [`by_default`] with the seas of `core`'s rules, not of `base:faithful`'s.
pub(super) fn by_rules(core: &Ruleset, s: Settings) -> (Objectives, Settings) {
    let objectives = default_preset().objectives(core.quirks(), s.size, s.two_levels);
    let work = objectives.work / 10;
    let objectives = Objectives {
        work,
        look: None,
        redraws: 0,
        recounts: 0,
        ..objectives
    };
    (objectives, with(objectives, s))
}

pub(super) fn traced(
    packs: &(Ruleset, RmgRuleset),
    s: &Settings,
    seed: u32,
    stop: Option<u8>,
) -> (Result<GeneratedMap, GenerateError>, Tries) {
    let sea = match s.generator {
        Generator::Objective(objectives) => objectives.sea_target(s.water),
        Generator::Original => None,
    };
    traced_on(packs, s, seed, stop, sea)
}

/// [`traced`], the layouts measured against the target `sea`, which the generation draws where `s`
/// leaves the water random or gives a range; against no sea on a map with a kept try that is meant dry.
fn traced_on(
    (core, part): &(Ruleset, RmgRuleset),
    s: &Settings,
    seed: u32,
    stop: Option<u8>,
    sea: Option<u16>,
) -> (Result<GeneratedMap, GenerateError>, Tries) {
    let mut trace = Tries {
        stop,
        sea,
        ..Tries::default()
    };
    (generate(core, part, s, seed, &mut trace), trace)
}

/// The default preset (E30 decision 10): the lab's weights, the equal starts' 1 beside them, no
/// bound, the original's two kinds of maps with normal water and its mean sea with islands
/// (decision 15), one try (E30 T2e), more work the larger the map. Every size's configuration is
/// accepted.
#[test]
fn the_default_preset_is_the_labs() {
    let preset = default_preset();
    let weight = |name: &str| {
        let at = LayoutObjective::ALL.iter().position(|o| o.name() == name);
        preset.weights[at.unwrap()]
    };
    assert_eq!(
        [
            "teleports",
            "unmade",
            "size",
            "worst_size",
            "spread",
            "levels",
            "no_zone",
            "sea",
            "starts"
        ]
        .map(weight),
        [4, 4, 2, 1, 1, 1, 1, 1, 1]
    );
    assert_eq!(
        ["shipyards", "apart", "ungated", "pieces"].map(weight),
        [0; 4]
    );
    assert_eq!(preset.bounds, [None; AIMS]);
    // The original's chances and seas by map size (E30 decision 23): small maps mostly dry.
    let two_kinds = Seas {
        chance: [
            [3_600, 1_600],
            [6_000, 7_100],
            [8_400, 6_300],
            [7_400, 6_400],
        ],
        share: [
            [[300, 1_500], [500, 4_500]],
            [[2_500, 5_700]; 2],
            [[2_700, 5_900]; 2],
            [[3_300, 6_500]; 2],
        ],
    };
    // Where `partition_units` is off each of its maps has a sea, so ours do (decision 25).
    let always = Seas {
        chance: [[10_000; 2]; 4],
        share: [
            [[2_100, 4_100], [2_800, 5_300]],
            [[3_400, 6_300], [3_200, 6_400]],
            [[2_900, 5_800], [3_600, 6_900]],
            [[3_400, 6_000], [4_200, 6_900]],
        ],
    };
    assert_eq!(preset.seas, [always, two_kinds]);
    // The original's islands lie in more sea by the rules without the flag (decision 26).
    let islands = [
        [
            [[5_500, 7_400], [6_000, 7_900]],
            [[5_400, 7_800], [5_500, 8_000]],
            [[5_500, 7_900], [5_200, 7_700]],
            [[5_200, 7_600], [5_500, 7_800]],
        ],
        [
            [[2_900, 4_100], [2_000, 5_600]],
            [[2_100, 7_100], [1_800, 7_400]],
            [[2_400, 7_600], [1_500, 7_300]],
            [[2_400, 7_400], [2_200, 7_600]],
        ],
    ];
    let chance = [[10_000; 2]; 4];
    assert_eq!(preset.islands, islands.map(|share| Seas { chance, share }));
    assert_eq!((preset.tries, preset.attempts), (1, 4));
    // The balance as the user decided (2026-12-22), which is the measure's default for each size; two
    // sides that never meet the one bound.
    let mut fairness = Fairness::of(MapSize::Small);
    fairness.bounds[BalanceObjective::Shut as usize] = Some(0);
    assert_eq!(preset.fairness, fairness);
    assert_eq!(preset.apart, [4, 7, 7, 7]);
    // What is tried on a layout, less where a run takes most of the price already (decision 21).
    let redraws = [
        [[1, 0], [1, 0], [1, 0], [1, 0]],
        [[1, 1], [2, 1], [2, 0], [0, 0]],
    ];
    let recounts = [
        [[10, 13], [30, 30], [30, 47], [45, 40]],
        [[50, 20], [30, 30], [30, 40], [30, 50]],
    ];
    assert_eq!((preset.redraws, preset.recounts), (redraws, recounts));
    // The original's look, a limit one in twenty of its own maps is beyond (E30 decision 14).
    assert_eq!(preset.look, Some(1_000));
    // Room for gates between the levels (E30 decision 16).
    assert_eq!(preset.gate_room, 60);
    // No guard between two zones is walked round (E30 decision 24).
    assert!(preset.passages_hold);
    // What the recounts leave of the price, nothing on small maps.
    let moves = [
        [[0, 0], [60, 130], [60, 0], [0, 90]],
        [[0, 0], [100, 80], [70, 110], [60, 300]],
    ];
    assert_eq!(preset.moves, moves);
    let [off, on] = preset.work;
    assert!(on.is_sorted_by(|a, b| a[0] < b[0] && a[1] < b[1]));
    assert!(on.iter().all(|w| w[0] < w[1]));
    // By the rules under which the original is done sooner (decision 25), never more of it.
    let [off, on] = [off, on].map(|work| work.as_flattened().to_vec());
    assert!(off.iter().zip(&on).all(|(off, on)| off <= on));
    // A whole run of it, all four attempts, leaves most of the cap to what else a run may do.
    let largest = MapSize::ExtraLarge;
    let objectives = preset.objectives(Quirks::default(), largest, true);
    let work = objectives.run_work(largest.cells(true));
    assert!(work < MAX_WORK / 3, "{work}");
}

/// The second preset (decision 21) makes the same layouts and judges the maps alike: a variant of the
/// default. It tries more on each at every size.
#[test]
fn the_fair_preset_tries_more_on_the_same_layouts() {
    let known = presets(&ORIGINAL_PRESETS).unwrap();
    let keys: Vec<&str> = known.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, [DEFAULT_PRESET, "sod:fair"]);
    let [default, fair] = &known[..] else {
        unreachable!("two keys");
    };
    let same = Preset {
        key: default.key.clone(),
        redraws: default.redraws,
        recounts: default.recounts,
        moves: default.moves,
        ..fair.clone()
    };
    assert_eq!(same, *default);
    let redraws = |p: &Preset| p.redraws.as_flattened().as_flattened().to_vec();
    assert!(redraws(fair).iter().min() > redraws(default).iter().max());
    let recounts = |p: &Preset| p.recounts.as_flattened().as_flattened().to_vec();
    let mut both = recounts(fair).into_iter().zip(recounts(default));
    assert!(both.all(|(more, less)| more >= less));
    let moves = |p: &Preset| p.moves.as_flattened().as_flattened().to_vec();
    let mut both = moves(fair).into_iter().zip(moves(default));
    assert!(both.all(|(more, less)| more >= less));
    // The cap on a run's work leaves room for both at every size, whoever plays and by either set of
    // rules.
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    let rules = ["base:faithful", "base:strict-fixed"].map(|p| original(p).0.quirks());
    for (size, two_levels) in sizes.into_iter().flat_map(|s| [(s, false), (s, true)]) {
        for (players, computers) in (1..=8).flat_map(|p| (0..=8 - p).map(move |c| (p, c))) {
            if players + computers < 2 {
                continue;
            }
            let choices = Choices {
                two_levels,
                ..choices(size, players, computers)
            };
            for (preset, quirks) in known.iter().flat_map(|p| rules.iter().map(move |q| (p, q))) {
                let objectives = preset.objectives(*quirks, size, two_levels);
                assert_eq!(
                    with(objectives, settings(&choices)).check(),
                    Ok(()),
                    "{}",
                    preset.key
                );
            }
        }
    }
}

#[test]
fn the_synthetic_presets_are_as_written() {
    let known = presets(&[(SYNTHETIC_CORE, SYNTHETIC_PRESETS)]).unwrap();
    let [plain, strict, more] = &known[..] else {
        panic!("{known:?}");
    };
    let set = |values: &[(LayoutObjective, u16)]| {
        let mut out = [None; AIMS];
        for &(objective, value) in values {
            out[objective as usize] = Some(value);
        }
        out
    };
    let (teleports, size, spread) = (
        LayoutObjective::Teleports,
        LayoutObjective::Size,
        LayoutObjective::Spread,
    );
    assert_eq!(
        *plain,
        Preset {
            key: "synthetic:plain".to_owned(),
            weights: set(&[(teleports, 3), (size, 1)]).map(Option::unwrap_or_default),
            bounds: set(&[(size, 9_000)]),
            seas: [
                Seas {
                    chance: [
                        [6_500, 6_600],
                        [7_500, 7_600],
                        [8_500, 8_600],
                        [9_500, 9_600]
                    ],
                    share: [
                        [[2_100, 3_100], [2_200, 3_200]],
                        [[2_300, 3_300], [2_400, 3_400]],
                        [[2_500, 3_500], [2_600, 3_600]],
                        [[2_700, 3_700], [2_800, 3_800]],
                    ],
                },
                Seas {
                    chance: [
                        [2_500, 2_600],
                        [3_500, 3_600],
                        [4_500, 4_600],
                        [5_500, 5_600]
                    ],
                    share: [
                        [[500, 1_500], [600, 1_700]],
                        [[1_600; 2], [1_700; 2]],
                        [[1_700, 2_700], [1_800, 2_900]],
                        [[1_800, 2_800], [1_900, 3_000]],
                    ],
                },
            ],
            islands: [
                Seas {
                    chance: [
                        [7_000, 7_100],
                        [7_500, 7_600],
                        [8_000, 8_100],
                        [8_500, 8_600]
                    ],
                    share: [
                        [[6_000, 7_000], [6_050, 7_050]],
                        [[6_100, 7_100], [6_150, 7_150]],
                        [[6_200, 7_200], [6_250, 7_250]],
                        [[6_300, 7_300], [6_350, 7_350]],
                    ],
                },
                Seas {
                    chance: [
                        [3_000, 3_100],
                        [4_000, 4_100],
                        [5_000, 5_100],
                        [6_000, 6_100]
                    ],
                    share: [
                        [[4_000, 5_000], [4_050, 5_050]],
                        [[4_100, 5_100], [4_150, 5_150]],
                        [[4_200, 5_200], [4_250, 5_250]],
                        [[4_300, 5_300], [4_350, 5_350]],
                    ],
                },
            ],
            gate_room: 30,
            passages_hold: false,
            moves: [
                [[12, 22], [32, 42], [52, 62], [72, 82]],
                [[10, 20], [30, 40], [50, 60], [70, 80]],
            ],
            work: [
                [[900, 1_900], [2_900, 3_900], [4_900, 5_900], [6_900, 7_900]],
                [
                    [1_000, 2_000],
                    [3_000, 4_000],
                    [5_000, 6_000],
                    [7_000, 8_000]
                ],
            ],
            tries: 2,
            attempts: 3,
            redraws: [
                [[3, 2], [1, 0], [0, 4], [2, 6]],
                [[2, 3], [0, 1], [4, 0], [1, 5]],
            ],
            recounts: [
                [[4, 7], [6, 9], [8, 12], [13, 0]],
                [[5, 6], [7, 8], [9, 10], [0, 11]],
            ],
            fairness: Fairness {
                pace: Pace {
                    day: 1_000,
                    boats: false,
                    beats: [100, 200, 300, 400, 500],
                    ..Pace::default()
                },
                horizon: 20,
                contest: 2,
                basics: 5,
                apart: 3,
                mines: [10, 11, 12, 13, 14, 15, 16],
                weights: [4, 0, 0, 0, 0, 0, 1],
                bounds: [Some(9_500), None, None, None, None, None, None],
            },
            apart: [3, 4, 5, 6],
            look: Some(2_500),
        }
    );
    // The variant: the first preset's but for what it gives itself.
    let expected = Preset {
        key: "synthetic:more".to_owned(),
        redraws: [
            [[2, 1], [4, 3], [6, 5], [8, 7]],
            [[1, 2], [3, 4], [5, 6], [7, 8]],
        ],
        recounts: [
            [[10, 9], [12, 11], [14, 13], [16, 15]],
            [[9, 10], [11, 12], [13, 14], [15, 16]],
        ],
        moves: [
            [[25, 15], [45, 35], [65, 55], [85, 75]],
            [[15, 25], [35, 45], [55, 65], [75, 85]],
        ],
        ..plain.clone()
    };
    assert_eq!(*more, expected);
    assert_eq!(strict.look, None, "left out");
    assert_eq!(strict.key, "synthetic:strict");
    assert_eq!(strict.bounds, set(&[(size, 0), (spread, 0)]));
    assert_eq!(strict.fairness.bounds[0], Some(0));
    assert_eq!(strict.fairness.weights, [0; 7]);
    // A pack folder without the file has none.
    assert_eq!(presets(&[(SYNTHETIC_CORE, "")]), Ok(vec![]));
}

#[test]
fn malformed_presets_are_refused() {
    let core = SYNTHETIC_CORE;
    let with = |from: &str, to: &str| {
        assert!(SYNTHETIC_PRESETS.contains(from), "{from}");
        presets(&[(core, &SYNTHETIC_PRESETS.replacen(from, to, 1))]).unwrap_err()
    };
    for (from, to) in [
        ("tries = 2", "tries = 256"),
        ("tries = 2", "attempts = 2"),
        ("attempts = 3\n", ""),
        ("[preset.redraws]", "[preset.again]"),
        ("small = [2, 3]", "small = [2, 256]"),
        ("small = [5, 6]", "small = 5"),
        ("[preset.sea.islands.partition_units_off]\n", ""),
        (
            "small = { chance = [7000, 7100], share = [[6000, 7000], [6050, 7050]] }\n",
            "",
        ),
        (
            "small = { chance = [2500, 2600], share = [[500, 1500], [600, 1700]] }\n",
            "",
        ),
        (
            "small = { chance = [6500, 6600], share = [[2100, 3100], [2200, 3200]] }\n",
            "",
        ),
        ("partition_units_on]", "always]"),
        ("partition_units_off]", "never]"),
        ("chance = [6500, 6600], ", ""),
        ("[2500, 2600]", "[2500]"),
        ("gate_room = 30\n", ""),
        ("passages_hold = false\n", ""),
        ("[preset.moves]", "[preset.steps]"),
        ("medium = [3000, 4000]", "medium = [3000]"),
        ("weight = 3", "weight = -3"),
        ("weight = 3", "value = 3"),
        ("horizon = 20\n", ""),
        ("boats = false", "boats = 0"),
        ("[100, 200, 300, 400, 500]", "[100, 200, 300, 400]"),
        // One too many is no list of theirs either, wherever two or five are asked for.
        (
            "[100, 200, 300, 400, 500]",
            "[100, 200, 300, 400, 500, 600]",
        ),
        ("medium = [3000, 4000]", "medium = [3000, 4000, 5000]"),
        ("small = [2, 3]", "small = [2, 3, 1]"),
        ("small = [5, 6]", "small = [5, 6, 7]"),
        ("small = [9, 10]", "small = [9, 10, 100]"),
        ("small = [1, 2]", "small = [100, 1, 2]"),
        ("chance = [2500, 2600]", "chance = [2500, 2600, 2700]"),
        ("[500, 1500]", "[500, 1500, 2500]"),
        ("[[500, 1500], ", "[[400, 500], [500, 1500], "),
        ("extra_large = 6 }", "huge = 6 }"),
        ("gold = 16", "gold = -16"),
    ] {
        assert!(matches!(with(from, to), RmgPackError::Syntax(_)), "{to}");
    }
    let one_more = with("[5, 6]", "[5, 6, 7]").to_string();
    assert!(
        one_more.contains("a list of 3 where 2 are asked for"),
        "{one_more}"
    );
    for (from, to, why) in [
        ("synthetic:plain", "plain", "`plain` is not a valid key"),
        (
            "synthetic:plain",
            "sod:plain",
            "pack `synthetic` defines the preset `sod:plain` outside its namespace",
        ),
        (
            "teleports =",
            "portals =",
            "the preset `synthetic:plain` names no objective `portals`",
        ),
        (
            "shut =",
            "teleports =",
            "the preset `synthetic:plain` names no objective `teleports`",
        ),
        (
            "synthetic:strict",
            "synthetic:plain",
            "the preset `synthetic:plain` is defined twice",
        ),
        (
            "synthetic:more",
            "synthetic:strict",
            "the preset `synthetic:strict` is defined twice",
        ),
        (
            "synthetic:more",
            "sod:more",
            "pack `synthetic` defines the preset `sod:more` outside its namespace",
        ),
        (
            "of = \"synthetic:plain\"",
            "of = \"synthetic:best\"",
            "the preset `synthetic:more` is a variant of `synthetic:best`, which this file has not",
        ),
    ] {
        let error = with(from, to);
        assert!(matches!(error, RmgPackError::Invalid(_)));
        assert!(error.to_string().starts_with(why), "{error}");
    }
    // Refused values, one of them at the largest size on two levels alone.
    let preset = |error| RmgPackError::Preset {
        key: "synthetic:plain".to_owned(),
        error,
    };
    let tries = with("tries = 2", "tries = 0");
    assert_eq!(tries, preset(SettingsError::Tries(0)));
    assert_eq!(
        tries.to_string(),
        "the preset `synthetic:plain`: 0 tries: 1 to 16"
    );
    assert_eq!(
        with("[7000, 8000]", "[7000, 8000000000]"),
        preset(SettingsError::Work(26_190_053_376))
    );
    assert_eq!(
        with("attempts = 3", "attempts = 9"),
        preset(SettingsError::Attempts(9))
    );
    assert_eq!(
        with("[[500, 1500]", "[[1501, 1500]"),
        RmgPackError::Invalid(
            "the preset `synthetic:plain`: the sea's least target 1501 is above its greatest 1500"
                .to_owned()
        )
    );
    // On two levels as well.
    assert_eq!(
        with("[1900, 3000]", "[3001, 3000]"),
        RmgPackError::Invalid(
            "the preset `synthetic:plain`: the sea's least target 3001 is above its greatest 3000"
                .to_owned()
        )
    );
    // By either rules.
    assert_eq!(
        with("[2800, 3800]", "[3801, 3800]"),
        RmgPackError::Invalid(
            "the preset `synthetic:plain`: the sea's least target 3801 is above its greatest 3800"
                .to_owned()
        )
    );
    // With islands.
    assert_eq!(
        with("[6350, 7350]", "[7351, 7350]"),
        RmgPackError::Invalid(
            "the preset `synthetic:plain`: the sea's least target 7351 is above its greatest 7350"
                .to_owned()
        )
    );
    assert_eq!(
        with("[6000, 6100]", "[6000, 10001]"),
        preset(SettingsError::SeaChance(10_001))
    );
    assert_eq!(
        with("[9500, 9600]", "[10001, 9600]"),
        preset(SettingsError::SeaChance(10_001))
    );
    assert_eq!(
        with("[2700, 3700]", "[2700, 10001]"),
        preset(SettingsError::Sea(10_001))
    );
    // One size's alone, the recounts with its redraws and all attempts, the moves once.
    let run_of = |redraws: u64, recounts: u64, moves: u64| {
        let a_cell = 2 * 1_000 + 1_000 + (redraws + 2) * 2_000 + recounts * 16;
        let cells = 144 * 144 * 2;
        SettingsError::Work(3 * (8_000 + cells * a_cell) + cells * moves * 16)
    };
    assert_eq!(with("[0, 11]", "[0, 5000]"), preset(run_of(5, 5_000, 80)));
    assert_eq!(with("[70, 80]", "[70, 9000]"), preset(run_of(5, 11, 9_000)));
    assert_eq!(
        with("[15, 16]", "[15, 5000]"),
        RmgPackError::Preset {
            key: "synthetic:more".to_owned(),
            error: run_of(8, 5_000, 85),
        }
    );
    // One size's alone.
    assert_eq!(
        with("[5500, 5600]", "[5500, 10001]"),
        preset(SettingsError::SeaChance(10_001))
    );
    assert_eq!(
        with("[1800, 2800]", "[1800, 10001]"),
        preset(SettingsError::Sea(10_001))
    );
    assert_eq!(
        with("extra_large = 6 }", "extra_large = 113 }").to_string(),
        "the preset `synthetic:plain`: the balance's `apart` 113: 1 to 112"
    );
    assert_eq!(
        with("look = 2500", "look = 10001"),
        preset(SettingsError::Look(10_001))
    );
    assert_eq!(
        with("gate_room = 30", "gate_room = 401"),
        preset(SettingsError::GateRoom(401))
    );
    assert!(matches!(
        presets(&[("", SYNTHETIC_PRESETS)]),
        Err(RmgPackError::Core(_))
    ));
}

/// A map from the default preset: whole (every step ran on the kept try), reported, the same again
/// for the same inputs, and a game starts on its file. The placements' draws are gone from the
/// original's stream, everything else of the frame is on it.
#[test]
fn a_preset_makes_a_whole_map_and_its_report() {
    let packs = original("base:faithful");
    let (objectives, s) = by_default(settings(&choices(MapSize::Small, 2, 0)));
    let (map, trace) = traced(packs, &s, 5, None);
    let map = map.unwrap();
    assert_eq!(map.settings.generator, Generator::Objective(objectives));
    let report = map.report.as_ref().unwrap();
    assert_eq!(trace.kept.as_ref(), Some(report));
    assert_eq!(report.cost, objectives.cost(&report.layout));
    assert!(report.cost < COST_WHOLE && report.missed.is_empty());
    assert_eq!(trace.tries.len(), usize::from(objectives.tries));
    assert_eq!(trace.after, [0, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
    assert!(trace.draws.iter().all(|d| d.0 != SITE_ZONE_POSITION));
    let again = generate(&packs.0, &packs.1, &s, 5, &mut NoTrace);
    assert_eq!(again.as_ref(), Ok(&map));
    // Another seed, another map; the original's has no report.
    let other = generate(&packs.0, &packs.1, &s, 6, &mut NoTrace).unwrap();
    assert_ne!(other.cells, map.cells);
    let plain = Settings {
        generator: Generator::Original,
        ..s
    };
    let (theirs, trace) = traced(packs, &plain, 5, None);
    let theirs = theirs.unwrap();
    assert_eq!(
        (theirs.report, trace.tries, trace.kept),
        (None, vec![], None)
    );
    assert_eq!(theirs.template.index, map.template.index);
    let bytes = h3_map::generated::write(&map, &packs.0, &packs.1).unwrap();
    game::game_on("objective-5", &bytes, 0);
}

/// An objective map is a map file as the original's is, in each format (increment 2's exit (a)):
/// written, read back, imported, a game set up on it for its two players.
#[test]
fn a_game_is_set_up_on_an_objective_map_of_each_format() {
    let packs = original("base:faithful");
    for (format, two_levels) in [
        (MapFormat::RoE, false),
        (MapFormat::AB, true),
        (MapFormat::SoD, true),
    ] {
        let mut base = settings(&choices(MapSize::Small, 2, 0));
        (base.format, base.two_levels) = (format, two_levels);
        let (_, s) = by_default(base);
        let map = generate(&packs.0, &packs.1, &s, 11, &mut NoTrace).unwrap();
        assert!(map.report.is_some());
        let bytes = h3_map::generated::write(&map, &packs.0, &packs.1).unwrap();
        let id = format!("objective-{format:?}");
        assert_eq!(game::game_on(&id, &bytes, 0).players, 2, "{id}");
    }
}

/// The tries (ADR-0032 points 3 and 5): each starts from one state of the original's stream and
/// has a stream of its own, so with the same share of the work it lays the zones out the same
/// whatever number follow it; the best measured layout is kept, and the later steps run on it.
#[test]
fn the_best_of_independent_tries_is_kept() {
    let packs = original("base:faithful");
    let (objectives, _) = by_default(settings(&choices(MapSize::Small, 2, 0)));
    let run = |tries: u8, seed| {
        let o = Objectives {
            tries,
            work: 1_000 * u64::from(tries),
            ..objectives
        };
        let s = with(o, settings(&choices(MapSize::Small, 2, 0)));
        let (map, trace) = traced(packs, &s, seed, Some(7));
        assert_eq!(map, Err(GenerateError::Stopped { step: 7 }));
        trace
    };
    let mut kept = std::collections::BTreeSet::new();
    for seed in 0..6 {
        let all = run(6, seed);
        assert_eq!(run(2, seed).tries, all.tries[..2]);
        let numbers: Vec<u8> = all.tries.iter().map(|t| t.number).collect();
        assert_eq!(numbers, [0, 1, 2, 3, 4, 5]);
        // Two layouts differ.
        assert_ne!(all.tries[0].zones, all.tries[1].zones);
        // The town types are drawn once, before the first try, and are every try's.
        let towns = |t: &Try| t.zones.iter().map(|z| z.town_type).collect::<Vec<_>>();
        assert!(all.tries.iter().all(|t| towns(t) == towns(&all.tries[0])));
        let report = all.kept.unwrap();
        let judged = |t: &Try| Some(objectives.report(t.layout.clone()?, t.number));
        let reports: Vec<LayoutReport> = all.tries.iter().filter_map(judged).collect();
        let best = (reports.iter()).min_by_key(|r| (r.excess(), r.cost, r.number));
        let lost = all.tries.iter().filter(|t| t.layout.is_none()).count();
        let best = LayoutReport {
            lost: lost as u8,
            sea: report.sea,
            ..best.unwrap().clone()
        };
        assert_eq!(report, best);
        kept.insert(report.number);
        assert_eq!(all.after, [0, 7]);
    }
    assert!(kept.len() > 1, "{kept:?}");
}

/// Asks the probe for each try's map before its steps, then holds the steps to it.
#[derive(Default)]
struct Probed {
    draws: Vec<(u32, u32)>,
    map: Option<(Cells, Vec<ZoneGenerator>)>,
    islands: bool,
    /// The tries, those whose map the probe drew, those whose step 2 drew it, and whose step 3 the
    /// islands'.
    seen: [usize; 4],
}

/// Per cell of the first level, or of all, its zone and whether it is land.
fn ground(cells: &Cells, surface: bool) -> Vec<(u8, bool)> {
    let (side, _, levels) = cells.size();
    let area = (side * side * if surface { 1 } else { levels }) as usize;
    let of = |c: &h3_rmg::Cell| (c.zone_byte(), c.is_land());
    cells.cells()[..area].iter().map(of).collect()
}

impl Probed {
    /// A level drawn alone is the whole map's.
    fn levels(&self, layout: &[Placement], probe: &mut dyn Probe) {
        // Level 1's zones in each other's places, level 0's as they were.
        let mut below = layout.to_vec();
        let on: Vec<usize> = (0..below.len())
            .filter(|&k| below[k].position[2] == 1)
            .collect();
        for (&from, &to) in on.iter().zip(on.iter().rev()) {
            below[to] = layout[from];
        }
        probe.draw(layout);
        let above = probe.above(layout).cloned();
        let under = probe.below(&below).cloned();
        let whole = probe.draw(&below).map(|d| d.cells.clone());
        if on.is_empty() {
            assert_eq!(above.as_ref(), self.map.as_ref().map(|m| &m.0));
            return;
        }
        assert_eq!(under, whole);
        if let (Some(above), Some((map, _))) = (above, &self.map) {
            let (first, second) = above.cells().split_at(map.cells().len() / 2);
            assert!(second.iter().all(|c| *c == h3_rmg::Cell::RESET));
            for (a, b) in first.iter().zip(map.cells()) {
                assert_eq!(a.zone_byte(), b.zone_byte());
                assert!(self.islands || a == b);
            }
        }
    }
}

impl Trace for Probed {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn try_begins(&mut self, _number: u8, layout: &[Placement], probe: &mut dyn Probe) {
        let mut draw = |layout: &[Placement]| {
            let drawn = probe.draw(layout)?;
            Some((drawn.cells.clone(), drawn.zones.to_vec()))
        };
        self.map = draw(layout);
        // Another layout between, its zones' places exchanged: nothing of it stays.
        let mut other = layout.to_vec();
        other.reverse();
        draw(&other);
        assert_eq!(draw(layout), self.map);
        self.levels(layout, probe);
        self.seen[0] += 1;
        self.seen[1] += usize::from(self.map.is_some());
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn before_repair(&mut self, step: u8, cells: &Cells, zones: &[ZoneGenerator]) {
        // It comes after the try began; the probe has no map where step 3 will refuse the layout.
        let Some((theirs, boxed)) = &self.map else {
            return;
        };
        let zone = |c: &Cells, surface| -> Vec<u8> {
            ground(c, surface).into_iter().map(|c| c.0).collect()
        };
        if step == 2 {
            assert!(zone(cells, false) == zone(theirs, false));
            // The probe's islands have their land already, which step 2 does not draw.
            assert!(self.islands || cells == theirs);
            self.seen[2] += 1;
        } else if zone(cells, true) == zone(theirs, true) {
            // Step 2's repair, which takes the pockets no fill reached and the gates' room, left the
            // surface alone: its coasts are the probe's.
            assert!(ground(cells, true) == ground(theirs, true));
            let surface = |zones: &[ZoneGenerator]| -> Vec<ZoneGenerator> {
                let of = zones.iter().filter(|z| z.position[2] == 0);
                of.cloned().collect()
            };
            assert_eq!(surface(boxed), surface(zones));
            self.seen[3] += 1;
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// The probe shows the map the run then draws and repairs: step 2's cells and the zones' shapes of
/// step 3, on both levels, with every water and in both profiles; and the run never notices it.
#[test]
fn the_probe_draws_the_map_the_layout_gets() {
    let mut seen = [0; 4];
    for profile in ["base:faithful", "base:strict-fixed"] {
        let packs = original(profile);
        for (size, seeds) in [(MapSize::Small, 4), (MapSize::Medium, 1)] {
            for (two_levels, water) in [false, true]
                .into_iter()
                .flat_map(|l| [Water::None, Water::Normal, Water::Islands].map(|w| (l, w)))
            {
                for seed in 0..seeds {
                    let mut base = settings(&choices(size, 2, 0));
                    (base.two_levels, base.water) = (two_levels, water);
                    let (mut objectives, _) = by_rules(&packs.0, base);
                    objectives.tries = 2;
                    let s = with(objectives, base);
                    let mut trace = Probed {
                        islands: water == Water::Islands,
                        ..Probed::default()
                    };
                    let probed = generate(&packs.0, &packs.1, &s, seed, &mut trace);
                    let (plain, tries) = traced(packs, &s, seed, Some(6));
                    assert_eq!((probed, &trace.draws), (plain, &tries.draws));
                    let passed = tries.tries.iter().filter(|t| t.steps.contains(&3)).count();
                    assert_eq!(trace.seen[2], passed);
                    for (sum, n) in seen.iter_mut().zip(trace.seen) {
                        *sum += n;
                    }
                }
            }
        }
    }
    assert!(seen[0] == 120 && seen[2] > 90 && seen[3] > 10, "{seen:?}");
}

/// Asks the probe for the first try's layout with every size of a level the one of `sizes`, then for
/// the layout itself: whether each has a map, whole, of level 0 and below the last whole one's; at
/// last whether the resized one has one below the layout itself.
struct Resized {
    sizes: [Option<i32>; 2],
    drawn: Option<[bool; 7]>,
}

impl Trace for Resized {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn try_begins(&mut self, _number: u8, layout: &[Placement], probe: &mut dyn Probe) {
        let resized: Vec<Placement> = (layout.iter())
            .map(|&p| Placement {
                size: self.sizes[p.position[2] as usize].unwrap_or(p.size),
                ..p
            })
            .collect();
        let mut has = |l: &[Placement]| {
            let whole = probe.draw(l).is_some();
            [whole, probe.above(l).is_some(), probe.below(l).is_some()]
        };
        let ([a, b, c], [d, e, f]) = (has(&resized), has(layout));
        self.drawn = Some([a, b, c, d, e, f, probe.below(&resized).is_some()]);
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn stop_after(&self) -> Option<u8> {
        Some(1)
    }
}

/// A layout the run would refuse has no map: a border's limit of 0 in step 2, a coast's in step 3
/// (RMG-QUIRK-3), on the level that has it. The probe draws the next layout all the same. On one
/// level nothing is drawn below, and below a level 0 that is refused neither.
#[test]
fn a_layout_a_step_refuses_has_no_map() {
    let packs = original("base:faithful");
    let (yes, no) = (true, false);
    let (one, two) = ([Some(0), None], [None, Some(0)]);
    let coast = [Some(1), None];
    for (two_levels, water, sizes, drawn) in [
        (false, Water::None, one, [no, no, no, yes, yes, no, no]),
        (false, Water::None, coast, [yes, yes, no, yes, yes, no, no]),
        (false, Water::Islands, coast, [no, no, no, yes, yes, no, no]),
        (true, Water::None, one, [no, no, no, yes, yes, yes, yes]),
        (true, Water::None, two, [no, yes, no, yes, yes, yes, no]),
        (
            true,
            Water::Islands,
            coast,
            [no, no, no, yes, yes, yes, yes],
        ),
    ] {
        let mut base = settings(&choices(MapSize::Small, 2, 0));
        (base.water, base.two_levels) = (water, two_levels);
        let (_, s) = by_default(base);
        let mut trace = Resized { sizes, drawn: None };
        let map = generate(&packs.0, &packs.1, &s, 5, &mut trace);
        assert_eq!(map, Err(GenerateError::Stopped { step: 1 }));
        assert_eq!(trace.drawn, Some(drawn), "{two_levels} {water:?} {sizes:?}");
    }
}

/// Nor has one with more zones than a cell's byte tells apart (RMG-QUIRK-4): 8XM8's 48 zones, of
/// one cell's size in `strict-fixed`, get over 207 water zones. Every such layout is refused,
/// whether or not the 256th zone finds a free cell and fills without end.
#[test]
fn a_layout_of_256_zones_has_no_map() {
    let packs = original("base:strict-fixed");
    let mut base = settings(&choices(MapSize::Large, 8, 0));
    base.water = Water::Normal;
    let template = (packs.1.templates().iter()).position(|t| t.name == "8XM8");
    let objectives = Objectives {
        template: template.map(|t| t as u16),
        work: 0,
        tries: 1,
        ..default_preset().objectives(packs.0.quirks(), MapSize::Large, false)
    };
    let mut trace = Resized {
        sizes: [Some(1), None],
        drawn: None,
    };
    let s = with(objectives, base);
    let map = generate(&packs.0, &packs.1, &s, 5, &mut trace);
    assert_eq!(map, Err(GenerateError::Stopped { step: 1 }));
    assert_eq!(
        trace.drawn,
        Some([false, false, false, true, true, false, false])
    );
}

/// A bound outweighs the cost, in the search and among the tries, and a missed one is reported, not
/// refused.
#[test]
fn a_bound_chooses_the_try_and_a_missed_one_is_reported() {
    let packs = original("base:faithful");
    let s = settings(&choices(MapSize::Small, 2, 0));
    let objectives = Objectives {
        tries: 4,
        ..by_default(s).0
    };
    let (spread, size) = (LayoutObjective::Spread, LayoutObjective::Size);
    let mut bounded = objectives;
    bounded.bounds[spread as usize] = Some(0);
    let (mut maps, mut spreads, mut costs) = (0, [0; 2], [0; 2]);
    // Eight are too few to show it: a map's spread hangs more on its layout than on the bound.
    for seed in 0..24 {
        let free = generate(&packs.0, &packs.1, &with(objectives, s), seed, &mut NoTrace);
        let held = generate(&packs.0, &packs.1, &with(bounded, s), seed, &mut NoTrace);
        // A later step may refuse either kept layout.
        let (Ok(free), Ok(held)) = (free, held) else {
            continue;
        };
        let (free, held) = (free.report.unwrap(), held.report.unwrap());
        let score = held.layout.get(spread).score();
        assert_eq!(held.missed.len(), 1);
        assert_eq!(
            (held.missed[0].objective, held.missed[0].score),
            (spread, score)
        );
        assert_eq!(held.excess(), score);
        maps += 1;
        for (k, report) in [&free, &held].into_iter().enumerate() {
            spreads[k] += u64::from(report.layout.get(spread).score());
            costs[k] += report.cost;
        }
    }
    // Each map is a search of its own: what the bound buys and costs shows over all.
    assert!(maps > 16 && spreads[1] < spreads[0] && costs[1] > costs[0]);
    // A bound every layout keeps changes nothing.
    let mut loose = objectives;
    loose.bounds[size as usize] = Some(10_000);
    let a = generate(&packs.0, &packs.1, &with(loose, s), 1, &mut NoTrace).unwrap();
    let b = generate(&packs.0, &packs.1, &with(objectives, s), 1, &mut NoTrace).unwrap();
    assert_eq!((a.report, a.cells), (b.report, b.cells));
}

// covers: RMG-AIM-013
/// A weight on equal starts makes them more alike.
#[test]
fn equal_starts_are_searched_for() {
    let packs = original("base:faithful");
    let s = settings(&choices(MapSize::Small, 2, 0));
    let starts = |weight: u16| -> [u64; 2] {
        let (mut objectives, _) = by_default(s);
        objectives.weights[LayoutObjective::Starts as usize] = weight;
        let each = (0..6).map(|seed| {
            let (_, trace) = traced(packs, &with(objectives, s), seed, Some(6));
            let layout = trace.kept.unwrap().layout;
            let measured = layout.get(LayoutObjective::Starts);
            let both = layout.starts.into_iter().flatten();
            assert_eq!(measured.value, both.clone().map(u64::from).sum::<u64>());
            assert_eq!(measured.of, both.count() as u64 * u64::from(WORST));
            [measured.score().into(), measured.of]
        });
        each.fold([0; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    };
    let [free, asked] = [0, 20].map(starts);
    assert_eq!(free[1], 12 * u64::from(WORST));
    assert!(3 * asked[0] < 2 * free[0], "{free:?} {asked:?}");
}

/// The template by its index (E30 decision 12): made whatever the draw, which is still the
/// frame's; refused when the settings do not keep it or the table has no such one.
#[test]
fn a_named_template_is_taken_if_the_settings_keep_it() {
    let packs = original("base:faithful");
    let s = settings(&choices(MapSize::Small, 2, 0));
    let (objectives, _) = by_default(s);
    let at = |name: &str| {
        let all = packs.1.templates().iter();
        let index = all.clone().position(|t| t.name == name).unwrap();
        u16::try_from(index).unwrap()
    };
    let named = |template| {
        let o = Objectives {
            template: Some(template),
            ..objectives
        };
        traced(packs, &with(o, s), 3, None)
    };
    let (drawn, plain) = traced(packs, &with(objectives, s), 3, Some(1));
    assert_eq!(drawn, Err(GenerateError::Stopped { step: 1 }));
    for name in ["2SM2a", "2SM4d"] {
        let (map, trace) = named(at(name));
        let map = map.unwrap();
        assert_eq!(
            (map.template_name.as_str(), map.template.index),
            (name, usize::from(at(name)))
        );
        assert_eq!(trace.draws[0], plain.draws[0]);
        assert_eq!(trace.draws[0].0, SITE_TEMPLATE);
    }
    // An XL template on a small map, and an index past the table.
    for template in [at("8XM8"), u16::MAX] {
        let refused = GenerateError::TemplateNotKept { template };
        let (map, trace) = named(template);
        assert_eq!(map, Err(refused.clone()));
        assert_eq!(trace.tries, []);
        assert_eq!(
            refused.to_string(),
            format!("template {template} does not fit the settings")
        );
    }
}

/// The sea's target is the configuration's, by the map's water (RMG-AIM-012): the same layouts
/// against other targets are other scores, and without water there is nothing to measure.
#[test]
fn the_seas_target_is_the_configurations() {
    let packs = original("base:faithful");
    let sea = |water, targets: [u16; 2]| {
        let mut base = settings(&choices(MapSize::Small, 2, 0));
        base.water = water;
        let (objectives, _) = by_default(base);
        let o = Objectives {
            sea_chance: [10_000; 2],
            sea_least: targets,
            sea: targets,
            tries: 1,
            ..objectives
        };
        let (_, trace) = traced(packs, &with(o, base), 5, Some(6));
        trace.kept.unwrap().layout.get(LayoutObjective::Sea)
    };
    assert_eq!(sea(Water::None, SEA_TARGETS).of, 0);
    let (low, high) = ([1_000, 0], [9_000, 0]);
    assert!(sea(Water::Normal, low).of > 0);
    assert_ne!(sea(Water::Normal, low), sea(Water::Normal, high));
    // With islands the first target says nothing.
    assert_eq!(sea(Water::Islands, low), sea(Water::Islands, high));
    assert_ne!(sea(Water::Islands, low), sea(Water::Islands, SEA_TARGETS));
}

// covers: RMG-AIM-012
/// A map meant dry is dry in both profiles, and one meant to have a sea has one: whether, its seed
/// says once for all tries, by the chance alone.
#[test]
fn a_map_with_normal_water_is_dry_or_has_a_sea() {
    let mut base = settings(&choices(MapSize::Small, 2, 0));
    base.water = Water::Normal;
    let (objectives, _) = by_default(base);
    // The template with the most room for a sea: its bases are the least.
    let templates = original("base:faithful").1.templates();
    let bases = |&t: &usize| -> i32 {
        let zones = templates[t].zones.iter();
        zones.map(|z| z.base_size * z.base_size).sum()
    };
    let fit = Fit::new(36, 1, Water::Normal, 2, 0);
    let known = kept_templates(templates, fit).into_iter();
    let template = known.min_by_key(bases).unwrap();
    let o = Objectives {
        template: Some(u16::try_from(template).unwrap()),
        sea_chance: [5_000, 10_000],
        // One target, where the default draws each map's own.
        sea_least: [4_500, 5_000],
        sea: [4_500, 5_000],
        ..objectives
    };
    let mut kinds = [0; 2];
    for seed in 0..8 {
        let mut meant = Vec::new();
        for (profile, tries) in [
            ("base:faithful", 1),
            ("base:strict-fixed", 1),
            ("base:faithful", 2),
        ] {
            let (_, trace) = traced(
                original(profile),
                &with(Objectives { tries, ..o }, base),
                seed,
                Some(6),
            );
            let kept = trace.kept.unwrap();
            let sea = kept.layout.get(LayoutObjective::Sea);
            match kept.sea {
                // Under a hundredth of the level, a twentieth of the error's whole; else what the
                // repair leaves of the target, over a third of the level.
                Some(0) => assert!(sea.score() < 500, "{seed} {profile} {sea:?}"),
                Some(4_500) => assert!(sea.score() < 2_000, "{seed} {profile} {sea:?}"),
                other => panic!("{other:?}"),
            }
            meant.push(kept.sea);
        }
        assert!(meant.iter().all(|&sea| sea == meant[0]));
        kinds[usize::from(meant[0] == Some(0))] += 1;
    }
    assert!(kinds.iter().all(|&n| n > 0), "{kinds:?}");
}

// covers: RMG-AIM-012
/// The default's seas follow the original's by the same rules (E30 decisions 25 and 26), and what decides
/// is the one flag: by rules between the profiles too, whatever their other flags are.
#[test]
fn the_seas_go_by_partition_units_alone() {
    let mut base = settings(&choices(MapSize::Small, 2, 0));
    base.water = Water::Normal;
    let flags = ["quirk.rmg.partition_units", "quirk.rmg.cosmetic"];
    for (profile, was) in [("base:faithful", true), ("base:strict-fixed", false)] {
        let (core, _) = original(profile);
        let (units, cosmetic) = (
            flipped(flags[0], profile, was),
            flipped(flags[1], profile, was),
        );
        for (core, on) in [(core, was), (&units.0, !was), (&cosmetic.0, was)] {
            let o = by_rules(core, base).0;
            let sea = [o.sea_chance, o.sea_least, o.sea];
            let expected = match on {
                true => [[3_600, 10_000], [300, 2_900], [1_500, 4_100]],
                false => [[10_000; 2], [2_100, 5_500], [4_100, 7_400]],
            };
            assert_eq!(sea, expected, "{profile}");
        }
    }
    // Where every map has a sea none is meant dry, each has its own share, and the layout has it.
    let packs = original("base:strict-fixed");
    for (water, [least, most], off) in [
        (Water::Normal, [2_100, 4_100], 2_000),
        // So much sea leaves small zones, whose own water is felt more.
        (Water::Islands, [5_500, 7_400], 3_000),
    ] {
        base.water = water;
        let (_, s) = by_rules(&packs.0, base);
        let mut meant: Vec<u16> = (0..12)
            .map(|seed| {
                let kept = traced(packs, &s, seed, Some(6)).1.kept.unwrap();
                let score = kept.layout.get(LayoutObjective::Sea).score();
                assert!(score < off, "{seed}: {score}");
                kept.sea.unwrap()
            })
            .collect();
        meant.sort_unstable();
        assert!(meant[0] >= least && meant[11] <= most, "{meant:?}");
        assert!(meant[11] - meant[0] > 1_000, "{meant:?}");
    }
}

/// The configuration is checked with the settings, before anything runs.
#[test]
fn a_refused_configuration_generates_nothing() {
    let packs = original("base:faithful");
    let (objectives, _) = by_default(settings(&choices(MapSize::Small, 2, 0)));
    let tries = MAX_TRIES + 1;
    let s = with(
        Objectives {
            tries,
            ..objectives
        },
        settings(&choices(MapSize::Small, 2, 0)),
    );
    let (map, trace) = traced(packs, &s, 3, None);
    let refused = GenerateError::Settings(SettingsError::Tries(tries));
    assert_eq!((map, trace.draws.len()), (Err(refused), 0));
}

/// A stop before step 6 ends the run in its first try; one after it once a try is kept.
#[test]
fn a_stop_ends_the_first_try_or_the_kept_one() {
    let packs = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let objectives = Objectives {
        tries: 4,
        ..by_default(base).0
    };
    let s = with(objectives, base);
    for step in 0..=8 {
        let (map, trace) = traced(packs, &s, 5, Some(step));
        assert_eq!(map, Err(GenerateError::Stopped { step }));
        let begun = [0, 1, 4][usize::from(step > 0) + usize::from(step > 5)];
        assert_eq!(trace.tries.len(), begun, "step {step}");
        assert_eq!(trace.kept.is_some(), step > 5);
    }
}

/// A pack whose maps a step may refuse. Dirt's pictures being plain only, a dirt cell beside another
/// terrain finds no transition shape (RMG-QUIRK-3): whether one comes to lie there hangs on the
/// layout.
pub(super) fn plain_dirt() -> (Ruleset, RmgRuleset) {
    let rmg = one_template(&[
        with_town(zone_row(1, "human_start", 10, 1, "111111111", "00000001")),
        with_town(zone_row(
            2,
            "computer_start",
            10,
            2,
            "111111111",
            "10000001",
        )),
    ])
    .replace(
        "[[0, 0, 2], [0, 1, 1], [8, 0, 1], [9, 0, 1], [10, 0, 1], [11, 0, 1], [12, 0, 1], \
         [13, 0, 1], [16, 0, 1], [24, 0, 1]]",
        "[[0, 0, 2], [0, 1, 1]]",
    );
    lone("lone:on", &rmg)
}

/// A try a ported step refuses is lost and counted, the best of the others kept; only when every
/// one is lost is the run refused, with the first one's error.
#[test]
fn a_refused_try_is_lost_and_all_refused_end_the_run() {
    let packs = plain_dirt();
    let mut base = settings(&choices(MapSize::Small, 1, 1));
    base.water = Water::Normal;
    let (mut objectives, _) = by_default(base);
    (objectives.work, objectives.tries) = (0, 4);
    // Of a sea this large, not the small one a small map draws, some tries are refused.
    (objectives.sea_least[0], objectives.sea[0]) = (4_500, 4_500);
    let s = with(objectives, base);
    let (mut some, mut all) = (0, 0);
    for seed in 0..30 {
        let (map, trace) = traced(&packs, &s, seed, Some(6));
        let lost = trace.tries.iter().filter(|t| t.layout.is_none()).count();
        assert_eq!(trace.tries.len(), 4);
        match (lost, &map) {
            (4, Err(e)) => {
                // The first try's error, which it gives alone too.
                let one = with(
                    Objectives {
                        tries: 1,
                        ..objectives
                    },
                    base,
                );
                assert_eq!(traced(&packs, &one, seed, Some(6)).0.as_ref(), Err(e));
                assert!(!matches!(e, GenerateError::Stopped { .. }));
                assert_eq!(trace.kept, None);
                all += 1;
            }
            (_, Err(GenerateError::Stopped { step: 6 })) => {
                let kept = trace.kept.unwrap();
                assert_eq!(usize::from(kept.lost), lost);
                assert!(trace.tries[usize::from(kept.number)].layout.is_some());
                some += usize::from(lost > 0);
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(some > 0 && all > 0, "{some} {all}");
}

/// How a balance is judged, every number within its range, its ends often.
fn any_judge() -> impl Strategy<Value = Fairness> {
    let number =
        |least: u32, most: u32| prop_oneof![1 => Just(least), 1 => Just(most), 6 => least..=most];
    let pace = (
        number(1, 100_000),
        proptest::collection::vec(number(1, 10_000), 13),
        number(1, 10),
        any::<bool>(),
        proptest::collection::vec(number(0, 7), 9),
        proptest::collection::vec(prop_oneof![number(0, 100_000), number(0, 1_000_000_000)], 5),
    );
    let pace = pace.prop_map(|(day, prices, pickup, boats, homes, mut armies)| {
        armies.sort_unstable();
        Pace {
            day,
            land: core::array::from_fn(|k| prices[k]),
            water: prices[8],
            roads: core::array::from_fn(|k| prices[9 + k]),
            native: prices[12],
            pickup,
            boats,
            homes: core::array::from_fn(|k| homes[k]),
            beats: core::array::from_fn(|k| armies[k]),
        }
    });
    (
        prop_oneof![Just(Pace::default()), pace],
        proptest::collection::vec(number(1, 112), 4),
        proptest::collection::vec(number(0, 1_000_000), 7),
        proptest::collection::vec(number(0, 1_000), 7),
        proptest::collection::vec(proptest::option::weighted(0.2, 0u16..=10_000), 7),
    )
        .prop_map(|(pace, days, mines, weights, bounds)| Fairness {
            pace,
            horizon: days[0],
            contest: days[1],
            basics: days[2],
            apart: days[3],
            mines: core::array::from_fn(|k| mines[k]),
            weights: core::array::from_fn(|k| weights[k]),
            bounds: core::array::from_fn(|k| bounds[k]),
        })
}

/// Configurations, one in eight with a value past its cap.
fn any_objectives() -> impl Strategy<Value = Objectives> {
    let weight = prop_oneof![1 => Just(0u16), 2 => 1u16..=1_000];
    let good = (
        proptest::option::weighted(0.5, 0u16..80),
        proptest::collection::vec(weight, AIMS),
        proptest::collection::vec(proptest::option::of(0u16..=10_000), AIMS),
        // The sea's least targets and its targets.
        any::<[[u16; 2]; 2]>().prop_map(|sea| sea.map(|both| both.map(|share| share % 10_001))),
        // Its chances, among them a sure sea and none.
        [(); 2].map(|()| prop_oneof![2 => 0u16..=10_000, 1 => Just(0), 1 => Just(10_000)]),
        prop_oneof![1 => Just(0u16), 1 => Just(60u16), 1 => 0u16..=MAX_GATE_ROOM],
        // Half of them search on drawn maps too: the first takes 7 776 (S) to 290 304 (XL) pairs of
        // work.
        prop_oneof![0u64..=20_000, 300_000u64..=2_000_000],
        1u8..5,
        1u8..4,
        // The passages, and the search over the obstacles.
        (any::<bool>(), prop_oneof![1 => Just(0u16), 2 => 0u16..=200]),
        any_judge(),
        // Among them limits that every map and that none keeps; the redraws and recounts.
        (
            proptest::option::of(prop_oneof![0u16..=2_000, 0u16..=10_000]),
            0u8..3,
            prop_oneof![Just(0u16), 1u16..12],
        ),
    );
    let spoiled = prop_oneof![7 => Just(None), 1 => (0usize..13).prop_map(Some)];
    (good, spoiled, 0..AIMS).prop_map(|(good, spoiled, k)| {
        let (
            template,
            weights,
            bounds,
            [sea_least, sea],
            sea_chance,
            gate_room,
            work,
            tries,
            attempts,
            (passages_hold, moves),
            fairness,
            (look, redraws, recounts),
        ) = good;
        let mut o = Objectives {
            template,
            weights: core::array::from_fn(|k| weights[k]),
            bounds: core::array::from_fn(|k| bounds[k]),
            sea_chance,
            sea_least,
            sea,
            gate_room,
            work,
            tries,
            attempts,
            redraws,
            recounts,
            passages_hold,
            moves,
            fairness,
            look,
        };
        match spoiled {
            None => {}
            Some(0) => o.weights = [0; AIMS],
            Some(1) => o.weights[k] = MAX_WEIGHT + 1,
            Some(2) => o.bounds[k] = Some(10_001),
            Some(3) if k % 4 > 1 => o.sea_least[k % 2] = 10_001,
            Some(3) => o.sea[k % 2] = 10_001,
            Some(4) => o.work = MAX_WORK + 1,
            Some(5) => o.sea_chance[k % 2] = 10_001,
            Some(6) => o.gate_room = MAX_GATE_ROOM + 1,
            Some(8) => o.fairness.horizon = 113,
            Some(9) => o.fairness.pace.beats = [1, 0, 0, 0, 0],
            Some(7) => o.attempts = (k as u8 % 2) * (MAX_ATTEMPTS + 1),
            Some(10) => o.look = Some(10_001),
            Some(11) if k % 2 == 0 => (o.attempts, o.recounts) = (MAX_ATTEMPTS, u16::MAX),
            Some(11) => (o.moves, o.work) = (u16::MAX, MAX_WORK - 1),
            Some(_) => o.tries = (k as u8 % 2) * (MAX_TRIES + 1),
        }
        o
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 16, ..ProptestConfig::default() })]

    /// Increment 2's exit (a): arbitrary choices, configurations, seeds and named templates never
    /// panic. A configuration the settings' check refuses is refused as it says; else the same
    /// inputs give the same end, a map or an error; a map has the template asked for, and its report
    /// is a fresh measure of the try kept, judged by the configuration.
    #[test]
    fn arbitrary_objectives_never_panic(
        c in any_choices(),
        mut objectives in any_objectives(),
        kept in any::<bool>(),
        seed in any::<u32>(),
        fixed in any::<bool>(),
    ) {
        let packs = original(if fixed { "base:strict-fixed" } else { "base:faithful" });
        let Ok(s) = resolve_random(&c, &mut CrtRand::new(seed)) else {
            return Ok(());
        };
        // A large map makes one try: the time is the ported steps'.
        let cells = s.size.cells(s.two_levels);
        if cells >= 11_664 && objectives.check(cells).is_ok() {
            (objectives.tries, objectives.attempts) = (1, 1);
            objectives.redraws = objectives.redraws.min(1);
        }
        // Half of the named templates are among those the settings keep.
        if let (Some(template), true) = (objectives.template, kept) {
            let levels = 1 + i32::from(s.two_levels);
            let (humans, computers) = (s.players.into(), s.computers.into());
            let fit = Fit::new(s.size.side(), levels, s.water, humans, computers);
            let known = kept_templates(packs.1.templates(), fit);
            if !known.is_empty() {
                let index = known[usize::from(template) % known.len()];
                objectives.template = Some(u16::try_from(index).unwrap());
            }
        }
        let s = with(objectives, s);
        let map = generate(&packs.0, &packs.1, &s, seed, &mut NoTrace);
        if let Err(refused) = objectives.check(cells) {
            prop_assert_eq!(map, Err(GenerateError::Settings(refused)));
            return Ok(());
        }
        let water = map.as_ref().map_or(s.water, |map| map.settings.water);
        let reported = map.as_ref().ok().and_then(|map| map.report.as_ref()?.sea);
        let (again, trace) = traced_on(packs, &s, seed, None, reported);
        prop_assert_eq!(&again, &map);
        if let Ok(map) = map {
            let finished = map.finished.as_ref().unwrap();
            // The balance is a fresh measure's, and what it misses is what the map was refused for.
            let balance = finished.balance.as_ref().unwrap();
            let fairness = &objectives.fairness;
            prop_assert_eq!(&balance.measure, &BalanceMeasure::new(&map, fairness));
            prop_assert_eq!(balance.total, balance.measure.total(&fairness.weights));
            let all = BalanceObjective::ALL.into_iter().zip(fairness.bounds);
            let mut above: Vec<u32> = all
                .filter_map(|(o, bound)| {
                    balance.measure.get(o).checked_sub(bound?.into()).filter(|&by| by > 0)
                })
                .collect();
            prop_assert!(finished.attempt < objectives.attempts);
            let made = trace.earlier.len();
            prop_assert_eq!(made, finished.thrown.len());
            let table = objectives.look.and(packs.1.look());
            let look = table.map(|table| table.score(&LookMeasure::new(&map)));
            prop_assert_eq!(finished.look, look);
            // The look is asked last; how far the map is from each gate adds up.
            above.extend(look.zip(objectives.look).and_then(|(look, limit)| {
                look.score.checked_sub(limit.into()).filter(|&by| by > 0)
            }));
            let refused: Vec<_> = finished.refusals.iter().map(Refusal::excess).collect();
            prop_assert_eq!(&refused, &above.iter().copied().map(Some).collect::<Vec<_>>());
            prop_assert_eq!(finished.excess(), Some(above.iter().sum()));
            let trace = trace.attempt(finished.attempt);
            guards_as_drawn(&packs.0, &map)?;
            let report = map.report.unwrap();
            prop_assert!(report.number < objectives.tries && report.lost < objectives.tries);
            // The layout's report is the kept map's: a redraw makes the connections anew.
            // As many redraws as asked for, up to two more until a map of the layout passes.
            let asked = usize::from(objectives.redraws);
            let passed = finished.redraws.iter().position(|r| r.refusals.is_empty());
            let redraws = match (asked, passed) {
                (0, _) => 0,
                (_, None) => asked + 2,
                (_, Some(first)) => asked.max(first),
            };
            prop_assert_eq!(finished.redraws.len(), 1 + redraws);
            prop_assert_eq!(trace.redraws.len(), redraws);
            let made = match finished.redraw {
                0 => &trace.tries[usize::from(report.number)],
                number => &trace.redraws[usize::from(number) - 1],
            };
            let measured = made.layout.clone();
            let mut fresh = objectives.report(measured.unwrap(), report.number);
            (fresh.lost, fresh.sea) = (report.lost, report.sea);
            prop_assert_eq!(&fresh, &report);
            // A map is meant dry or to have a sea up to the configuration's: less than its least where
            // the starts leave no room for that.
            let target = objectives.sea_target(water);
            prop_assert!(report.sea.is_some() == target.is_some() && report.sea <= target);
            prop_assert!(report.cost <= COST_WHOLE);
            if let Some(template) = objectives.template {
                prop_assert_eq!(map.template.index, usize::from(template));
            }
        }
    }
}
