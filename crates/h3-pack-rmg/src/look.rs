//! The look's table (E30 increment 4, RMG-AIM-047): the original's maps as quantiles of the
//! statistics [`h3_rmg::LookMeasure`] takes, one pack's `rmg-look.toml` apart from `rmg.toml` and not in
//! the rmg part's hash: no map of the original's generator depends on it. Written by the lab
//! (`$look quantiles`, `examples/look/guise.rs`), never by hand. The format, every field required,
//! unknown ones refused:
//!
//! ```toml
//! [[table]]                               # one for each kind of rules the original's maps are made by
//! # The rules: the quirk flags that move the look, as they were when the maps were made. A ruleset
//! # that has all of them so is judged by this table. Every table names the same flags.
//! rules = { "quirk.rmg.cosmetic" = true }
//! version = 1                             # the measure's (h3_rmg::LOOK_VERSION)
//! # A digest of the statistics of a few of the original's maps, which a test measures again.
//! witness = "0123456789abcdef"
//!
//! [[table.statistic]]                     # the surface's, then the underground's, in any order
//! name = "density"                        # h3_rmg::LookStatistic
//! level = "surface"                       # or "underground"
//! floor = 120                             # the least standard deviation, in its own unit
//! limit = 2_400                           # what one of the original's maps in a hundred reaches,
//!                                         # in thousandths of a standard deviation
//! rarely = [4]                            # the groups (rows) of which more than one in a hundred
//!                                         # lack it
//! # Per group the values of 2.5, 10, 25, 50, 75, 90 and 97.5 per cent of its maps, `[]` where most
//! # lack it: the surface's by size, S to XL, and water, none, normal and islands; the
//! # underground's by size.
//! quantiles = [
//!     [3_000, 3_200, 3_350, 3_500, 3_650, 3_800, 4_000],
//! ]
//!
//! [table.one_level]                       # the scales of maps of one level, then `two_levels`:
//! surface = [[300, 350]]                  # per family and for the whole the median and the way
//! parts = [[0, 1000], [900, 1000]]        # of the whole, of the farthest family
//! sizes = [[100, 1000], [100, 1000], [100, 1000], [100, 1000]] # of the farther by size, S to XL
//! ```

use std::collections::BTreeMap;

use h3_content::{REGISTRY, Ruleset};
use h3_rmg::{
    LOOK_BLOCKS, LOOK_STATISTICS, LookColumn, LookRow, LookScale, LookScales, LookStatistic,
    LookTable,
};
use serde::Deserialize;

use crate::RmgPackError;

