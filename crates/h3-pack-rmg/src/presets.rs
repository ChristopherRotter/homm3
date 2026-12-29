//! The objective generator's presets (E30, ADR-0032 point 7): each pack's hand-written
//! `rmg-presets.toml`, apart from the harvested `rmg.toml` and not in the rmg part's hash. A map
//! depends on the values a preset resolves to ([`Preset::objectives`]), which its settings hold,
//! so a retuned preset changes no recorded map. The format, every field but `look`,
//! `objectives`' entries and theirs required, unknown ones refused:
//!
//! ```toml
//! [[preset]]
//! key = "sod:default"                     # pack:name, the pack's own
//! tries = 1                               # whole layouts measured after step 6, 1 to 16
//! attempts = 4                            # whole maps made at most until one passes the gates, 1 to 8
//! look = 1000                             # the farthest a finished map may be from the look of the
//!                                         # original's, 0 to 10 000; left out: as far as it likes
//! gate_room = 60                          # cells a gate's two zones share, 0 (none) to 400
//! passages_hold = true                    # whether no guard between two zones can be walked round
//!
//! # Level 0's share of water, in ten-thousandths, with normal water, on one level and on two: the chance
//! # that a map is meant to have a sea, else to be dry, and how much of one, the least and the greatest.
//! # By a ruleset with the flag `quirk.rmg.partition_units` on, whatever its profile is called.
//! [preset.sea.normal.partition_units_on]
//! small = { chance = [3600, 1600], share = [[300, 1500], [500, 4500]] }
//! medium = { chance = [6000, 7100], share = [[2500, 5700], [2500, 5700]] }
//! large = { chance = [8400, 6300], share = [[2700, 5900], [2700, 5900]] }
//! extra_large = { chance = [7400, 6400], share = [[3300, 6500], [3300, 6500]] }
//!
//! [preset.sea.normal.partition_units_off] # by one with it off
//! small = { chance = [10000, 10000], share = [[2100, 4100], [2800, 5300]] }
//! medium = { chance = [10000, 10000], share = [[3400, 6300], [3200, 6400]] }
//! large = { chance = [10000, 10000], share = [[2900, 5800], [3600, 6900]] }
//! extra_large = { chance = [10000, 10000], share = [[3400, 6000], [4200, 6900]] }
//!
//! [preset.sea.islands.partition_units_on] # the same with islands
//! small = { chance = [10000, 10000], share = [[2900, 4100], [2000, 5600]] }
//! medium = { chance = [10000, 10000], share = [[2100, 7100], [1800, 7400]] }
//! large = { chance = [10000, 10000], share = [[2400, 7600], [1500, 7300]] }
//! extra_large = { chance = [10000, 10000], share = [[2400, 7400], [2200, 7600]] }
//!
//! [preset.sea.islands.partition_units_off]
//! small = { chance = [10000, 10000], share = [[5500, 7400], [6000, 7900]] }
//! medium = { chance = [10000, 10000], share = [[5400, 7800], [5500, 8000]] }
//! large = { chance = [10000, 10000], share = [[5500, 7900], [5200, 7700]] }
//! extra_large = { chance = [10000, 10000], share = [[5200, 7600], [5500, 7800]] }
//!
//! # The attempt's site pairs, on one level and on two, by the same flag.
//! [preset.work.partition_units_on]
//! small = [1_500_000, 2_500_000]
//! medium = [6_000_000, 8_000_000]
//! large = [13_000_000, 35_000_000]
//! extra_large = [55_000_000, 60_000_000]
//!
//! [preset.work.partition_units_off]
//! small = [1_000_000, 2_500_000]
//! medium = [6_000_000, 8_000_000]
//! large = [13_000_000, 35_000_000]
//! extra_large = [55_000_000, 60_000_000]
//!
//! # Maps made besides the first on an attempt's layout, the fairest kept, by the same flag.
//! [preset.redraws]
//! partition_units_on = { small = [1, 1], medium = [1, 1], large = [1, 1], extra_large = [1, 1] }
//! partition_units_off = { small = [0, 0], medium = [1, 1], large = [1, 0], extra_large = [0, 0] }
//!
//! # Then draws of some of its guards' counts, the fairest kept; together within the run's cap.
//! [preset.recounts]
//! partition_units_on = { small = [30, 30], medium = [30, 30], large = [30, 30], extra_large = [30, 30] }
//! partition_units_off = { small = [30, 30], medium = [30, 30], large = [30, 30], extra_large = [30, 30] }
//!
//! # At last the kept map's obstacles, moved near a guard so often, each time to stay if the balance
//! # is fairer for it.
//! [preset.moves]
//! partition_units_on = { small = [300, 300], medium = [300, 300], large = [300, 300], extra_large = [300, 300] }
//! partition_units_off = { small = [300, 300], medium = [300, 300], large = [300, 300], extra_large = [300, 300] }
//!
//! [preset.objectives]                     # by name (h3_rmg::LayoutObjective); one not named: off
//! teleports = { weight = 4 }              # 0 to 1 000, one at least above 0
//! size = { weight = 2, bound = 3000 }     # the greatest score accepted, in ten-thousandths
//!
//! [preset.balance]                        # how a finished map's balance is judged (h3_rmg::Fairness)
//! horizon = 28                            # the days that count, 1 to 112, as the next three
//! contest = 1                             # a start so many behind the first still contests a place
//! basics = 7                              # the days the first wood and ore should come within
//! apart = { small = 7, medium = 7, large = 7, extra_large = 7 } # enemies should be apart
//! # A mine's worth, its day's income in gold, 0 to 1 000 000.
//! mines = { wood = 500, mercury = 500, ore = 500, sulfur = 500, crystal = 500, gems = 500, gold = 1000 }
//! day = 1560                              # a hero's movement points, 1 to 100 000
//! boats = true                            # whether heroes buy boats at shipyards
//! # The guard an army beats, its count times its AI value, on day 1 and after 1 to 4 weeks.
//! armies = [1500, 6000, 15000, 30000, 50000]
//!
//! [preset.balance.objectives]             # by name (h3_rmg::BalanceObjective), as above; all may be off
//! treasure = { weight = 3 }
//! rush = { weight = 2, bound = 5000 }     # a map above it is made again, as often as `attempts` lets
//!
//! # A preset that differs from another of the file by what is tried on a layout alone, so that a change
//! # of the one is a change of both.
//! [[variant]]
//! key = "sod:fair"
//! of = "sod:default"
//!
//! [variant.redraws]
//! partition_units_on = { small = [10, 10], medium = [10, 10], large = [10, 10], extra_large = [10, 10] }
//! partition_units_off = { small = [8, 8], medium = [10, 10], large = [10, 10], extra_large = [8, 8] }
//!
//! [variant.recounts]
//! partition_units_on = { small = [30, 30], medium = [30, 30], large = [30, 30], extra_large = [30, 30] }
//! partition_units_off = { small = [30, 30], medium = [30, 30], large = [30, 30], extra_large = [30, 30] }
//!
//! [variant.moves]
//! partition_units_on = { small = [300, 300], medium = [300, 300], large = [300, 300], extra_large = [300, 300] }
//! partition_units_off = { small = [300, 300], medium = [300, 300], large = [300, 300], extra_large = [300, 300] }
//! ```
//!
//! What a step costs is the game's, not a preset's ([`h3_rmg::Pace`]).

