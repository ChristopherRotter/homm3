//! HotA's towns (E34 M2 T2c2; survey `E34-hota.md` §1.1): the records of Cove, Factory and Bulwark,
//! their classes in the game's Taverns, Conflux's Vault of Ashes and the new dragons of the Skeleton
//! Transformer (`towns.toml`), and the towns' sieges (`battle.toml`).
//!
//! `HotA.dat` holds a new town's tables in the game's layouts, its buildings under the game's ids
//! (`cas…10` to `-12` are towns 9 to 11): the requirements and what each building supersedes as
//! masks of every building behind it, which are written here as the direct ones; the costs, the
//! hordes, the guild's weights and the puzzle. The neutral buildings (ids 0 to 16) are the game's own
//! records, taken from the committed `base` pack. What code decides (the map's slots, the machine
//! sold, the silo, the buildings' own effects) comes from the gap-fill file.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::gapfill::{GapFill, Town, Used, Vault};
use super::lod::HashedLod;
use super::numbers::Numbers;
use super::pack::ID;
use super::sources::{Dat, Lng, fit, number};
use crate::gapfill::TownPuzzle;
use crate::towns::{ROLES, covers, inline, puzzle_picture};
use crate::{RESOURCE_COUNT, key_of, quote};

/// The buildings of the game's tables.
const BUILDINGS: usize = 44;
/// The buildings every town has alike, by id: Mage Guild to Blacksmith.
const NEUTRAL: std::ops::Range<u8> = 0..17;
/// The guild's fifth level, which some towns lack.
const FIFTH_GUILD: u8 = 4;
/// The Shipyard's id, which a town without one gives another building.
const SHIPYARD: u8 = 6;
/// The Village Hall, which no list of drawn buildings needs to name.
const VILLAGE_HALL: u8 = 10;
/// The Resource Silo and the Blacksmith.
const SILO: u8 = 15;
/// See [`SILO`].
const BLACKSMITH: u8 = 16;
/// The first of a town's own nine buildings.
const FIRST_SPECIAL: u8 = 17;
/// The hordes with their upgrades.
const HORDES: [[u8; 2]; 2] = [[18, 19], [24, 25]];
/// The Grail's building.
const GRAIL: u8 = 26;
/// The dwellings and the upgraded ones: seven each.
const DWELLING: u8 = 30;
/// See [`DWELLING`].
const UPGRADED: u8 = 37;
/// The numbers of the drawn list that are no buildings of the town: the Shipyard with its boat, the
/// pictures of the town's look and the list's end.
const NO_BUILDINGS: [u8; 5] = [20, 27, 28, 29, 255];
/// The names of a town's own buildings in the order of `casspcost`'s string 7.
const SPECIAL_NAMES: [u8; 11] = [17, 18, 19, SHIPYARD, 21, 22, 23, 24, 25, GRAIL, SILO];
/// The column of `HCTRAITS.TXT` with the first town's Tavern weight: after the name, the
/// aggression, the primary skills and their gains, and a weight for each of 30 skills.
const TAVERNS: usize = 44;
/// The spells a guild may hold.
const GUILD_SPELLS: usize = 70;
/// The puzzle's pieces.
const PIECES: usize = 48;
/// The parts of a siege's picture, 36 bytes each; the last number is the part's hit points.
const SIEGE_PARTS: usize = 18;
/// The parts of the walls that a shot can hit.
const WALL_PARTS: usize = 8;

/// What the towns are written from.
#[derive(Debug)]
pub struct Sources<'a> {
    /// `HotA.dat`.
    pub dat: &'a Dat<'a>,
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// `HotA.lod`, for the puzzle's pictures.
    pub lod: &'a HashedLod<'a>,
    /// HotA's gap-fill file.
    pub gap: &'a GapFill,
    /// The game's puzzle.
    pub puzzle: &'a TownPuzzle,
    /// Every pack's content by number, HotA's included.
    pub numbers: &'a Numbers,
    /// The `base` pack's `towns.toml`, for the neutral buildings.
    pub base: &'a str,
    /// HotA's hero classes, by number.
    pub classes: &'a BTreeMap<usize, String>,
}

/// The texts the towns give.
#[derive(Debug)]
pub struct Texts {
    /// `towns.toml` without its header.
    pub towns: String,
    /// The sieges and the changed creatures, for `core.toml` and `battle.toml`.
    pub content: String,
    /// The first creature of each new town's lines with its level from 1, by faction.
    pub lines: Vec<(String, Vec<(usize, usize)>)>,
}

