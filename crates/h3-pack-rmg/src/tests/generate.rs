//! `generate` over the packs' tables (E14 T2c, T3c, T3d, T3e): the oracle's corpus against
//! `phases.txt`, `layout.txt`, `zones.txt` and `water.txt` (the comparison seam, ADR-0029 point
//! 8), the run's adjustments, steps 1 to 3, the flags and the errors.

use std::collections::BTreeMap;

use h3_map::generated::GeneratedError;
use h3_rmg::{
    Cells, Choices, Content, CrtRand, Fit, GUARD_CREATURES, GenerateError, GeneratedMap,
    GeneratorKind, GeneratorSpell, GuardCreature, LayoutMeasure, LayoutObjective, MapFormat,
    MapSize, MemoryZone, Monsters, Objects, PaintFault, PartitionFault, PositionError, Reward,
    SEA_TARGETS, SITE_ISLET_CENTRE, SITE_QUEST_ARTIFACT, SITE_TEMPLATE, SITE_TOWN_CENTRAL_CELL,
    SITE_TOWN_TYPE_ANY, SITE_WATER, SITE_ZONE_POSITION, SITE_ZONE_TERRAIN_TOWN,
    SITE_ZONE_TOWN_TYPE, Settings, SettingsError, StepState, TerrainFault, Trace, ValueInput,
    WORST, Water, Way, ZoneGenerator, ZoneKind, ZoneMemory, generate, generator_spells,
    guard_creatures, kept_templates, resolve_random, sea_target,
};
use proptest::prelude::*;
use std::sync::LazyLock;

use super::digest::{digest12, sha256};
use super::*;

/// The draws and the steps' ends, as the phase oracle's log has them, with the draws made before
/// each end and the objects placed by then; the layout measured at step 6's end (E30 T1a), the sea
/// against the target `sea` (none: no water).
#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
    steps: Vec<u8>,
    ends: Vec<usize>,
    placed: Vec<usize>,
    layout: Option<LayoutMeasure>,
    sea: Option<u16>,
}

impl Log {
    /// The frame's draws, before step 1.
    fn frame(&self) -> &[(u32, u32)] {
        &self.draws[..self.ends[0]]
    }
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        self.steps.push(step);
        self.ends.push(self.draws.len());
        self.placed.push(state.objects.len());
        if step == 6 {
            self.layout = LayoutMeasure::new(&state, self.sea);
        }
    }
}

/// The phase oracle's view of a run (`phases.txt`'s `steps=` and `cells=`, `layout.txt`): per
/// phase its draws and their lines' digest, per step end its dump's digest, the zone generators
/// after steps 1 and 2.
#[derive(Debug, Default)]
struct Phases {
    log: Log,
    phases: BTreeMap<String, (usize, String)>,
    cells: BTreeMap<u8, String>,
    layout: Vec<ZoneGenerator>,
    /// The zone generators after step 2 (step 3 moves their centres).
    partitioned: Vec<ZoneGenerator>,
    /// Step 2's zones' bytes as measured (`zones.txt`), in the call order.
    memory: Vec<ZoneMemory>,
    /// The kinds of step 2's zones whose bytes the run asked for, in the call order.
    kinds: Vec<MemoryZone>,
    /// The step after which the run stops (a test that checks no later step), and the map and
    /// the zone generators it left.
    stop: Option<u8>,
    stopped: Option<(Cells, Vec<ZoneGenerator>)>,
}

impl Phases {
    /// A corpus case's trace with its measured bytes (`zones.txt`), stopping after `stop`.
    fn measured(id: &str, stop: Option<u8>) -> Self {
        Self {
            memory: kept_zone_memory()
                .get(id)
                .map(|zones| zones.iter().map(|&(_, bytes)| bytes).collect())
                .unwrap_or_default(),
            stop,
            ..Self::default()
        }
    }
}

/// The log's lines of `draws` (`<site> <value>`, the site in upper-case hex) and their digest.
fn lines_digest(draws: &[(u32, u32)]) -> (usize, String) {
    let text: String = draws.iter().map(|(s, v)| format!("{s:X} {v}\n")).collect();
    (draws.len(), digest12(text.as_bytes()))
}

impl Trace for Phases {
    fn draw(&mut self, site: u32, value: u32) {
        self.log.draw(site, value);
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        let from = self.log.ends.last().copied().unwrap_or(0);
        let draws = &self.log.draws[from..];
        if step == 0 {
            // The constructor draws water's Random (the setup), `rmg_generate_map` the template.
            let (setup, template): (Vec<_>, Vec<_>) =
                draws.iter().partition(|&&(site, _)| site == SITE_WATER);
            self.phases.insert("setup".into(), lines_digest(&setup));
            self.phases
                .insert("template".into(), lines_digest(&template));
        } else {
            self.phases.insert(step.to_string(), lines_digest(draws));
        }
        self.cells.insert(step, digest12(&state.dump(step)));
        match step {
            1 => self.layout = state.zones.to_vec(),
            2 => self.partitioned = state.zones.to_vec(),
            _ => {}
        }
        if self.stop == Some(step) {
            self.stopped = Some((state.cells.clone(), state.zones.to_vec()));
        }
        self.log.step_end(step, state);
    }

    fn zone_memory(&mut self, kind: MemoryZone, index: usize) -> Option<ZoneMemory> {
        self.kinds.push(kind);
        self.memory.get(index).copied()
    }

    fn stop_after(&self) -> Option<u8> {
        self.stop
    }
}

/// The bytes the oracle model gives a zone of step 2 of `kind` (RMG-QUIRK-1, provisional).
fn own_bytes(kind: MemoryZone) -> ZoneMemory {
    match kind {
        MemoryZone::Temporary => ZoneMemory::TEMPORARY,
        MemoryZone::Water => ZoneMemory::WATER,
    }
}

/// `zones.txt`'s step 2 zones by case in the call order: each zone's kind and the bytes
/// RMG-QUIRK-1 reads.
fn kept_zone_memory() -> BTreeMap<String, Vec<(MemoryZone, ZoneMemory)>> {
    let mut out: BTreeMap<String, Vec<(MemoryZone, ZoneMemory)>> = BTreeMap::new();
    for line in include_str!("../../../../clients/capture/rmg/zones.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        let field = |name: &str| {
            words
                .iter()
                .find_map(|w| w.strip_prefix(name))
                .unwrap()
                .to_string()
        };
        let kind = match words[2] {
            "temporary" => MemoryZone::Temporary,
            _ => MemoryZone::Water,
        };
        out.entry(words[0].to_string()).or_default().push((
            kind,
            ZoneMemory {
                town_types: u16::from_str_radix(&field("mask="), 16).unwrap(),
                same_type: field("same=") == "1",
                terrain_match: field("m84=") == "1",
                monster_match: field("m94=") == "1",
            },
        ));
    }
    out
}

/// `phases.txt`'s lines by case: per phase its draws and digest, per step its dump's digest.
type Kept = BTreeMap<String, (BTreeMap<String, (usize, String)>, BTreeMap<u8, String>)>;

fn kept_phases() -> Kept {
    include_str!("../../../../clients/capture/rmg/phases.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split(' ');
            let id = words.next().unwrap().to_string();
            let field = |name: &str| {
                line.split(' ')
                    .find_map(|w| w.strip_prefix(name))
                    .unwrap()
                    .split(',')
                    .map(|p| p.split(':').collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            };
            let phases = field("steps=")
                .into_iter()
                .map(|p| (p[0].to_string(), (p[1].parse().unwrap(), p[2].to_string())))
                .collect();
            let cells = field("cells=")
                .into_iter()
                .map(|p| (p[0].parse().unwrap(), p[1].to_string()))
                .collect();
            (id, (phases, cells))
        })
        .collect()
}

/// The C runtime's first `rand()` after `srand(seed)`.
fn first_rand(seed: u32) -> u32 {
    (seed.wrapping_mul(214_013).wrapping_add(2_531_011) >> 16) & 0x7FFF
}

/// The original packs' core and part in `faithful` and `strict-fixed`, compiled once.
static ORIGINAL: LazyLock<[(Ruleset, RmgRuleset); 2]> = LazyLock::new(|| {
    let cores: Vec<&str> = ORIGINAL_PACKS.iter().map(|(core, _)| *core).collect();
    ["base:faithful", "base:strict-fixed"].map(|profile| {
        (
            core(&cores, profile),
            compile(&ORIGINAL_PACKS, profile).unwrap(),
        )
    })
});

pub(super) fn original(profile: &str) -> &'static (Ruleset, RmgRuleset) {
    &ORIGINAL[usize::from(profile == "base:strict-fixed")]
}

/// The same with the table the look is judged by, as an objective map is made in play.
static JUDGING: LazyLock<[(Ruleset, RmgRuleset); 2]> = LazyLock::new(|| {
    ORIGINAL.each_ref().map(|(core, part)| {
        let look = parse_look(SOD_LOOK).unwrap().unwrap();
        (core.clone(), part.clone().with_look(look.table))
    })
});

pub(super) fn judging(profile: &str) -> &'static (Ruleset, RmgRuleset) {
    &JUDGING[usize::from(profile == "base:strict-fixed")]
}

pub(super) fn lone(profile: &str, rmg: &str) -> (Ruleset, RmgRuleset) {
    (
        core(&[LONE_CORE], profile),
        compile(&[(LONE_CORE, rmg)], profile).unwrap(),
    )
}

pub(super) fn choices(size: MapSize, players: u8, computers: u8) -> Choices {
    let mut humans = [false; 8];
    humans[0] = true;
    Choices {
        size,
        two_levels: false,
        humans,
        towns: [None; 8],
        players: Some(players),
        teams: Some(0),
        computers: Some(computers),
        computer_teams: Some(0),
        water: Water::Normal,
        monsters: Some(Monsters::Normal),
        format: MapFormat::SoD,
    }
}

pub(super) fn settings(c: &Choices) -> Settings {
    resolve_random(c, &mut CrtRand::new(0)).unwrap()
}

fn run(
    (core, part): &(Ruleset, RmgRuleset),
    s: &Settings,
    seed: u32,
) -> (Result<GeneratedMap, GenerateError>, Log) {
    let mut log = Log {
        sea: sea_target(s.water, SEA_TARGETS),
        ..Log::default()
    };
    (generate(core, part, s, seed, &mut log), log)
}

/// The oracle's corpus (`clients/capture/rmg/corpus.toml`; `kept.txt`'s templates, the
/// original's under Wine, `docs/lanes/rmg/ORACLE.md`): id, size, levels, players, teams,
/// computers, computer teams (the tab's: 0 none), water, monsters, seed, the template; the
/// format (the generator's version, SoD's unless a case sets it past the scenario screen, E14
/// T7e) and a colour's town choice set so (colour, town; none: every choice Random).
type Case = (
    &'static str,
    MapSize,
    u8,
    u8,
    u8,
    u8,
    u8,
    Water,
    Monsters,
    u32,
    &'static str,
    MapFormat,
    Option<(usize, u8)>,
);

#[rustfmt::skip]
const CORPUS: [Case; 32] = {
    use MapFormat::{AB, RoE, SoD};
    use MapSize::{ExtraLarge as XL, Large as L, Medium as M, Small as S};
    use Monsters::{Normal as Nm, Strong as St, Weak as Wk};
    use Water::{Islands as I, None as D, Normal as N};
    [
        ("s1-2p", S, 1, 2, 0, 0, 0, N, Nm, 1_000_000_000, "3SB0b", SoD, None),
        ("s1-2p-dry", S, 1, 2, 0, 0, 0, D, Wk, 1_100_000_000, "2SM2i", SoD, None),
        ("s1-2p-c1-islands", S, 1, 2, 0, 1, 0, I, St, 1_200_000_000, "5SB0b", SoD, None),
        ("s2-2p", S, 2, 2, 0, 0, 0, N, Nm, 1_300_000_000, "2SM4d", SoD, None),
        ("m1-4p", M, 1, 4, 0, 0, 0, N, Nm, 1_400_000_000, "4MM2h", SoD, None),
        ("m1-4p-t2", M, 1, 4, 2, 0, 0, D, St, 1_500_000_000, "4SM0g", SoD, None),
        ("m2-2p", M, 2, 2, 0, 0, 0, N, Nm, 1_000_000_000, "Dragons", SoD, None),
        ("m2-4p", M, 2, 4, 0, 0, 0, N, Wk, 1_600_000_000, "2SM4d(2)", SoD, None),
        ("m2-3p-c2-islands", M, 2, 3, 0, 2, 1, I, Nm, 1_700_000_000, "8SM0c", SoD, None),
        ("l1-4p-a", L, 1, 4, 0, 0, 0, N, Nm, 1_763_900_000, "6LM10", SoD, None),
        ("l1-4p-b", L, 1, 4, 0, 0, 0, N, Nm, 1_763_900_001, "7SB0c", SoD, None),
        ("l1-4p-c", L, 1, 4, 0, 0, 0, N, Nm, 1_763_900_002, "Ring", SoD, None),
        ("l1-6p-t3", L, 1, 6, 3, 0, 0, N, Nm, 1_800_000_000, "Meeting \nin Muzgob", SoD, None),
        ("l1-8p-dry", L, 1, 8, 0, 0, 0, D, Nm, 1_900_000_000, "8MM0b", SoD, None),
        ("l2-4p", L, 2, 4, 0, 0, 0, N, Nm, 2_000_000_000, "Dwarven Tunnels", SoD, None),
        ("l2-2p-c4-islands", L, 2, 2, 0, 4, 1, I, St, 2_100_000_000, "Dragons", SoD, None),
        ("xl1-4p-seed1", XL, 1, 4, 0, 0, 0, N, Nm, 1, "Dwarven Tunnels", SoD, None),
        ("xl1-6p-c2", XL, 1, 6, 2, 2, 0, N, Wk, 2_147_483_647, "8XM8", SoD, None),
        ("xl2-4p-seed0", XL, 2, 4, 0, 0, 0, N, Nm, 0, "8XM12", SoD, None),
        ("xl2-8p-t4-islands", XL, 2, 8, 4, 0, 0, I, St, 123_456_789, "8XM8", SoD, None),
        ("m1-2p-t1", M, 1, 2, 1, 0, 0, N, Nm, 1_400_000_001, "3SB0b", SoD, None),
        ("s1-3p-2sm2i2", S, 1, 3, 0, 0, 0, N, Nm, 1_350_000_003, "2SM2i(2)", SoD, None),
        ("s1-2p-2sm0k", S, 1, 2, 0, 0, 0, N, Nm, 1_350_000_000, "2SM0k", SoD, None),
        ("s1-1p-c1-2sm0k", S, 1, 1, 0, 1, 0, N, Nm, 1_450_000_002, "2SM0k", SoD, None),
        ("m1-2p-ready", M, 1, 2, 0, 0, 0, N, Nm, 2_120_000_037, "Ready \nor Not", SoD, None),
        ("s1-2p-roe", S, 1, 2, 0, 0, 0, N, Nm, 1_010_000_002, "2SM2a", RoE, None),
        ("m2-4p-roe-dry", M, 2, 4, 0, 0, 0, D, Wk, 1_020_000_002, "4SM4e", RoE, None),
        ("l1-3p-c2-roe-islands", L, 1, 3, 0, 2, 1, I, St, 1_030_000_001, "5SB0a", RoE, None),
        ("s2-2p-ab-islands", S, 2, 2, 0, 0, 0, I, Nm, 1_040_000_001, "2SM2h", AB, None),
        ("m1-4p-t2-ab", M, 1, 4, 2, 0, 0, N, Nm, 1_050_000_002, "4SM3i", AB, None),
        ("xl1-4p-c2-ab-dry", XL, 1, 4, 0, 2, 0, D, Nm, 1_060_000_002, "6LM10", AB, None),
        ("m1-2p-roe-conflux", M, 1, 2, 0, 0, 0, N, Nm, 1_070_000_000, "8MM0e", RoE, Some((0, 8))),
    ]
};

/// The settings of a corpus case.
fn corpus_settings(case: usize) -> (&'static str, Settings, u32, &'static str) {
    let (
        id,
        size,
        levels,
        players,
        teams,
        computers,
        computer_teams,
        water,
        monsters,
        seed,
        name,
        format,
        town,
    ) = CORPUS[case];
    let mut towns = [None; 8];
    if let Some((colour, t)) = town {
        towns[colour] = Some(t);
    }
    let c = Choices {
        two_levels: levels == 2,
        teams: Some(teams),
        computer_teams: Some(computer_teams),
        water,
        monsters: Some(monsters),
        towns,
        format,
        ..choices(size, players, computers)
    };
    (id, settings(&c), seed, name)
}

