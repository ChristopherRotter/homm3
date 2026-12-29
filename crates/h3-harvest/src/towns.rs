//! The town part's files (E09 T5b2b2; design `docs/epics/E09-design.md` §3, the epic's decisions
//! 23 and 27 to 30; survey `docs/rules/surveys/E09-towns.md` §16): the `towns.toml` of `base` (the
//! RoE factions' records and the `[town_params]`), `ab` (Conflux's record) and `sod` (the moats as
//! SoD plays them, overrides), from the executable's town tables (`h3_formats::exe::towns`,
//! `docs/formats/installation.md` §7.61), the buildings' names (`BldgNeut.txt`, `BldgSpec.txt`,
//! `Dwelling.txt`; names only, Q13) and the gap-fill's `[towns]`.
//!
//! A record holds the faction's listed buildings and the Village Hall (not the hall companions 23,
//! 27 to 29 of Rampart, Necropolis and Conflux, which no list holds, nor the ship 20: decision 27);
//! each building's `supersedes` as the common and the faction's supersede lists give them
//! (direct); each upgraded horde forbidden with its horde and built once its horde and its level's
//! upgraded dwelling are (decision 29); the roles (the dwellings' by their ids, the others from
//! the gap-fill); the seven levels with their upgrades; the Resource Silo's resources. Keys come
//! from the names; an upgraded horde, named as its horde, gets the prefix `upg_` (the upgraded
//! dwellings' "Upg." names give theirs). Since E09 T16b (design §25; survey
//! `docs/rules/surveys/E09-construction.md` §5, §6): each building's `requires`, its direct
//! requirements in the faction's list order; its `cost` from `Building.txt` as
//! `building_costs_load` 0x5C14C0 reads it ([`cost_row`]; the zero columns dropped, the Village
//! Hall's 1 gold kept); the role `shipyard` on the building [`SHIPYARD`]. Since E09 T25a (design
//! §38; survey `docs/rules/surveys/E09-growth.md` §1): each horde's role `horde` from the horde
//! table (its level by its creature's, upgraded for the upgrades' buildings), its growth checked
//! equal to its creature's `horde_growth`, which the engine reads (one fact, held once); the gap-fill's
//! roles `portal` and `week_of`; `roe = false` on the `ab` pack's records; the growth's
//! parameters from the gap-fill. Since E09 T36 (design §60; survey
//! `docs/rules/surveys/E09-tavern.md` §2.2): each record's `[town.tavern]`, `HCTRAITS.TXT`'s
//! column of its faction over the classes of its pack's closure (class i is faction i / 2's), the
//! `ab` pack's overrides of the base records with its two classes' weights; the hire's price from
//! the gap-fill. Since E09 T46 (design §83; survey `docs/rules/surveys/E09-guild.md` §2): each
//! record's `[town.guild]`, `SPTRAITS.TXT`'s town column of its faction over the hero spells (a
//! spell of the `sod` pack, outside every record's closure, must weigh 0); the roles `guild`,
//! `library`, `aurora` and `mana_vortex` and the guild's parameters from the gap-fill. Since E09
//! T56 (design §102; survey `docs/rules/surveys/E09-trades.md` §4, §7.5): the roles
//! `marketplace`, `artifact_merchants`, `freelancers`, `university` and `transformer` from the
//! gap-fill; each faction's Blacksmith's `war_machine` from the executable's
//! `blacksmith_machine_creatures`, the creature's war machine artifact of the gap-fill's
//! `[[artifacts.war_machines]]`, and the Stronghold's Ballista Yard's (the Castle's machine) from
//! the gap-fill; the trades' parameters from the gap-fill; the Skeleton Transformer's two targets
//! and each pack's `[town_transformer]` dragons from `skeleton_transformer_targets`. Since E09
//! T66 (design §122): increment 7's roles and the Mystic Pond's parameters from the gap-fill,
//! each building's `original_id`. Since E09 T77a (design §142): the roles `castle_gate`,
//! `owner_morale` and `owner_luck` from the gap-fill; each record's `[town.puzzle]`, its order
//! from `puzzle_piece_order` 0x681F64 and each piece's rectangle from `puzzle_piece_positions`
//! 0x6818A4 (less the view's origin on the screen) with the size of its picture
//! `puz%s%02d.pcx` (`puzzle_faction_codes` 0x681880's code); the puzzle's parameters from the
//! gap-fill (the pieces the executable's table's). Since E31 T5h (AI-Q74): each piece's covered
//! tiles (`covers`), the view's tiles whose centre lies on a drawn pixel of its picture at its
//! place, as `puzzle_mask_piece` 0x52C8B0 tests them for the computer's Grail target; since E24 L8
//! its touched tiles (`touches`), those with any drawn pixel of it. Since E09
//! T88 (design §162, §166): each record's `names`, `TownName.txt`'s [`TOWN_NAMES`] rows of its
//! faction (names, Q13); the Castle Gate's computer points from the gap-fill.
//!
//! The files are compiled with `h3-pack-towns` on the harvested core files in every allowed
//! combination before they are returned.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use h3_formats::exe::towns::{
    FactionTowns, HORDE_RECORDS, PUZZLE_PIECES, TOWN_CREATURES, TownData,
};
use h3_formats::text::TextTable;

use crate::gapfill::{GapFill, TownPuzzle, TownSiege, Towns};
use crate::{Inputs, RESOURCE_COUNT, creature_rows, heroes, key_of, quote};

/// The buildings' text tables of `H3bitmap.lod`: the names (survey §16.7) and the costs.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `BldgNeut.txt`: the ids 0 to 14 by row, the Blacksmith (16) in row 17.
    pub neutral: TextTable,
    /// `BldgSpec.txt`: [`SPECIAL_ROWS`] rows a faction, the ids of [`SPECIAL_ORDER`].
    pub special: TextTable,
    /// `Dwelling.txt`: [`DWELLING_ROWS`] rows a faction, the dwellings 30 to 43.
    pub dwellings: TextTable,
    /// `Building.txt`: the costs, seven columns in `RESTYPES.TXT`'s order, its rows as
    /// [`cost_row`] picks them (E09 T16b).
    pub costs: TextTable,
    /// `TownName.txt`: [`TOWN_NAMES`] rows a faction in `TownType.txt`'s order, the names an
    /// unnamed town draws (E09 T88; survey `E09-last-rules.md` §1.1).
    pub names: TextTable,
}

/// `TownName.txt`'s rows a faction (`town_names_load` 0x5B9600: row = faction × 16 + i).
pub const TOWN_NAMES: usize = 16;