/// A building being written.
#[derive(Debug, Default)]
struct Building {
    key: String,
    name: String,
    supersedes: Vec<u8>,
    requires: Vec<u8>,
    cost: BTreeMap<String, u32>,
    roles: toml::Table,
}

/// A creature of HotA's data: its town, level, horde growth, and upgrade.
#[derive(Debug, Clone, Copy)]
struct Creature {
    town: i32,
    level: i32,
    horde_growth: i32,
    upgrade: i32,
}

/// The town part of the pack ([`Texts`]); the gap-fill names it takes go into `used`.
///
/// # Errors
/// A record not as expected, a building the tables disagree on, or a gap-fill fact without its town
/// or building.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<Texts, String> {
    let gap = (s.gap.towns.as_ref()).ok_or("hota gapfill: no [towns]")?;
    let neutral = neutral(s.base)?;
    castle_row(s.base, &gap.castle_slots.row)?;
    let creatures = creatures(s)?;
    let names: BTreeSet<&str> = s.gap.faction.iter().map(|f| f.name.as_str()).collect();
    if let Some(t) = gap.town.iter().find(|t| !names.contains(t.name.as_str())) {
        return Err(format!("hota gapfill: no faction `{}`", t.name));
    }
    let mut towns = String::new();
    let mut content = String::new();
    transformer(s, &gap.transformer.dragons, &mut towns)?;
    let factions = s.numbers.list("faction");
    let old = factions.len() - s.gap.faction.len();
    let taverns = taverns(s, factions.len())?;
    for (number, weights) in taverns.iter().enumerate().take(old) {
        let faction = s.numbers.reference("faction", index(number)?, ID)?;
        let own = |(class, weight): &(usize, u8)| {
            let name = s.classes.get(class)?;
            Some(format!("{} = {weight}", key_of(name)))
        };
        let _ = writeln!(
            towns,
            "\n[[town_override]]\nfaction = {}\ntavern = {{ {} }}",
            quote(&faction),
            (weights.iter().filter_map(own).collect::<Vec<_>>()).join(", ")
        );
        if faction == gap.vault.faction {
            vault(s, &gap.vault, &mut towns)?;
        }
    }
    vault_creatures(&gap.vault, &mut content);
    let mut first_creatures = Vec::new();
    for (number, faction) in (old..).zip(&s.gap.faction) {
        let town = (gap.town.iter().find(|t| t.name == faction.name))
            .ok_or_else(|| format!("hota gapfill: no town `{}`", faction.name))?;
        let writer = Writer {
            s,
            town,
            // HotA.dat numbers its towns from 1.
            entry: number + 1,
            number: index(number)?,
        };
        let row = &gap.castle_slots.row;
        let text = writer.record(row, &neutral, &creatures, &taverns[number], used);
        towns.push_str(&text.map_err(|e| format!("town `{}`: {e}", town.name))?);
        writer.first_creature(&creatures, &mut content)?;
        content.push_str(&writer.siege()?);
        let mut lines = Vec::new();
        for line in writer.lines(&creatures)? {
            // The level is HotA's own creature's: the game's first of a line is not in its data.
            let level = (line.iter().rev().find_map(|c| creatures.get(c))).map(|c| c.level + 1);
            let level = level.and_then(|l| usize::try_from(l).ok());
            lines.extend(level.zip(line.first().copied()));
        }
        first_creatures.push((town.name.clone(), lines));
    }
    Ok(Texts {
        towns,
        content,
        lines: first_creatures,
    })
}

/// An index as the tables' number.
fn index(number: usize) -> Result<i32, String> {
    i32::try_from(number).map_err(|_| format!("number {number} is out of range"))
}

