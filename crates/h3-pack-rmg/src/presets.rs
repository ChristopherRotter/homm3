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
//! # Level 0's share of water, in ten-thousandths: with normal water that of the maps that are meant
//! # to have a sea, by a chance in ten-thousandths, the others meant dry; with islands.
//! sea = { chance = 6000, normal = 4500, islands = 5000 }
//! look = 1000                             # the farthest a finished map may be from the look of the
//!                                         # original's, 0 to 10 000; left out: as far as it likes
//! gate_room = 60                          # cells a gate's two zones share, 0 (none) to 400
//!
//! [preset.work]                           # the attempt's site pairs, on one level and on two
//! small = [1_500_000, 2_500_000]
//! medium = [6_000_000, 8_000_000]
//! large = [13_000_000, 35_000_000]
//! extra_large = [55_000_000, 60_000_000]
//!
//! [preset.objectives]                     # by name (h3_rmg::LayoutObjective); one not named: off
//! teleports = { weight = 4 }              # 0 to 1 000, one at least above 0
//! size = { weight = 2, bound = 3000 }     # the greatest score accepted, in ten-thousandths
//! ```

use std::collections::BTreeMap;

use h3_content::{ContentKey, PackManifest};
use h3_rmg::{AIMS, LayoutObjective, MapSize, Preset};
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
    work: WorkDto,
    objectives: BTreeMap<String, ObjectiveDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeaDto {
    chance: u16,
    normal: u16,
    islands: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkDto {
    small: [u64; 2],
    medium: [u64; 2],
    large: [u64; 2],
    extra_large: [u64; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectiveDto {
    #[serde(default)]
    weight: u16,
    bound: Option<u16>,
}

fn preset(manifest: &PackManifest, p: PresetDto) -> Result<Preset, RmgPackError> {
    let key = ContentKey::parse(&p.key).map_err(|e| RmgPackError::Invalid(e.to_string()))?;
    if key.pack() != manifest.id {
        return Err(RmgPackError::Invalid(format!(
            "pack `{}` defines the preset `{key}` outside its namespace",
            manifest.id
        )));
    }
    let (mut weights, mut bounds) = ([0; AIMS], [None; AIMS]);
    for (name, objective) in p.objectives {
        let index = LayoutObjective::ALL
            .iter()
            .position(|o| o.name() == name)
            .ok_or_else(|| {
                RmgPackError::Invalid(format!("the preset `{key}` names no objective `{name}`"))
            })?;
        weights[index] = objective.weight;
        bounds[index] = objective.bound;
    }
    let preset = Preset {
        key: p.key,
        weights,
        bounds,
        sea_chance: p.sea.chance,
        sea: [p.sea.normal, p.sea.islands],
        gate_room: p.gate_room,
        work: [
            p.work.small,
            p.work.medium,
            p.work.large,
            p.work.extra_large,
        ],
        tries: p.tries,
        attempts: p.attempts,
        look: p.look,
    };
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    for (size, two_levels) in sizes.into_iter().flat_map(|s| [(s, false), (s, true)]) {
        let refused = |error| RmgPackError::Preset {
            key: preset.key.clone(),
            error,
        };
        (preset.objectives(size, two_levels).check()).map_err(refused)?;
    }
    Ok(preset)
}

/// Parses one pack's `rmg-presets.toml` (`""` for a pack folder without one) for the core pack of
/// `manifest`: its presets in the file's order.
///
/// # Errors
///
/// [`RmgPackError::Syntax`] for text that does not fit the schema, [`RmgPackError::Invalid`] for a
/// key that is not `pack:name` of this pack or an objective of no such name,
/// [`RmgPackError::Preset`] for values [`h3_rmg::Objectives::check`] refuses at some map size.
pub fn parse_presets(manifest: &PackManifest, text: &str) -> Result<Vec<Preset>, RmgPackError> {
    let file: PresetFile = toml::from_str(text).map_err(|e| RmgPackError::Syntax(e.to_string()))?;
    file.preset
        .into_iter()
        .map(|p| preset(manifest, p))
        .collect()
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