use std::collections::BTreeMap;

use h3_content::{ContentKey, PackManifest, Quirks, RMG_PARTITION_UNITS};
use h3_rmg::{AIMS, BalanceObjective, Fairness, LayoutObjective, MapSize, Pace, Preset, Seas};
use serde::Deserialize;

use crate::RmgPackError;

/// The synthetic pack's presets (tests; invented).
pub const SYNTHETIC_PRESETS: &str = include_str!("../../../packs/synthetic/rmg-presets.toml");
/// The SoD pack's presets, the generator's pack: the default one ([`DEFAULT_PRESET`]).
pub const SOD_PRESETS: &str = include_str!("../../../packs/sod/rmg-presets.toml");

/// The original packs' `(core.toml, rmg-presets.toml)` texts in load order, for [`presets`].
pub const ORIGINAL_PRESETS: [(&str, &str); 3] = [
    (h3_pack::BASE_CORE, ""),
    (h3_pack::AB_CORE, ""),
    (h3_pack::SOD_CORE, SOD_PRESETS),
];

/// The preset an objective map takes unless another is asked for (E30 decision 10).
pub const DEFAULT_PRESET: &str = "sod:default";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetFile {
    #[serde(default)]
    preset: Vec<PresetDto>,
    #[serde(default)]
    variant: Vec<VariantDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantDto {
    key: String,
    of: String,
    redraws: UnitsDto<List<u8, 2>>,
    recounts: UnitsDto<List<u16, 2>>,
    moves: UnitsDto<List<u16, 2>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetDto {
    key: String,
    tries: u8,
    attempts: u8,
    look: Option<u16>,
    sea: SeaDto,
    gate_room: u16,
    passages_hold: bool,
    work: UnitsDto<List<u64, 2>>,
    redraws: UnitsDto<List<u8, 2>>,
    recounts: UnitsDto<List<u16, 2>>,
    moves: UnitsDto<List<u16, 2>>,
    objectives: BTreeMap<String, ObjectiveDto>,
    balance: BalanceDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BalanceDto {
    horizon: u32,
    contest: u32,
    basics: u32,
    apart: SizesDto<u32>,
    mines: MinesDto,
    day: u32,
    boats: bool,
    armies: List<u32, 5>,
    objectives: BTreeMap<String, ObjectiveDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SizesDto<T> {
    small: T,
    medium: T,
    large: T,
    extra_large: T,
}

impl<T> SizesDto<T> {
    /// By map size, S to XL.
    fn all(self) -> [T; 4] {
        [self.small, self.medium, self.large, self.extra_large]
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MinesDto {
    wood: u32,
    mercury: u32,
    ore: u32,
    sulfur: u32,
    crystal: u32,
    gems: u32,
    gold: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeaDto {
    normal: UnitsDto<ShareDto>,
    islands: UnitsDto<ShareDto>,
}

/// What goes by the size and by whether the ruleset has [`RMG_PARTITION_UNITS`] on.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UnitsDto<T> {
    partition_units_off: SizesDto<T>,
    partition_units_on: SizesDto<T>,
}

impl<T> UnitsDto<T> {
    /// By map size, S to XL: with the flag off, with it on.
    fn both(self) -> [[T; 4]; 2] {
        [
            self.partition_units_off.all(),
            self.partition_units_on.all(),
        ]
    }
}

impl<T, const N: usize> UnitsDto<List<T, N>> {
    fn lists(self) -> [[[T; N]; 4]; 2] {
        self.both().map(|sizes| sizes.map(|list| list.0))
    }
}

/// `N` values, neither more nor fewer: an array alone would take the first `N` of a longer list.
#[derive(Deserialize)]
#[serde(try_from = "Vec<T>")]
struct List<T, const N: usize>([T; N]);

impl<T, const N: usize> TryFrom<Vec<T>> for List<T, N> {
    type Error = String;

    fn try_from(list: Vec<T>) -> Result<Self, String> {
        let found = list.len();
        let list = list.try_into().map(Self);
        list.map_err(|_| format!("a list of {found} where {N} are asked for"))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareDto {
    chance: List<u16, 2>,
    share: List<List<u16, 2>, 2>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectiveDto {
    #[serde(default)]
    weight: u16,
    bound: Option<u16>,
}

/// The weights and bounds of `objectives`, each at the place `at` finds its name; one not named is
/// off.
fn by_name<W: Copy + Default + From<u16>, const N: usize>(
    key: &ContentKey,
    objectives: BTreeMap<String, ObjectiveDto>,
    at: impl Fn(&str) -> Option<usize>,
) -> Result<([W; N], [Option<u16>; N]), RmgPackError> {
    let (mut weights, mut bounds) = ([W::default(); N], [None; N]);
    for (name, objective) in objectives {
        let index = at(&name).ok_or_else(|| {
            RmgPackError::Invalid(format!("the preset `{key}` names no objective `{name}`"))
        })?;
        weights[index] = objective.weight.into();
        bounds[index] = objective.bound;
    }
    Ok((weights, bounds))
}

/// The key `text` of a preset of the pack `manifest`.
fn key(manifest: &PackManifest, text: &str) -> Result<ContentKey, RmgPackError> {
    let key = ContentKey::parse(text).map_err(|e| RmgPackError::Invalid(e.to_string()))?;
    if key.pack() != manifest.id {
        return Err(RmgPackError::Invalid(format!(
            "pack `{}` defines the preset `{key}` outside its namespace",
            manifest.id
        )));
    }
    Ok(key)
}

fn preset(manifest: &PackManifest, p: PresetDto) -> Result<Preset, RmgPackError> {
    let key = key(manifest, &p.key)?;
    let (weights, bounds) = by_name::<_, AIMS>(&key, p.objectives, |name| {
        LayoutObjective::ALL.iter().position(|o| o.name() == name)
    })?;
    let b = p.balance;
    let (balance, balance_bounds) = by_name(&key, b.objectives, |name| {
        BalanceObjective::ALL.iter().position(|o| o.name() == name)
    })?;
    let [seas, islands] = [p.sea.normal, p.sea.islands].map(|water| {
        water.both().map(|sizes| Seas {
            chance: sizes.each_ref().map(|s| s.chance.0),
            share: sizes.map(|s| s.share.0.map(|range| range.0)),
        })
    });
    let both = seas.iter().chain(&islands);
    let mut shares = both.flat_map(|s| s.share.as_flattened());
    if let Some([least, most]) = shares.find(|[least, most]| least > most) {
        return Err(RmgPackError::Invalid(format!(
            "the preset `{key}`: the sea's least target {least} is above its greatest {most}"
        )));
    }
    let (m, apart) = (b.mines, b.apart.all());
    let fairness = Fairness {
        pace: Pace {
            day: b.day,
            boats: b.boats,
            beats: b.armies.0,
            ..Pace::default()
        },
        horizon: b.horizon,
        contest: b.contest,
        basics: b.basics,
        // Each size's own, from `apart`.
        apart: apart[0],
        mines: [
            m.wood, m.mercury, m.ore, m.sulfur, m.crystal, m.gems, m.gold,
        ],
        weights: balance,
        bounds: balance_bounds,
    };
    let preset = Preset {
        key: p.key,
        weights,
        bounds,
        seas,
        islands,
        gate_room: p.gate_room,
        work: p.work.lists(),
        tries: p.tries,
        attempts: p.attempts,
        redraws: p.redraws.lists(),
        recounts: p.recounts.lists(),
        passages_hold: p.passages_hold,
        moves: p.moves.lists(),
        fairness,
        apart,
        look: p.look,
    };
    checked(preset)
}

/// The preset `v` makes of the one it names among `known`, its pack's.
fn variant(
    manifest: &PackManifest,
    known: &[Preset],
    v: VariantDto,
) -> Result<Preset, RmgPackError> {
    let key = key(manifest, &v.key)?;
    let of = known.iter().find(|p| p.key == v.of).ok_or_else(|| {
        RmgPackError::Invalid(format!(
            "the preset `{key}` is a variant of `{}`, which this file has not",
            v.of
        ))
    })?;
    checked(Preset {
        key: v.key,
        redraws: v.redraws.lists(),
        recounts: v.recounts.lists(),
        moves: v.moves.lists(),
        ..of.clone()
    })
}

/// `preset` if its values are accepted at every map size.
fn checked(preset: Preset) -> Result<Preset, RmgPackError> {
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    let rules = [false, true].map(|on| Quirks::default().with(RMG_PARTITION_UNITS, on));
    let maps = sizes.into_iter().flat_map(|s| [(s, false), (s, true)]);
    for ((size, two_levels), quirks) in maps.flat_map(|map| rules.map(|quirks| (map, quirks))) {
        let refused = |error| RmgPackError::Preset {
            key: preset.key.clone(),
            error,
        };
        let objectives = preset.objectives(quirks, size, two_levels);
        (objectives.check(size.cells(two_levels))).map_err(refused)?;
    }
    Ok(preset)
}

/// Parses one pack's `rmg-presets.toml` (`""` for a pack folder without one) for the core pack of
/// `manifest`: its presets in the file's order, then its variants.
///
/// # Errors
///
/// [`RmgPackError::Syntax`] for text that does not fit the schema, [`RmgPackError::Invalid`] for a
/// key that is not `pack:name` of this pack, an objective of no such name or a variant of no preset
/// of the file,
/// [`RmgPackError::Preset`] for values [`h3_rmg::Objectives::check`] refuses at some map size.
pub fn parse_presets(manifest: &PackManifest, text: &str) -> Result<Vec<Preset>, RmgPackError> {
    let file: PresetFile = toml::from_str(text).map_err(|e| RmgPackError::Syntax(e.to_string()))?;
    let presets = file.preset.into_iter().map(|p| preset(manifest, p));
    let mut out = presets.collect::<Result<Vec<_>, _>>()?;
    for v in file.variant {
        out.push(variant(manifest, &out, v)?);
    }
    Ok(out)
}

/// The presets of `(core.toml, rmg-presets.toml)` texts in load order, every key once.
///
/// # Errors
///
/// [`RmgPackError::Core`] if a core pack does not parse, the errors of [`parse_presets`],
/// [`RmgPackError::Invalid`] for a key defined twice.
pub fn presets(packs: &[(&str, &str)]) -> Result<Vec<Preset>, RmgPackError> {
    let mut out: Vec<Preset> = Vec::new();
    for (core, text) in packs {
        let manifest = h3_pack::parse_pack(core)?.manifest;
        for preset in parse_presets(&manifest, text)? {
            if out.iter().any(|p| p.key == preset.key) {
                return Err(RmgPackError::Invalid(format!(
                    "the preset `{}` is defined twice",
                    preset.key
                )));
            }
            out.push(preset);
        }
    }
    Ok(out)
}