/// A trace stops the run after the step it names (`Trace::stop_after`: a corpus test stops where
/// its check ends): `s1-2p` ends its steps in order up to that one and returns
/// `GenerateError::Stopped` with it, after any of the 15.
#[test]
fn a_run_stops_after_the_step_its_trace_names() {
    let case = CORPUS.iter().position(|c| c.0 == "s1-2p").unwrap();
    let (id, s, seed, _) = corpus_settings(case);
    let packs = original("base:faithful");
    for step in 0..=15 {
        let mut t = Phases::measured(id, Some(step));
        let stopped = generate(&packs.0, &packs.1, &s, seed, &mut t).err();
        assert_eq!(stopped, Some(GenerateError::Stopped { step }));
        assert_eq!(t.log.steps, (0..=step).collect::<Vec<u8>>());
        assert!(t.stopped.is_some());
    }
    assert_eq!(
        GenerateError::Stopped { step: 3 }.to_string(),
        "stopped by the trace after step 3"
    );
}

// covers: RMG-AIM-001, RMG-AIM-004, RMG-AIM-006, RMG-AIM-011, RMG-AIM-012
/// The original's own layouts measured at step 6's end (E30 T1a), some of the corpus's smaller
/// cases, dry, with water, islands and two levels: each objective's score in the order of
/// [`LayoutObjective::ALL`]. The maps are the original's (the phase oracle's tests), so a score
/// that moves is the measure's change.
#[test]
fn the_originals_layouts_are_measured() {
    let packs = original("base:faithful");
    let mut scores = BTreeMap::new();
    for (case, (id, ..)) in CORPUS.iter().enumerate() {
        if ![
            "s1-2p",
            "s1-2p-dry",
            "s1-2p-c1-islands",
            "s2-2p",
            "m1-4p-t2",
            "m2-2p",
        ]
        .contains(id)
        {
            continue;
        }
        let (_, s, seed, _) = corpus_settings(case);
        let mut t = Phases::measured(id, Some(6));
        t.log.sea = sea_target(s.water, SEA_TARGETS);
        assert_eq!(
            generate(&packs.0, &packs.1, &s, seed, &mut t).err(),
            Some(GenerateError::Stopped { step: 6 })
        );
        let layout = t.log.layout.unwrap();
        scores.insert(*id, layout.measured.map(h3_rmg::Measured::score));
    }
    let expected = BTreeMap::from([
        ("s1-2p", [0, 0, 0, 0, 0, 3369, 5363, 1985, 8, 0, 8, 9961]),
        ("s1-2p-dry", [0, 0, 0, 0, 0, 1376, 2865, 2505, 0, 0, 0, 0]),
        (
            "s1-2p-c1-islands",
            [3750, 7500, 0, 2500, 0, 1509, 2924, 1071, 12, 0, 0, 3071],
        ),
        (
            "s2-2p",
            [1333, 0, 0, 1111, 1667, 1711, 3761, 2675, 0, 3354, 15, 9961],
        ),
        (
            "m1-4p-t2",
            [1818, 0, 0, 1818, 0, 3452, 7452, 2430, 23, 0, 6, 0],
        ),
        (
            "m2-2p",
            [250, 0, 0, 0, 588, 3886, 8083, 2051, 0, 458, 15, 9990],
        ),
    ]);
    assert_eq!(scores, expected);
}

// covers: RMG-SET-007, RMG-TPL-005
/// Water's Random is the generation's first draw, `rand() % 3`, before the templates are kept:
/// islands halve the size index.
#[test]
fn waters_random_is_drawn_first() {
    let packs = lone("lone:on", SYNTHETIC_RMG);
    let random = Settings {
        water: Water::Random,
        ..settings(&choices(MapSize::Medium, 1, 1))
    };
    for (k, water) in [Water::None, Water::Normal, Water::Islands]
        .into_iter()
        .enumerate()
    {
        let seed = (0u32..).find(|&s| first_rand(s) % 3 == k as u32).unwrap();
        let (map, log) = run(&packs, &random, seed);
        let map = map.unwrap();
        assert_eq!(map.settings.water, water);
        assert_eq!(log.draws[0], (SITE_WATER, first_rand(seed)));
        assert_eq!(log.frame().len(), 2);
        assert_eq!(log.draws[1].0, SITE_TEMPLATE);
    }
    // L with islands: index 9 halved to 4, Twin Vales' range [1, 8].
    let large = Settings {
        water: Water::Islands,
        ..settings(&choices(MapSize::Large, 1, 1))
    };
    assert!(run(&packs, &large, 0).0.is_ok());
    let normal = Settings {
        water: Water::Normal,
        ..large
    };
    assert_eq!(run(&packs, &normal, 0).0, Err(GenerateError::NoTemplate));
}

// covers: RMG-SET-005, RMG-TPL-008
/// One player without computers is run as one player and one computer: synthetic Twin Vales
/// (its human start for 1 to 2 humans, its computer start for 2 players in all) is kept, the
/// computer on its computer start.
#[test]
fn under_two_players_in_all_the_run_takes_one_and_one() {
    let packs = lone("lone:on", SYNTHETIC_RMG);
    let alone = settings(&choices(MapSize::Medium, 1, 0));
    let (map, log) = run(&packs, &alone, 7);
    let map = map.unwrap();
    assert_eq!((map.settings.players, map.settings.computers), (1, 1));
    assert_eq!(map.template_name, "Twin Vales");
    assert_eq!(
        map.positions,
        [Some(0), Some(1), None, None, None, None, None, None]
    );
    assert_eq!(map.template.zones.len(), 3);
    assert_eq!(
        log.steps,
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
    );
    // Two players: Twin Vales has one human start, so nothing is kept.
    let two = settings(&choices(MapSize::Medium, 2, 0));
    assert_eq!(run(&packs, &two, 7).0, Err(GenerateError::NoTemplate));
}

// covers: RMG-SET-008
/// The banned heroes: a campaign hero, or not one of the format's heroes.
#[test]
fn heroes_are_banned_by_the_format() {
    let packs = original("base:faithful");
    let (_, s, seed, _) = corpus_settings(0);
    let banned = |format| {
        let map = run(packs, &Settings { format, ..s }, seed).0.unwrap();
        (0..)
            .zip(map.banned_heroes)
            .filter(|(_, b)| *b)
            .map(|(id, _)| id)
            .collect::<Vec<u32>>()
    };
    // Lord Haart the Knight (4) and the eleven campaign heroes; RoE: every hero past its 128.
    let campaign: Vec<u32> = (145..156).collect();
    assert_eq!(banned(MapFormat::SoD), [&[4][..], &campaign].concat());
    assert_eq!(banned(MapFormat::AB), banned(MapFormat::SoD));
    assert_eq!(banned(MapFormat::RoE), (128..156).collect::<Vec<_>>());
    let limits = packs.1.generator().unwrap().type_limits();
    assert_eq!(
        (limits.map[6], limits.map[8], limits.map[0]),
        (200, 64, 32_000)
    );
    assert_eq!((limits.zone[113], limits.zone[2]), (3, 1));
}

// covers: RMG-TPL-003
/// RMG-QUIRK-11: an RoE map's zones lose Fortress's monster town with the flag, Conflux's
/// without; their town types lose Conflux either way.
#[test]
fn roe_zones_lose_a_monster_town_by_the_flag() {
    let rmg = SYNTHETIC_RMG.replacen(
        "monster_towns = \"000010000\"",
        "monster_towns = \"111111111\"",
        1,
    );
    let roe = Settings {
        format: MapFormat::RoE,
        ..settings(&choices(MapSize::Medium, 1, 1))
    };
    let towns = |profile| {
        let map = run(&lone(profile, &rmg), &roe, 3).0.unwrap();
        let z = &map.template.zones[2];
        (z.town_types, z.monster_towns)
    };
    assert_eq!(towns("lone:on"), (0x010, 0x17F));
    assert_eq!(towns("lone:off"), (0x010, 0x0FF));
}

// covers: RMG-SET-004, RMG-WRT-008
/// RMG-QUIRK-32 (E14 T7e): an RoE map whose human colour 2 chose Conflux (the property test's
/// regression case: S, one level, no water, RoE, the draws' seed 0, the seed 0). With the flag on
/// (`faithful`) the choice is taken as given: a Conflux town is placed and written as it is
/// (class 98, subclass 8; colour 2's allowed towns the mask's low byte, none), read back and a
/// game set up on it (the import gives the colour Conflux, TWN-SET-001). Off (`strict-fixed`) the
/// choice is Random: no Conflux town, nothing beyond the format, the description without that
/// colour's town-choice clause.
#[test]
fn an_roe_maps_conflux_choice_is_taken_as_given_by_the_flag() {
    let c = Choices {
        size: MapSize::Small,
        two_levels: false,
        humans: [false, false, true, false, false, false, false, false],
        towns: [None, Some(0), Some(8), None, Some(3), None, None, Some(1)],
        players: None,
        teams: None,
        computers: None,
        computer_teams: None,
        water: Water::None,
        monsters: None,
        format: MapFormat::RoE,
    };
    let s = resolve_random(&c, &mut CrtRand::new(0)).unwrap();
    let conflux = |map: &GeneratedMap| {
        map.placed
            .towns
            .iter()
            .filter(|t| map.objects.placed()[t.object].subclass == 8)
            .count()
    };
    let clauses = |packs: &(Ruleset, RmgRuleset), raw: &h3_map::RawMap| {
        let texts = &packs.1.generator().unwrap().texts;
        let description = String::from_utf8_lossy(&raw.header.description.0);
        description.matches(texts.town_choice.as_str()).count()
    };
    let faithful = original("base:faithful");
    let map = run(faithful, &s, 0).0.unwrap();
    assert_eq!(map.settings.towns[2], Some(8));
    assert!(conflux(&map) > 0);
    assert_eq!(map.colours.towns[2], 0x100);
    assert!(beyond_format(&map).is_some());
    let bytes = h3_map::generated::write(&map, &faithful.0, &faithful.1).unwrap();
    let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).unwrap();
    let details = raw.players[2].details.as_ref().unwrap();
    assert_eq!(details.allowed_towns, 0);
    assert!(details.main_town.is_some());
    let towns = raw
        .objects
        .iter()
        .map(|o| &raw.templates[o.template as usize]);
    assert!(towns.filter(|t| (t.class, t.subclass) == (98, 8)).count() > 0);
    assert_eq!(clauses(faithful, &raw), 4);
    let started = game::game_on("roe-conflux", &bytes, 0);
    assert!(started.main_towns > 0);
    let fixed = original("base:strict-fixed");
    let map = run(fixed, &s, 0).0.unwrap();
    assert_eq!(map.settings.towns[2], None);
    assert_eq!((conflux(&map), beyond_format(&map)), (0, None));
    let bytes = h3_map::generated::write(&map, &fixed.0, &fixed.1).unwrap();
    let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).unwrap();
    assert_eq!(clauses(fixed, &raw), 3);
    game::game_on("roe-conflux-fixed", &bytes, 0);
}

// covers: RMG-CON-019
/// RMG-QUIRK-27's fixed side (E14 T7e, agent decision): a monolith's Border Guard marks no cell
/// holding an object, so step 9's carve places no second Border Guard on its cell. E14 T7e's
/// census case k=168 (`strict-fixed`, SoD, L, one level, no water, Ready or Not) placed two at
/// (67, 29, 0) before, which the game's import refused (a shared type and anchor); now each stands
/// on its own cell and a game is set up on the map.
#[test]
fn a_monoliths_border_guard_gets_no_second_on_its_cell() {
    let mut towns = [None; 8];
    towns[1] = Some(0);
    let c = Choices {
        size: MapSize::Large,
        two_levels: false,
        humans: [false; 8],
        towns,
        players: None,
        teams: Some(6),
        computers: Some(2),
        computer_teams: Some(2),
        water: Water::None,
        monsters: Some(Monsters::Normal),
        format: MapFormat::SoD,
    };
    let s = resolve_random(&c, &mut CrtRand::new(2_315_140_969)).unwrap();
    let fixed = original("base:strict-fixed");
    let map = run(fixed, &s, 247_853_602).0.unwrap();
    assert_eq!(map.template_name, "Ready \nor Not");
    let guards: Vec<[i32; 3]> = map
        .objects
        .placed()
        .iter()
        .filter(|o| o.class == 9)
        .map(|o| o.position)
        .collect();
    assert!(guards.contains(&[67, 29, 0]), "{guards:?}");
    let mut cells = guards.clone();
    cells.sort_unstable();
    cells.dedup();
    assert_eq!(cells.len(), guards.len());
    let bytes = h3_map::generated::write(&map, &fixed.0, &fixed.1).unwrap();
    game::game_on("census-168", &bytes, 0);
}

// covers: RMG-TPL-005, RMG-TPL-008
/// RMG-QUIRK-24: AB's 2SM2i(2) with three players puts the third on position 7, which no zone
/// has, with the flag; four run out with it too (RMG-QUIRK-4). Without it (E14 T7e) the template
/// filter counts only owned starts: 2SM2i(2), two owned human starts, is not kept for three or
/// four players, and the same seeds draw templates whose starts seat them.
#[test]
fn two_sm2i_2_gives_the_third_player_a_seventh_start() {
    let three = settings(&choices(MapSize::Small, 3, 0));
    let seed_for = |packs: &(Ruleset, RmgRuleset), s: &Settings| {
        let fit = Fit::new(36, 1, Water::Normal, i32::from(s.players), 0);
        let kept = kept_templates(packs.1.templates(), fit);
        let at = kept
            .iter()
            .position(|&i| packs.1.templates()[i].name == "2SM2i(2)")
            .unwrap();
        (0u32..)
            .find(|&seed| first_rand(seed) as usize % kept.len() == at)
            .unwrap()
    };
    let faithful = original("base:faithful");
    let seed = seed_for(faithful, &three);
    let map = run(faithful, &three, seed).0.unwrap();
    assert_eq!(map.template_name, "2SM2i(2)");
    assert_eq!(
        map.positions,
        [Some(0), Some(1), None, None, None, None, None, Some(2)]
    );
    let exhausted = |packs: &(Ruleset, RmgRuleset), s: &Settings, seed| {
        matches!(
            run(packs, s, seed).0,
            Err(GenerateError::Positions {
                error: PositionError::Exhausted,
                ..
            })
        )
    };
    let four = settings(&choices(MapSize::Small, 4, 0));
    let four_seed = seed_for(faithful, &four);
    assert!(exhausted(faithful, &four, four_seed));
    let fixed = original("base:strict-fixed");
    for (s, seed) in [(&three, seed), (&four, four_seed)] {
        let owned = Fit {
            unowned_starts: false,
            ..Fit::new(36, 1, Water::Normal, i32::from(s.players), 0)
        };
        let kept = kept_templates(fixed.1.templates(), owned);
        assert!(
            kept.iter()
                .all(|&i| fixed.1.templates()[i].name != "2SM2i(2)")
        );
        let map = run(fixed, s, seed).0.unwrap();
        let mut colours: Vec<u8> = map.positions.iter().flatten().copied().collect();
        colours.sort_unstable();
        assert_eq!(colours, (0..s.players).collect::<Vec<_>>());
    }
}