/// The Village Hall: in no faction's list, every town's from the start (§16.1, §5.3).
pub const VILLAGE_HALL: u8 = 10;
/// The ids no record holds, and no list may: the ship, the hall companions (decision 27).
pub const LEFT_OUT: [u8; 4] = [20, 27, 28, 29];
/// The Shipyard: the building with the role `shipyard` (design §25, decision 46).
pub const SHIPYARD: u8 = 6;
/// The first of a faction's special buildings, 17 to 25 in `Building.txt`'s faction rows.
const FIRST_SPECIAL: u8 = 17;
/// `Building.txt`'s first row (from 0) of the first faction's special buildings 17 to 25.
const SPECIAL_COSTS: usize = 4;
/// `Building.txt`'s rows from one faction's special buildings to the next's: nine, then two.
const SPECIAL_COSTS_STRIDE: usize = 11;
/// `Building.txt`'s first row of the neutral buildings 0 to 16, the same for every faction.
const NEUTRAL_COSTS: usize = 104;
/// `Building.txt`'s first row of the first faction's dwellings 30 to 43.
const DWELLING_COSTS: usize = 125;
/// `Building.txt`'s rows from one faction's dwellings to the next's: fourteen, then two.
const DWELLING_COSTS_STRIDE: usize = 16;
/// The Blacksmith, named by `BldgNeut.txt`'s row [`BLACKSMITH_ROW`].
const BLACKSMITH: u8 = 16;
/// `BldgNeut.txt`'s row (from 0) of the Blacksmith.
const BLACKSMITH_ROW: usize = 16;
/// The ids `BldgNeut.txt` names by its rows 0 to 14.
const NEUTRAL_IDS: u8 = 15;
/// The ids of a faction's `BldgSpec.txt` rows, in their order.
pub const SPECIAL_ORDER: [u8; 11] = [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 15];
/// `BldgSpec.txt`'s rows a faction.
pub const SPECIAL_ROWS: usize = SPECIAL_ORDER.len();
/// The level-1 dwelling; the level's dwelling is this + the level's index.
const DWELLING: u8 = 30;
/// The upgraded level-1 dwelling.
const UPGRADED_DWELLING: u8 = 37;
/// Levels of a faction.
const LEVELS: u8 = 7;
/// `Dwelling.txt`'s rows a faction.
pub const DWELLING_ROWS: usize = 2 * LEVELS as usize;
/// The role fields, in the order a building's record writes them (`h3-pack-towns`' table).
pub(crate) const ROLES: [&str; 35] = [
    "hall",
    "fort",
    "tavern",
    "silo",
    "grail",
    "shipyard",
    "horde",
    "portal",
    "week_of",
    "dwelling",
    "morale",
    "luck",
    "escape_tunnel",
    "defender",
    "reveal",
    "guild",
    "library",
    "aurora",
    "mana_vortex",
    "marketplace",
    "artifact_merchants",
    "freelancers",
    "university",
    "transformer",
    "visit_primary",
    "visit_experience",
    "stables",
    "lighthouse",
    "treasury",
    "pond",
    "cover",
    "necromancy",
    "castle_gate",
    "owner_morale",
    "owner_luck",
];
/// The packs' files, in load order, with their header's line.
const PACKS: [(&str, &str); 3] = [
    (
        "base",
        "The Restoration of Erathia's town records and the town part's parameters.",
    ),
    (
        "ab",
        "Armageddon's Blade: Conflux's record and its classes in the base taverns.",
    ),
    (
        "sod",
        "The Shadow of Death: the moats as SoD plays them (overrides).",
    ),
];

/// A key as a pack's file writes it: bare in its own pack, `pack:key` in another.
fn reference(own: &str, key: &str, file: &str) -> Result<String, String> {
    if own == file {
        Ok(key.to_owned())
    } else if file == "base" {
        Err(format!("towns: `{own}:{key}` is outside base's closure"))
    } else {
        Ok(format!("{own}:{key}"))
    }
}

/// A table's first column at `row`, trimmed, or an error naming the table.
fn cell<'a>(table: &'a TextTable, row: usize, what: &str) -> Result<&'a str, String> {
    let name = table
        .records
        .get(row)
        .and_then(|r| r.first())
        .map_or("", |c| c.trim());
    if name.is_empty() {
        Err(format!("{what}: no name in row {}", row + 1))
    } else {
        Ok(name)
    }
}

/// A building's name: `BldgNeut.txt` for the common ids, `BldgSpec.txt` for the faction's
/// specials and the Resource Silo, `Dwelling.txt` for the dwellings (survey §16.7).
fn building_name(tables: &Tables, faction: usize, id: u8) -> Result<&str, String> {
    if id < NEUTRAL_IDS && id != 15 {
        cell(&tables.neutral, usize::from(id), "BldgNeut.txt")
    } else if id == BLACKSMITH {
        cell(&tables.neutral, BLACKSMITH_ROW, "BldgNeut.txt")
    } else if let Some(k) = SPECIAL_ORDER.iter().position(|&s| s == id) {
        cell(&tables.special, faction * SPECIAL_ROWS + k, "BldgSpec.txt")
    } else if (DWELLING..DWELLING + 2 * LEVELS).contains(&id) {
        cell(
            &tables.dwellings,
            faction * DWELLING_ROWS + usize::from(id - DWELLING),
            "Dwelling.txt",
        )
    } else {
        Err(format!("towns: building id {id} has no name table"))
    }
}