/// The synthetic pack's table (tests; invented).
pub const SYNTHETIC_LOOK: &str = include_str!("../../../packs/synthetic/rmg-look.toml");
/// The SoD pack's table: the original generator's maps.
pub const SOD_LOOK: &str = include_str!("../../../packs/sod/rmg-look.toml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LookFile {
    table: Vec<TableDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TableDto {
    rules: BTreeMap<String, bool>,
    version: u32,
    witness: String,
    statistic: Vec<StatisticDto>,
    one_level: ScalesDto,
    two_levels: ScalesDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatisticDto {
    name: String,
    level: LevelDto,
    floor: u32,
    limit: u32,
    rarely: Vec<usize>,
    quantiles: Vec<Vec<u32>>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum LevelDto {
    Surface,
    Underground,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScalesDto {
    surface: Vec<(i32, u32)>,
    #[serde(default)]
    underground: Vec<(i32, u32)>,
    parts: [(i32, u32); 2],
    sizes: [(i32, u32); 4],
}

/// One of a pack's tables, with whose maps it is of and what a test holds it against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackLook {
    /// The quirk flags that move the look, by name, as the table's maps were made with them.
    pub rules: BTreeMap<String, bool>,
    /// The table.
    pub table: LookTable,
    /// The digest of the witnesses' statistics when it was written.
    pub witness: u64,
}

impl PackLook {
    /// Whether the table's maps were made by `core`'s rules, as far as these move the look.
    // rule: RMG-AIM-047
    pub fn suits(&self, core: &Ruleset) -> bool {
        let on = |name: &str| {
            let flag = REGISTRY.lookup(name);
            flag.map(|flag| core.quirks().is_enabled(flag))
        };
        self.rules
            .iter()
            .all(|(name, &value)| on(name) == Some(value))
    }
}

fn invalid(what: String) -> RmgPackError {
    RmgPackError::Invalid(format!("the look's table: {what}"))
}

fn column(s: StatisticDto) -> Result<LookColumn, RmgPackError> {
    let row = |(k, quantiles): (usize, Vec<u32>)| {
        if quantiles.is_empty() {
            return Ok(None);
        }
        let quantiles = quantiles.try_into().map_err(|q: Vec<u32>| {
            invalid(format!("`{}` has a row of {} quantiles", s.name, q.len()))
        })?;
        let always = !s.rarely.contains(&k);
        Ok(Some(LookRow { quantiles, always }))
    };
    let rows = s.quantiles.into_iter().enumerate().map(row);
    Ok(LookColumn {
        floor: s.floor,
        limit: s.limit,
        rows: rows.collect::<Result<_, RmgPackError>>()?,
    })
}

/// The scales of one list, plain ones for a list left out.
fn blocks(list: Vec<(i32, u32)>) -> Result<[LookScale; LOOK_BLOCKS], RmgPackError> {
    if list.is_empty() {
        return Ok([LookScale::PLAIN; LOOK_BLOCKS]);
    }
    let list: Vec<LookScale> = list.into_iter().map(scale).collect();
    list.try_into().map_err(|l: Vec<_>| {
        invalid(format!(
            "{} scales for {} families and the whole",
            l.len(),
            LOOK_BLOCKS - 1
        ))
    })
}

const fn scale((median, way): (i32, u32)) -> LookScale {
    LookScale { median, way }
}

fn scales(s: ScalesDto) -> Result<LookScales, RmgPackError> {
    Ok(LookScales {
        blocks: [blocks(s.surface)?, blocks(s.underground)?],
        parts: s.parts.map(scale),
        sizes: s.sizes.map(scale),
    })
}

fn look(file: TableDto) -> Result<PackLook, RmgPackError> {
    if let Some(name) = file.rules.keys().find(|n| REGISTRY.lookup(n).is_none()) {
        return Err(invalid(format!("no quirk flag `{name}`")));
    }
    let mut columns: [[Option<LookColumn>; LOOK_STATISTICS]; 2] =
        std::array::from_fn(|_| std::array::from_fn(|_| None));
    for statistic in file.statistic {
        let (name, level) = (statistic.name.clone(), statistic.level);
        let index = LookStatistic::ALL.iter().position(|s| s.name() == name);
        let index = index.ok_or_else(|| invalid(format!("no statistic `{name}`")))?;
        let place = &mut columns[level as usize][index];
        if place.is_some() {
            return Err(invalid(format!("`{name}` is given twice")));
        }
        *place = Some(column(statistic)?);
    }
    let witness = u64::from_str_radix(&file.witness, 16)
        .map_err(|_| invalid(format!("no witness `{}`", file.witness)))?;
    let scales = [scales(file.one_level)?, scales(file.two_levels)?];
    let table = LookTable::new(file.version, columns, scales).map_err(RmgPackError::Look)?;
    Ok(PackLook {
        rules: file.rules,
        table,
        witness,
    })
}

/// Parses one pack's `rmg-look.toml`, its tables in their order; none for `""`, a pack folder without
/// one. At most one table suits a ruleset ([`PackLook::suits`]): all name the same flags, no two the
/// same values.
///
/// # Errors
///
/// [`RmgPackError::Syntax`] for text that does not fit the schema, [`RmgPackError::Invalid`] for a
/// flag or a statistic of no such name, a statistic given twice, a row or a list of the wrong length,
/// a witness that is no digest or two tables that could suit one ruleset, [`RmgPackError::Look`]
/// for a table [`LookTable::new`] refuses.
pub fn parse_look(text: &str) -> Result<Vec<PackLook>, RmgPackError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let file: LookFile = toml::from_str(text).map_err(|e| RmgPackError::Syntax(e.to_string()))?;
    let looks: Vec<PackLook> = (file.table.into_iter().map(look)).collect::<Result<_, _>>()?;
    for (k, look) in looks.iter().enumerate() {
        let clash = |other: &PackLook| {
            other.rules == look.rules || !other.rules.keys().eq(look.rules.keys())
        };
        if looks[..k].iter().any(clash) {
            return Err(invalid("two of them could suit one ruleset".to_owned()));
        }
    }
    Ok(looks)
}