// covers: RMG-SET-004, RMG-TPL-008
/// The errors: refused settings, a part of another core, no generator's tables, positions
/// outside the original's arrays; each with a message.
#[test]
fn generations_that_cannot_run_are_refused() {
    let packs = lone("lone:on", SYNTHETIC_RMG);
    let ok = settings(&choices(MapSize::Medium, 1, 1));
    let bad = Settings { teams: 0, ..ok };
    assert_eq!(
        run(&packs, &bad, 0).0,
        Err(GenerateError::Settings(SettingsError::Teams {
            teams: 0,
            players: 1
        }))
    );
    let other = (core(&[LONE_CORE], "lone:off"), packs.1.clone());
    assert!(matches!(
        run(&other, &ok, 0).0,
        Err(GenerateError::Core { .. })
    ));
    let start = SYNTHETIC_RMG.find("\n# The generator's constants").unwrap();
    let without = lone("lone:on", &SYNTHETIC_RMG[..start]);
    assert_eq!(run(&without, &ok, 0).0, Err(GenerateError::NoGenerator));
    let ab = ORIGINAL_PACKS[..2].to_vec();
    let cores: Vec<&str> = ab.iter().map(|(core, _)| *core).collect();
    let ab = (
        core(&cores, "base:faithful"),
        compile(&ab, "base:faithful").unwrap(),
    );
    assert_eq!(run(&ab, &ok, 0).0, Err(GenerateError::NoGenerator));
    let far = SYNTHETIC_RMG.replacen("ownership = 2", "ownership = 9", 1);
    assert_eq!(
        run(&lone("lone:on", &far), &ok, 0).0,
        Err(GenerateError::Positions {
            template: 0,
            error: PositionError::Outside {
                zone: 1,
                position: 8
            }
        })
    );
    // A treasure zone with a neutral town at position 8 generates to the end and is refused at
    // the header's colours (E14 decision 33, RMG-WRT-002).
    let far = one_template(&[
        with_town(zone_row(1, "human_start", 10, 1, "111111111", "00000000")),
        zone_row(2, "computer_start", 10, 2, "000000010", "00000000"),
        zone_row(3, "treasure", 10, 9, "100000000", "00000000").replace(
            "neutral_towns = [0, 0, 0, 0]",
            "neutral_towns = [1, 0, 0, 0]",
        ),
    ]);
    let small = settings(&choices(MapSize::Small, 1, 1));
    let (map, log) = run(&lone("lone:on", &far), &small, 0);
    assert_eq!(
        map,
        Err(GenerateError::Positions {
            template: 0,
            error: PositionError::Outside {
                zone: 2,
                position: 8
            }
        })
    );
    assert_eq!(log.ends.len(), 16);
    let errors = [
        GenerateError::Settings(SettingsError::Players(0)),
        GenerateError::Core { part: 1, core: 2 },
        GenerateError::NoGenerator,
        GenerateError::NoTemplate,
        GenerateError::Positions {
            template: 0,
            error: PositionError::Outside {
                zone: 1,
                position: 8,
            },
        },
        GenerateError::Positions {
            template: 0,
            error: PositionError::Exhausted,
        },
    ];
    for e in errors {
        assert!(!e.to_string().is_empty());
    }
    assert_eq!(
        GenerateError::from(SettingsError::Players(9)),
        GenerateError::Settings(SettingsError::Players(9))
    );
}

/// The first content `map` holds beyond its format (E14 T7e, the census's scan of
/// `examples/census.rs` without AB's object table): a Conflux town (98/8) in RoE; a monster's,
/// a Pandora's Box's or a seer hut's creature past the format's (RoE 118, AB 145); an artifact
/// object's or a seer hut's quest artifact past the format's (RoE 127, AB 129); a prison's hero
/// past its heroes (RoE 128, AB 156); a spell past 69; AB's dwellings (17/59 to 79 but 68) and
/// random monsters 5 to 7 (162 to 164) in RoE; a monolith channel past 2 (43 to 45); a class past
/// the format's (RoE 164, AB 221); a playing colour's Conflux among its allowed towns in RoE.
/// `None`: none (an SoD map holds every content).
fn beyond_format(map: &GeneratedMap) -> Option<String> {
    let roe = match map.settings.format {
        MapFormat::SoD => return None,
        MapFormat::RoE => true,
        MapFormat::AB => false,
    };
    let (creatures, artifacts, heroes, classes) = if roe {
        (118, 127, 128, 165)
    } else {
        (145, 129, 156, 222)
    };
    let creature_past = |c: i32| u32::try_from(c).map_or(true, |c| c >= creatures);
    let spell_past = |s: i32| !(0..70).contains(&s);
    for (i, o) in map.objects.placed().iter().enumerate() {
        let past = match o.class {
            98 => roe && o.subclass == 8,
            54 => o.subclass >= creatures,
            5 => o.subclass >= artifacts,
            17 => roe && (59..=79).contains(&o.subclass) && o.subclass != 68,
            162..=164 => roe,
            43..=45 => o.subclass >= 3,
            c => c >= classes,
        };
        if past {
            return Some(format!("object {i} {}/{}", o.class, o.subclass));
        }
    }
    for t in &map.treasured.treasures {
        let past = match &t.content {
            Content::Prison { hero, .. } => *hero >= heroes,
            Content::Pandora(Reward::Creature { creature, .. })
            | Content::Seer {
                reward: Reward::Creature { creature, .. },
                ..
            } => creature_past(*creature),
            Content::Pandora(Reward::Spells(spells)) => spells.iter().any(|&s| spell_past(s)),
            Content::Scroll { spell } => spell_past(*spell),
            _ => false,
        };
        if past {
            return Some(format!("object {} {:?}", t.object, t.content));
        }
    }
    if let Some(s) = map.treasured.seers.iter().find(|s| s.quest >= artifacts) {
        return Some(format!("hut {} quest {}", s.hut, s.quest));
    }
    let colours = &map.colours;
    (0..8)
        .find(|&c| roe && colours.towns[c] >> 8 != 0 && (colours.human[c] || colours.computer[c]))
        .map(|c| format!("colour {c} towns {:#x}", colours.towns[c]))
}