/// What every record needs beside its faction's tables.
struct Ctx<'a> {
    spec: &'a Towns,
    tables: &'a Tables,
    data: &'a TownData,
    /// Faction names (`TownType.txt`).
    factions: &'a [String],
    /// A creature id's key and pack.
    creatures: BTreeMap<u16, (String, &'static str)>,
    /// A creature id's horde growth (`CRTRAITS.TXT`), which a horde's record must match.
    horde_growth: BTreeMap<u16, u16>,
    /// The resources' keys, in `RESTYPES.TXT`'s order (the silo's).
    resources: Vec<String>,
    /// The merged roles by faction (index) and building.
    roles: BTreeMap<(usize, u8), BTreeMap<String, toml::Value>>,
    /// The hero classes in `HCTRAITS.TXT`'s order (E09 T36): each one's key, pack (its faction's,
    /// class i of faction i / 2) and weight in each faction's taverns.
    taverns: Vec<(String, &'static str, Vec<u8>)>,
    /// The hero spells in `SPTRAITS.TXT`'s order (E09 T46): each one's key, pack and weight in each
    /// faction's guild.
    guilds: Vec<heroes::SpellGuild>,
    /// The war machine artifacts' keys by their creature's id (E09 T56; the base pack's).
    machines: BTreeMap<u16, String>,
    /// The puzzle pieces' pictures by lower-case name (E09 T77a; their pixels since E31 T5h).
    pictures: &'a BTreeMap<String, PuzzlePicture>,
    /// The secondary skills' keys in `SSTRAITS.TXT`'s order (E09 T56).
    skills: Vec<String>,
}

/// Runs the town harvest: `(pack id, towns.toml text)` for `base`, `ab` and `sod`, checked to
/// compile on the core files of `packs` (a [`crate::Harvest`]'s) in every allowed combination.
///
/// # Errors
/// No `[towns]` in the gap-fill; the tables, the names and the gap-fill disagreeing (a count, a
/// missing name or building, a key twice, a slot twice, a horde without its dwelling, a role of
/// every faction on a building none holds, a `sod` spell weighing in a guild); the files failing
/// to compile.
pub fn harvest_towns(
    inputs: &Inputs,
    gap: &GapFill,
    packs: &[(&'static str, (String, String))],
    report: &mut Vec<String>,
) -> Result<Vec<(&'static str, String)>, String> {
    let spec = gap
        .towns
        .as_ref()
        .ok_or("gapfill: no [towns] (the town harvest's facts)")?;
    let data = &inputs.town_tables;
    let factions: Vec<String> = inputs
        .towns
        .records
        .iter()
        .map(|r| r[0].trim().to_owned())
        .collect();
    if data.factions.len() != factions.len() {
        return Err(format!(
            "towns: the executable has {} factions' tables, TownType.txt {} rows",
            data.factions.len(),
            factions.len()
        ));
    }
    let names = inputs.town_names.names.records.len();
    if names != factions.len() * TOWN_NAMES {
        return Err(format!(
            "towns: TownName.txt has {names} rows, not {TOWN_NAMES} for each of {} factions",
            factions.len()
        ));
    }
    if data.horde_buildings.len() != HORDE_RECORDS {
        return Err("towns: the hordes' buildings are not four".into());
    }
    let ab_creatures: BTreeSet<&str> = gap.ab.creatures.iter().map(String::as_str).collect();
    let rows = creature_rows(&inputs.sod_creatures)?;
    let horde_growth = rows
        .iter()
        .enumerate()
        .filter_map(|(id, r)| Some((u16::try_from(id).ok()?, r.horde_growth)))
        .collect();
    // The war machine artifacts by their creature (the artifact harvest checked each creature).
    let machines = gap
        .artifacts
        .war_machines
        .iter()
        .filter_map(|w| {
            let id = rows.iter().position(|r| r.name == w.creature)?;
            Some((u16::try_from(id).ok()?, key_of(&w.artifact)))
        })
        .collect();
    let skills = heroes::skill_names(&inputs.hero_tables)?
        .iter()
        .map(|name| key_of(name))
        .collect();
    let creatures = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.name.starts_with("NOT USED"))
        .map(|(id, r)| {
            let pack = if ab_creatures.contains(r.name.as_str()) {
                "ab"
            } else {
                "base"
            };
            let id = u16::try_from(id).map_err(|_| "towns: creature id".to_owned())?;
            Ok((id, (key_of(&r.name), pack)))
        })
        .collect::<Result<_, String>>()?;
    let resources: Vec<String> = inputs
        .resources
        .records
        .iter()
        .take(RESOURCE_COUNT)
        .map(|r| key_of(&r[0]))
        .collect();
    let faction_index = |name: &str| {
        factions
            .iter()
            .position(|f| f == name)
            .ok_or_else(|| format!("gapfill: towns: unknown town `{name}`"))
    };
    // A role of every faction goes to each faction whose list holds the building (E09 T46: the
    // Mage Guilds 3 to 5 are not every faction's), one of a faction to that faction's.
    let holds = |f: usize, id: u8| {
        id == VILLAGE_HALL
            || data
                .factions
                .get(f)
                .is_some_and(|t| t.buildings.iter().any(|e| e.building == id))
    };
    let mut roles: BTreeMap<(usize, u8), BTreeMap<String, toml::Value>> = BTreeMap::new();
    for role in &spec.role {
        let targets = match &role.faction {
            Some(name) => vec![faction_index(name)?],
            None => (0..factions.len())
                .filter(|&f| holds(f, role.building))
                .collect(),
        };
        if targets.is_empty() {
            return Err(format!(
                "gapfill: towns: building {}: no faction's list holds it",
                role.building
            ));
        }
        for (name, value) in &role.roles {
            if !ROLES.contains(&name.as_str())
                || ["dwelling", "shipyard", "horde"].contains(&name.as_str())
            {
                return Err(format!(
                    "gapfill: towns: building {}: `{name}` is not a role it may give",
                    role.building
                ));
            }
            for &f in &targets {
                let merged = roles.entry((f, role.building)).or_default();
                if merged.insert(name.clone(), value.clone()).is_some() {
                    return Err(format!(
                        "gapfill: towns: {} building {}: `{name}` twice",
                        factions[f], role.building
                    ));
                }
            }
        }
    }
    for f in &spec.moat.faction {
        faction_index(&f.faction)?;
    }
    for m in &spec.trades.machine_of {
        faction_index(&m.faction)?;
    }
    let ab_factions: BTreeSet<&str> = gap.ab.factions.iter().map(String::as_str).collect();
    let pack_of = |f: usize| {
        if ab_factions.contains(factions[f].as_str()) {
            "ab"
        } else {
            "base"
        }
    };
    let taverns = heroes::class_taverns(&inputs.hero_tables, factions.len())?
        .into_iter()
        .enumerate()
        .map(|(i, (key, weights))| {
            let f = i / 2;
            if f < factions.len() {
                Ok((key, pack_of(f), weights))
            } else {
                Err(format!("towns: hero class `{key}` has no town {f}"))
            }
        })
        .collect::<Result<_, String>>()?;
    let guilds = heroes::spell_guilds(&inputs.hero_tables, factions.len())?;
    if let Some((key, _, weights)) = guilds
        .iter()
        .find(|(_, pack, weights)| *pack != "base" && weights.iter().any(|&w| w > 0))
    {
        let f = weights.iter().position(|&w| w > 0).unwrap_or_default();
        return Err(format!(
            "towns: spell `{key}` of the `sod` pack weighs in {}'s guild",
            factions[f]
        ));
    }
    let ctx = Ctx {
        spec,
        tables: &inputs.town_names,
        data,
        factions: &factions,
        creatures,
        horde_growth,
        resources,
        roles,
        taverns,
        guilds,
        machines,
        skills,
        pictures: &inputs.puzzle_pictures,
    };
    let mut texts: BTreeMap<&str, String> =
        PACKS.iter().map(|&(id, line)| (id, header(line))).collect();
    let (targets, dragons) = transformer(&ctx)?;
    let base = texts.entry("base").or_default();
    base.push_str(&params(&ctx)?);
    base.push_str(&trade_params(&ctx, &targets)?);
    base.push_str(&pond_params(&ctx)?);
    base.push_str(&puzzle_params(&ctx));
    let _ = writeln!(
        base,
        "castle_gate_computer_points = {}",
        ctx.spec.castle_gate.computer_points
    );
    for (pack, text) in dragons {
        texts.entry(pack).or_default().push_str(&text);
    }
    for (f, t) in data.factions.iter().enumerate() {
        let pack = pack_of(f);
        let record = record(&ctx, f, t, pack)?;
        texts.entry(pack).or_default().push_str(&record);
        let ab = texts.entry("ab").or_default();
        ab.push_str(&tavern_override(&ctx, f, pack)?);
        let sod = texts.entry("sod").or_default();
        sod.push_str(&moat_override(&ctx, f, pack)?);
    }
    let files: Vec<(&'static str, String)> = PACKS
        .iter()
        .map(|&(id, _)| (id, texts.remove(id).unwrap_or_default()))
        .collect();
    check(packs, &files)?;
    report.push("towns: the hordes' growth checked against the creatures' (E09 T25a)".into());
    Ok(files)
}

fn header(line: &str) -> String {
    format!(
        "# GENERATED by h3-harvest (E09 T5b2b2) from the user's installation (Complete 4.0) and\n\
         # crates/h3-harvest/data/gapfill.toml.\n\
         # {line}\n\
         # Do not edit by hand: change the harvester or the gap-fill file and re-run it\n\
         # (`cargo run -p h3-harvest -- --install original-data/install --out packs`).\n\
         # Gameplay data and names only (OPEN-QUESTIONS Q13); sources: docs/formats/installation.md\n\
         # 7.61, docs/rules/surveys/E09-towns.md 16, E09-construction.md 5 and 6, E09-guild.md 2\n\
         # (the guild weights, docs/epics/E09-design.md 83), E09-trades.md 4 and 7.5 (the war\n\
         # machines and the Transformer, design 102), E09-hero-buildings.md 2 to 7 (the buildings\n\
         # for heroes and the map, design 122); format: crates/h3-pack-towns.\n"
    )
}

/// The `[town_params]` (the base pack's).
fn params(ctx: &Ctx<'_>) -> Result<String, String> {
    let p = &ctx.spec.params;
    let gold = ctx
        .resources
        .iter()
        .find(|r| **r == key_of(&p.gold))
        .ok_or_else(|| format!("gapfill: towns: unknown resource `{}`", p.gold))?;
    let demoted = key_of(building_name(ctx.tables, 0, p.capitol_demoted_to)?);
    let garrison = &ctx.data.garrison;
    if garrison.len() != 4 {
        return Err("towns: the neutral garrison has not four levels".into());
    }
    let rows = garrison
        .iter()
        .map(|g| {
            let fits = u8::try_from(g.chance).is_ok()
                && u16::try_from(g.least).is_ok()
                && u16::try_from(g.most).is_ok();
            if fits {
                Ok(format!(
                    "  {{ chance = {}, count = [{}, {}] }}",
                    g.chance, g.least, g.most
                ))
            } else {
                Err("towns: a neutral garrison row does not fit the format".to_owned())
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let [h1, h2, h3, h4] = p.hall_gold;
    let g = &ctx.spec.growth;
    let w = &g.garrison_week;
    let weights: Vec<String> = w.weights.iter().map(u8::to_string).collect();
    let m = &ctx.spec.mage_guild;
    let slots: Vec<String> = m.guild_slots.iter().map(u8::to_string).collect();
    Ok(format!(
        "\n[town_params]\n\
         gold = {}\n\
         hall_gold = [{h1}, {h2}, {h3}, {h4}]\n\
         grail_gold = {}\n\
         reveal_radius = {}\n\
         level_2_dwelling_chance = {}\n\
         neutral_garrison = [\n{},\n]\n\
         capitol_demoted_to = {}\n\
         week_creature_chance = [{}, {}]\n\
         week_creature_bonus = {}\n\
         garrison_week = {{ odds = [{}, {}], out_of = {}, weights = [{}], weeks = {}, upgrade = {} }}\n\
         most_heroes = {}\n\
         hire_price = {{ {} = {} }}\n\
         guild_resources = [{}]\n\
         guild_slots = [{}]\n\
         spell_book_price = {{ {} = {} }}\n\
         vortex_factor = {}\n",
        quote(gold),
        p.grail_gold,
        p.reveal_radius,
        ctx.data.dwelling_2_chance,
        rows.join(",\n"),
        quote(&demoted),
        g.week_creature_chance[0],
        g.week_creature_chance[1],
        g.week_creature_bonus,
        w.odds[0],
        w.odds[1],
        w.out_of,
        weights.join(", "),
        w.weeks,
        w.upgrade,
        ctx.spec.rows.most_heroes,
        toml_key(gold),
        ctx.spec.tavern.hire_price,
        guild_rows(ctx)?,
        slots.join(", "),
        toml_key(gold),
        m.spell_book_price,
        m.vortex_factor,
    ))
}

/// The Thieves' Guild's resource rows (E09 T39b1): each row's resources by `RESTYPES.TXT`'s
/// index, written as their keys.
fn guild_rows(ctx: &Ctx<'_>) -> Result<String, String> {
    let rows = ctx.spec.guild.resources.iter().map(|row| {
        let keys = row.iter().map(|&index| {
            ctx.resources
                .get(index)
                .map(|key| quote(key))
                .ok_or_else(|| format!("gapfill: towns: the guild's resource {index} is unknown"))
        });
        keys.collect::<Result<Vec<_>, String>>()
            .map(|keys| format!("[{}]", keys.join(", ")))
    });
    Ok(rows.collect::<Result<Vec<_>, String>>()?.join(", "))
}

/// The trades' `[town_params]` (E09 T56, design §102), after the others: the merchants' stock,
/// the boat's price (in `RESTYPES.TXT`'s order) and type, the University's skills and price (in
/// the parameters' gold), the Transformer's two targets (`targets`, [`transformer`]'s).
fn trade_params(ctx: &Ctx<'_>, targets: &str) -> Result<String, String> {
    let t = &ctx.spec.trades;
    let stock: Vec<String> = t.merchants_stock.iter().map(|c| quote(c)).collect();
    let mut prices = t.boat_price.clone();
    let boat: Vec<String> = ctx
        .resources
        .iter()
        .filter_map(|r| {
            let name = prices.keys().find(|n| key_of(n) == *r)?.clone();
            Some(format!("{} = {}", toml_key(r), prices.remove(&name)?))
        })
        .collect();
    if let Some(name) = prices.keys().next() {
        return Err(format!(
            "gapfill: towns: the boat's resource `{name}` is unknown"
        ));
    }
    let skills = t
        .university_skills
        .iter()
        .map(|&i| {
            ctx.skills
                .get(i)
                .map(|k| quote(k))
                .ok_or_else(|| format!("gapfill: towns: the University's skill {i} is unknown"))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let gold = key_of(&ctx.spec.params.gold);
    Ok(format!(
        "merchants_stock = [{}]\n\
         boat_price = {{ {} }}\n\
         boat_type = {}\n\
         university_skills = [{}]\n\
         university_price = {{ {} = {} }}\n\
         {targets}",
        stock.join(", "),
        boat.join(", "),
        t.boat_type,
        skills.join(", "),
        toml_key(&gold),
        t.university_price,
    ))
}

/// The Mystic Pond's `[town_params]` (E09 T66, design §122), after the trades': its resources in
/// the gap-fill's (the table's) order, each a harvested resource, and its amount's bounds.
fn pond_params(ctx: &Ctx<'_>) -> Result<String, String> {
    let p = &ctx.spec.pond;
    let resources = p
        .resources
        .iter()
        .map(|name| {
            let key = key_of(name);
            if ctx.resources.contains(&key) {
                Ok(quote(&key))
            } else {
                Err(format!(
                    "gapfill: towns: the Mystic Pond's resource `{name}` is unknown"
                ))
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(format!(
        "pond_resources = [{}]\npond_amount = [{}, {}]\n",
        resources.join(", "),
        p.amount[0],
        p.amount[1]
    ))
}

/// A picture's width and height from its header (E09 T77a): the game's `.pcx` in an archive
/// starts with its pixels' size, its width and its height (three `u32`), the pixels a byte each
/// with a palette or three without; each side 1 to 65 535, the size one of the two.
///
/// # Errors
/// A header too short or out of those bounds.
pub fn picture_size(bytes: &[u8]) -> Result<[u16; 2], String> {
    let header: Vec<u32> = bytes
        .chunks_exact(4)
        .take(3)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let &[size, width, height] = header.as_slice() else {
        return Err("a picture's header is short".into());
    };
    let pixels = u64::from(width) * u64::from(height);
    match (u16::try_from(width), u16::try_from(height)) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 && [pixels, 3 * pixels].contains(&u64::from(size)) => {
            Ok([w, h])
        }
        _ => Err(format!(
            "a picture's header gives {width} x {height} with {size} bytes"
        )),
    }
}

/// A puzzle piece's picture (E09 T77a; its pixels since E31 T5h): its width and height and its
/// pixels row by row from its top-left, each a palette index (0 not drawn).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzlePicture {
    /// Its width and height.
    pub size: [u16; 2],
    /// Its pixels, `width` a row.
    pub pixels: Vec<u8>,
}

/// A puzzle piece's picture from its bytes in an archive (E31 T5h): the header
/// ([`picture_size`]) of a picture with a palette (its pixels' size its width times its height)
/// and its pixels after it, a byte each.
///
/// # Errors
/// A header [`picture_size`] refuses, a picture without a palette or with too few pixels.
pub fn puzzle_picture(bytes: &[u8]) -> Result<PuzzlePicture, String> {
    let size = picture_size(bytes)?;
    let count = usize::from(size[0]) * usize::from(size[1]);
    let declared = bytes
        .get(..4)
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes);
    match bytes.get(12..12 + count) {
        Some(pixels) if declared == u32::try_from(count).ok() => Ok(PuzzlePicture {
            size,
            pixels: pixels.to_vec(),
        }),
        _ => Err(format!(
            "a puzzle piece's picture of {} x {} has no palette or too few pixels",
            size[0], size[1]
        )),
    }
}

/// A piece's covered tiles (E31 T5h; the original's `puzzle_mask_piece` 0x52C8B0, called by
/// `puzzle_map_compute` 0x52C9B0 with the piece's place less the view's origin): over the
/// view's whole tiles (19 × 17), each tile whose centre (`tile` × column + `tile` / 2, likewise
/// the row: the original's (−16 − place) & 31 from the place, clipped to 608 × 544) lies inside
/// the picture at `place` and on a pixel that is not 0. A mask a row from the view's top, bit c
/// for column c, the rows past the last covered one left out; written as TOML's array, each mask
/// in hexadecimal, 0 as itself.
pub(crate) fn covers(spec: &TownPuzzle, place: [u16; 2], picture: &PuzzlePicture) -> String {
    let tile = u32::from(spec.tile.max(1));
    let [columns, rows] = spec.view.map(|side| u32::from(side).div_ceil(tile));
    let [width, height] = picture.size.map(u32::from);
    let [x, y] = place.map(u32::from);
    let drawn = |column: u32, row: u32| {
        let px = (column * tile + tile / 2).checked_sub(x);
        let py = (row * tile + tile / 2).checked_sub(y);
        px.zip(py)
            .filter(|&(px, py)| px < width && py < height)
            .and_then(|(px, py)| picture.pixels.get(usize::try_from(py * width + px).ok()?))
            .is_some_and(|&pixel| pixel != 0)
    };
    let masks: Vec<u64> = (0..rows)
        .map(|row| {
            (0..columns.min(64))
                .filter(|&column| drawn(column, row))
                .fold(0, |mask, column| mask | 1 << column)
        })
        .collect();
    written(masks)
}

/// A piece's touched tiles (E24 L8): over the view's tiles as they are drawn, the Grail's before its
/// shift in the view's middle (`h3_towns::PuzzleParams::touched`: the original's columns from 8
/// pixels left of the rectangle), each tile whose shown part holds a drawn pixel (not 0) of the
/// picture at `place`; written as [`covers`].
fn touches(spec: &TownPuzzle, place: [u16; 2], picture: &PuzzlePicture) -> String {
    let tile = usize::from(spec.tile.max(1));
    let [columns, rows] = spec.view.map(|side| usize::from(side).div_ceil(tile));
    let mut masks = vec![0_u64; rows];
    let width = usize::from(picture.size[0]).max(1);
    // The tile a pixel of the view lies on along an axis.
    let on = |axis: usize, at: usize| {
        let middle = usize::from(spec.grail[axis]) * tile + tile / 2;
        (at + middle).saturating_sub(usize::from(spec.view[axis] / 2)) / tile
    };
    let drawn = (picture.pixels.iter().enumerate()).filter(|&(_, &pixel)| pixel != 0);
    for (i, _) in drawn {
        let x = usize::from(place[0]) + i % width;
        let y = usize::from(place[1]) + i / width;
        let shown = x < usize::from(spec.view[0]) && y < usize::from(spec.view[1]);
        let (column, row) = (on(0, x), on(1, y));
        if shown && column < columns.min(64) && row < rows {
            masks[row] |= 1 << column;
        }
    }
    written(masks)
}

/// A piece's masks as TOML's array ([`covers`]), the rows past the last with a tile left out.
fn written(mut masks: Vec<u64>) -> String {
    while masks.last() == Some(&0) {
        masks.pop();
    }
    let masks: Vec<String> = masks
        .iter()
        .map(|&m| {
            if m == 0 {
                "0".into()
            } else {
                format!("0x{m:X}")
            }
        })
        .collect();
    format!("[{}]", masks.join(", "))
}

/// The puzzle's `[town_params]` line (E09 T77a, design §142): the executable's pieces, the
/// gap-fill's tile, view and Grail.
fn puzzle_params(ctx: &Ctx<'_>) -> String {
    let p = &ctx.spec.puzzle;
    format!(
        "puzzle = {{ pieces = {PUZZLE_PIECES}, tile = {}, view = [{}, {}], grail = [{}, {}] }}\n",
        p.tile, p.view[0], p.view[1], p.grail[0], p.grail[1]
    )
}

/// A record's names (E09 T88, design §162; survey `E09-last-rules.md` §1.1): `TownName.txt`'s
/// rows f × 16 to f × 16 + 15, each one's first column trimmed, in the file's order
/// (`town_names_load` 0x5B9600 fills `town_names` 0x6A6048 alike); none empty, none twice in the
/// record (one text in two records is the original's, T-43: Rampart's and Stronghold's
/// "Strongglen").
fn names(ctx: &Ctx<'_>, f: usize) -> Result<String, String> {
    let names = (0..TOWN_NAMES)
        .map(|i| cell(&ctx.tables.names, f * TOWN_NAMES + i, "TownName.txt"))
        .collect::<Result<Vec<_>, String>>()?;
    let distinct: BTreeSet<&str> = names.iter().copied().collect();
    if distinct.len() != names.len() {
        return Err("TownName.txt: a name twice in its rows".into());
    }
    let quoted: Vec<String> = names.iter().map(|n| quote(n)).collect();
    let rows: Vec<String> = quoted.chunks(4).map(|row| row.join(", ")).collect();
    Ok(format!("names = [\n  {},\n]\n", rows.join(",\n  ")))
}

/// A record's puzzle (E09 T77a, design §142): `[town.puzzle]` with the executable's order and
/// each piece's rectangle, its position less the gap-fill's view origin and its picture's size;
/// since E31 T5h each piece's covered tiles from its picture ([`covers`]), since E24 L8 its touched
/// ones ([`touches`]).
fn puzzle(ctx: &Ctx<'_>, t: &FactionTowns) -> Result<String, String> {
    let z = &t.puzzle;
    let origin = ctx.spec.puzzle.origin;
    let pieces = z
        .positions
        .iter()
        .enumerate()
        .map(|(p, &[x, y])| {
            let name = format!("puz{}{p:02}.pcx", z.code.to_ascii_lowercase());
            let picture = ctx
                .pictures
                .get(&name)
                .ok_or_else(|| format!("no picture {name}"))?;
            let [width, height] = picture.size;
            match (x.checked_sub(origin[0]), y.checked_sub(origin[1])) {
                (Some(x), Some(y)) => Ok((
                    format!("[{x}, {y}, {width}, {height}]"),
                    [
                        covers(&ctx.spec.puzzle, [x, y], picture),
                        touches(&ctx.spec.puzzle, [x, y], picture),
                    ],
                )),
                _ => Err(format!("piece {p} lies above or left of the view")),
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    let order: Vec<String> = z.order.iter().map(u8::to_string).collect();
    let (rectangles, masks): (Vec<String>, Vec<[String; 2]>) = pieces.into_iter().unzip();
    let (covered, touched): (Vec<String>, Vec<String>) =
        masks.into_iter().map(|[c, t]| (c, t)).unzip();
    let rows: Vec<String> = rectangles.chunks(4).map(|row| row.join(", ")).collect();
    Ok(format!(
        "\n  [town.puzzle]\n  order = [{}]\n  pieces = [\n    {},\n  ]\n  covers = [\n    {},\n  ]\n  touches = [\n    {},\n  ]\n",
        order.join(", "),
        rows.join(",\n    "),
        covered.join(",\n    "),
        touched.join(",\n    ")
    ))
}

/// The Skeleton Transformer (E09 T56; survey `E09-trades.md` §7.5): the `[town_params]` lines of
/// its two targets and each pack's `[town_transformer]` with its dragons. Over the harvested
/// creatures of the table (the unused rows left out), the targets are exactly two: the one target
/// that is its own (the Skeleton's) is `transformer_into`, the other `transformer_dragons_into`,
/// and the creatures that become it the dragons, each in its own pack's file.
fn transformer(ctx: &Ctx<'_>) -> Result<(String, BTreeMap<&'static str, String>), String> {
    let table = &ctx.data.transformer_targets;
    let target = |id: u16| table.get(usize::from(id)).copied();
    let pairs: Vec<(u16, u16)> = ctx
        .creatures
        .keys()
        .filter_map(|&id| Some((id, target(id)?)))
        .collect();
    let targets: BTreeSet<u16> = pairs.iter().map(|&(_, t)| t).collect();
    let fixed: Vec<u16> = targets
        .iter()
        .copied()
        .filter(|&t| target(t) == Some(t))
        .collect();
    let (&[into], 2) = (fixed.as_slice(), targets.len()) else {
        return Err(format!(
            "towns: the Transformer's targets {targets:?} are not one fixed point and one other"
        ));
    };
    let dragons_into = targets.iter().copied().find(|&t| t != into).unwrap_or(into);
    let key = |id: u16| {
        ctx.creatures
            .get(&id)
            .ok_or_else(|| format!("towns: the Transformer's target {id} is not harvested"))
    };
    let lines = format!(
        "transformer_into = {}\ntransformer_dragons_into = {}\n",
        quote(&key(into)?.0),
        quote(&key(dragons_into)?.0)
    );
    let mut by_pack: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for &(id, t) in &pairs {
        if t == dragons_into {
            let (k, pack) = key(id)?;
            by_pack.entry(pack).or_default().push(quote(k));
        }
    }
    let files = by_pack
        .into_iter()
        .map(|(pack, keys)| {
            let text = format!("\n[town_transformer]\ndragons = [{}]\n", keys.join(", "));
            (pack, text)
        })
        .collect();
    Ok((lines, files))
}

/// The siege fields of a faction under RoE and AB rules and under SoD rules.
fn sieges(ctx: &Ctx<'_>, f: usize) -> (TownSiege, TownSiege) {
    let moat = &ctx.spec.moat;
    moat.faction
        .iter()
        .find(|s| s.faction == ctx.factions[f])
        .map_or((moat.roe_ab, moat.sod), |s| (s.roe_ab, s.sod))
}

/// A record's tavern weights (E09 T36, design §60): the classes of the record's pack's closure
/// that weigh in its faction's column, as `[town.tavern]`.
fn tavern(ctx: &Ctx<'_>, f: usize, pack: &str) -> Result<String, String> {
    let mut out = String::from("\n  [town.tavern]\n");
    for (key, own, weights) in &ctx.taverns {
        let w = weights[f];
        if w > 0 && (*own == pack || *own == "base") {
            let _ = writeln!(out, "  {} = {w}", toml_key(&reference(own, key, pack)?));
        }
    }
    Ok(out)
}

/// A record's guild weights (E09 T46, design §83): the hero spells that weigh in its faction's
/// column, as `[town.guild]` (every one the `base` pack's, which every record's closure holds).
fn guild(ctx: &Ctx<'_>, f: usize, pack: &str) -> Result<String, String> {
    let mut out = String::from("\n  [town.guild]\n");
    for (key, own, weights) in &ctx.guilds {
        let w = weights[f];
        if w > 0 {
            let _ = writeln!(out, "  {} = {w}", toml_key(&reference(own, key, pack)?));
        }
    }
    Ok(out)
}

/// The AB pack's override of a base faction's record (E09 T36): its classes' weights in that
/// faction's taverns, which the base pack cannot name.
fn tavern_override(ctx: &Ctx<'_>, f: usize, pack: &str) -> Result<String, String> {
    let weights: Vec<String> = ctx
        .taverns
        .iter()
        .filter(|(_, own, w)| *own == "ab" && w[f] > 0)
        .map(|(key, _, w)| format!("{} = {}", toml_key(key), w[f]))
        .collect();
    if pack != "base" || weights.is_empty() {
        return Ok(String::new());
    }
    let faction = reference(pack, &key_of(&ctx.factions[f]), "ab")?;
    Ok(format!(
        "\n[[town_override]]\nfaction = {}\ntavern = {{ {} }}\n",
        quote(&faction),
        weights.join(", ")
    ))
}

/// The SoD pack's override of a faction's record, when SoD plays its siege otherwise.
fn moat_override(ctx: &Ctx<'_>, f: usize, pack: &str) -> Result<String, String> {
    let (old, new) = sieges(ctx, f);
    let mut out = String::new();
    if old == new {
        return Ok(out);
    }
    let faction = reference(pack, &key_of(&ctx.factions[f]), "sod")?;
    let _ = write!(out, "\n[[town_override]]\nfaction = {}\n", quote(&faction));
    if old.moat != new.moat {
        let _ = writeln!(out, "moat = {}", quote(new.moat.word()));
    }
    if old.siege_obstacles != new.siege_obstacles {
        let _ = writeln!(out, "siege_obstacles = {}", new.siege_obstacles);
    }
    Ok(out)
}

/// A building being written.
#[derive(Default)]
struct Building {
    key: String,
    name: String,
    slot: Option<usize>,
    supersedes: Vec<u8>,
    forbidden_with: Option<u8>,
    auto_with: Vec<u8>,
    requires: Vec<u8>,
    cost: Vec<(String, u32)>,
}

/// The row of `Building.txt` that holds building `id`'s cost in faction `f`'s town, as
/// `building_costs_load` 0x5C14C0 fills its three tables and `building_cost` 0x5C1080 picks from
/// them (survey `E09-construction.md` §5): the neutral rows below 17, the faction's rows 17 to 25,
/// its dwellings' rows 30 to 43; none for 26 to 29 (past the faction's nine rows; no path asks
/// their cost).
pub(crate) fn cost_row(f: usize, id: u8) -> Option<usize> {
    let n = usize::from(id);
    match id {
        0..FIRST_SPECIAL => Some(NEUTRAL_COSTS + n),
        FIRST_SPECIAL..26 => {
            Some(SPECIAL_COSTS + SPECIAL_COSTS_STRIDE * f + n - usize::from(FIRST_SPECIAL))
        }
        DWELLING..44 => {
            Some(DWELLING_COSTS + DWELLING_COSTS_STRIDE * f + n - usize::from(DWELLING))
        }
        _ => None,
    }
}

/// Building `id`'s cost in faction `f`'s town: each of `resources` (`RESTYPES.TXT`'s order, the
/// file's columns) its row gives, the zero columns dropped; empty without a row.
pub(crate) fn cost(
    table: &TextTable,
    resources: &[String],
    f: usize,
    id: u8,
) -> Result<Vec<(String, u32)>, String> {
    let Some(row) = cost_row(f, id) else {
        return Ok(Vec::new());
    };
    let mut cost = Vec::new();
    for (r, resource) in resources.iter().enumerate() {
        let text = table
            .records
            .get(row)
            .and_then(|record| record.get(r))
            .map_or("", |c| c.trim());
        let n: u32 = text.parse().map_err(|_| {
            format!(
                "Building.txt row {}, column {}: `{text}` is not a number",
                row + 1,
                r + 1
            )
        })?;
        if n > 0 {
            cost.push((resource.clone(), n));
        }
    }
    Ok(cost)
}

/// A faction's `[[town]]` record.
#[allow(
    clippy::too_many_lines,
    reason = "one record, its parts in the format's order"
)]
fn record(ctx: &Ctx<'_>, f: usize, t: &FactionTowns, pack: &str) -> Result<String, String> {
    let faction = &ctx.factions[f];
    let err = |what: String| format!("towns: {faction}: {what}");
    // The buildings: the faction's list and the Village Hall.
    let mut buildings: BTreeMap<u8, Building> = BTreeMap::new();
    for id in std::iter::once(VILLAGE_HALL).chain(t.buildings.iter().map(|e| e.building)) {
        if buildings.contains_key(&id) || LEFT_OUT.contains(&id) {
            return Err(err(format!("its list holds building {id}")));
        }
        buildings.insert(id, Building::default());
    }
    let hordes = &ctx.data.horde_buildings;
    let upgraded_hordes = [hordes[1], hordes[3]];
    let mut keys = BTreeSet::new();
    for (&id, b) in &mut buildings {
        b.name = building_name(ctx.tables, f, id)?.to_owned();
        b.key = key_of(&b.name);
        if upgraded_hordes.contains(&id) {
            b.key = format!("upg_{}", b.key);
        }
        if !keys.insert(b.key.clone()) {
            return Err(err(format!("the key `{}` twice", b.key)));
        }
    }
    // The requirements (direct, in the list's order) and the costs (E09 T16b); a building with a
    // cost row has a cost.
    for e in &t.buildings {
        if let Some(&r) = e.listed.iter().find(|r| !buildings.contains_key(r)) {
            return Err(err(format!(
                "building {} requires building {r}, not its",
                e.building
            )));
        }
        if let Some(b) = buildings.get_mut(&e.building) {
            b.requires.clone_from(&e.listed);
        }
    }
    for (&id, b) in &mut buildings {
        b.cost = cost(&ctx.tables.costs, &ctx.resources, f, id)?;
        if b.cost.is_empty() && cost_row(f, id).is_some() {
            return Err(err(format!("building {id}'s cost row is blank")));
        }
    }
    // The map's slots; a slot naming a building the faction lacks (a Castle's fifth guild
    // level) gives none.
    for (slot, id) in t.map_building_ids.iter().enumerate() {
        let Some(b) = id.and_then(|id| buildings.get_mut(&id)) else {
            continue;
        };
        if b.slot.replace(slot).is_some() {
            return Err(err(format!("building {} in two slots", b.key)));
        }
    }
    // The supersede lists: the common one's entries of its buildings, then its own.
    for (entry, own) in ctx
        .data
        .common_supersedes
        .iter()
        .map(|e| (e, false))
        .chain(t.supersedes.iter().map(|e| (e, true)))
    {
        if !buildings.contains_key(&entry.building) {
            if own {
                return Err(err(format!(
                    "its supersede list names building {}, not its",
                    entry.building
                )));
            }
            continue;
        }
        for &s in &entry.listed {
            if !buildings.contains_key(&s) {
                return Err(err(format!(
                    "building {} supersedes building {s}, not its",
                    entry.building
                )));
            }
            let list = &mut buildings
                .get_mut(&entry.building)
                .ok_or_else(|| err(String::from("supersede list")))?
                .supersedes;
            if !list.contains(&s) {
                list.push(s);
            }
        }
    }
    // The hordes: a horde supersedes its level's dwelling; its upgrade is forbidden with it and
    // built with it and the level's upgraded dwelling (decision 29). Each grows at its level's
    // index, the upgrade's at the upgrade's (E09 T25a; survey `E09-growth.md` §1 step 5), its
    // record's growth its creature's horde growth.
    if t.creatures.len() != TOWN_CREATURES || t.hordes.len() != HORDE_RECORDS {
        return Err(err(String::from("the creatures or hordes do not fit")));
    }
    // A horde's role is its line (the level, from 1) and step (1 for the upgrade's; E09 T91b).
    let mut horde_roles: BTreeMap<u8, (u8, u8)> = BTreeMap::new();
    for pair in [0, 2] {
        let (horde, upgrade) = (hordes[pair], hordes[pair + 1]);
        if !buildings.contains_key(&horde) {
            if buildings.contains_key(&upgrade) {
                return Err(err(format!("building {upgrade} without its horde {horde}")));
            }
            continue;
        }
        let creature = t.hordes[pair]
            .creature
            .ok_or_else(|| err(format!("horde {horde} without a creature")))?;
        let level = t.creatures[..usize::from(LEVELS)]
            .iter()
            .position(|&c| c == creature)
            .and_then(|l| u8::try_from(l).ok())
            .ok_or_else(|| err(format!("horde {horde}'s creature is no level's")))?;
        let dwelling = DWELLING + level;
        if !buildings[&horde].supersedes.contains(&dwelling) {
            return Err(err(format!(
                "horde {horde} does not supersede its level's dwelling {dwelling}"
            )));
        }
        if ctx.horde_growth.get(&creature) != Some(&t.hordes[pair].growth) {
            return Err(err(format!(
                "horde {horde}'s growth is not its creature's horde growth"
            )));
        }
        horde_roles.insert(horde, (level + 1, 0));
        if let Some(b) = buildings.get_mut(&upgrade) {
            b.forbidden_with = Some(horde);
            b.auto_with = vec![horde, UPGRADED_DWELLING + level];
            horde_roles.insert(upgrade, (level + 1, 1));
        }
    }
    // The creatures by level, the silo, the siege's fields.
    let mut levels = Vec::new();
    for l in 0..usize::from(LEVELS) {
        let mut level = Vec::new();
        for c in [t.creatures[l], t.creatures[l + usize::from(LEVELS)]] {
            let (key, own) = ctx
                .creatures
                .get(&c)
                .ok_or_else(|| err(format!("creature {c} is not harvested")))?;
            level.push(quote(&reference(own, key, pack)?));
        }
        levels.push(format!("[{}]", level.join(", ")));
    }
    let silo = t
        .silo
        .iter()
        .zip(&ctx.resources)
        .filter(|(n, _)| **n > 0)
        .map(|(n, r)| Ok(format!("{} = {n}", toml_key(&reference("base", r, pack)?))))
        .collect::<Result<Vec<_>, String>>()?;
    // The war machines (E09 T56): the Blacksmith's of the faction's table entry, a building of
    // `machine_of` another faction's.
    let machine_of = |of: usize| {
        let creature = ctx
            .data
            .blacksmith_machines
            .get(of)
            .ok_or_else(|| err(format!("no Blacksmith machine of town {of}")))?;
        let artifact = ctx
            .machines
            .get(creature)
            .ok_or_else(|| err(format!("creature {creature} is no war machine artifact's")))?;
        Ok::<_, String>(quote(&reference("base", artifact, pack)?))
    };
    let mut machines: BTreeMap<u8, String> = BTreeMap::new();
    let blacksmith = ctx.spec.trades.blacksmith;
    if buildings.contains_key(&blacksmith) {
        machines.insert(blacksmith, machine_of(f)?);
    }
    for m in ctx
        .spec
        .trades
        .machine_of
        .iter()
        .filter(|m| m.faction == *faction)
    {
        let of = ctx
            .factions
            .iter()
            .position(|name| *name == m.machine_of)
            .ok_or_else(|| format!("gapfill: towns: unknown town `{}`", m.machine_of))?;
        if !buildings.contains_key(&m.building) {
            return Err(err(format!(
                "the gap-fill gives a war machine to building {}, not its",
                m.building
            )));
        }
        if machines.insert(m.building, machine_of(of)?).is_some() {
            return Err(err(format!(
                "building {} sells two war machines",
                m.building
            )));
        }
    }
    let (siege, _) = sieges(ctx, f);
    let mut out = String::new();
    let _ = write!(
        out,
        "\n[[town]]\nfaction = {}\nmoat = {}\n",
        quote(&key_of(faction)),
        quote(siege.moat.word())
    );
    if siege.siege_obstacles {
        out.push_str("siege_obstacles = true\n");
    }
    if !silo.is_empty() {
        let _ = writeln!(out, "silo = {{ {} }}", silo.join(", "));
    }
    let _ = writeln!(out, "creatures = [\n  {},\n]", levels.join(",\n  "));
    if pack == "ab" {
        out.push_str("roe = false\n");
    }
    out.push_str(&names(ctx, f).map_err(err)?);
    out.push_str(&tavern(ctx, f, pack)?);
    out.push_str(&guild(ctx, f, pack)?);
    out.push_str(&puzzle(ctx, t).map_err(err)?);
    // The buildings, by id.
    let key = |id: &u8| quote(&buildings[id].key);
    let mut given: BTreeSet<u8> = BTreeSet::new();
    for (&id, b) in &buildings {
        let _ = write!(
            out,
            "\n  [[town.building]]\n  key = {}\n  name = {}\n",
            quote(&b.key),
            quote(&b.name)
        );
        if let Some(slot) = b.slot {
            let _ = writeln!(out, "  slot = {slot}");
        }
        // The original's id (AI-Q46, E09 T66): the executable's, every harvested building's.
        let _ = writeln!(out, "  original_id = {id}");
        if !b.supersedes.is_empty() {
            let list: Vec<String> = b.supersedes.iter().map(key).collect();
            let _ = writeln!(out, "  supersedes = [{}]", list.join(", "));
        }
        if let Some(h) = &b.forbidden_with {
            let _ = writeln!(out, "  forbidden_with = {}", key(h));
        }
        if !b.auto_with.is_empty() {
            let list: Vec<String> = b.auto_with.iter().map(key).collect();
            let _ = writeln!(out, "  auto_with = [{}]", list.join(", "));
        }
        if !b.requires.is_empty() {
            let list: Vec<String> = b.requires.iter().map(key).collect();
            let _ = writeln!(out, "  requires = [{}]", list.join(", "));
        }
        if !b.cost.is_empty() {
            let cost = b
                .cost
                .iter()
                .map(|(r, n)| Ok(format!("{} = {n}", toml_key(&reference("base", r, pack)?))))
                .collect::<Result<Vec<_>, String>>()?;
            let _ = writeln!(out, "  cost = {{ {} }}", cost.join(", "));
        }
        if let Some(machine) = machines.get(&id) {
            let _ = writeln!(out, "  war_machine = {machine}");
        }
        let mut roles = ctx.roles.get(&(f, id)).cloned().unwrap_or_default();
        if !roles.is_empty() {
            given.insert(id);
        }
        if id == SHIPYARD {
            roles.insert("shipyard".into(), toml::Value::Boolean(true));
        }
        if let Some(&(line, step)) = horde_roles.get(&id) {
            roles.insert(
                "horde".into(),
                toml::Value::Array(vec![
                    toml::Value::Integer(i64::from(line)),
                    toml::Value::Integer(i64::from(step)),
                ]),
            );
        }
        if (DWELLING..DWELLING + 2 * LEVELS).contains(&id) {
            let upgraded = id >= UPGRADED_DWELLING;
            let level =
                id - if upgraded {
                    UPGRADED_DWELLING
                } else {
                    DWELLING
                } + 1;
            // The dwelling's line (its level) and step (1 the upgraded one's; E09 T91b).
            roles.insert(
                "dwelling".into(),
                toml::Value::Array(vec![
                    toml::Value::Integer(i64::from(level)),
                    toml::Value::Integer(i64::from(upgraded)),
                ]),
            );
        }
        for role in ROLES {
            if let Some(value) = roles.get(role) {
                let _ = writeln!(out, "  {role} = {}", inline(value));
            }
        }
    }
    if let Some(&(_, id)) = ctx
        .roles
        .keys()
        .find(|&&(rf, id)| rf == f && !given.contains(&id))
    {
        return Err(err(format!(
            "the gap-fill gives roles to building {id}, not its"
        )));
    }
    Ok(out)
}

/// A key as TOML writes it: bare when it can be, else quoted (`"base:wood"`).
fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { key.to_owned() } else { quote(key) }
}

/// A role's value as one line of TOML (an inline table for `defender`).
pub(crate) fn inline(value: &toml::Value) -> String {
    match value {
        toml::Value::Table(t) => {
            let fields: Vec<String> = t
                .iter()
                .map(|(k, v)| format!("{k} = {}", inline(v)))
                .collect();
            format!("{{ {} }}", fields.join(", "))
        }
        toml::Value::Array(a) => {
            let items: Vec<String> = a.iter().map(inline).collect();
            format!("[{}]", items.join(", "))
        }
        toml::Value::String(s) => quote(s),
        other => other.to_string(),
    }
}

/// Compiles the town files on the core files in every allowed combination and both profiles.
fn check(
    packs: &[(&'static str, (String, String))],
    towns: &[(&'static str, String)],
) -> Result<(), String> {
    let text = |id: &str| -> Result<(&str, &str), String> {
        let core = packs
            .iter()
            .find(|(p, _)| *p == id)
            .map(|(_, (core, _))| core.as_str())
            .ok_or_else(|| format!("towns: no core pack `{id}`"))?;
        let town = towns
            .iter()
            .find(|(p, _)| *p == id)
            .map_or("", |(_, t)| t.as_str());
        Ok((core, town))
    };
    for set in [&["base"][..], &["base", "ab"], &["base", "ab", "sod"]] {
        let texts = set
            .iter()
            .map(|id| text(id))
            .collect::<Result<Vec<_>, _>>()?;
        for profile in ["base:faithful", "base:strict-fixed"] {
            h3_pack_towns::compile(&texts, profile).map_err(|e| {
                format!(
                    "generated town files do not compile ({}, {profile}): {e}",
                    set.join("+")
                )
            })?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