/// The neutral buildings' records of the `base` pack, each from the first town that has it: the
/// name, the cost and what it does.
fn neutral(base: &str) -> Result<BTreeMap<u8, Building>, String> {
    let mut out = BTreeMap::new();
    for b in base_buildings(base)?.into_iter().flat_map(|(_, list)| list) {
        let Some(id) = original_id(&b).filter(|id| NEUTRAL.contains(id)) else {
            continue;
        };
        let text = |field: &str| {
            let text = b.get(field).and_then(toml::Value::as_str);
            text.map(str::to_owned)
                .ok_or_else(|| format!("base/towns.toml: building {id} has no {field}"))
        };
        let mut cost = BTreeMap::new();
        for (resource, n) in (b.get("cost").and_then(toml::Value::as_table))
            .into_iter()
            .flatten()
        {
            let n = n.as_integer().and_then(|n| u32::try_from(n).ok());
            let n = n.ok_or_else(|| format!("base/towns.toml: building {id}: a cost"))?;
            cost.insert(format!("base:{resource}"), n);
        }
        let building = Building {
            key: text("key")?,
            name: text("name")?,
            cost,
            roles: (b.iter())
                .filter(|(k, _)| ROLES.contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            ..Building::default()
        };
        out.entry(id).or_insert(building);
    }
    match { NEUTRAL }.find(|id| !out.contains_key(id)) {
        Some(id) => Err(format!("base/towns.toml: no building {id}")),
        None => Ok(out),
    }
}

/// The buildings of the `base` pack's towns, by faction.
fn base_buildings(base: &str) -> Result<Vec<(String, Vec<toml::Table>)>, String> {
    let file: toml::Table = base.parse().map_err(|e| format!("base/towns.toml: {e}"))?;
    let tables = |v: Option<&toml::Value>| -> Vec<toml::Table> {
        let list = v.and_then(toml::Value::as_array);
        (list.into_iter().flatten())
            .filter_map(|v| v.as_table().cloned())
            .collect()
    };
    Ok(tables(file.get("town"))
        .iter()
        .map(|t| {
            let faction = t.get("faction").and_then(toml::Value::as_str);
            (
                faction.unwrap_or_default().to_owned(),
                tables(t.get("building")),
            )
        })
        .collect())
}

fn original_id(building: &toml::Table) -> Option<u8> {
    let id = building.get("original_id")?.as_integer()?;
    u8::try_from(id).ok()
}

/// Checks the gap-fill's row of slots against the first town's record, Castle's.
fn castle_row(base: &str, row: &[i8]) -> Result<(), String> {
    let towns = base_buildings(base)?;
    let (_, castle) = towns.first().ok_or("base/towns.toml: no town")?;
    for b in castle {
        let slot = b.get("slot").and_then(toml::Value::as_integer);
        let Some((slot, id)) = slot.zip(original_id(b)) else {
            continue;
        };
        let given = usize::try_from(slot).ok().and_then(|s| row.get(s));
        if given.map(|&g| i64::from(g)) != Some(i64::from(id)) {
            return Err(format!(
                "hota gapfill: Castle's slot {slot} holds building {id}, not {given:?}"
            ));
        }
    }
    Ok(())
}

/// The numbers the towns need of HotA's creatures, by number.
fn creatures(s: &Sources<'_>) -> Result<BTreeMap<usize, Creature>, String> {
    let mut out = BTreeMap::new();
    for (number, key) in s.numbers.list("creature").iter().enumerate() {
        if !(key.as_ref()).is_some_and(|k| k.split_once(':').is_some_and(|(pack, _)| pack == ID)) {
            continue;
        }
        let entry = format!("monst{number}");
        let r = s.dat.record::<29>(&entry)?;
        let [_, _, _, upgrade] = s.dat.ints::<4>(&entry)?;
        out.insert(
            number,
            Creature {
                town: r[0],
                level: r[1],
                horde_growth: r[18],
                upgrade,
            },
        );
    }
    Ok(out)
}

/// The `[town_transformer]` line: HotA's creatures that become Bone Dragons.
fn transformer(s: &Sources<'_>, dragons: &[String], out: &mut String) -> Result<(), String> {
    let known = s.numbers.list("creature");
    let keys = dragons
        .iter()
        .map(|name| {
            let key = key_of(name);
            let full = format!("{ID}:{key}");
            (known.contains(&Some(full)))
                .then(|| quote(&key))
                .ok_or_else(|| format!("hota gapfill: no creature `{name}`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let _ = writeln!(out, "\n[town_transformer]\ndragons = [{}]", keys.join(", "));
    Ok(())
}

/// The Tavern weights of `towns` towns from `HCTRAITS.TXT`: each one's classes by number, those
/// without a weight left out.
fn taverns(s: &Sources<'_>, towns: usize) -> Result<Vec<Vec<(usize, u8)>>, String> {
    let table = s.lng.table("HCTRAITS.TXT")?;
    let mut out = vec![Vec::new(); towns];
    for class in 0..s.numbers.list("hero_class").len() {
        let what = format!("HCTRAITS.TXT: class {class}");
        // Two header rows, whose quoted cell is one record.
        let row = (table.records.get(2 + class)).ok_or_else(|| format!("{what}: no row"))?;
        for (town, weights) in out.iter_mut().enumerate() {
            let weight: u8 = number(row, TAVERNS + town, &what)?;
            if weight > 0 {
                weights.push((class, weight));
            }
        }
    }
    Ok(out)
}

/// The Vault of Ashes and its upgrade, as the override of Conflux's record it stands in.
fn vault(s: &Sources<'_>, v: &Vault, out: &mut String) -> Result<(), String> {
    let name = s.dat.name(&v.entry, 5)?;
    let key = key_of(&name);
    let [first, upgrade] = v.buildings;
    let [dwelling, upgraded] = &v.requires;
    let cost = amounts(s.numbers, &v.cost)?;
    let _ = write!(
        out,
        "\n  [[town_override.building]]\n  key = \"{key}\"\n  name = {name}\n  slot = {slot}\n  \
         original_id = {first}\n  requires = [\"{dwelling}\"]\n  cost = {{ {cost} }}\n  \
         horde = [{line}, 0]\n\
         \n  [[town_override.building]]\n  key = \"upg_{key}\"\n  name = {name}\n  \
         original_id = {upgrade}\n  supersedes = [\"{key}\"]\n  forbidden_with = \"{key}\"\n  \
         auto_with = [\"{key}\", \"{upgraded}\"]\n  requires = [\"{upgraded}\"]\n  \
         cost = {{ {cost} }}\n  horde = [{line}, 1]\n",
        name = quote(&name),
        slot = v.slot,
        line = v.line,
    );
    Ok(())
}

/// The horde growth the Vault of Ashes gives, on the creatures' records.
fn vault_creatures(v: &Vault, out: &mut String) {
    for creature in &v.creatures {
        let _ = write!(
            out,
            "\n[[creature_override]]\ntarget = {}\nhorde_growth = {}\n",
            quote(creature),
            v.growth
        );
    }
}

/// Amounts by resource as an inline table's fields, in the resources' order.
fn amounts(numbers: &Numbers, amounts: &BTreeMap<String, u32>) -> Result<String, String> {
    let mut left = amounts.len();
    let mut out = Vec::new();
    for resource in numbers.list("resource").iter().flatten() {
        if let Some(n) = amounts.get(resource) {
            out.push(format!("{} = {n}", quote(resource)));
            left -= 1;
        }
    }
    if left > 0 {
        return Err(format!("an unknown resource in {amounts:?}"));
    }
    Ok(out.join(", "))
}

/// The direct buildings of a mask that holds every one behind `id`: those that no other of them
/// implies. `behind` gives what one implies.
pub(super) fn direct(list: &BTreeSet<u8>, behind: impl Fn(u8) -> BTreeSet<u8>) -> Vec<u8> {
    let implied: BTreeSet<u8> = list.iter().flat_map(|&b| behind(b)).collect();
    list.difference(&implied).copied().collect()
}

/// A mask's bits.
fn bits(mask: u64) -> BTreeSet<u8> {
    (0..64).filter(|b| mask >> b & 1 == 1).collect()
}

/// The writer of one town's record.
struct Writer<'a> {
    s: &'a Sources<'a>,
    town: &'a Town,
    entry: usize,
    number: i32,
}

impl Writer<'_> {
    /// The key of a table of this town.
    fn at(&self, table: &str) -> String {
        format!("{table}{}", self.entry)
    }

    /// The reference to a creature.
    fn creature(&self, number: i32) -> Result<String, String> {
        self.s.numbers.reference("creature", number, ID)
    }

    /// The creature lines, each its creatures' numbers by step: the town's creatures that no other
    /// upgrades to, by level, then by number, each with its upgrades.
    fn lines(&self, creatures: &BTreeMap<usize, Creature>) -> Result<Vec<Vec<usize>>, String> {
        let own: BTreeMap<usize, &Creature> = (creatures.iter())
            .filter(|(_, c)| c.town == self.number)
            .map(|(&n, c)| (n, c))
            .collect();
        let upgrades: BTreeSet<i32> = own.values().map(|c| c.upgrade).collect();
        let mut bases = Vec::new();
        for (&n, c) in &own {
            if !upgrades.contains(&index(n)?) {
                bases.push((c.level, n));
            }
        }
        bases.sort_unstable();
        let mut lines = Vec::new();
        let mut first = self.town.first_creature;
        for (_, base) in bases {
            let mut line: Vec<usize> = first.take().into_iter().chain([base]).collect();
            let mut at = base;
            while let Some(next) = (own.get(&at)).and_then(|c| usize::try_from(c.upgrade).ok()) {
                if line.contains(&next) {
                    return Err(format!("creature {next} upgrades to itself"));
                }
                line.push(next);
                at = next;
            }
            lines.push(line);
        }
        Ok(lines)
    }

    /// The game's creature that this town takes as its first, with its new faction and upgrade.
    fn first_creature(
        &self,
        creatures: &BTreeMap<usize, Creature>,
        out: &mut String,
    ) -> Result<(), String> {
        let Some(first) = self.town.first_creature else {
            return Ok(());
        };
        let lines = self.lines(creatures)?;
        let upgrade = (lines.first().and_then(|l| l.get(1)))
            .ok_or_else(|| format!("creature {first} has no upgrade"))?;
        let _ = write!(
            out,
            "\n[[creature_override]]\ntarget = {}\nfaction = {}\nupgrades = [{}]\n",
            quote(&self.creature(index(first)?)?),
            quote(&key_of(&self.town.name)),
            quote(&self.creature(index(*upgrade)?)?)
        );
        Ok(())
    }

    /// The siege's record: the moat's damage and the hit points of the walls' parts.
    fn siege(&self) -> Result<String, String> {
        let key = self.at("casbattle");
        let parts = self.s.dat.record::<{ SIEGE_PARTS * 9 }>(&key)?;
        let mut hit_points = Vec::new();
        for part in parts.chunks_exact(9).filter(|p| p[8] != 0) {
            hit_points.push((fit::<u8>(part[8], &key)? + self.town.wall_bonus).to_string());
        }
        if hit_points.len() != WALL_PARTS {
            return Err(format!("{key}: {} parts to hit", hit_points.len()));
        }
        Ok(format!(
            "\n[[siege]]\nfaction = {}\nmoat_damage = {}\nhit_points = [{}]\n",
            quote(&key_of(&self.town.name)),
            self.town.moat_damage,
            hit_points.join(", ")
        ))
    }

    /// The buildings by id, with their names, costs, requirements and what they supersede.
    fn buildings(
        &self,
        neutral: &BTreeMap<u8, Building>,
    ) -> Result<BTreeMap<u8, Building>, String> {
        let dat = self.s.dat;
        let drawn = dat.bytes::<BUILDINGS>(&self.at("casrorder"))?;
        let ids: BTreeSet<u8> = (drawn.iter().copied())
            .filter(|id| !NO_BUILDINGS.contains(id))
            .chain([VILLAGE_HALL])
            .collect();
        let masks = |table: &str| -> Result<Vec<BTreeSet<u8>>, String> {
            let bytes = dat.bytes::<{ BUILDINGS * 8 }>(&self.at(table))?;
            let (words, _) = bytes.as_chunks::<8>();
            Ok(words.iter().map(|w| bits(u64::from_le_bytes(*w))).collect())
        };
        let (needs, replaces) = (masks("casdep")?, masks("casdrp")?);
        let behind = |table: &[BTreeSet<u8>], id: u8| table.get(usize::from(id)).cloned();
        let special = dat.text(&self.at("casspcost"), 7)?;
        let special: BTreeMap<u8, &str> = (SPECIAL_NAMES.into_iter())
            .zip(special.lines().map(str::trim))
            .collect();
        let dwellings = dat.text(&self.at("casdwcost"), 7)?;
        let dwellings: BTreeMap<u8, &str> =
            (DWELLING..).zip(dwellings.lines().map(str::trim)).collect();
        let special_costs = dat.record::<{ 9 * RESOURCE_COUNT }>(&self.at("casspcost"))?;
        let dwelling_costs = dat.record::<{ 14 * RESOURCE_COUNT }>(&self.at("casdwcost"))?;
        let mut out = BTreeMap::new();
        for &id in &ids {
            let mut b = Building::default();
            let own_6 = self.town.special_6.as_ref().filter(|_| id == SHIPYARD);
            if let Some(from) = neutral.get(&id).filter(|_| own_6.is_none()) {
                (b.key, b.name) = (from.key.clone(), from.name.clone());
                (b.cost, b.roles) = (from.cost.clone(), from.roles.clone());
                if special.get(&id).is_some_and(|name| *name != b.name) {
                    return Err(format!("building {id} is no {}", b.name));
                }
            } else {
                let name = special.get(&id).or_else(|| dwellings.get(&id));
                b.name = (name.filter(|n| !n.is_empty()).copied())
                    .ok_or_else(|| format!("building {id} has no name"))?
                    .to_owned();
                b.key = key_of(&b.name);
                if HORDES.iter().any(|[_, upgrade]| *upgrade == id) {
                    b.key = format!("upg_{}", b.key);
                }
                b.cost = match (own_6, id) {
                    (Some(cost), _) => cost.clone(),
                    (_, FIRST_SPECIAL..GRAIL) => self.cost(&special_costs, id - FIRST_SPECIAL)?,
                    (_, DWELLING..) => self.cost(&dwelling_costs, id - DWELLING)?,
                    _ => BTreeMap::new(),
                };
                if b.cost.is_empty() && id != GRAIL {
                    return Err(format!("building {id} costs nothing"));
                }
            }
            let replaced: BTreeSet<u8> = (behind(&replaces, id).unwrap_or_default())
                .intersection(&ids)
                .copied()
                .collect();
            let of = |b: u8| behind(&replaces, b).unwrap_or_default();
            b.supersedes = direct(&replaced, of);
            let needed = behind(&needs, id).unwrap_or_default();
            if let Some(other) = needed.difference(&ids).next() {
                return Err(format!("building {id} requires {other}, not its"));
            }
            // A building that another needed one supersedes was built before it.
            b.requires = direct(&needed, |b| &behind(&needs, b).unwrap_or_default() | &of(b));
            out.insert(id, b);
        }
        let keys: BTreeSet<&str> = out.values().map(|b| b.key.as_str()).collect();
        if keys.len() != out.len() {
            return Err("a building's key twice".to_owned());
        }
        Ok(out)
    }

    /// A row of costs by resource.
    fn cost(&self, table: &[i32], row: u8) -> Result<BTreeMap<String, u32>, String> {
        let start = usize::from(row) * RESOURCE_COUNT;
        let mut cost = BTreeMap::new();
        for (resource, &n) in (0..).zip(&table[start..start + RESOURCE_COUNT]) {
            if n != 0 {
                let key = self.s.numbers.reference("resource", resource, ID)?;
                cost.insert(key, fit(n, "a building's cost")?);
            }
        }
        Ok(cost)
    }

    /// The slot of the map by building.
    fn slots(
        &self,
        castle: &[i8],
        ids: &BTreeMap<u8, Building>,
    ) -> Result<BTreeMap<u8, usize>, String> {
        let mut row = castle.to_vec();
        for &[slot, building] in &self.town.slots {
            let at = usize::try_from(slot).ok().and_then(|s| row.get_mut(s));
            *at.ok_or_else(|| format!("no slot {slot}"))? = building;
        }
        let mut out = BTreeMap::new();
        for (slot, id) in row.iter().enumerate() {
            let Ok(id) = u8::try_from(*id) else { continue };
            if !ids.contains_key(&id) {
                // The row keeps Castle's slot of the guild's fifth level.
                if id != FIFTH_GUILD {
                    return Err(format!("slot {slot} names building {id}, not its"));
                }
            } else if out.insert(id, slot).is_some() {
                return Err(format!("building {id} in two slots"));
            }
        }
        Ok(out)
    }

    /// The hordes' lines, by building: a horde of the line whose first creature it is of, its
    /// upgrade of the line's second; each creature's growth its horde growth.
    fn hordes(
        &self,
        ids: &BTreeMap<u8, Building>,
        lines: &[Vec<usize>],
        creatures: &BTreeMap<usize, Creature>,
    ) -> Result<BTreeMap<u8, (usize, usize)>, String> {
        let records = self.s.dat.record::<8>(&self.at("cashordes"))?;
        let mut out = BTreeMap::new();
        for (&id, record) in HORDES.as_flattened().iter().zip(records.chunks_exact(2)) {
            let (creature, growth) = (record[0], record[1] & 0xFFFF);
            if !ids.contains_key(&id) {
                if growth != 0 {
                    return Err(format!("a horde without its building {id}"));
                }
                continue;
            }
            let place = lines.iter().enumerate().find_map(|(line, steps)| {
                let step = steps.iter().position(|&c| index(c) == Ok(creature))?;
                Some((line + 1, step))
            });
            let own = usize::try_from(creature)
                .ok()
                .and_then(|c| creatures.get(&c));
            if own.map(|c| c.horde_growth) != Some(growth) {
                return Err(format!(
                    "horde {id}: creature {creature}'s growth is not {growth}"
                ));
            }
            out.insert(id, place.ok_or_else(|| format!("horde {id}: no line"))?);
        }
        Ok(out)
    }

    /// The puzzle: the order the pieces go in and each piece's rectangle and covered tiles
    /// ([`covers`]). HotA's places already count from the view's corner.
    fn puzzle(&self) -> Result<String, String> {
        let words = |bytes: &[u8]| -> Vec<u16> {
            let (words, _) = bytes.as_chunks::<2>();
            words.iter().map(|w| u16::from_le_bytes(*w)).collect()
        };
        let places = words(&self.s.dat.bytes::<{ PIECES * 4 }>(&self.at("caspuzzle"))?);
        let order = words(&self.s.dat.bytes::<{ PIECES * 2 }>(&self.at("caspuzind"))?);
        let distinct: BTreeSet<&u16> = order.iter().collect();
        if distinct.len() != PIECES || order.iter().any(|&p| usize::from(p) >= PIECES) {
            return Err("the puzzle's order is no order of its pieces".to_owned());
        }
        let (mut rectangles, mut covered) = (Vec::new(), Vec::new());
        let (left, top) = places.split_at(PIECES);
        for (piece, (&x, &y)) in left.iter().zip(top).enumerate() {
            let name = format!("puz{}{piece:02}.pcx", self.town.puzzle);
            let lod = self.s.lod;
            let entry = lod
                .find(&name)
                .ok_or_else(|| format!("no picture {name}"))?;
            let bytes = lod.read(entry).map_err(|e| format!("{name}: {e}"))?;
            let picture = puzzle_picture(&bytes).map_err(|e| format!("{name}: {e}"))?;
            let [width, height] = picture.size;
            let inside =
                |at: u16, size: u16, view: u16| u32::from(at) + u32::from(size) <= view.into();
            let [w, h] = self.s.puzzle.view;
            if !inside(x, width, w) || !inside(y, height, h) {
                return Err(format!("{name} at {x}, {y} is not inside the view"));
            }
            rectangles.push(format!("[{x}, {y}, {width}, {height}]"));
            covered.push(covers(self.s.puzzle, [x, y], &picture));
        }
        let order: Vec<String> = order.iter().map(u16::to_string).collect();
        let rows: Vec<String> = rectangles.chunks(4).map(|r| r.join(", ")).collect();
        Ok(format!(
            "\n  [town.puzzle]\n  order = [{}]\n  pieces = [\n    {},\n  ]\n  covers = [\n    {},\n  ]\n",
            order.join(", "),
            rows.join(",\n    "),
            covered.join(",\n    ")
        ))
    }

    /// The record's fields before its buildings.
    fn head(&self, lines: &[Vec<usize>], tavern: &[(usize, u8)]) -> Result<String, String> {
        let s = self.s;
        let mut out = String::new();
        let silo = amounts(s.numbers, &self.town.silo)?;
        let mut creatures = Vec::new();
        for line in lines {
            let steps = (line.iter())
                .map(|&c| Ok(quote(&self.creature(index(c)?)?)))
                .collect::<Result<Vec<_>, String>>()?;
            creatures.push(format!("[{}]", steps.join(", ")));
        }
        let names = s.dat.text(&self.at("casrndname"), 7)?;
        let names: Vec<String> = (names.lines().map(str::trim))
            .filter(|n| !n.is_empty())
            .map(quote)
            .collect();
        if names.iter().collect::<BTreeSet<_>>().len() != 16 {
            return Err(format!("{} names, not 16 distinct ones", names.len()));
        }
        let names: Vec<String> = names.chunks(4).map(|r| r.join(", ")).collect();
        let _ = write!(
            out,
            "\n[[town]]\nfaction = {}\nmoat = \"damaging\"\nsilo = {{ {silo} }}\ncreatures = [\n  {},\n]\n\
             names = [\n  {},\n]\n\n  [town.tavern]\n",
            quote(&key_of(&self.town.name)),
            creatures.join(",\n  "),
            names.join(",\n  ")
        );
        for &(class, weight) in tavern {
            let key = s.numbers.reference("hero_class", index(class)?, ID)?;
            let _ = writeln!(out, "  {} = {weight}", quote(&key));
        }
        out.push_str("\n  [town.guild]\n");
        let guild = s.dat.bytes::<GUILD_SPELLS>(&self.at("casspells"))?;
        for (spell, weight) in guild.iter().enumerate().filter(|(_, w)| **w > 0) {
            let key = s.numbers.reference("spell", index(spell)?, ID)?;
            let _ = writeln!(out, "  {} = {weight}", quote(&key));
        }
        Ok(out)
    }

    /// The `[[town]]` record.
    fn record(
        &self,
        castle: &[i8],
        neutral: &BTreeMap<u8, Building>,
        creatures: &BTreeMap<usize, Creature>,
        tavern: &[(usize, u8)],
        used: &mut Used,
    ) -> Result<String, String> {
        let lines = self.lines(creatures)?;
        let mut buildings = self.buildings(neutral)?;
        let slots = self.slots(castle, &buildings)?;
        let hordes = self.hordes(&buildings, &lines, creatures)?;
        // What the buildings do: the dwellings by their ids, the hordes, the gap-fill's.
        let mut roles: Vec<(u8, &str, toml::Value)> = Vec::new();
        let place = |line: usize, step: usize| toml::Value::try_from([line, step]);
        for id in 0..UPGRADED - DWELLING {
            let line = usize::from(id) + 1;
            for (step, first) in [DWELLING, UPGRADED].into_iter().enumerate() {
                let value = place(line, step).map_err(|e| e.to_string())?;
                roles.push((first + id, "dwelling", value));
            }
        }
        for d in &self.town.dwellings {
            let value = place(d.line.into(), d.step.into()).map_err(|e| e.to_string())?;
            roles.push((d.building, "dwelling", value));
        }
        for (&id, &(line, step)) in &hordes {
            let value = place(line, step).map_err(|e| e.to_string())?;
            roles.push((id, "horde", value));
        }
        for r in &self.town.roles {
            let own = r
                .role
                .iter()
                .map(|(k, v)| (r.building, k.as_str(), v.clone()));
            roles.extend(own);
        }
        for (id, role, value) in roles {
            if !ROLES.contains(&role) {
                return Err(format!("no role `{role}`"));
            }
            let b = buildings.get_mut(&id);
            let b = b.ok_or_else(|| format!("a role of building {id}, not its"))?;
            if b.roles.insert(role.to_owned(), value).is_some() {
                return Err(format!("building {id} has the role `{role}` twice"));
            }
        }
        let mut out = self.head(&lines, tavern)?;
        out.push_str(&self.puzzle()?);
        let keys = |ids: &[u8]| {
            let keys: Vec<String> = ids.iter().map(|id| quote(&buildings[id].key)).collect();
            keys.join(", ")
        };
        for (&id, b) in &buildings {
            out.push_str("\n  [[town.building]]\n");
            for line in self.s.gap.unbuilt_of("building", &b.name, used) {
                let _ = writeln!(out, "  {line}");
            }
            let _ = writeln!(
                out,
                "  key = {}\n  name = {}",
                quote(&b.key),
                quote(&b.name)
            );
            if let Some(slot) = slots.get(&id) {
                let _ = writeln!(out, "  slot = {slot}");
            }
            let _ = writeln!(out, "  original_id = {id}");
            if !b.supersedes.is_empty() {
                let _ = writeln!(out, "  supersedes = [{}]", keys(&b.supersedes));
            }
            if let Some([horde, _]) = HORDES.iter().find(|[_, upgrade]| *upgrade == id) {
                let level = u8::try_from(hordes[&id].0).map_err(|e| e.to_string())? - 1;
                let _ = writeln!(out, "  forbidden_with = {}", keys(&[*horde]));
                let _ = writeln!(out, "  auto_with = [{}]", keys(&[*horde, UPGRADED + level]));
            }
            if !b.requires.is_empty() {
                let _ = writeln!(out, "  requires = [{}]", keys(&b.requires));
            }
            if !b.cost.is_empty() {
                let cost = amounts(self.s.numbers, &b.cost)?;
                let _ = writeln!(out, "  cost = {{ {cost} }}");
            }
            if id == BLACKSMITH {
                let _ = writeln!(out, "  war_machine = {}", quote(&self.town.war_machine));
            }
            for role in ROLES {
                if let Some(value) = b.roles.get(role) {
                    let _ = writeln!(out, "  {role} = {}", inline(value));
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