pub(super) fn any_choices() -> impl Strategy<Value = Choices> {
    let size = prop_oneof![
        Just(MapSize::Small),
        Just(MapSize::Medium),
        Just(MapSize::Large),
        Just(MapSize::ExtraLarge)
    ];
    let water = prop_oneof![
        Just(Water::None),
        Just(Water::Normal),
        Just(Water::Islands),
        Just(Water::Random)
    ];
    let monsters = proptest::option::of(prop_oneof![
        Just(Monsters::Weak),
        Just(Monsters::Normal),
        Just(Monsters::Strong)
    ]);
    let format = prop_oneof![
        Just(MapFormat::RoE),
        Just(MapFormat::AB),
        Just(MapFormat::SoD)
    ];
    let count = || proptest::option::of(0u8..10);
    (
        (size, any::<bool>(), any::<[bool; 8]>()),
        (count(), count(), count(), count()),
        (water, monsters, format),
    )
        .prop_map(
            |((size, two_levels, humans), (players, teams, computers, computer_teams), rest)| {
                Choices {
                    size,
                    two_levels,
                    humans,
                    towns: [None, Some(0), Some(8), None, Some(3), None, None, Some(1)],
                    players,
                    teams,
                    computers,
                    computer_teams,
                    water: rest.0,
                    monsters: rest.1,
                    format: rest.2,
                }
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    /// Arbitrary choices, seeds and either profile run the frame, steps 1 to 15 and the teams'
    /// draw over the original tables without a panic (exit criterion (d); `strict-fixed` with every flag off,
    /// the piles' RMG-QUIRK-15, -29 and -30 among them since E14 T5e); a map's
    /// template is kept, its positions' colours distinct, one per player and computer (or the
    /// error says why not).
    #[test]
    fn arbitrary_settings_never_panic(
        c in any_choices(),
        draws in any::<u32>(),
        seed in any::<u32>(),
        fixed in any::<bool>(),
    ) {
        let profile = if fixed { "base:strict-fixed" } else { "base:faithful" };
        let packs = original(profile);
        let Ok(s) = resolve_random(&c, &mut CrtRand::new(draws)) else {
            return Ok(());
        };
        if let (Ok(map), log) = run(packs, &s, seed) {
            let source = &packs.1.templates()[map.template.index];
            prop_assert_eq!(&map.template_name, &source.name);
            let mut colours: Vec<u8> = map.positions.iter().flatten().copied().collect();
            colours.sort_unstable();
            colours.dedup();
            let run = map.settings;
            prop_assert_eq!(colours.len(), usize::from(run.players + run.computers));
            prop_assert_eq!(log.steps, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
            prop_assert!(map.settings.water != Water::Random);
            // The teams (RMG-WRT-004): the colours flagged are the positions'; with teams, each
            // flagged colour's team below the count, the others' 0; without, every team 0.
            let flagged: Vec<bool> = (0..8)
                .map(|c| map.colours.human[c] || map.colours.computer[c])
                .collect();
            for (c, &f) in flagged.iter().enumerate() {
                prop_assert!(!f || map.positions.contains(&Some(c as u8)));
                let team = map.teams.of[c];
                let fits = if f && map.teams.count > 0 {
                    team < map.teams.count
                } else {
                    team == 0
                };
                prop_assert!(fits, "colour {} team {}", c, team);
            }
            // Step 1: a zone generator per kept zone, on the map's levels, a land terrain on
            // level 0 and subterranean or lava on level 1, town types of the nine or none; step
            // 2's water zones (terrain 8) on level 0 with water, each its own template zone.
            prop_assert_eq!(map.zones.len(), map.template.zones.len());
            prop_assert_eq!(map.partition.polygons.len(), map.zones.len());
            for g in &map.zones {
                let z = g.position[2];
                prop_assert!(z == 0 || (z == 1 && run.two_levels));
                prop_assert!((-1..=8).contains(&g.town_type));
                if g.terrain == 8 {
                    prop_assert!(z == 0 && run.water != Water::None);
                    continue;
                }
                prop_assert!((0..=7).contains(&g.terrain));
                prop_assert!(z == 0 || g.terrain == 6 || g.terrain == 7);
                prop_assert!((-1..=8).contains(&g.town_type_2));
            }
            // Step 2's cells: none, or a zone's. Step 3's: a terrain and one of its set's
            // pictures, rock's unmirrored; a zone with cells centred in its box.
            let tables = packs.1.generator().unwrap();
            for c in map.cells.cells() {
                let b = c.zone_byte();
                prop_assert!(b == 0xFF || usize::from(b) < map.zones.len());
                let (terrain, picture) = ((c.tile & 0x3F) as usize, ((c.tile >> 6) & 0xFF) as usize);
                let count = match tables.picture_sets.get(terrain) {
                    Some(set) => set.pictures.len(),
                    None => tables.rock_pictures.len(),
                };
                prop_assert!(terrain <= 9 && picture < count);
                prop_assert!(terrain != 9 || c.tile_data & (3 << 15) == 0);
            }
            for g in &map.zones {
                let [x0, y0, x1, y1] = g.bounds;
                if x0 < x1 {
                    prop_assert!((x0..x1).contains(&g.position[0]));
                    prop_assert!((y0..y1).contains(&g.position[1]));
                }
            }
            // Steps 4 and 5: each town an object of class 98 with its entrance a road target, its
            // serial the next, its owner neutral or a position's colour, its zone with a first
            // town whose entrance is that zone's first road target. Step 6 appends each
            // shipyard's entrance.
            let placed = &map.placed;
            let guards = &map.connected.monsters;
            let yards: Vec<_> = map.objects.placed().iter().filter(|o| o.class == 87).collect();
            prop_assert_eq!(placed.towns.len() + yards.len(), placed.road_targets.len());
            for (o, &[x, y, z]) in yards.iter().zip(&placed.road_targets[placed.towns.len()..]) {
                let [ex, ey] = map.objects.prototypes()[o.prototype].shape.entrance;
                prop_assert_eq!([o.position[0] - ex, o.position[1] - ey, o.position[2]], [x, y, z]);
            }
            let mine_guards = &map.mined.monsters;
            // Step 10's guard monsters and prisons take serials too, a released one's kept.
            let treasured = &map.treasured;
            let prisons = treasured
                .treasures
                .iter()
                .filter(|t| matches!(t.content, Content::Prison { .. }))
                .count();
            prop_assert!(
                map.objects.serial()
                    > (placed.towns.len()
                        + guards.len()
                        + mine_guards.len()
                        + treasured.monsters.len()
                        + prisons) as i32
            );
            for (k, t) in placed.towns.iter().enumerate() {
                let o = &map.objects.placed()[t.object];
                prop_assert_eq!(o.class, 98);
                prop_assert_eq!(t.serial, k as i32 + 1);
                prop_assert!(
                    t.owner == -1 || map.positions.contains(&u8::try_from(t.owner).ok())
                );
                let first = placed.towns.iter().position(|u| u.zone == t.zone);
                prop_assert_eq!(
                    map.zones[t.zone].town,
                    first.map(|f| placed.road_targets[f])
                );
                let [x, y, z] = placed.road_targets[k];
                let cell = map.cells.get(x, y, z).unwrap();
                prop_assert_eq!(i32::from(cell.zone_byte() as i8), map.template.zones[map.zones[t.zone].zone].id);
            }
            // Step 6: each guard monster an object of class 54 after the towns, its serial the
            // next, of a count of 1 or more; each passage end of its zone generator's zone, on
            // its level, or kept free (bit 27: the row below a shipyard, of any zone), or a
            // junction zone's cell: step 7's reset (`rmg_junction_zone_paths` 0x5446A0) makes
            // every empty land cell of a junction zone an obstacle, a neighbouring shipyard's kept
            // row cell (step 6, 0x541E15) too (the user, 2026-12-03: harmless, not a quirk).
            for (k, m) in guards.iter().enumerate() {
                prop_assert_eq!(map.objects.placed()[m.object].class, 54);
                prop_assert_eq!(m.serial, (placed.towns.len() + k) as i32 + 1);
                prop_assert!(m.count >= 1);
            }
            prop_assert_eq!(map.connected.passages.len(), map.zones.len());
            for (g, ends) in map.zones.iter().zip(&map.connected.passages) {
                for &[x, y] in ends {
                    let cell = map.cells.get(x, y, g.position[2]).unwrap();
                    let junction = map
                        .template
                        .zones
                        .get(usize::from(cell.zone_byte()))
                        .is_some_and(|z| z.kind == ZoneKind::Junction);
                    prop_assert!(
                        i32::from(cell.zone_byte() as i8) == map.template.zones[g.zone].id
                            || cell.tile_data & 1 << 27 != 0
                            || junction
                    );
                }
            }
            // Step 13: its obstacles are the objects placed last, of the decorations' classes;
            // every cell left free, not rock and without a pending guard is kept free.
            let objects = &map.objects.placed()[..log.placed[12]];
            let obstacles = &map.objects.placed()[log.placed[12]..];
            prop_assert!(obstacles.iter().all(|o| (114..=211).contains(&o.class)));
            let kept = map.cells.cells().iter().all(|c| {
                c.tile_data & (1 << 25) == 0
                    || c.land() == 9
                    || c.pending_guard & 1 != 0
                    || c.tile_data & (1 << 27) != 0
            });
            prop_assert!(kept);
            // Step 6's monoliths: the one-way entrances and exits (+0x14C0) and the two-way ones
            // (+0x14D0), each placed once, every monolith placed among them.
            let (one_way, two_way) = (&map.connected.one_way, &map.connected.two_way);
            for &o in one_way {
                prop_assert!([43, 44].contains(&objects[o].class));
            }
            for &o in two_way {
                prop_assert_eq!(objects[o].class, 45);
            }
            // Its ways (E30 T1a): one at least between two zones of land, none for step 2's
            // connections made already (one to the sea may find no shipyard's site), as many
            // gates and monoliths as they say; the layout measured on them.
            let ways = &map.connected.ways;
            prop_assert_eq!(ways.len(), map.template.connections.len());
            for (c, ways) in map.template.connections.iter().zip(ways) {
                let land = c.zones.iter().all(|&k| map.zones[k].terrain != 8);
                let fits = if land {
                    !ways.is_empty()
                } else {
                    !c.created || ways.is_empty()
                };
                prop_assert!(fits, "{:?}: {:?}", c.zones, ways);
            }
            let made = |way: Way| ways.iter().flatten().filter(|&&w| w == way).count();
            let gates = objects.iter().filter(|o| o.class == 103).count();
            prop_assert_eq!(gates, 2 * made(Way::Gates));
            prop_assert!(one_way.len() + two_way.len() >= 2 * made(Way::Monoliths));
            let layout = log.layout.as_ref().unwrap();
            let own = map.zones.iter().filter(|g| g.terrain != 8).count();
            prop_assert_eq!(layout.zones.len(), own);
            for o in LayoutObjective::ALL {
                let m = layout.get(o);
                prop_assert!(m.value <= m.of && m.score() <= WORST, "{:?} {:?}", o, m);
            }
            let mut listed: Vec<usize> = one_way.iter().chain(two_way).copied().collect();
            listed.sort_unstable();
            listed.dedup();
            prop_assert_eq!(listed.len(), one_way.len() + two_way.len());
            let monoliths = objects.iter().filter(|o| (43..=45).contains(&o.class)).count();
            prop_assert_eq!(monoliths, listed.len());
            // Step 8: each mine an object of class 53 after step 6's, of a resource; each of its
            // guards one of class 54, its serial the next after step 6's; the objects of class
            // 79 its resources, at most three a mine.
            for &o in &map.mined.mines {
                prop_assert_eq!(objects[o].class, 53);
                prop_assert!(objects[o].subclass < 7);
            }
            let after = placed.towns.len() + guards.len();
            for (k, m) in mine_guards.iter().enumerate() {
                prop_assert_eq!(objects[m.object].class, 54);
                prop_assert_eq!(m.serial, (after + k) as i32 + 1);
                prop_assert!(m.count >= 1);
            }
            let mut step_10: Vec<usize> = treasured
                .treasures
                .iter()
                .map(|t| t.object)
                .chain(treasured.monsters.iter().map(|m| m.object))
                .chain(treasured.seers.iter().map(|s| s.hut))
                .chain(treasured.border_guards.iter().copied())
                .collect();
            step_10.sort_unstable();
            let resources = objects[..objects.len() - step_10.len()]
                .iter()
                .filter(|o| o.class == 79)
                .count();
            prop_assert!(resources <= 3 * map.mined.mines.len());
            // Step 10: its treasures, guard monsters, seer huts and Border Guards are the objects
            // it placed, the last ones (a failed hook's object removed); each guard of class 54,
            // a count of 1 or more, at most one a band's pile; each prison's hero banned; each
            // seer hut of class 83, its quest artifact an artifact (5) of the quest's subclass,
            // asked for once (+0x1024); the Border Guards of class 9, in `strict-fixed` only
            // (RMG-QUIRK-27).
            let from = objects.len() - step_10.len();
            // No mine and no resource before the first mine; without one, before step 10's.
            let first = map.mined.mines.first().copied().unwrap_or(from);
            prop_assert!(objects[..first].iter().all(|o| ![53, 79].contains(&o.class)));
            prop_assert_eq!(step_10, (from..objects.len()).collect::<Vec<_>>());
            prop_assert!(treasured.monsters.len() <= treasured.piles);
            for s in &treasured.seers {
                prop_assert_eq!(objects[s.hut].class, 83);
                prop_assert_eq!((objects[s.artifact].class, objects[s.artifact].subclass), (5, s.quest));
                prop_assert!(map.objects.quests()[s.quest as usize]);
                let quest = treasured.treasures.iter().find(|t| t.object == s.artifact);
                let seer = matches!(quest.map(|t| &t.content), Some(Content::Seer { .. }));
                prop_assert!(seer);
            }
            let asked = map.objects.quests().iter().filter(|&&q| q).count();
            prop_assert_eq!(asked, treasured.seers.len());
            for &g in &treasured.border_guards {
                prop_assert!(fixed);
                prop_assert_eq!(objects[g].class, 9);
            }
            // Each Border Guard on its own cell (E14 T7e, RMG-QUIRK-27's fixed side: the game's
            // import refuses two of one type on one anchor).
            let mut guard_cells: Vec<[i32; 3]> =
                objects.iter().filter(|o| o.class == 9).map(|o| o.position).collect();
            let all = guard_cells.len();
            guard_cells.sort_unstable();
            guard_cells.dedup();
            prop_assert_eq!(guard_cells.len(), all);
            for m in &treasured.monsters {
                prop_assert_eq!(objects[m.object].class, 54);
                prop_assert!(m.count >= 1);
            }
            for t in &treasured.treasures {
                if let Content::Prison { hero, .. } = t.content {
                    prop_assert!(map.banned_heroes[hero as usize]);
                }
            }
            // The towns counted (RMG-QUIRK-28): in `faithful` one per zone generator with a town
            // by its town type, one of type -1 twice in all; in `strict-fixed` each town placed
            // once in all and once by its object's subclass. Step 9 places no object in
            // `faithful` (RMG-QUIRK-27).
            let towned: Vec<i32> = if fixed {
                placed.towns.iter().map(|t| objects[t.object].subclass as i32).collect()
            } else {
                map.zones.iter().filter(|g| g.town.is_some()).map(|g| g.town_type).collect()
            };
            let counts = map.town_counts;
            for (t, &n) in counts.by_type.iter().enumerate() {
                prop_assert_eq!(n as usize, towned.iter().filter(|&&k| k == t as i32).count());
            }
            let none = towned.iter().filter(|&&k| k == -1).count();
            prop_assert!(!fixed || none == 0);
            prop_assert_eq!(counts.all as usize, towned.len() + none);
            // The object generators (E14 T5c): every creature reward of a count of 0 or more (0:
            // a creature worth more than its level's budget, the Azure and Crystal Dragons);
            // each valued for every zone generator without a panic, a refused one -1 (a seer
            // hut's creature reward -1334 at the least).
            for g in map.generators.generators() {
                if matches!(g.kind, GeneratorKind::Creature | GeneratorKind::SeerCreature) {
                    prop_assert!(g.extra[1] >= 0);
                }
                for z in &map.zones {
                    let input = ValueInput {
                        town_type: z.town_type_2,
                        towns: &counts,
                        seer_prototype: 0,
                        seers_blocked: false,
                        keymaster: map.objects.keymaster(),
                    };
                    prop_assert!(map.generators.value(g, &input) >= -1334);
                }
            }
            if !fixed {
                prop_assert!(objects.iter().all(|o| o.class != 9));
            }
            // The writer (E14 T7c2): the map written in its format and read back, every placed
            // object once, the template table's two first entries (the random monster's and the
            // hole's) named by none; since E14 T7e every map, an RoE map with a Conflux town in
            // `faithful` too (RMG-QUIRK-32), and in `strict-fixed` nothing beyond its format.
            let written = h3_map::generated::write(&map, &packs.0, &packs.1);
            prop_assert!(written.is_ok(), "{:?}", written.err());
            let raw = h3_map::parse(&written.unwrap_or_default(), &h3_map::Limits::default());
            prop_assert!(raw.is_ok(), "{:?}", raw.err());
            let raw = raw.unwrap();
            prop_assert_eq!(raw.objects.len(), map.objects.placed().len());
            prop_assert!(raw.objects.iter().all(|o| o.template >= 2));
            if fixed {
                prop_assert_eq!(beyond_format(&map), None);
            }
        }
    }
}

// covers: RMG-OBJ-001, RMG-OBJ-002
/// The original tables' object generators (`rmg_object_generators_create` 0x538B10): the part's
/// 126 entries with their loops, a creature reward per creature of a level (141 of SoD's 145 ids,
/// 117 of RoE's 118), its count the level's budget over the AI value rounded (Pikeman 62 to 60,
/// Troll 15 to 15, Archangel 3), a dwelling per subtype (80, RoE's 58), the tents' five per
/// Keymaster's Tent prototype, the seer huts' per seer hut prototype; the spell table by the
/// original's ids (E14 T5c).
#[test]
fn the_originals_object_generators_follow_the_format() {
    use GeneratorKind as K;
    let packs = original("base:faithful");
    let (_, s, seed, _) = corpus_settings(0);
    let built = |format| run(packs, &Settings { format, ..s }, seed).0.unwrap();
    let table = guard_creatures(&packs.0);
    let walked = |n: usize| (0..n).filter(|&c| table[c].level >= 0).count();
    for (format, creatures, dwellings) in [
        (MapFormat::SoD, 145, 80),
        (MapFormat::AB, 145, 80),
        (MapFormat::RoE, 118, 58),
    ] {
        let map = built(format);
        let gens = map.generators.generators();
        let count = |kind| gens.iter().filter(|g| g.kind == kind).count();
        let (tents, seers) = (map.objects.group(10).len(), map.objects.group(83).len());
        let rewards = walked(creatures);
        assert_eq!(count(K::Creature), rewards, "{format:?}");
        assert_eq!(count(K::SeerCreature), rewards * seers);
        assert_eq!(count(K::Tent), 5 * tents);
        assert_eq!(count(K::Dwelling), dwellings);
        assert_eq!(
            gens.len(),
            126 - 1 - 5 - 1 - 9 + rewards + 5 * tents + dwellings + seers * (rewards + 8)
        );
        let reward = |c: i32| {
            gens.iter()
                .find(|g| g.kind == K::Creature && g.extra[0] == c)
                .map(|g| g.extra[1])
        };
        assert_eq!([reward(0), reward(13)], [Some(60), Some(3)]);
        assert_eq!(reward(144), (creatures == 145).then_some(15));
        // The Azure and Crystal Dragons (132, 133) are worth more than their level's 27 000: 0.
        assert_eq!(
            [reward(132), reward(133)],
            [(creatures == 145).then_some(0); 2]
        );
    }
    assert_eq!(walked(145), 141);
    let spells = generator_spells(&packs.0);
    assert_eq!(spells.len(), 70);
    let spell = |level, schools, by_name_only| GeneratorSpell {
        level,
        schools,
        by_name_only,
    };
    // Visions, Magic Arrow (all four schools), Fly (air), Titan's Lightning Bolt.
    assert_eq!(
        [spells[2], spells[15], spells[6], spells[57]],
        [
            spell(2, 15, false),
            spell(1, 15, false),
            spell(5, 1, false),
            spell(5, 1, true)
        ]
    );
    // AB's core lacks the bolt: an id without a spell, never offered.
    let ab = core(&[h3_pack::BASE_CORE, h3_pack::AB_CORE], "base:faithful");
    assert_eq!(generator_spells(&ab)[57], GeneratorSpell::UNUSED);
    // RMG-QUIRK-18 by the profile: a zone generator of town type -1 values the neutral Troll's
    // reward (1024 × 15) in `faithful`, refuses it in `strict-fixed`.
    let towns = h3_rmg::TownCounts::default();
    let troll = |profile| {
        let map = run(original(profile), &s, seed).0.unwrap();
        let g = *map
            .generators
            .generators()
            .iter()
            .find(|g| g.kind == K::Creature && g.extra[0] == 144)
            .unwrap();
        let input = ValueInput {
            town_type: -1,
            towns: &towns,
            seer_prototype: 0,
            seers_blocked: false,
            keymaster: None,
        };
        map.generators.value(&g, &input)
    };
    assert_eq!(
        [troll("base:faithful"), troll("base:strict-fixed")],
        [15_360, -1]
    );
}

// covers: RMG-CON-021
/// The guards' creature table from the original packs, by the original's ids 0 to 144: the
/// packs' handles are not those ids (`base` lists the war machines after 117, `ab` its creatures
/// after them), their keys are; the four ids CRTRAITS.TXT leaves unused have none (level -1,
/// never fitting), every other id a monster prototype; the town and the level as the creature
/// table holds them (0x6747B0's records: levels from 0), the AI value and the counts as the
/// packs harvested them.
#[test]
fn the_guards_read_the_creature_table_by_the_originals_ids() {
    let (core, part) = original("base:faithful");
    let table = guard_creatures(core);
    assert_eq!(table.len(), GUARD_CREATURES);
    let unused: Vec<usize> = (0..GUARD_CREATURES)
        .filter(|&c| table[c] == GuardCreature::UNUSED)
        .collect();
    assert_eq!(unused, [122, 124, 126, 128]);
    let row = |faction, level, ai_value, growth, counts| GuardCreature {
        faction,
        level,
        ai_value,
        growth,
        counts,
    };
    assert_eq!(table[0], row(0, 0, 80, 14, [20, 50]));
    assert_eq!(table[117], row(-1, 5, 775, 2, [8, 12]));
    assert_eq!(table[118], row(8, 0, 55, 20, [20, 50]));
    assert_eq!(table[144], row(-1, 4, 1024, 3, [8, 12]));
    let tables = part.generator().unwrap();
    let objects = Objects::new(
        part.object_templates(),
        &tables.object_settings,
        MapFormat::SoD,
        0,
    );
    for c in (0..GUARD_CREATURES).filter(|c| !unused.contains(c)) {
        assert!(objects.with_subclass(54, c as u32).next().is_some(), "{c}");
    }
}

// covers: RMG-OBJ-009
/// The original tables' prototypes (`rmg_objects_read`): SoD's table files every line of a class
/// below 232, AB's format those below 222 but SoD's monoliths and gates past subclass 2, RoE's
/// below 165 likewise; AB's and SoD's decorations 165 to 205 file among RoE's 114 to 161 (their
/// class group); the monsters' prototypes rise by subclass. A generated map has them, its
/// placed objects steps 4 and 5's towns, step 6's (`s1-2p-c1-islands`: guard monsters and
/// two-way monoliths among them), step 8's (mines, guards, resources) and step 10's, each
/// prototype used once per object placed from it (a mine without a site and a pile's objects
/// released deleted, their counts back).
#[test]
fn the_originals_prototypes_are_filed_by_the_format() {
    let (_, part) = original("base:faithful");
    let tables = part.generator().unwrap();
    let lines = part.object_templates();
    let filed = |format| Objects::new(lines, &tables.object_settings, format, 0);
    let wanted = |bound: u32, roe_ab: bool| {
        lines
            .iter()
            .filter(|t| {
                t.class < bound && !(roe_ab && (43..=45).contains(&t.class) && t.subclass > 2)
            })
            .count()
    };
    let (roe, ab, sod) = (
        filed(MapFormat::RoE),
        filed(MapFormat::AB),
        filed(MapFormat::SoD),
    );
    assert_eq!(roe.prototypes().len(), wanted(165, true));
    assert_eq!(ab.prototypes().len(), wanted(222, true));
    assert_eq!(sod.prototypes().len(), wanted(232, false));
    assert!(roe.prototypes().len() < ab.prototypes().len());
    assert!(ab.prototypes().len() < sod.prototypes().len());
    for o in [&roe, &ab, &sod] {
        let group = |class: usize| -> Vec<u32> {
            o.group(class)
                .iter()
                .map(|&p| o.prototypes()[p].shape.class)
                .collect()
        };
        assert!(group(165).is_empty() && group(205).is_empty());
        let monsters: Vec<u32> = o
            .group(54)
            .iter()
            .map(|&p| o.prototypes()[p].shape.subclass)
            .collect();
        assert!(!monsters.is_empty() && monsters.is_sorted());
    }
    assert!((114..=161).any(|g| {
        sod.group(g)
            .iter()
            .any(|&p| sod.prototypes()[p].shape.class >= 165)
    }));
    let (core, part) = original("base:faithful");
    let (_, s, seed, _) = corpus_settings(2);
    let mut log = Log::default();
    let map = generate(core, part, &s, seed, &mut log).unwrap();
    // Steps 4 and 5 placed towns, step 6 guard monsters, shipyards, gates and monoliths, step 8
    // mines, their guards and resources, step 10 its treasures (no seer hut here) and guards.
    assert!(!map.connected.two_way.is_empty());
    let step_10 = map.treasured.treasures.len() + map.treasured.monsters.len();
    let before = log.placed[10] - step_10;
    assert!(step_10 > 0);
    assert!(
        map.objects.placed()[..before]
            .iter()
            .all(|o| { [98, 54, 87, 103, 43, 44, 45, 53, 79].contains(&o.class) })
    );
    let filed = |o: &Objects| -> Vec<_> {
        o.prototypes()
            .iter()
            .map(|p| (p.template, p.shape))
            .collect()
    };
    assert_eq!(filed(&map.objects), filed(&sod));
    // The prototypes are used (+0x8) once per object placed.
    let used: i32 = map.objects.prototypes().iter().map(|p| p.used).sum();
    assert_eq!(used as usize, map.objects.placed().len());
    assert_eq!(map.objects.zone_count(map.zones.len() - 1).len(), 232);
}

// covers: RMG-TPL-008
/// RMG-QUIRK-24 against the oracle (E14 T3a, `docs/lanes/rmg/ORACLE.md`): the corpus's 2SM2i(2)
/// case with three players puts the third colour on position 7, which no zone has, and the
/// original's map leaves that colour (tan) out; its two 2SM0k cases put both colours on the two
/// zones with Ownership, and the original's maps give both their main towns.
#[test]
fn the_corpus_starts_without_ownership_place_the_colours_as_the_original() {
    let packs = original("base:faithful");
    let two = [Some(0), Some(1), None, None, None, None, None, None];
    for (id, positions) in [
        (
            "s1-3p-2sm2i2",
            [Some(0), Some(1), None, None, None, None, None, Some(2)],
        ),
        ("s1-2p-2sm0k", two),
        ("s1-1p-c1-2sm0k", two),
    ] {
        let case = CORPUS.iter().position(|c| c.0 == id).unwrap();
        let (_, s, seed, _) = corpus_settings(case);
        let map = run(packs, &s, seed).0.unwrap();
        assert_eq!(map.positions, positions, "{id}");
    }
}

// covers: RMG-SET-010, RMG-ZON-001, RMG-ZON-002, RMG-ZON-003, RMG-ZON-004, RMG-ZON-005
// covers: RMG-ZON-006, RMG-ZON-007, RMG-ZON-008, RMG-ZON-009, RMG-ZON-010, RMG-ZON-011
// covers: RMG-ZON-012, RMG-ZON-013, RMG-ZON-014, RMG-TER-001, RMG-TER-002, RMG-TER-003
// covers: RMG-TER-005, RMG-TER-007, RMG-TER-009, RMG-TER-012, RMG-TER-014, RMG-TER-015
/// `plan.txt`'s lines by case: the lanes' draws and their digest, the draws of step 6's plan and
/// theirs.
type KeptPlan = ((usize, String), (usize, String));

fn kept_plan() -> BTreeMap<String, KeptPlan> {
    include_str!("../../../../clients/capture/rmg/plan.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let field = |name: &str| line.split(' ').find_map(|w| w.strip_prefix(name)).unwrap();
            let (n, digest) = field("lanes=").split_once(':').unwrap();
            let id = line.split(' ').next().unwrap().to_string();
            let lanes = (n.parse().unwrap(), digest.to_string());
            let plan = (
                field("draws=").parse().unwrap(),
                field("digest=").to_string(),
            );
            (id, (lanes, plan))
        })
        .collect()
}

/// What a group of the corpus's cases adds up to: the cases with a step 7 and with a step 11,
/// the quest artifacts drawn and the seer huts placed in step 10, the cases whose seer huts were
/// blocked.
#[derive(Debug, PartialEq, Eq)]
struct Totals {
    junctions: usize,
    undergrounds: usize,
    quests: usize,
    seers: usize,
    blocked: Vec<&'static str>,
    rivers: usize,
    deltas: usize,
    teams: usize,
    /// The cases whose whole written map is the oracle's uncompressed map (E14 T7c2; its header
    /// and cells checked first, T7c1).
    maps: usize,
    /// The generated Witch Huts written, each with RMG-QUIRK-16's mask as read and, written with
    /// the `strict-fixed` core, with the fixed one (E14 T7c3).
    witch_huts: usize,
    /// The games set up on the written maps, read and imported as map files (E14 T7d1).
    games: usize,
    /// Their main towns, each with its player's generated hero on its entrance as its visitor.
    main_towns: usize,
    /// The cases with a neutral main town (RMG-QUIRK-23).
    neutral_main_towns: Vec<&'static str>,
    /// The cases whose map the `strict-fixed` core's writer refuses (RMG-QUIRK-32, E14 T7e).
    refused_fixed: Vec<&'static str>,
}

/// The corpus's cases on islands (`islands`) or on land generated to the end in `faithful` with
/// the measured bytes and checked against the phase oracle (the doc of
/// `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end`); what they add up to.
fn phase_oracle(islands: bool) -> Totals {
    let packs = original("base:faithful");
    let kept = kept_phases();
    let plans = kept_plan();
    let memory = kept_zone_memory();
    let streams = kept_streams();
    let maps = kept_maps();
    assert_eq!(kept.len(), CORPUS.len());
    assert_eq!(maps.len(), CORPUS.len());
    assert_eq!(plans.len(), CORPUS.len());
    let mut totals = Totals {
        junctions: 0,
        undergrounds: 0,
        quests: 0,
        seers: 0,
        blocked: Vec::new(),
        rivers: 0,
        deltas: 0,
        teams: 0,
        maps: 0,
        witch_huts: 0,
        games: 0,
        main_towns: 0,
        neutral_main_towns: Vec::new(),
        refused_fixed: Vec::new(),
    };
    let group = (0..CORPUS.len()).filter(|&case| (CORPUS[case].7 == Water::Islands) == islands);
    for case in group {
        let (id, s, seed, name) = corpus_settings(case);
        let mut t = Phases::measured(id, None);
        let map =
            generate(&packs.0, &packs.1, &s, seed, &mut t).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(map.template_name, name, "{id}");
        assert_eq!(packs.1.templates()[map.template.index].name, name, "{id}");
        assert_eq!(t.log.frame(), [(SITE_TEMPLATE, first_rand(seed))], "{id}");
        assert_eq!(t.log.steps, (0..=15).collect::<Vec<u8>>(), "{id}");
        assert_eq!((map.seed, map.settings), (seed, s), "{id}");
        let kinds: Vec<MemoryZone> = memory
            .get(id)
            .map(|zones| zones.iter().map(|&(kind, _)| kind).collect())
            .unwrap_or_default();
        assert_eq!(t.kinds, kinds, "{id}");
        assert_eq!(map.template.zones.len(), map.zones.len(), "{id}");
        let by_town = |k: GeneratorKind| {
            matches!(
                k,
                GeneratorKind::Creature | GeneratorKind::Dwelling | GeneratorKind::SeerCreature
            )
        };
        for g in map
            .generators
            .generators()
            .iter()
            .filter(|g| by_town(g.kind))
        {
            let on_water = map.objects.group(g.object_type as usize).iter().any(|&p| {
                let shape = map.objects.prototypes()[p].shape;
                !matches!(shape.page, 4 | 5) && shape.on_terrain(8)
            });
            assert!(!on_water, "{id}: type {}", g.object_type);
        }
        let step_10 = &t.log.draws[t.log.ends[9]..t.log.ends[10]];
        totals.quests += step_10
            .iter()
            .filter(|&&(site, _)| site == SITE_QUEST_ARTIFACT)
            .count();
        totals.seers += map.treasured.seers.len();
        if map.objects.seers_blocked() {
            totals.blocked.push(id);
        }
        let ((lanes, digest), plan) = &plans[id];
        let after = &t.log.draws[t.log.ends[5]..];
        assert!(after.len() >= plan.0, "{id}: {} draws", after.len());
        assert_eq!(
            lines_digest(&after[..*lanes]),
            (*lanes, digest.clone()),
            "{id}"
        );
        assert_eq!(lines_digest(&after[..plan.0]), *plan, "{id}");
        let (phases, cells) = &kept[id];
        for phase in ["setup", "template", "1", "2", "3", "4", "5", "6"] {
            assert_eq!(t.phases.get(phase), phases.get(phase), "{id} {phase}");
        }
        for step in [0, 1, 2, 3, 4, 5, 6] {
            assert_eq!(t.cells.get(&step), cells.get(&step), "{id} cells {step}");
        }
        // Step 7 only where the original called `rmg_junction_zone_paths`.
        if phases.contains_key("7") {
            assert_eq!(t.phases.get("7"), phases.get("7"), "{id} 7");
            assert_eq!(t.cells.get(&7), cells.get(&7), "{id} cells 7");
            totals.junctions += 1;
        } else {
            assert_eq!(t.phases["7"].0, 0, "{id} 7");
        }
        for step in [8, 9] {
            let phase = step.to_string();
            assert_eq!(t.phases.get(&phase), phases.get(&phase), "{id} {step}");
            assert_eq!(t.cells.get(&step), cells.get(&step), "{id} cells {step}");
        }
        assert_eq!(t.phases.get("10"), phases.get("10"), "{id} 10");
        assert_eq!(t.cells.get(&10), cells.get(&10), "{id} cells 10");
        // Step 11 only with two levels.
        if phases.contains_key("11") {
            assert_eq!(t.phases.get("11"), phases.get("11"), "{id} 11");
            assert_eq!(t.cells.get(&11), cells.get(&11), "{id} cells 11");
            totals.undergrounds += 1;
        } else {
            assert_eq!(t.phases["11"].0, 0, "{id} 11");
        }
        assert_eq!(t.phases.get("12"), phases.get("12"), "{id} 12");
        assert_eq!(t.cells.get(&12), cells.get(&12), "{id} cells 12");
        for step in [13, 14, 15] {
            let phase = step.to_string();
            assert_eq!(t.phases.get(&phase), phases.get(&phase), "{id} {step}");
            assert_eq!(t.cells.get(&step), cells.get(&step), "{id} cells {step}");
        }
        totals.rivers += usize::from(t.phases["15"].0 > 0);
        totals.deltas += map
            .objects
            .placed()
            .iter()
            .filter(|o| o.class == 143)
            .count();
        // Nothing draws between step 15 and the writer, whose only draws are the teams'.
        let write = &t.log.draws[t.log.ends[15]..];
        assert_eq!(phases.get("generated"), Some(&(0, digest12(b""))), "{id}");
        assert_eq!(
            Some(&lines_digest(write)),
            phases.get("write"),
            "{id} write"
        );
        totals.teams += usize::from(!write.is_empty());
        assert_eq!(
            (t.log.draws.len(), whole_log(seed, &t.log, &map)),
            streams[id],
            "{id}"
        );
        // The written map as the oracle's: its header and cells (`kept.txt`'s `head=`, RMG-WRT-001
        // to -003, -005, -010; E14 T7c1), then the whole (`bytes=`, `h3m=`: the template table,
        // the objects and the end, RMG-WRT-006 to -009; E14 T7c2).
        let bytes = h3_map::generated::write(&map, &packs.0, &packs.1)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let end = head_end(&bytes);
        let kept = &maps[id];
        assert_eq!(digest16(&bytes[..end]), kept.head, "{id} head");
        assert_eq!(bytes.len(), kept.bytes, "{id} bytes");
        assert_eq!(digest16(&bytes), kept.h3m, "{id} h3m");
        totals.maps += 1;
        // A game on the written map (E14 T7d1): read and imported as a map file, built with the
        // case's seed, each main town's hero on its entrance as the town's visitor.
        let started = game::game_on(id, &bytes, u64::from(seed));
        totals.games += 1;
        totals.main_towns += started.main_towns;
        if started.neutral > 0 {
            totals.neutral_main_towns.push(id);
        }
        // RMG-QUIRK-16 (E14 T7c3): every generated Witch Hut allows skills 0 to 15 but Navigation
        // and Necromancy as read; written with `quirk.rmg.witch_hut_mask` off (the `strict-fixed`
        // core's), every skill but those two, and nothing else in its body changes. An RoE Witch
        // Hut has no mask (E14 T7e: its body empty either way).
        let fixed = h3_map::generated::write(&map, &original("base:strict-fixed").0, &packs.1);
        // RMG-QUIRK-32 (E14 T7e): the `strict-fixed` core's writer refuses an RoE map's Conflux
        // town, which `faithful` writes as the original does (`m1-2p-roe-conflux`).
        if s.format == MapFormat::RoE && s.towns.contains(&Some(8)) {
            let refused = h3_map::writer::WriteError::OutOfRange {
                what: "town in an RoE map",
                value: 8,
            };
            assert_eq!(fixed, Err(GeneratedError::Write(refused)), "{id}");
            totals.refused_fixed.push(id);
            continue;
        }
        let fixed = fixed.unwrap_or_else(|e| panic!("{id}: {e}"));
        let huts = |bytes: &[u8]| {
            let raw = h3_map::parse(bytes, &h3_map::Limits::default()).unwrap();
            raw.objects
                .iter()
                .filter_map(|o| match &o.body {
                    h3_map::model::Body::WitchHut(skills) => Some((o.pos, skills.bytes().to_vec())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let (read, fixed) = (huts(&bytes), huts(&fixed));
        assert_eq!(read.len(), fixed.len(), "{id}");
        let masks: [&[u8]; 2] = if s.format == MapFormat::RoE {
            [&[], &[]]
        } else {
            [&[0xDF, 0xEF, 0, 0], &[0xDF, 0xEF, 0xFF, 0x0F]]
        };
        for ((at, as_read), (fixed_at, fixed)) in read.iter().zip(&fixed) {
            assert_eq!(at, fixed_at, "{id}");
            assert_eq!(as_read[..], *masks[0], "{id}");
            assert_eq!(fixed[..], *masks[1], "{id}");
        }
        totals.witch_huts += read.len();
    }
    totals
}

/// The oracle's map as `kept.txt` keeps it (`h3rmg.py`'s digests; never the map): its digest
/// before the template table (`head=`, `h3rmg.py`'s `head_end`; E14 T7c1), its uncompressed
/// length (`bytes=`) and digest (`h3m=`).
struct KeptMap {
    head: String,
    bytes: usize,
    h3m: String,
}

/// `kept.txt`'s maps by case.
fn kept_maps() -> BTreeMap<String, KeptMap> {
    include_str!("../../../../clients/capture/rmg/kept.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let id = line.split(' ').next().unwrap();
            let field = |name: &str| {
                line.split(' ')
                    .find_map(|w| w.strip_prefix(name))
                    .unwrap()
                    .to_owned()
            };
            let map = KeptMap {
                head: field("head="),
                bytes: field("bytes=").parse().unwrap(),
                h3m: field("h3m="),
            };
            (id.to_owned(), map)
        })
        .collect()
}

/// The first 16 hex digits of `data`'s SHA-256 (`kept.txt`'s digests).
fn digest16(data: &[u8]) -> String {
    sha256(data)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Where a generated map's template table starts, as `h3rmg.py`'s `head_end` finds it: after the
/// header (the name and description, the colours, standard victory and loss, the teams, the
/// allowed heroes, the format's zero counts and sets) and the cells.
fn head_end(raw: &[u8]) -> usize {
    let u32_at = |at: usize| u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()) as usize;
    let (format, size, levels) = (u32_at(0), u32_at(5), usize::from(raw[9]) + 1);
    let (ab, sod) = (format >= 0x15, format >= 0x1C);
    let mut at = 10;
    for _ in 0..2 {
        at += 4 + u32_at(at);
    }
    at += 1 + usize::from(ab);
    for _ in 0..8 {
        let plays = raw[at] != 0 || raw[at + 1] != 0;
        at += 2;
        if !plays {
            at += if sod {
                13
            } else if ab {
                12
            } else {
                6
            };
            continue;
        }
        at += 1 + usize::from(sod) + if ab { 2 } else { 1 } + 1;
        let main = raw[at] != 0;
        at += 1 + if main { 2 * usize::from(ab) + 3 } else { 0 };
        let hero = raw[at + 1];
        at += 2;
        if hero != 0xFF {
            at += 1 + 4 + u32_at(at + 1);
        }
        if ab {
            assert_eq!(u32_at(at + 1), 0, "a colour's heroes");
            at += 5;
        }
    }
    assert_eq!(&raw[at..at + 2], [0xFF, 0xFF], "victory and loss");
    at += 2;
    at += 1 + if raw[at] != 0 { 8 } else { 0 };
    at += if ab { 20 } else { 16 };
    at += if ab { 4 } else { 0 } + usize::from(sod);
    at += 31
        + if sod {
            18 + 13
        } else if ab {
            17
        } else {
            0
        };
    at += 4 + if sod { 156 } else { 0 };
    at + size * size * levels * 7
}

/// `phases.txt`'s whole streams by case: the draws logged and the log's digest (`draws=`,
/// `log=`).
fn kept_streams() -> BTreeMap<String, (usize, String)> {
    include_str!("../../../../clients/capture/rmg/phases.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let field = |name: &str| line.split(' ').find_map(|w| w.strip_prefix(name)).unwrap();
            let id = line.split(' ').next().unwrap().to_string();
            (
                id,
                (field("draws=").parse().unwrap(), field("log=").to_string()),
            )
        })
        .collect()
}

/// The digest of a run's whole log as the harness writes it (`clients/capture/xdd.c` 10.,
/// `rmg<g>.draws`; `log=`, the first 16 hex digits of its SHA-256): "seed <s>", the setup's
/// draws, "generate", the template's, "step <k>" before each step the original calls (step 7
/// only with a junction zone generator not on water, step 11 only with two levels; the port's
/// draw nothing there otherwise), "generated 1", "write", the writer's draws (the teams'), "end
/// <draws> 0"; each draw "<site in upper-case hex> <value>"; each line ends in CR LF (the C
/// library's text mode under Wine).
fn whole_log(seed: u32, log: &Log, map: &GeneratedMap) -> String {
    let lines = |draws: &[(u32, u32)]| -> String {
        draws
            .iter()
            .map(|(s, v)| format!("{s:X} {v}\r\n"))
            .collect()
    };
    let (setup, template): (Vec<_>, Vec<_>) = log
        .frame()
        .iter()
        .copied()
        .partition(|&(site, _)| site == SITE_WATER);
    let mut text = format!(
        "seed {seed}\r\n{}generate\r\n{}",
        lines(&setup),
        lines(&template)
    );
    let junction = map
        .zones
        .iter()
        .any(|g| map.template.zones[g.zone].kind == ZoneKind::Junction && g.terrain != 8);
    for step in 1..=15 {
        let draws = &log.draws[log.ends[step - 1]..log.ends[step]];
        let called = match step {
            7 => junction,
            11 => map.settings.two_levels,
            _ => true,
        };
        if called {
            text += &format!("step {step}\r\n{}", lines(draws));
        } else {
            assert!(draws.is_empty(), "step {step}");
        }
    }
    text += &format!(
        "generated 1\r\nwrite\r\n{}end {} 0\r\n",
        lines(&log.draws[log.ends[15]..]),
        log.draws.len()
    );
    sha256(text.as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// covers: RMG-OBJ-009, RMG-OBJ-010, RMG-OBJ-011, RMG-TWN-001, RMG-TWN-002, RMG-TWN-003
// covers: RMG-TWN-004, RMG-TWN-005
// covers: RMG-CON-001, RMG-CON-002, RMG-CON-003, RMG-CON-004, RMG-CON-005, RMG-CON-006
// covers: RMG-CON-007, RMG-CON-008, RMG-CON-009, RMG-CON-010, RMG-CON-011, RMG-CON-012
// covers: RMG-CON-013, RMG-CON-014, RMG-CON-015, RMG-CON-017, RMG-CON-018, RMG-CON-020
// covers: RMG-CON-019, RMG-CON-021, RMG-TER-005, RMG-OBS-001, RMG-OBS-002
// covers: RMG-MIN-001, RMG-MIN-002, RMG-MIN-003, RMG-MIN-004, RMG-MIN-005, RMG-MIN-006
// covers: RMG-CON-022, RMG-TER-004, RMG-OBS-003, RMG-OBS-004, RMG-OBS-005, RMG-OBS-006
// covers: RMG-OBS-007, RMG-RDR-001, RMG-RDR-002, RMG-RDR-003, RMG-RDR-004, RMG-RDR-010
// covers: RMG-RDR-011, RMG-RDR-012, RMG-RDR-013, RMG-RDR-014
// covers: RMG-RDR-005, RMG-RDR-006, RMG-RDR-007, RMG-RDR-008, RMG-RDR-009, RMG-WRT-004
// covers: RMG-WRT-001, RMG-WRT-002, RMG-WRT-003, RMG-WRT-005, RMG-WRT-006, RMG-WRT-007
// covers: RMG-WRT-008, RMG-WRT-009, RMG-WRT-010
// covers: RMG-SET-006, RMG-TPL-005, RMG-TPL-007, RMG-ZON-010, RMG-ZON-011
/// The comparison seam (ADR-0029 point 8) over the oracle's corpus (the 26 cases on land here,
/// the six on islands in `the_islands_draw_and_dump_as_the_phase_oracle_to_the_end`: each half
/// takes about half the time, and the test threads run them at once), step 2's unwritten bytes
/// as the memory record measured them (`zones.txt`, RMG-QUIRK-1, asked for by the kinds it
/// records): each case draws the original's template (the first `rand()` after `srand(seed)`, no
/// water Random drawing before it, over the templates kept in SoD's table: the only draw before
/// step 1) and ends every step, every zone generator has its template zone; the port's draws
/// before step 1, in it and in steps 2 to 9, and its dumps after the frame and after steps 1 to 9 (the objects
/// with the cells) have the phase oracle's digests (`clients/capture/rmg/phases.txt`) in all 32
/// cases. RMG-QUIRK-13 and -25 in `faithful` are among them: `xl1-4p-seed1`'s zone 3 and
/// `xl2-8p-t4-islands`' zone 4, human starts with only their border cells, get no town. Step 6
/// whole (E14 T4d1): first the original's lanes (`plan.txt`: `rmg_free_lanes_draw`'s, their
/// count and digest), then its plan's draws (the walls, the cells of no zone and the joining
/// draw nothing; the islets, 4 cases, and the sealed shores, 11 cases, draw as the original's),
/// then the connections: by land, by a shipyard (8 cases), by gates and by monoliths (20 cases,
/// two-way in all, one-way in `l1-4p-a`, `xl1-6p-c2` and `xl2-8p-t4-islands`, RMG-QUIRK-26 on;
/// `l1-4p-a`'s self-connection of 6LM10's zone 13 made twice by monoliths, both ends in the
/// zone), with their guard monsters. `m1-2p-ready`'s three Border Guard connections are made by
/// land without a Border Guard, the Keymaster colour unset (RMG-QUIRK-27 in `faithful`: no tent
/// prototype found, nothing placed or drawn, E14 T4d2). Step 7 (E14 T4e): the 7 cases with a
/// junction zone (`m2-2p`, `l1-4p-a`, `l1-6p-t3`, `l2-4p`, `l2-2p-c4-islands`, `xl1-4p-seed1`,
/// `xl2-4p-seed0`) draw and dump as the original's; the oracle records no step 7 for the other
/// 18 (no call of `rmg_junction_zone_paths`), where the port's draws nothing. Step 8 (E14 T5b):
/// every case's mines (830 in all, 13 to 72 a case), their guards (424; none in `xl1-6p-c2`)
/// and resources (1 167), the row below a mine as wide as the class's last template (3; the
/// sawmills are 5 wide), draw and dump as the original's. Step 9 (E14 T5b): the zones' free cells
/// joined again draw nothing (no pending Border Guard, RMG-QUIRK-27) and dump as the original's.
/// Step 10 (E14 T5d, T5e): every case's piles and their placed hooks draw and dump as the
/// original's (13 803 to 286 599 draws): 121 quest artifacts drawn in 19 cases, 120 seer huts
/// placed in near zones and one not (`xl1-6p-c2`: its artifact removed and replaced by a Shrine,
/// the ask 2 466 to 3 699), the seer huts blocked in 2 (`xl1-6p-c2`, `xl2-8p-t4-islands`: fewer
/// than 20 treasure artifacts left); no Keymaster's Tent (RMG-QUIRK-27). RMG-QUIRK-28's
/// `faithful` counts (towns by zone generator) read by the creature rewards' and dwellings'
/// values give the original's draws; the towns placed instead differ in 6 cases (`m2-2p`,
/// `l1-4p-c`, `l2-4p`, `l2-2p-c4-islands`, `xl1-4p-seed1`, `m1-2p-ready`; T5d, before the
/// first hook). Step 11 (E14 T6b): the 8 two-level cases' underground rock draws (2 892 to
/// 45 701, the terrain painter's) and dumps as the original's; the oracle records no step 11 for
/// the 17 others, where the port's draws nothing. Step 12 (E14 T6b): every case's shores (0 to
/// 2 152 cells) dump as the original's, no draw. Step 13 (E14 T6b): every case's obstacles draw
/// and dump as the original's (142 to 3 940 draws, one per obstacle), RMG-QUIRK-21's sixth item
/// as read (`faithful`: the Overlap column never read). Step 14 (E14 T6c): every case's roads
/// draw and dump as the original's (115 to 2 998 draws: the type's, then the road painter's one
/// per picture fitted; the last flood's costs and previous cells with them), RMG-QUIRK-17 as read
/// (`faithful`: one-way monoliths joined both ways). Step 15 (E14 T6d1): every case's rivers draw
/// and dump as the original's (15 cases draw, 53 to 224 410 draws: the floods' step costs, one
/// per neighbour examined, then the river painter's; the last flood's costs and previous cells
/// with them), 15 deltas placed, RMG-QUIRK-2's bound and RMG-QUIRK-21's fourth item as read
/// (`faithful`: the cell past the array as the oracle model gives it, rivers under objects). The
/// writer (E14 T6d2): nothing draws between step 15 and it (the oracle's `generated` phase), its
/// teams' draws equal the original's (6 cases draw, 4 to 8 draws: `m1-4p-t2`, `l1-6p-t3`,
/// `xl1-6p-c2` here), and every case's whole stream, the draws logged and the log's digest
/// (`draws=`, `log=`: the harness's log rebuilt from the port's draws), equals the oracle's; the
/// written map's header and cells (E14 T7c1: `h3_map::generated`) equal the oracle's map's before
/// its template table in every case (`kept.txt`'s `head=`), and the whole uncompressed map (E14
/// T7c2: the template table, the objects decorations first with their serials and bodies, the
/// end) equals it byte for byte (`bytes=`, `h3m=`; the corpus's 32 maps, 22 573 to 438 813
/// bytes), its generated Witch Huts with RMG-QUIRK-16's mask as read and, written with the
/// `strict-fixed` core, with every skill but Navigation and Necromancy (E14 T7c3). A game is set
/// up on every written map (E14 T7d1: gzipped, read and imported as a map file, built with the
/// case's seed): 93 main towns here, each generating its player's hero on its entrance as the
/// town's visitor, each its player's own. No
/// prototype of the generators valued by a
/// town type (creature rewards, dwellings, seer huts' creatures) stands on water
/// (`the_oracle_models_own_bytes_give_the_whole_stream_on_all_but_two`). The counts above are
/// the 25 SoD cases'; since E14 T7e the corpus holds 7 cases generated with another version
/// (`xdd.dll`'s parameters' hook, `docs/lanes/rmg/ORACLE.md`): RoE `s1-2p-roe`,
/// `m2-4p-roe-dry`, `l1-3p-c2-roe-islands`, `m1-2p-roe-conflux` (red's choice Conflux) and AB
/// `s2-2p-ab-islands`, `m1-4p-t2-ab`, `xl1-4p-c2-ab-dry`, each equal to the original draw for
/// draw, step by step and byte for byte (the formats 0x0E and 0x15: the RoE and AB layouts, the
/// extra objects' AB bodies); an RoE Witch Hut has no mask. `m1-2p-roe-conflux`'s main town is a
/// Conflux town (class 98, subclass 8) and red's allowed towns the byte 0, as the original
/// writes them (RMG-QUIRK-32 in `faithful`); the `strict-fixed` core's writer refuses that map.
#[test]
fn the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end() {
    assert_eq!(
        phase_oracle(false),
        Totals {
            junctions: 7,
            undergrounds: 6,
            quests: 115,
            seers: 114,
            blocked: vec!["xl1-6p-c2"],
            rivers: 16,
            deltas: 13,
            teams: 4,
            maps: 26,
            witch_huts: 37,
            games: 26,
            main_towns: 93,
            neutral_main_towns: vec![],
            refused_fixed: vec!["m1-2p-roe-conflux"],
        }
    );
}

/// The same on the corpus's six islands cases; with the 26 on land, 8 cases with a junction
/// zone, 10 with two levels, 156 quest artifacts drawn and 155 seer huts placed, 2 cases' seer
/// huts blocked, 19 cases with rivers and 16 deltas, 8 cases with teams drawn, 49 generated Witch
/// Huts written, 32 games set up with 121 main towns. One main town here is neutral
/// (RMG-QUIRK-23, E14 T7d1): `l2-2p-c4-islands`' purple's, whose hero stands on its entrance
/// (9, 39, 0) as its visitor while the town stays neutral, as in the original.
#[test]
fn the_islands_draw_and_dump_as_the_phase_oracle_to_the_end() {
    assert_eq!(
        phase_oracle(true),
        Totals {
            junctions: 1,
            undergrounds: 4,
            quests: 41,
            seers: 41,
            blocked: vec!["xl2-8p-t4-islands"],
            rivers: 3,
            deltas: 3,
            teams: 4,
            maps: 6,
            witch_huts: 12,
            games: 6,
            main_towns: 28,
            neutral_main_towns: vec!["l2-2p-c4-islands"],
            refused_fixed: vec![],
        }
    );
}

// covers: RMG-TRS-006, RMG-TRS-007
/// The piles' quirks fixed over the corpus (E14 T5e): `faithful` with RMG-QUIRK-15's, -29's and
/// -30's flags off (`quirk.rmg.pile_unguarded`, `quirk.rmg.pile_guard_shift`,
/// `quirk.rmg.pile_way_in_other_zone`) draws and dumps as the phase oracle through step 9 in every
/// case and reaches step 10, whose draws differ in 29 of the 32 (equal in `s1-2p`, `s1-2p-dry`,
/// `s2-2p`; the runs stop there). Measured one flag at a time (T5e): RMG-QUIRK-15's off changes
/// step 10 in 1 case (`m1-2p-ready`), -29's in 20, -30's in 11.
#[test]
fn the_corpus_with_the_piles_fixed_differs_from_step_10_on() {
    let mut base = h3_pack::BASE_CORE.to_string();
    for flag in [
        "quirk.rmg.pile_unguarded",
        "quirk.rmg.pile_guard_shift",
        "quirk.rmg.pile_way_in_other_zone",
    ] {
        let on = format!("\"{flag}\" = true");
        assert_eq!(base.matches(&on).count(), 1, "{flag}");
        base = base.replace(&on, &format!("\"{flag}\" = false"));
    }
    let packs = [
        (base.as_str(), ""),
        (h3_pack::AB_CORE, AB_RMG),
        (h3_pack::SOD_CORE, SOD_RMG),
    ];
    let cores: Vec<&str> = packs.iter().map(|(core, _)| *core).collect();
    let core = core(&cores, "base:faithful");
    let part = compile(&packs, "base:faithful").unwrap();
    let kept = kept_phases();
    let mut equal = Vec::new();
    for case in 0..CORPUS.len() {
        let (id, s, seed, _) = corpus_settings(case);
        let mut t = Phases::measured(id, Some(10));
        let stopped = generate(&core, &part, &s, seed, &mut t).err();
        assert_eq!(stopped, Some(GenerateError::Stopped { step: 10 }), "{id}");
        let (phases, cells) = &kept[id];
        // Step 7 only where the original called `rmg_junction_zone_paths`.
        for phase in [
            "setup", "template", "1", "2", "3", "4", "5", "6", "7", "8", "9",
        ] {
            if let Some(oracle) = phases.get(phase) {
                assert_eq!(t.phases.get(phase), Some(oracle), "{id} {phase}");
            }
        }
        for step in 0..10 {
            if let Some(oracle) = cells.get(&step) {
                assert_eq!(t.cells.get(&step), Some(oracle), "{id} cells {step}");
            }
        }
        if t.phases.get("10") == phases.get("10") {
            equal.push(id);
        }
    }
    assert_eq!(equal, ["s1-2p", "s1-2p-dry", "s2-2p"]);
}

// covers: RMG-ZON-010, RMG-ZON-011, RMG-TRS-004
/// The oracle model's own bytes (RMG-QUIRK-1: the temporary zone's 0BB, a water zone's nine town
/// types) give the oracle's whole stream, every phase's draws and dumps, the draws logged and the
/// log's digest, on 30 of the corpus's 32 (E14 T6d2; steps 2 to 13 since T6b, 2 to 10 since T5e,
/// 2 to 8 since T5b, step 2 alone until T4d2): `l1-4p-b`'s and `xl2-4p-seed0`'s first and
/// fourteenth water zones have none set (one draw fewer in step 2, every later step moved).
/// Through step 8 no step of the corpus changes with a water zone's town type: `m2-4p`'s sixth
/// water zone draws Stronghold where the oracle's bytes give Tower (the model's nine town types
/// against the measured mask 187's five), and its steps 3 to 13 still equal the oracle's. Step 10
/// reads a water zone generator's +0x8 (the heap's in the original, -1 in the port: the creature
/// rewards', dwellings' and seer huts' creature values), but no prototype of those generators'
/// types (Pandora's Box 6, dwellings 17, seer huts 83) stands on water, so a candidate valued by
/// it finds none and draws nothing: every +0x8 from -1 to 8 gave the same step 10 on all 25 (E14
/// T5e, measured with the port's water zones set to each; the phase oracle's test checks that no
/// such prototype stands on water). The 20 cases whose measured bytes are all the model's own
/// generate as the phase oracle's test does (the same answers to the same asks, its kinds
/// checked there): only the 12 others run, to the end.
#[test]
fn the_oracle_models_own_bytes_give_the_whole_stream_on_all_but_two() {
    let packs = original("base:faithful");
    let kept = kept_phases();
    let memory = kept_zone_memory();
    let streams = kept_streams();
    let mut run = Vec::new();
    let mut differ = Vec::new();
    for case in 0..CORPUS.len() {
        let (id, s, seed, _) = corpus_settings(case);
        // A case whose measured bytes are all the model's own generates as in
        // `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end`, which checks it.
        let measured = memory.get(id).map(Vec::as_slice).unwrap_or_default();
        if measured
            .iter()
            .all(|&(kind, bytes)| bytes == own_bytes(kind))
        {
            continue;
        }
        run.push(id);
        let mut t = Phases::default();
        let map = generate(&packs.0, &packs.1, &s, seed, &mut t).unwrap();
        let (phases, cells) = &kept[id];
        let equal = (2u8..=15)
            .filter(|step| phases.contains_key(&step.to_string()))
            .all(|step| {
                t.phases.get(&step.to_string()) == phases.get(&step.to_string())
                    && t.cells.get(&step) == cells.get(&step)
            })
            && (t.log.draws.len(), whole_log(seed, &t.log, &map)) == streams[id];
        if !equal {
            differ.push(id);
        }
    }
    assert_eq!(
        run,
        [
            "m2-2p",
            "m2-4p",
            "m2-3p-c2-islands",
            "l1-4p-a",
            "l1-4p-b",
            "l1-4p-c",
            "l2-2p-c4-islands",
            "xl2-4p-seed0",
            "m1-2p-ready",
            "m2-4p-roe-dry",
            "s2-2p-ab-islands",
            "m1-2p-roe-conflux"
        ]
    );
    assert_eq!(differ, ["l1-4p-b", "xl2-4p-seed0"]);
}

/// `water.txt`'s zone generators by case: per water zone its index, town type, terrain,
/// position and size.
fn kept_water() -> BTreeMap<String, Vec<[i32; 7]>> {
    let mut out: BTreeMap<String, Vec<[i32; 7]>> = BTreeMap::new();
    for line in include_str!("../../../../clients/capture/rmg/water.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        let mut values = vec![words[1].parse().unwrap()];
        values.extend(
            words[2..]
                .iter()
                .map(|w| w.split_once('=').unwrap().1.parse::<i32>().unwrap()),
        );
        out.entry(words[0].to_string())
            .or_default()
            .push(values.try_into().unwrap());
    }
    out
}

// covers: RMG-ZON-010, RMG-ZON-011
/// Step 2's water zones are the original's (`clients/capture/rmg/water.txt`, the memory
/// record's zone generators after step 2, E14 T3d) on the corpus, with the measured bytes: their
/// town types, water, positions (some off the map) and sizes; no other zone generator changes.
#[test]
fn the_corpus_appends_the_originals_water_zones() {
    let packs = original("base:faithful");
    let kept = kept_water();
    let layout = kept_layout();
    assert_eq!(kept.values().map(Vec::len).sum::<usize>(), 73);
    for case in 0..CORPUS.len() {
        let (id, s, seed, _) = corpus_settings(case);
        let mut t = Phases::measured(id, Some(2));
        let stopped = generate(&packs.0, &packs.1, &s, seed, &mut t).err();
        assert_eq!(stopped, Some(GenerateError::Stopped { step: 2 }), "{id}");
        let before = layout[id].len();
        let water: Vec<[i32; 7]> = t.partitioned[before..]
            .iter()
            .enumerate()
            .map(|(k, g)| {
                let [x, y, z] = g.position;
                [(before + k) as i32, g.town_type, g.terrain, x, y, z, g.size]
            })
            .collect();
        assert_eq!(water, kept.get(id).cloned().unwrap_or_default(), "{id}");
        assert_eq!(t.layout, t.partitioned[..before], "{id}");
    }
}

// covers: RMG-ZON-010, RMG-ZON-011
/// In `strict-fixed` step 2's unwritten bytes are zeroed (RMG-QUIRK-1): no zone of the step
/// draws a town type, a water zone has none; `faithful`'s temporary and water zones draw.
#[test]
fn strict_fixed_zeroes_step_2s_unwritten_bytes() {
    let case = CORPUS.iter().position(|c| c.0 == "m2-4p").unwrap();
    let (_, s, seed, _) = corpus_settings(case);
    for (profile, draws) in [("base:faithful", true), ("base:strict-fixed", false)] {
        let mut t = Phases::default();
        let map = generate(&original(profile).0, &original(profile).1, &s, seed, &mut t).unwrap();
        let from = t.log.ends[1];
        let step_2 = &t.log.draws[from..t.log.ends[2]];
        assert_eq!(
            step_2.iter().any(|&(site, _)| site == SITE_ZONE_TOWN_TYPE),
            draws,
            "{profile}"
        );
        let water = &map.template.zones[t.layout.len()..];
        assert!(!water.is_empty(), "{profile}");
        for (zone, g) in water.iter().zip(&map.zones[t.layout.len()..]) {
            assert_eq!(
                (zone.town_types == 0, g.town_type == -1),
                (!draws, !draws),
                "{profile}"
            );
            assert_eq!(zone.same_type, draws, "{profile}");
        }
    }
}

/// `layout.txt`'s zone generators by case: per zone its town types, terrain, position and size.
fn kept_layout() -> BTreeMap<String, Vec<[i32; 7]>> {
    let mut out: BTreeMap<String, Vec<[i32; 7]>> = BTreeMap::new();
    for line in include_str!("../../../../clients/capture/rmg/layout.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        let values: Vec<i32> = words[2..]
            .iter()
            .map(|w| w.split_once('=').unwrap().1.parse().unwrap())
            .collect();
        out.entry(words[0].to_string())
            .or_default()
            .push(values.try_into().unwrap());
    }
    out
}

// covers: RMG-ZON-001, RMG-ZON-002, RMG-ZON-003, RMG-ZON-004, RMG-ZON-005, RMG-ZON-006
// covers: RMG-ZON-007, RMG-ZON-008
/// The zone generators after step 1 are the original's (`clients/capture/rmg/layout.txt`, the
/// phase oracle's record of `rmg_zones_lay_out`'s result, E14 T3c) on the corpus: town types,
/// terrain, position on the map and size.
#[test]
fn the_corpus_lays_the_zones_out_as_the_original() {
    let packs = original("base:faithful");
    let kept = kept_layout();
    assert_eq!(kept.len(), CORPUS.len());
    for case in 0..CORPUS.len() {
        let (id, s, seed, _) = corpus_settings(case);
        // The zone generators as step 1 left them (step 2 appends water zones).
        let mut t = Phases {
            stop: Some(1),
            ..Phases::default()
        };
        let stopped = generate(&packs.0, &packs.1, &s, seed, &mut t).err();
        assert_eq!(stopped, Some(GenerateError::Stopped { step: 1 }), "{id}");
        let port: Vec<[i32; 7]> = t
            .layout
            .iter()
            .map(|g| {
                let [x, y, z] = g.position;
                [g.town_type, g.town_type_2, g.terrain, x, y, z, g.size]
            })
            .collect();
        assert_eq!(port, kept[id], "{id}");
    }
}

/// A zone row of a test template: its id, kind, base, Ownership, town types and terrains.
// covers: RMG-WRT-001, RMG-WRT-002, RMG-WRT-010
/// A generated map written (E14 T7c1) and read back: the pack's name and description texts (the
/// template's name, the seed, the side, the levels, the players and computers as run, the water's
/// name, the strength, the format's suffix; per colour its human clause and its town choice by
/// the colour's index, RMG-QUIRK-21's fifth item as read: red's Inferno named as Castle), the
/// colours playing with their allowed towns and main towns. Without the generator's tables the
/// part gives no texts.
#[test]
fn a_generated_map_is_written_with_its_packs_texts() {
    // The synthetic pack with the random monster's and the hole's templates, which the template
    // table opens with (RMG-WRT-006); without them it cannot be written as the original writes.
    let last = "colour = \"100000001000000000000000000000000000000000000000\" },\n]";
    let line = |name: &str, class: u32| {
        format!(
            "  {{ picture = \"{name}\", passability = \"{}\", actions = \"{}\", \
             editor_terrains = \"011111111\", terrains = \"011111111\", class = {class}, \
             subclass = 0, group = 0, overlay = 0, width = 1, height = 1, colour = \"{}\" }},\n",
            "0".to_owned() + &"1".repeat(47),
            "1".to_owned() + &"0".repeat(47),
            "1".to_owned() + &"0".repeat(47),
        )
    };
    let rmg = SYNTHETIC_RMG.replacen(
        last,
        &format!(
            "{}{}{}]",
            &last[..last.len() - 1],
            line("synth_monster.def", 71),
            line("synth_hole.def", 124)
        ),
        1,
    );
    let packs = lone("lone:on", &rmg);
    let mut towns = [None; 8];
    towns[0] = Some(3);
    let s = settings(&Choices {
        towns,
        ..choices(MapSize::Small, 1, 1)
    });
    let map = run(&packs, &s, 7).0.unwrap();
    let bytes = h3_map::generated::write(&map, &packs.0, &packs.1).unwrap();
    let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).unwrap();
    // covers: RMG-WRT-006, RMG-WRT-007
    // The template table opens with the two, which no object names; the objects are written
    // decorations first, then the rest, each in placing order (here the towns of steps 4 and 5,
    // then the mines of step 8: no decoration placed).
    let classes: Vec<u32> = raw.templates.iter().map(|t| t.class).collect();
    assert_eq!(classes[..2], [71, 124]);
    let written: Vec<u32> = raw
        .objects
        .iter()
        .map(|o| classes[o.template as usize])
        .collect();
    let tables = packs.1.generator().unwrap();
    let decoration = |class: &u32| tables.object_settings_of(*class).unwrap().decoration;
    let (mut order, rest): (Vec<u32>, Vec<u32>) = map
        .objects
        .placed()
        .iter()
        .map(|o| o.class)
        .partition(decoration);
    order.extend(rest);
    assert_eq!(written, order);
    assert_eq!(written, [98, 98, 98, 53, 53]);
    assert_eq!(
        h3_map::generated::write(&map, &packs.0, &lone("lone:on", SYNTHETIC_RMG).1),
        Err(GeneratedError::Templates)
    );
    assert_eq!(raw.header.name.as_bytes(), b"Synthetic Map");
    let description = format!(
        "Made by the synthetic generator: {}, seed 7, side 36, levels 1, players 1, computers 1, \
         water wet, monsters 3 (second); one plays; one picks keep",
        map.template_name
    );
    assert_eq!(
        String::from_utf8_lossy(raw.header.description.as_bytes()),
        description
    );
    // RMG-QUIRK-21's fifth item fixed (`quirk.rmg.cosmetic` off, E14 T7c3): the town chosen
    // named, the humans counted as the colours the setup marks human and the rest of the players
    // among the computers (here two players as run, red alone marked human; as read the humans
    // are the players and red's choice is named by its index).
    let two = GeneratedMap {
        settings: Settings {
            players: 2,
            ..map.settings
        },
        ..map.clone()
    };
    let off = lone("lone:off", &rmg);
    let written = |core| {
        h3_map::generated::to_writer(&two, core, &packs.1)
            .unwrap()
            .map
            .description
    };
    let clauses = |humans, computers, town| {
        format!(
            "Made by the synthetic generator: {}, seed 7, side 36, levels 1, players {humans}, \
             computers {computers}, water wet, monsters 3 (second); one plays; one picks {town}",
            map.template_name
        )
    };
    assert_eq!(written(&packs.0), clauses(2, 1, "keep"));
    assert_eq!(written(&off.0), clauses(1, 2, "pit"));
    for (c, player) in raw.players.iter().enumerate() {
        let plays = map.colours.human[c] || map.colours.computer[c];
        assert_eq!(
            (player.human, player.computer),
            (map.colours.human[c], plays),
            "{c}"
        );
        let details = player.details.as_ref();
        assert_eq!(details.is_some(), plays, "{c}");
        if let Some(d) = details {
            assert_eq!(d.allowed_towns, map.colours.towns[c], "{c}");
            let main = d
                .main_town
                .as_ref()
                .map(|m| [m.pos.x, m.pos.y, m.pos.z].map(i32::from));
            assert_eq!(main, map.colours.main_towns[c], "{c}");
        }
    }
    assert!(map.colours.human[0] && map.colours.main_towns[0].is_some());
    let other = lone(
        "lone:on",
        &SYNTHETIC_RMG[..SYNTHETIC_RMG.find("\n[generator]").unwrap()],
    );
    assert_eq!(
        h3_map::generated::to_writer(&map, &packs.0, &other.1),
        Err(GeneratedError::NoGenerator)
    );
}

pub(super) fn zone_row(
    id: i32,
    kind: &str,
    base: i32,
    ownership: i32,
    towns: &str,
    terrains: &str,
) -> String {
    format!(
        "{{ id = {id}, kind = \"{kind}\", base_size = {base}, humans = [0, 8], players = [0, 8], \
         ownership = {ownership}, player_towns = [0, 0, 0, 0], neutral_towns = [0, 0, 0, 0], \
         same_type = false, town_types = \"{towns}\", mines = [0, 0, 0, 0, 0, 0, 0], mine_density \
         = [0, 0, 0, 0, 0, 0, 0], terrain_match = false, terrains = \"{terrains}\", strength = \
         \"average\", monster_match = false, neutral_monsters = false, monster_towns = \
         \"000000000\", treasure = [[0, 0, 0], [0, 0, 0], [0, 0, 0]] }}"
    )
}

/// A zone row with one least player town.
pub(super) fn with_town(row: String) -> String {
    row.replace("player_towns = [0, 0, 0, 0]", "player_towns = [1, 0, 0, 0]")
}

/// An rmg pack with one template of `zones`, its zones connected in a chain, and the synthetic
/// pack's object templates and generator tables.
pub(super) fn one_template(zones: &[String]) -> String {
    let links: Vec<String> = (1..zones.len())
        .map(|k| {
            format!(
                "{{ zones = [{k}, {}], value = 0, wide = false, border_guard = false, humans = \
                 [0, 0], players = [0, 0] }}",
                k + 1
            )
        })
        .collect();
    format!(
        "{}[[template]]\nname = \"Test\"\nsizes = [1, 32]\nzones = [{}]\nconnections = \
         [{}]\n\n{}",
        &SYNTHETIC_RMG[..SYNTHETIC_RMG.find("[[template]]").unwrap()],
        zones.join(", "),
        links.join(", "),
        &SYNTHETIC_RMG[SYNTHETIC_RMG.find("[generator]").unwrap()..]
    )
}

// covers: RMG-ZON-001, RMG-ZON-008
/// RMG-QUIRK-12: a zone without a town type takes its second one from its terrain's row: with
/// the flag `rand() % 4` of the four entries, the -1 and the padding among them; without, of
/// those before the -1, Conflux not in RoE, and none (-1, no draw) when the row starts with -1.
/// The synthetic rows: rough Stronghold, Conflux, -1, Castle; swamp -1, Fortress, Necropolis,
/// Castle. The zones with a town type copy it. The human start holds a town: a road target,
/// without which step 14 fails as the original does (E14 T6c, `RoadFault::NoTarget`).
#[test]
fn a_zone_without_a_town_type_draws_its_second_by_the_flag() {
    let rmg = one_template(&[
        with_town(zone_row(1, "human_start", 10, 1, "111111111", "00000000")),
        zone_row(2, "computer_start", 10, 2, "000000010", "00000000"),
        zone_row(3, "treasure", 5, 0, "000000000", "00000100"),
        zone_row(4, "treasure", 5, 0, "000000000", "00001000"),
    ]);
    let swamp = [-1, 7, 4, 0];
    for (profile, format, rough, flag) in [
        ("lone:on", MapFormat::SoD, &[6, 8, -1, 0][..], true),
        ("lone:off", MapFormat::SoD, &[6, 8][..], false),
        ("lone:off", MapFormat::RoE, &[6][..], false),
    ] {
        let packs = lone(profile, &rmg);
        let s = Settings {
            format,
            ..settings(&choices(MapSize::Small, 1, 1))
        };
        for seed in 0..16 {
            let (map, log) = run(&packs, &s, seed);
            let map = map.unwrap();
            assert_eq!(map.zones[1].town_type, 7);
            assert_eq!(map.zones[1].town_type_2, 7);
            assert_eq!(map.zones[0].town_type_2, map.zones[0].town_type);
            // Step 1's four (step 2 appends water zones).
            let terrains: Vec<i32> = map.zones.iter().take(4).map(|g| g.terrain).collect();
            assert_eq!(terrains, [0, 0, 5, 4]);
            let drawn: Vec<u32> = log
                .draws
                .iter()
                .filter(|d| d.0 == SITE_ZONE_TERRAIN_TOWN)
                .map(|d| d.1)
                .collect();
            assert_eq!(drawn.len(), 1 + usize::from(flag), "{profile} {seed}");
            assert_eq!(map.zones[2].town_type, -1);
            assert_eq!(
                map.zones[2].town_type_2,
                rough[drawn[0] as usize % rough.len()],
                "{profile} {seed}"
            );
            let fourth = if flag {
                swamp[drawn[1] as usize % 4]
            } else {
                -1
            };
            assert_eq!(map.zones[3].town_type_2, fourth, "{profile} {seed}");
        }
    }
    // A zone's town type is drawn among its set ones (the computer start's one alone: a draw).
    let (_, log) = run(
        &lone("lone:on", &rmg),
        &settings(&choices(MapSize::Small, 1, 1)),
        3,
    );
    let towns = log.draws[..log.ends[1]]
        .iter()
        .filter(|d| d.0 == SITE_ZONE_TOWN_TYPE)
        .count();
    assert_eq!(towns, 2);
}

// covers: RMG-ZON-001
/// A start zone with colour towns whose position's colour has a town choice takes the choice
/// over its drawn town type (synthetic Twin Vales: red on the human start, Tower chosen); the
/// computer's start keeps its draw.
#[test]
fn a_start_zones_colour_choice_replaces_its_town_type() {
    let packs = lone("lone:on", SYNTHETIC_RMG);
    let mut c = choices(MapSize::Medium, 1, 1);
    c.towns[0] = Some(2);
    let s = settings(&c);
    for seed in 0..8 {
        let (map, log) = run(&packs, &s, seed);
        let map = map.unwrap();
        assert_eq!(map.positions[0], Some(0));
        assert_eq!(map.template.zones[1].town_types, 0x1FF);
        assert_eq!(map.zones[0].town_type, 2, "{seed}");
        // Both drawn among their nine types; the first replaced (step 1's draws).
        let drawn: Vec<u32> = log.draws[..log.ends[1]]
            .iter()
            .filter(|d| d.0 == SITE_ZONE_TOWN_TYPE)
            .map(|d| d.1)
            .collect();
        assert_eq!(drawn.len(), 3, "{seed}");
        assert_eq!(map.zones[1].town_type, (drawn[1] % 9) as i32, "{seed}");
    }
}

// covers: RMG-ZON-002, RMG-ZON-004, RMG-ZON-006
/// RMG-QUIRK-3's step 1 cases, where the original divides by zero, are typed errors: a zone with
/// no position (around a zone of base 50 000 every point's squared distance wraps to a negative
/// number, whose root truncates to 0, so none fits) and a layout spanning nothing (two zones of
/// base -1 end within one cell).
#[test]
fn step_1s_divisions_by_zero_are_refused() {
    let s = settings(&choices(MapSize::Medium, 1, 1));
    let wide = one_template(&[
        zone_row(1, "human_start", 50_000, 1, "000000000", "00000000"),
        zone_row(2, "computer_start", 1, 2, "000000000", "00000000"),
    ]);
    let (map, log) = run(&lone("lone:on", &wide), &s, 1);
    assert_eq!(map, Err(GenerateError::NoPosition { zone: 1 }));
    // Zone 0's placement drew, zone 1's did not.
    assert_eq!(log.draws.last().unwrap().0, SITE_ZONE_POSITION);
    assert_eq!(log.steps, [0]);
    let none = one_template(&[
        zone_row(1, "human_start", -1, 1, "000000000", "00000000"),
        zone_row(2, "computer_start", -1, 2, "000000000", "00000000"),
    ]);
    for seed in 0..8 {
        let (map, log) = run(&lone("lone:on", &none), &s, seed);
        assert_eq!(map, Err(GenerateError::LayoutSpan));
        // Three passes over two zones, then nothing.
        let placements = log
            .draws
            .iter()
            .filter(|d| d.0 == SITE_ZONE_POSITION)
            .count();
        assert_eq!(placements, 6);
    }
    for e in [
        GenerateError::NoPosition { zone: 1 },
        GenerateError::LayoutSpan,
    ] {
        assert!(e.to_string().starts_with("step 1: "));
    }
}

// covers: RMG-TER-002
/// RMG-QUIRK-3's step 3 case is a typed error: with islands a zone of base 0 has a scaled size
/// of 0, so its coast draws `rand() % 0` (step 2's borders on the islands' level are straight).
#[test]
fn step_3s_coast_limit_of_0_is_refused() {
    let s = Settings {
        water: Water::Islands,
        ..settings(&choices(MapSize::Medium, 1, 1))
    };
    let small = one_template(&[
        zone_row(1, "human_start", 0, 1, "000000000", "00000000"),
        zone_row(2, "computer_start", 10, 2, "000000000", "00000000"),
    ]);
    let (map, log) = run(&lone("lone:on", &small), &s, 1);
    let error = GenerateError::Terrain(TerrainFault::CoastLimit);
    assert_eq!(map, Err(error.clone()));
    assert_eq!(log.steps, [0, 1, 2]);
    assert_eq!(error.to_string(), "step 3: CoastLimit");
}

// covers: RMG-CON-007, RMG-CON-008
/// RMG-QUIRK-3's step 6 case is a typed error: with dirt's pictures plain only, a dirt islet
/// drawn into a water zone (the synthetic zones are lava: step 3 never paints dirt) asks the
/// terrain painter for a transition shape its set lacks, `rand() % 0` in the original; the plan
/// runs to its end and the first fault is the step's.
#[test]
fn step_6s_islet_without_its_shape_is_refused() {
    let rmg = one_template(&[
        zone_row(1, "human_start", 10, 1, "111111111", "00000001"),
        zone_row(2, "computer_start", 10, 2, "111111111", "00000001"),
    ])
    .replace(
        "[[0, 0, 2], [0, 1, 1], [8, 0, 1], [9, 0, 1], [10, 0, 1], [11, 0, 1], [12, 0, 1], \
         [13, 0, 1], [16, 0, 1], [24, 0, 1]]",
        "[[0, 0, 2], [0, 1, 1]]",
    );
    let (map, log) = run(
        &lone("lone:on", &rmg),
        &settings(&choices(MapSize::Medium, 1, 1)),
        1,
    );
    let Err(error @ GenerateError::Paint { step: 6, fault }) = map else {
        panic!("{map:?}");
    };
    assert!(matches!(fault, PaintFault::NoPicture { terrain: 0, .. }));
    assert_eq!(log.steps, [0, 1, 2, 3, 4, 5]);
    assert!(log.draws.iter().any(|&(site, _)| site == SITE_ISLET_CENTRE));
    assert!(
        error
            .to_string()
            .starts_with("step 6, the terrain painter: NoPicture")
    );
}

// covers: RMG-ZON-012
/// RMG-QUIRK-3's step 2 case is a typed error: a zone of base 0 has a scaled size of 0, so its
/// jagged borders draw `rand() % 0`.
#[test]
fn step_2s_jagged_limit_of_0_is_refused() {
    let s = Settings {
        water: Water::None,
        ..settings(&choices(MapSize::Medium, 1, 1))
    };
    let small = one_template(&[
        zone_row(1, "human_start", 0, 1, "000000000", "00000000"),
        zone_row(2, "computer_start", 10, 2, "000000000", "00000000"),
    ]);
    let (map, log) = run(&lone("lone:on", &small), &s, 1);
    let error = GenerateError::Partition {
        level: 0,
        fault: PartitionFault::Limit,
    };
    assert_eq!(map, Err(error.clone()));
    assert_eq!(log.steps, [0, 1]);
    assert_eq!(error.to_string(), "step 2, level 0: Limit");
}

/// The towns of zone generator `zone`: owner and castle, in placing order.
fn towns_of(map: &GeneratedMap, zone: usize) -> Vec<(i32, bool)> {
    map.placed
        .towns
        .iter()
        .filter(|t| t.zone == zone)
        .map(|t| (t.owner, t.castle))
        .collect()
}

// covers: RMG-TWN-001, RMG-TWN-003
/// The corpus's start zones without Ownership (position -1; RMG-QUIRK-24's zones) get what their
/// rows ask for, as the phase oracle's steps 4 and 5 (the corpus's comparison): their rows ask
/// for no town of their colour, so the colours' slot -1 is never used; 2SM2i(2)'s human start 3
/// and 2SM0k's computer starts 3 and 4 nothing, 2SM2i(2)'s human start 5 and 2SM0k's computer
/// starts 5 to 8 one neutral town each (their least neutral town, a village of their drawn town
/// type), no castle.
#[test]
fn the_corpus_starts_without_ownership_get_their_rows_neutral_towns() {
    let packs = original("base:faithful");
    for (id, nothing, neutral) in [
        ("s1-3p-2sm2i2", &[2][..], &[4][..]),
        ("s1-2p-2sm0k", &[2, 3][..], &[4, 5, 6, 7][..]),
        ("s1-1p-c1-2sm0k", &[2, 3][..], &[4, 5, 6, 7][..]),
    ] {
        let case = CORPUS.iter().position(|c| c.0 == id).unwrap();
        let (_, s, seed, _) = corpus_settings(case);
        let mut t = Phases::measured(id, None);
        let map = generate(&packs.0, &packs.1, &s, seed, &mut t).unwrap();
        for &g in nothing.iter().chain(neutral) {
            let zone = &map.template.zones[map.zones[g].zone];
            assert_eq!(zone.ownership, 0, "{id} {g}");
            assert_eq!(zone.player_towns, [0; 4], "{id} {g}");
        }
        for &g in nothing {
            assert!(towns_of(&map, g).is_empty(), "{id} {g}");
        }
        for &g in neutral {
            assert_eq!(towns_of(&map, g), [(-1, false)], "{id} {g}");
        }
    }
}

// covers: RMG-TWN-003, RMG-TWN-005
/// RMG-QUIRK-13 over the packs: a zone without a town type that asks for one least neutral town
/// gets none in step 4 (type -1 refused); with the flag step 5 skips that town as step 4's, so the
/// zone has none; without it step 5 places it, its type drawn among all nine (no type set), at
/// the cell nearest the centre. The human start holds a town (step 4's: a road target, as above).
#[test]
fn a_least_town_step_4_never_placed_comes_in_step_5_by_the_flag() {
    let treasure = zone_row(3, "treasure", 10, 0, "000000000", "00000001").replace(
        "neutral_towns = [0, 0, 0, 0]",
        "neutral_towns = [1, 0, 0, 0]",
    );
    let rmg = one_template(&[
        with_town(zone_row(1, "human_start", 10, 1, "111111111", "00000001")),
        zone_row(2, "computer_start", 10, 2, "111111111", "00000001"),
        treasure,
    ]);
    for (profile, skipped) in [("lone:on", true), ("lone:off", false)] {
        let packs = lone(profile, &rmg);
        let s = settings(&choices(MapSize::Small, 1, 1));
        for seed in 0..8 {
            let (map, log) = run(&packs, &s, seed);
            let map = map.unwrap();
            assert_eq!(map.zones[2].town_type, -1);
            let step_5 = &log.draws[log.ends[4]..log.ends[5]];
            if skipped {
                assert!(towns_of(&map, 2).is_empty(), "{profile} {seed}");
                assert!(step_5.is_empty(), "{profile} {seed}");
            } else {
                assert_eq!(towns_of(&map, 2), [(-1, false)], "{profile} {seed}");
                let sites: Vec<u32> = step_5.iter().map(|d| d.0).collect();
                assert_eq!(
                    sites,
                    [SITE_TOWN_TYPE_ANY, SITE_TOWN_CENTRAL_CELL],
                    "{seed}"
                );
                let town = map.placed.towns.iter().find(|t| t.zone == 2).unwrap();
                let subclass = map.objects.placed()[town.object].subclass;
                assert_eq!(subclass, step_5[0].1 % 9, "{seed}");
            }
        }
    }
}

// covers: RMG-ZON-013, RMG-TWN-002
/// RMG-QUIRK-25 over the corpus: in `faithful` `xl1-4p-seed1`'s zone 3 and `xl2-8p-t4-islands`'
/// zone 4 (human starts whose centre and the cell left of it lie on borders) keep only their
/// border cells and get no town by the end of step 5 (the corpus's comparison checks the later
/// steps); in `strict-fixed` their fills start from a free cell and each gets its first town, of
/// its colour (the other flags off move the maps too: the cells are not compared).
#[test]
fn a_zone_whose_start_lies_on_borders_gets_its_region_by_the_flag() {
    for (id, g, faithful_cells) in [("xl1-4p-seed1", 3, 133), ("xl2-8p-t4-islands", 4, 225)] {
        let case = CORPUS.iter().position(|c| c.0 == id).unwrap();
        let (_, s, seed, _) = corpus_settings(case);
        let cells = |cells: &Cells| {
            cells
                .cells()
                .iter()
                .filter(|c| usize::from(c.zone_byte()) == g)
                .count()
        };
        // `faithful` to the end of step 5, where the towns are placed.
        let mut t = Phases::measured(id, Some(5));
        let packs = original("base:faithful");
        let stopped = generate(&packs.0, &packs.1, &s, seed, &mut t).err();
        assert_eq!(stopped, Some(GenerateError::Stopped { step: 5 }), "{id}");
        let (faithful, zones) = t.stopped.unwrap();
        assert_eq!(cells(&faithful), faithful_cells, "{id}");
        assert_eq!(zones[g].town, None, "{id}");
        let (fixed, _) = run(original("base:strict-fixed"), &s, seed);
        let fixed = fixed.unwrap();
        assert!(fixed.zones[g].town.is_some(), "{id}");
        let colour = fixed.positions[g].map(i32::from).unwrap();
        assert_eq!(towns_of(&fixed, g)[0].0, colour, "{id}");
    }
}

// covers: RMG-TWN-001, RMG-TPL-008
/// RMG-QUIRK-4's colour cases over the packs: a treasure zone asking for a town of its colour
/// with an Ownership past the eight positions is refused before step 1, whose town choice would
/// read its colour past them (E14 T4e); with one below 0 (position -6), which step 1 leaves alone,
/// step 4 reads its owner outside the colours, a typed error at step 4's end (no step 4
/// reported).
#[test]
fn a_towns_colour_outside_the_positions_is_refused() {
    let run_with = |ownership: i32| {
        let treasure = zone_row(3, "treasure", 10, ownership, "111111111", "00000001")
            .replace("player_towns = [0, 0, 0, 0]", "player_towns = [1, 0, 0, 0]");
        let rmg = one_template(&[
            zone_row(1, "human_start", 10, 1, "111111111", "00000001"),
            zone_row(2, "computer_start", 10, 2, "111111111", "00000001"),
            treasure,
        ]);
        run(
            &lone("lone:on", &rmg),
            &settings(&choices(MapSize::Small, 1, 1)),
            1,
        )
    };
    let (map, log) = run_with(10);
    assert!(
        matches!(
            map,
            Err(GenerateError::Positions {
                error: PositionError::Outside {
                    zone: 2,
                    position: 9
                },
                ..
            })
        ),
        "{map:?}"
    );
    assert!(log.steps.is_empty());
    let (map, log) = run_with(-5);
    let error = GenerateError::Objects {
        step: 4,
        fault: h3_rmg::ObjectFault::Colour,
    };
    assert_eq!(map, Err(error.clone()));
    assert_eq!(log.steps, [0, 1, 2, 3]);
    assert_eq!(error.to_string(), "step 4, an object: Colour");
}

// covers: RMG-TWN-002, RMG-TWN-004
/// RMG-QUIRK-23's towns' half, as the original (the corpus's comparison): Dragons' zone 32,
/// purple's computer start asking only for neutral towns by density, takes a neutral castle as
/// its first town (step 5's densities, the castle first on their tie), whose entrance is purple's
/// main town's; the other starts' first towns are their colours'.
#[test]
fn a_start_zone_without_colour_towns_takes_a_neutral_first_town() {
    let id = "l2-2p-c4-islands";
    let case = CORPUS.iter().position(|c| c.0 == id).unwrap();
    let (_, s, seed, _) = corpus_settings(case);
    let mut t = Phases::measured(id, None);
    let packs = original("base:faithful");
    let map = generate(&packs.0, &packs.1, &s, seed, &mut t).unwrap();
    let purple = &map.template.zones[31];
    assert_eq!((purple.ownership, purple.player_towns), (6, [0; 4]));
    assert_eq!(map.positions[5], Some(5));
    assert_eq!(towns_of(&map, 31), [(-1, true)]);
    let first = map.placed.towns.iter().position(|t| t.zone == 31).unwrap();
    assert_eq!(map.zones[31].town, Some(map.placed.road_targets[first]));
    for (g, colour) in [(0, 0), (28, 1), (27, 2), (10, 3), (3, 4)] {
        assert_eq!(towns_of(&map, g)[0].0, colour, "{g}");
    }
}
