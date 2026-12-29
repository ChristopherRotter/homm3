//! The town part's compiler (E09 increment 1's design note §2; increment 2's requirements, costs
//! and role `shipyard`, design §24; increment 3's roles `horde`, `portal`, `week_of`, `roe` and
//! the growth's parameters, design §38; increment 4's tavern weights and the hire's price, design
//! §60; increment 5's guild weights, roles `guild`, `library`, `aurora`, `mana_vortex` and the
//! guild's parameters, design §83; increment 6's trade roles, war machines and parameters,
//! design §102): the load order, each pack's parameters, records and overrides in it, then the checks
//! across packs.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{
    ArtifactClass, ArtifactTypeId, ContentKey, CreatureTypeId, FactionId, HeroClassId, ResourceId,
    Ruleset, SkillId, SpellCategory, SpellId, TOWN_GROWTH_LEVELS,
};
use h3_contracts::{MAX_TOWN_BONUSES, Moat};

use super::{
    Building, BuildingDef, BuildingRoles, CreatureLine, CreatureLineDef, GarrisonRow,
    MAX_BUILDING_SLOTS, MAX_CREATURE_INDEXES, MAX_LINES, MAX_MERCHANTS_STOCK,
    MAX_NECROMANCY_BASIS_POINTS, MAX_OWNER_BONUS, MAX_PUZZLE_PIECES, MAX_PUZZLE_TILES, MAX_STEPS,
    MAX_TOWN_NAMES, Puzzle, PuzzleParams, TownCompileError, TownDef, TownPack, TownParams,
    TownParamsDef, TownPatch, TownRecord,
};
use crate::building::{BuildingId, BuildingSet, MAX_BUILDINGS};

type Result<T> = core::result::Result<T, TownCompileError>;

// The garrison week's weights' message names the Legion's capacity less one (E18's CT-81).
const _: () = assert!(
    TOWN_GROWTH_LEVELS == 8,
    "update the garrison week's weights' message"
);

/// The highest weight a spell has in a record's guild draw (E09 design §83).
const MAX_GUILD_WEIGHT: u16 = 10_000;
/// The mage guild's spell levels.
const GUILD_LEVELS: u8 = 5;
/// The most slots a guild level shows without the Library: the draw's spare makes at most six, the
/// original's slots a level (survey `E09-guild.md` §3.2).
const MAX_GUILD_SLOTS: u8 = 5;
/// The highest Mana Vortex factor.
const MAX_VORTEX_FACTOR: u8 = 10;

/// A record being compiled: the pack that defined it and its fields (the demoted Capitol's
/// building is resolved once the parameters are known), with its lines' and buildings'
/// definitions, which an override's appends join and compile again (E18's CT-75, E09 T91f), in
/// the closures of the packs that wrote them.
struct Entry {
    pack: String,
    /// The defining pack's closure and every appending pack's: the record's references resolve
    /// within it when an append compiles it again.
    closure: BTreeSet<String>,
    key: String,
    faction: FactionId,
    moat: Moat,
    siege_obstacles: bool,
    silo: Vec<(ResourceId, u32)>,
    line_defs: Vec<CreatureLineDef>,
    creatures: Vec<CreatureLine>,
    building_defs: Vec<BuildingDef>,
    buildings: Vec<Building>,
    roe: bool,
    /// The tavern weights by the core's class index (checked once the overrides are applied).
    tavern: Vec<u8>,
    /// The guild weights by the core's spell index.
    guild: Vec<u16>,
    /// The puzzle (checked against the parameters once they are known).
    puzzle: Puzzle,
    /// The names an unnamed town draws (checked).
    names: Vec<String>,
}

/// The pack being compiled: references resolve against the core within its dependency closure.
struct Scope<'a> {
    core: &'a Ruleset,
    pack: &'a str,
    closure: &'a BTreeSet<String>,
}

impl Scope<'_> {
    /// `key` must belong to a pack of the closure.
    fn check(&self, key: &ContentKey) -> Result<()> {
        if self.closure.contains(key.pack()) {
            Ok(())
        } else {
            Err(TownCompileError::ReferenceOutsideDependencies {
                key: String::from(key.as_str()),
                pack: String::from(self.pack),
            })
        }
    }

    fn faction(&self, key: &ContentKey) -> Result<FactionId> {
        let id = self
            .core
            .faction_by_key(key.as_str())
            .ok_or_else(|| TownCompileError::UnknownFaction(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    fn resource(&self, key: &ContentKey) -> Result<ResourceId> {
        let id = self
            .core
            .resources()
            .iter()
            .position(|r| r.key == *key)
            .and_then(ResourceId::from_index)
            .ok_or_else(|| TownCompileError::UnknownResource(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    fn creature(&self, key: &ContentKey) -> Result<CreatureTypeId> {
        let id = self
            .core
            .creature_by_key(key.as_str())
            .ok_or_else(|| TownCompileError::UnknownCreature(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    fn hero_class(&self, key: &ContentKey) -> Result<HeroClassId> {
        let id = self
            .core
            .hero_classes()
            .iter()
            .position(|c| c.key == *key)
            .and_then(HeroClassId::from_index)
            .ok_or_else(|| TownCompileError::UnknownHeroClass(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    /// Sets the listed classes' tavern weights in `weights` (by the core's class index): a class
    /// listed twice is refused.
    fn tavern(&self, def: &[(ContentKey, u8)], faction: &str, weights: &mut [u8]) -> Result<()> {
        let mut seen = BTreeSet::new();
        for (key, weight) in def {
            let class = self.hero_class(key)?;
            if !seen.insert(class) {
                return Err(invalid_town(
                    faction,
                    "a tavern weight's class is given twice",
                ));
            }
            weights[class.index()] = *weight;
        }
        Ok(())
    }

    fn artifact(&self, key: &ContentKey) -> Result<ArtifactTypeId> {
        let id = self
            .core
            .artifact_by_key(key.as_str())
            .ok_or_else(|| TownCompileError::UnknownArtifact(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    fn skill(&self, key: &ContentKey) -> Result<SkillId> {
        let id = self
            .core
            .skill_by_key(key.as_str())
            .ok_or_else(|| TownCompileError::UnknownSkill(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    fn spell(&self, key: &ContentKey) -> Result<SpellId> {
        let id = self
            .core
            .spell_by_key(key.as_str())
            .ok_or_else(|| TownCompileError::UnknownSpell(String::from(key.as_str())))?;
        self.check(key).map(|()| id)
    }

    /// The guild weights by the core's spell index (TWN-GLD-001; E09 design §83): each listed
    /// spell a hero spell of the core, once, weighing 1 to 10 000; the others 0.
    // rule: TWN-GLD-001
    fn guild(&self, def: &[(ContentKey, u16)], faction: &str) -> Result<Vec<u16>> {
        let mut weights = alloc::vec![0; self.core.spells().len()];
        for (key, weight) in def {
            let spell = self.spell(key)?;
            if self
                .core
                .spell(spell)
                .is_some_and(|s| s.category == SpellCategory::Ability)
            {
                return Err(invalid_town(
                    faction,
                    "a guild weight's spell is a creature ability",
                ));
            }
            if !(1..=MAX_GUILD_WEIGHT).contains(weight) {
                return Err(invalid_town(faction, "a guild weight is 1 to 10 000"));
            }
            let slot = &mut weights[spell.index()];
            if *slot != 0 {
                return Err(invalid_town(
                    faction,
                    "a guild weight's spell is given twice",
                ));
            }
            *slot = *weight;
        }
        Ok(weights)
    }

    /// Amounts of resources in the core's order, or `None` when one is named twice or is 0.
    fn amounts(&self, def: &[(ContentKey, u32)]) -> Result<Option<Vec<(ResourceId, u32)>>> {
        let mut amounts = BTreeMap::new();
        for (key, amount) in def {
            let resource = self.resource(key)?;
            if *amount == 0 || amounts.insert(resource, *amount).is_some() {
                return Ok(None);
            }
        }
        Ok(Some(amounts.into_iter().collect()))
    }

    /// A silo's resources in the core's order: each once, at least 1.
    fn silo(&self, def: &[(ContentKey, u32)], faction: &str) -> Result<Vec<(ResourceId, u32)>> {
        self.amounts(def)?
            .ok_or_else(|| invalid_town(faction, "the silo gives each resource once, at least 1"))
    }
}

fn invalid_town(faction: &str, reason: &'static str) -> TownCompileError {
    TownCompileError::InvalidTown {
        faction: String::from(faction),
        reason,
    }
}

fn invalid_building(
    faction: &str,
    building: &BuildingDef,
    reason: &'static str,
) -> TownCompileError {
    TownCompileError::InvalidBuilding {
        faction: String::from(faction),
        building: building.key.clone(),
        reason,
    }
}

/// Compiles the packs into the parameters (with every pack's Transformer dragons) and the
/// records in faction order.
pub(super) fn compile(
    core: &Ruleset,
    packs: &[TownPack],
) -> Result<(Option<TownParams>, Vec<TownRecord>)> {
    let order = load_order(core, packs)?;
    let mut params = None;
    let mut dragons = BTreeSet::new();
    let mut towns: BTreeMap<FactionId, Entry> = BTreeMap::new();
    for (pack, closure) in &order {
        let scope = Scope {
            core,
            pack: pack.manifest.id.as_str(),
            closure,
        };
        if let Some(def) = &pack.params {
            if params.is_some() {
                return Err(TownCompileError::DuplicateParams(pack.manifest.id.clone()));
            }
            params = Some(compile_params(&scope, def)?);
        }
        // rule: TWN-TRD-001
        for key in &pack.transformer_dragons {
            if !dragons.insert(scope.creature(key)?) {
                return Err(TownCompileError::InvalidParams(
                    "a Transformer dragon is named twice",
                ));
            }
        }
        for def in &pack.towns {
            let faction = scope.faction(&def.faction)?;
            let entry = compile_town(&scope, faction, def)?;
            if towns.insert(faction, entry).is_some() {
                return Err(TownCompileError::DuplicateTown(String::from(
                    def.faction.as_str(),
                )));
            }
        }
        for o in &pack.overrides {
            let faction = scope.faction(&o.faction)?;
            let key = || String::from(o.faction.as_str());
            let entry = towns
                .get_mut(&faction)
                .ok_or_else(|| TownCompileError::UnknownTown(key()))?;
            if !closure.contains(&entry.pack) {
                return Err(TownCompileError::ReferenceOutsideDependencies {
                    key: key(),
                    pack: pack.manifest.id.clone(),
                });
            }
            if let Some(silo) = &o.patch.silo {
                entry.silo = scope.silo(silo, o.faction.as_str())?;
            }
            if let Some(tavern) = &o.patch.tavern {
                scope.tavern(tavern, o.faction.as_str(), &mut entry.tavern)?;
            }
            entry.moat = o.patch.moat.unwrap_or(entry.moat);
            entry.siege_obstacles = o.patch.siege_obstacles.unwrap_or(entry.siege_obstacles);
            append(&scope, entry, &o.patch)?;
        }
    }
    if params.is_none() && (!towns.is_empty() || !dragons.is_empty()) {
        return Err(TownCompileError::MissingParams);
    }
    let Some(params) = params.map(|p| TownParams {
        transformer_dragons: dragons.into_iter().collect(),
        ..p
    }) else {
        return Ok((None, Vec::new()));
    };
    let records = towns
        .into_values()
        .map(|entry| finish(&params, entry))
        .collect::<Result<Vec<_>>>()?;
    check_indexes(&records)?;
    Ok((Some(params), records))
}

/// The part's creature indexes (E09 design §169, T91d2b; ADR-0031 point 7): its records' most lines
/// × their lines' most steps ([`super::TownRuleset::indexes`]) at most [`MAX_CREATURE_INDEXES`].
fn check_indexes(records: &[TownRecord]) -> Result<()> {
    let lines = records.iter().map(|r| r.creatures.len()).max().unwrap_or(0);
    let all = records.iter().flat_map(|r| &r.creatures);
    let steps = all.map(|line| line.steps.len()).max().unwrap_or(0);
    let count = lines * steps;
    if count > MAX_CREATURE_INDEXES {
        return Err(TownCompileError::Capacity {
            faction: None,
            what: "creature indexes",
            count,
            capacity: MAX_CREATURE_INDEXES,
        });
    }
    Ok(())
}

/// The packs in the core's load order, each with its dependency closure (its own id included),
/// as `h3-adventure`'s part compiles them.
fn load_order<'a>(
    core: &Ruleset,
    packs: &'a [TownPack],
) -> Result<Vec<(&'a TownPack, BTreeSet<String>)>> {
    let mut by_id: BTreeMap<&str, &TownPack> = BTreeMap::new();
    for pack in packs {
        let id = pack.manifest.id.as_str();
        let known = core
            .packs()
            .iter()
            .any(|(core_id, version)| core_id == id && *version == pack.manifest.version);
        if !known {
            let mut text = String::from(id);
            text.push('@');
            text.push_str(&pack.manifest.version);
            return Err(TownCompileError::UnknownPack(text));
        }
        if by_id.insert(id, pack).is_some() {
            return Err(TownCompileError::DuplicatePack(String::from(id)));
        }
    }
    let mut closures: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut order = Vec::new();
    for (id, _) in core.packs() {
        let pack = *by_id
            .get(id.as_str())
            .ok_or_else(|| TownCompileError::MissingPack(id.clone()))?;
        let mut closure = BTreeSet::from([id.clone()]);
        for dependency in &pack.manifest.depends {
            let inner = closures.get(dependency.as_str()).ok_or_else(|| {
                TownCompileError::UnknownDependency {
                    pack: id.clone(),
                    dependency: dependency.clone(),
                }
            })?;
            closure.extend(inner.iter().cloned());
        }
        closures.insert(id.as_str(), closure.clone());
        order.push((pack, closure));
    }
    Ok(order)
}

fn compile_params(scope: &Scope<'_>, def: &TownParamsDef) -> Result<TownParams> {
    let gold = scope.resource(&def.gold)?;
    if def.level_2_dwelling_chance > 100 {
        return Err(TownCompileError::InvalidParams(
            "the level-2 dwelling's chance is above 100",
        ));
    }
    if def.neutral_garrison.iter().any(|row| row.chance > 100) {
        return Err(TownCompileError::InvalidParams(
            "a garrison row's chance is above 100",
        ));
    }
    if def.neutral_garrison.iter().any(
        |&GarrisonRow {
             count: [least, most],
             ..
         }| least == 0 || least > most,
    ) {
        return Err(TownCompileError::InvalidParams(
            "a garrison row's count needs 1 <= least <= most",
        ));
    }
    check_growth_params(def)?;
    if def.most_heroes == 0 {
        return Err(TownCompileError::InvalidParams(
            "the most heroes on the map needs at least 1",
        ));
    }
    let hire_price = scope
        .amounts(&def.hire_price)?
        .ok_or(TownCompileError::InvalidParams(
            "the hire's price gives each resource once, at least 1",
        ))?;
    let guild_resources = guild_resources(scope, &def.guild_resources)?;
    // rule: TWN-GLD-001
    if def
        .guild_slots
        .iter()
        .any(|&n| !(1..=MAX_GUILD_SLOTS).contains(&n))
    {
        return Err(TownCompileError::InvalidParams(
            "a guild level's slots are 1 to 5",
        ));
    }
    let spell_book_price =
        scope
            .amounts(&def.spell_book_price)?
            .ok_or(TownCompileError::InvalidParams(
                "the spell book's price gives each resource once, at least 1",
            ))?;
    if !(1..=MAX_VORTEX_FACTOR).contains(&def.vortex_factor) {
        return Err(TownCompileError::InvalidParams(
            "the Mana Vortex's factor is 1 to 10",
        ));
    }
    let trades = trade_params(scope, def)?;
    let pond_resources = pond_resources(scope, def)?;
    check_puzzle_params(&def.puzzle)?;
    Ok(TownParams {
        gold,
        hall_gold: def.hall_gold,
        grail_gold: def.grail_gold,
        reveal_radius: def.reveal_radius,
        level_2_dwelling_chance: def.level_2_dwelling_chance,
        neutral_garrison: def.neutral_garrison,
        capitol_demoted_to: def.capitol_demoted_to.clone(),
        week: def.week,
        garrison_week: def.garrison_week.clone(),
        most_heroes: def.most_heroes,
        hire_price,
        guild_resources,
        guild_slots: def.guild_slots,
        spell_book_price,
        vortex_factor: def.vortex_factor,
        merchants_stock: def.merchants_stock.clone(),
        boat_price: trades.boat_price,
        boat_type: def.boat_type,
        university_skills: trades.university_skills,
        university_price: trades.university_price,
        transformer_into: trades.transformer_into,
        transformer_dragons_into: trades.transformer_dragons_into,
        transformer_dragons: Vec::new(),
        pond_resources,
        pond_amount: def.pond_amount,
        puzzle: def.puzzle,
        castle_gate_computer_points: def.castle_gate_computer_points,
    })
}

/// The puzzle map's parameters (TWN-HBL-002; E09 design §142): 1 to [`MAX_PUZZLE_PIECES`] pieces,
/// a tile and the view's sides at least 1, at most [`MAX_PUZZLE_TILES`] tiles a side (E31 T5h),
/// the Grail on one of the view's tiles.
// rule: TWN-HBL-002
fn check_puzzle_params(p: &PuzzleParams) -> Result<()> {
    if !(1..=MAX_PUZZLE_PIECES).contains(&p.pieces) {
        return Err(TownCompileError::InvalidParams(
            "the puzzle's pieces are 1 to 64",
        ));
    }
    if p.tile == 0 || p.view.contains(&0) {
        return Err(TownCompileError::InvalidParams(
            "the puzzle's tile and view are at least 1",
        ));
    }
    if p.tiles().iter().any(|&tiles| tiles > MAX_PUZZLE_TILES) {
        return Err(TownCompileError::InvalidParams(
            "the puzzle's view is at most 64 tiles a side",
        ));
    }
    if p.grail
        .iter()
        .zip(p.tiles())
        .any(|(&at, tiles)| u16::from(at) >= tiles)
    {
        return Err(TownCompileError::InvalidParams(
            "the puzzle's Grail is not on a tile of the view",
        ));
    }
    Ok(())
}

/// A record's puzzle against the parameters (TWN-HBL-002; E09 design §142): the order a
/// permutation of the pieces, a rectangle a piece, each at least 1 wide and high and inside the
/// view's tiles; the covered tiles (E31 T5h) and the touched ones (E24 L8) each none, or a piece's
/// masks each at most the view's rows with no tile past its columns. Compiled with each piece's
/// masks the view's rows: given, the rows left out empty; none, each rectangle's own
/// ([`PuzzleParams::covered`], [`PuzzleParams::touched`]).
// rule: TWN-HBL-002
fn compile_puzzle(params: &PuzzleParams, faction: &str, mut puzzle: Puzzle) -> Result<Puzzle> {
    let pieces = usize::from(params.pieces);
    let mut seen = alloc::vec![false; pieces];
    let permutation = puzzle.order.len() == pieces
        && puzzle.order.iter().all(|&p| {
            seen.get_mut(usize::from(p))
                .is_some_and(|s| !core::mem::replace(s, true))
        });
    if !permutation {
        return Err(invalid_town(
            faction,
            "its puzzle's order is no permutation of the pieces",
        ));
    }
    let [columns, rows] = params
        .tiles()
        .map(|n| u32::from(n) * u32::from(params.tile));
    let inside = |r: &super::PuzzlePiece| {
        r.width > 0
            && r.height > 0
            && u32::from(r.x) + u32::from(r.width) <= columns
            && u32::from(r.y) + u32::from(r.height) <= rows
    };
    if puzzle.pieces.len() != pieces || !puzzle.pieces.iter().all(inside) {
        return Err(invalid_town(
            faction,
            "its puzzle needs a rectangle a piece inside the view",
        ));
    }
    let [columns, rows] = params.tiles();
    if puzzle.covers.is_empty() {
        puzzle.covers = puzzle.pieces.iter().map(|p| params.covered(p)).collect();
    }
    // The bits past the columns (none with 64 columns).
    let outside = u64::MAX.checked_shl(u32::from(columns)).unwrap_or(0);
    let rows = usize::from(rows);
    let fits = |masks: &Vec<u64>| masks.len() <= rows && masks.iter().all(|&m| m & outside == 0);
    if puzzle.covers.len() != pieces || !puzzle.covers.iter().all(fits) {
        return Err(invalid_town(
            faction,
            "its puzzle's covered tiles need a piece's masks inside the view",
        ));
    }
    puzzle.covers.iter_mut().for_each(|m| m.resize(rows, 0));
    if puzzle.touches.is_empty() {
        puzzle.touches = puzzle.pieces.iter().map(|p| params.touched(p)).collect();
    }
    if puzzle.touches.len() != pieces || !puzzle.touches.iter().all(fits) {
        return Err(invalid_town(
            faction,
            "its puzzle's touched tiles need a piece's masks inside the view",
        ));
    }
    puzzle.touches.iter_mut().for_each(|m| m.resize(rows, 0));
    Ok(puzzle)
}

/// The Mystic Pond's parameters (TWN-HBL-001; E09 design §122): its resources of the core, at
/// least one, each once, kept in draw order; its amount `1 <= least <= most`.
// rule: TWN-HBL-001
fn pond_resources(scope: &Scope<'_>, def: &TownParamsDef) -> Result<Vec<ResourceId>> {
    let mut seen = BTreeSet::new();
    let resources = def
        .pond_resources
        .iter()
        .map(|key| {
            let resource = scope.resource(key)?;
            if seen.insert(resource) {
                Ok(resource)
            } else {
                Err(TownCompileError::InvalidParams(
                    "a Mystic Pond's resource is given twice",
                ))
            }
        })
        .collect::<Result<Vec<_>>>()?;
    if resources.is_empty() {
        return Err(TownCompileError::InvalidParams(
            "the Mystic Pond draws from no resource",
        ));
    }
    let [least, most] = def.pond_amount;
    if least == 0 || least > most {
        return Err(TownCompileError::InvalidParams(
            "the Mystic Pond's amount needs 1 <= least <= most",
        ));
    }
    Ok(resources)
}

/// The trades' parameters resolved (TWN-TRD-001; E09 design §102).
struct TradeParams {
    boat_price: Vec<(ResourceId, u32)>,
    university_skills: Vec<SkillId>,
    university_price: Vec<(ResourceId, u32)>,
    transformer_into: CreatureTypeId,
    transformer_dragons_into: CreatureTypeId,
}

/// The trades' parameters (TWN-TRD-001; E09 design §102): the merchants' stock at most
/// [`MAX_MERCHANTS_STOCK`] entries, none special; the boat's and the University's prices as a
/// building's cost; the University's skills of the core, at least one, each once; the
/// Transformer's two targets creatures of the core.
// rule: TWN-TRD-001
fn trade_params(scope: &Scope<'_>, def: &TownParamsDef) -> Result<TradeParams> {
    if def.merchants_stock.len() > MAX_MERCHANTS_STOCK {
        return Err(TownCompileError::InvalidParams(
            "the merchants' stock holds more than 8 entries",
        ));
    }
    if def.merchants_stock.contains(&ArtifactClass::Special) {
        return Err(TownCompileError::InvalidParams(
            "the merchants' stock names the special class",
        ));
    }
    let boat_price = scope
        .amounts(&def.boat_price)?
        .ok_or(TownCompileError::InvalidParams(
            "the boat's price gives each resource once, at least 1",
        ))?;
    let mut skills = BTreeSet::new();
    let university_skills = def
        .university_skills
        .iter()
        .map(|key| {
            let skill = scope.skill(key)?;
            if skills.insert(skill) {
                Ok(skill)
            } else {
                Err(TownCompileError::InvalidParams(
                    "a University's skill is given twice",
                ))
            }
        })
        .collect::<Result<Vec<_>>>()?;
    if university_skills.is_empty() {
        return Err(TownCompileError::InvalidParams(
            "the University offers no skill",
        ));
    }
    let university_price =
        scope
            .amounts(&def.university_price)?
            .ok_or(TownCompileError::InvalidParams(
                "the University's price gives each resource once, at least 1",
            ))?;
    Ok(TradeParams {
        boat_price,
        university_skills,
        university_price,
        transformer_into: scope.creature(&def.transformer_into)?,
        transformer_dragons_into: scope.creature(&def.transformer_dragons_into)?,
    })
}

/// The Thieves' Guild's resource rows (TWN-TAV-008; E09 design §73, T39b1): each row's resources
/// of the core in the core's order, a resource in at most one row.
fn guild_resources(scope: &Scope<'_>, def: &[Vec<ContentKey>; 3]) -> Result<[Vec<ResourceId>; 3]> {
    let mut seen = BTreeSet::new();
    let mut rows: [Vec<ResourceId>; 3] = Default::default();
    for (row, keys) in rows.iter_mut().zip(def) {
        let mut ordered = BTreeSet::new();
        for key in keys {
            let resource = scope.resource(key)?;
            if !seen.insert(resource) {
                return Err(TownCompileError::InvalidParams(
                    "a resource of the Thieves' Guild's rows is given twice",
                ));
            }
            ordered.insert(resource);
        }
        *row = ordered.into_iter().collect();
    }
    Ok(rows)
}

/// The growth's parameters (E09 design §38): a week's creature chance `1 <= numerator <=
/// denominator`; the garrison week's draw out of at least 1, both odds within it, one to seven
/// weights (E18's CT-81, E09 T91d1: the level past the last at most the Legion's capacity
/// `TOWN_GROWTH_LEVELS`, 8; a level without a line of a record grows nothing, `garrison.rs`), an
/// upgrade chance at most 100.
fn check_growth_params(def: &TownParamsDef) -> Result<()> {
    let [numerator, denominator] = def.week.creature_chance;
    if numerator == 0 || numerator > denominator {
        return Err(TownCompileError::InvalidParams(
            "the week's creature chance needs 1 <= numerator <= denominator",
        ));
    }
    let g = &def.garrison_week;
    if g.out_of == 0 || g.odds.iter().any(|&odds| odds > g.out_of) {
        return Err(TownCompileError::InvalidParams(
            "the garrison week's odds need 0 <= odds <= out_of, out_of >= 1",
        ));
    }
    if g.weights.is_empty() || g.weights.len() >= usize::from(TOWN_GROWTH_LEVELS) {
        return Err(TownCompileError::InvalidParams(
            "the garrison week has one to seven level weights",
        ));
    }
    if g.upgrade > 100 {
        return Err(TownCompileError::InvalidParams(
            "the garrison week's upgrade chance is above 100",
        ));
    }
    Ok(())
}

/// An override's appended lines and buildings (E18's CT-75, E09 T91f; ADR-0031 point 7): their
/// references checked in the overriding pack's scope, then joined after the record's and the
/// record's lines and buildings compiled again with them over the closures that wrote them (the
/// record's ids kept, the appended after), the roles checked again over the whole record. Nothing
/// appended: the record as it is.
fn append(scope: &Scope<'_>, entry: &mut Entry, patch: &TownPatch) -> Result<()> {
    let changes = &patch.building_changes;
    if patch.creatures.is_empty() && patch.buildings.is_empty() && changes.is_empty() {
        return Ok(());
    }
    // The appended references in the overriding pack's closure; the record's own, and an
    // earlier pack's appends, in theirs (two extensions appending to one record need not depend
    // on each other).
    for key in patch.creatures.iter().flat_map(|line| &line.creatures) {
        scope.creature(key)?;
    }
    for def in &patch.buildings {
        scope.amounts(&def.cost)?;
        war_machine(scope, &entry.key, def)?;
    }
    for (i, change) in changes.iter().enumerate() {
        if let Some(cost) = &change.cost {
            scope.amounts(cost)?;
        }
        let twice = changes.iter().take(i).any(|c| c.key == change.key);
        let mut defs = entry.building_defs.iter_mut();
        let Some(def) = defs.find(|d| d.key == change.key).filter(|_| !twice) else {
            return Err(invalid_town(
                &entry.key,
                "an override changes a building twice or one the record has not",
            ));
        };
        if let Some(name) = &change.name {
            def.name.clone_from(name);
        }
        if let Some(cost) = &change.cost {
            def.cost.clone_from(cost);
        }
        if let Some(requires) = &change.requires {
            def.requires.clone_from(requires);
        }
    }
    entry.closure.extend(scope.closure.iter().cloned());
    entry.line_defs.extend(patch.creatures.iter().cloned());
    entry.building_defs.extend(patch.buildings.iter().cloned());
    let whole = Scope {
        core: scope.core,
        pack: scope.pack,
        closure: &entry.closure,
    };
    entry.creatures = compile_lines(&whole, entry.faction, &entry.key, &entry.line_defs)?;
    entry.buildings =
        compile_buildings(&whole, &entry.key, &entry.building_defs, &entry.creatures)?;
    check_roles(&entry.key, &entry.buildings)
}

/// A record's creature lines (ADR-0031 point 7; E09 design §169, E18's CT-66, CT-69, CT-71), in
/// order: one line or more; each line one to [`MAX_STEPS`] creatures, its base the faction's, its
/// level the base's core level, each step an upgrade of the one before; the lines' levels
/// non-decreasing (several lines a level allowed, E09 T91d2b); at most [`MAX_LINES`]
/// ([`TownCompileError::Capacity`], before the lines are read).
fn compile_lines(
    scope: &Scope<'_>,
    faction: FactionId,
    name: &str,
    defs: &[CreatureLineDef],
) -> Result<Vec<CreatureLine>> {
    if defs.is_empty() {
        return Err(invalid_town(name, "needs a creature line"));
    }
    if defs.len() > MAX_LINES {
        return Err(TownCompileError::Capacity {
            faction: Some(String::from(name)),
            what: "creature lines",
            count: defs.len(),
            capacity: MAX_LINES,
        });
    }
    let mut lines: Vec<CreatureLine> = Vec::with_capacity(defs.len());
    for line_def in defs {
        let [first, upgrades @ ..] = line_def.creatures.as_slice() else {
            return Err(invalid_town(name, "a creature line is empty"));
        };
        if line_def.creatures.len() > MAX_STEPS {
            return Err(invalid_town(
                name,
                "a creature line has more than four creatures",
            ));
        }
        let base = scope.creature(first)?;
        let level = scope
            .core
            .creature(base)
            .filter(|c| c.faction == Some(faction))
            .map(|c| c.level)
            .ok_or_else(|| invalid_town(name, "a line's base is not the faction's creature"))?;
        let mut steps = alloc::vec![base];
        for key in upgrades {
            let step = scope.creature(key)?;
            let previous = steps[steps.len() - 1];
            if !scope.core.upgrades(previous).contains(&step) {
                return Err(invalid_town(
                    name,
                    "a line's step is not an upgrade of the one before",
                ));
            }
            steps.push(step);
        }
        if lines.last().is_some_and(|last| last.level > level) {
            return Err(invalid_town(name, "the lines' levels decrease"));
        }
        lines.push(CreatureLine { level, steps });
    }
    Ok(lines)
}

fn compile_town(scope: &Scope<'_>, faction: FactionId, def: &TownDef) -> Result<Entry> {
    let name = def.faction.as_str();
    let creatures = compile_lines(scope, faction, name, &def.creatures)?;
    let silo = scope.silo(&def.silo, name)?;
    let mut tavern = alloc::vec![0; scope.core.hero_classes().len()];
    scope.tavern(&def.tavern, name, &mut tavern)?;
    let guild = scope.guild(&def.guild, name)?;
    let buildings = compile_buildings(scope, name, &def.buildings, &creatures)?;
    check_roles(name, &buildings)?;
    check_names(name, &def.names)?;
    Ok(Entry {
        pack: String::from(scope.pack),
        closure: scope.closure.clone(),
        key: String::from(name),
        faction,
        moat: def.moat,
        siege_obstacles: def.siege_obstacles,
        silo,
        line_defs: def.creatures.clone(),
        creatures,
        building_defs: def.buildings.clone(),
        buildings,
        roe: def.roe,
        tavern,
        guild,
        puzzle: def.puzzle.clone(),
        names: def.names.clone(),
    })
}

/// A record's names (TWN-NAM-001; E09 design §162): none empty, none twice within the record (the
/// same text in two records stays allowed, T-43), at most [`MAX_TOWN_NAMES`] (a listed name's
/// index is a byte).
// rule: TWN-NAM-001
fn check_names(faction: &str, names: &[String]) -> Result<()> {
    if names.len() > MAX_TOWN_NAMES {
        return Err(invalid_town(faction, "its names are more than 256"));
    }
    if names.iter().any(String::is_empty) {
        return Err(invalid_town(faction, "a name is empty"));
    }
    let mut seen = BTreeSet::new();
    if !names.iter().all(|n| seen.insert(n.as_str())) {
        return Err(invalid_town(faction, "a name twice"));
    }
    Ok(())
}

/// A building's key: `[a-z0-9_]+`.
fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// A building's own checks: its key, slot and role values.
fn check_building(
    faction: &str,
    def: &BuildingDef,
    creatures: &[CreatureLine],
    slots: &mut BTreeSet<u8>,
    original_ids: &mut BTreeSet<u8>,
) -> Result<()> {
    let bad = |reason| Err(invalid_building(faction, def, reason));
    let roles = &def.roles;
    if !valid_key(&def.key) {
        return bad("a key is `[a-z0-9_]+`");
    }
    if def
        .slot
        .is_some_and(|slot| slot >= MAX_BUILDING_SLOTS || !slots.insert(slot))
    {
        return bad("a slot is below 64 and the faction's only one");
    }
    if def.original_id.is_some_and(|id| !original_ids.insert(id)) {
        return bad("an original id is the faction's only one");
    }
    if roles.hall.is_some_and(|level| !(1..=4).contains(&level)) {
        return bad("a hall level is 1 to 4");
    }
    if roles.fort.is_some_and(|level| !(1..=3).contains(&level)) {
        return bad("a fort level is 1 to 3");
    }
    let fits = |line: u8, step: u8| {
        usize::from(line)
            .checked_sub(1)
            .and_then(|i| creatures.get(i))
            .is_some_and(|l| l.step(step).is_some())
    };
    if !roles.dwelling.is_none_or(|d| fits(d.line, d.step)) {
        return bad("a dwelling's line, or its step, is not the faction's");
    }
    if !roles.horde.is_none_or(|h| fits(h.line, h.step)) {
        return bad("a horde's line, or its step, is not the faction's");
    }
    if !roles.week_of.is_none_or(|line| fits(line, 0)) {
        return bad("a week's line is not the faction's");
    }
    if !(-3..=3).contains(&roles.morale) || !(-3..=3).contains(&roles.luck) {
        return bad("morale and luck are -3 to 3");
    }
    // rule: TWN-HBL-002
    if [roles.owner_morale, roles.owner_luck]
        .iter()
        .flatten()
        .any(|n| !(1..=MAX_OWNER_BONUS).contains(n))
    {
        return bad("an owner's morale and luck are 1 to 3");
    }
    if roles
        .guild
        .is_some_and(|level| !(1..=GUILD_LEVELS).contains(&level))
    {
        return bad("a guild level is 1 to 5");
    }
    check_hero_roles(roles).map_err(|reason| invalid_building(faction, def, reason))
}

/// The values of increment 7's roles (TWN-HBL-001; E09 design §122): at most one visit role, a
/// visit's amount and experience at least 1, a Treasury's percent 1 to 100, a Cover's radius at
/// least 1, the Necromancy's basis points 1 to [`MAX_NECROMANCY_BASIS_POINTS`].
// rule: TWN-HBL-001
fn check_hero_roles(roles: &BuildingRoles) -> core::result::Result<(), &'static str> {
    if roles.visit_primary.is_some() && roles.visit_experience.is_some() {
        return Err("it has two visit roles");
    }
    if roles.visit_primary.is_some_and(|v| v.amount == 0) || roles.visit_experience == Some(0) {
        return Err("a visit gives at least 1");
    }
    if roles.treasury.is_some_and(|p| !(1..=100).contains(&p)) {
        return Err("a Treasury's percent is 1 to 100");
    }
    if roles.cover == Some(0) {
        return Err("a Cover's radius is at least 1");
    }
    if roles
        .necromancy
        .is_some_and(|n| !(1..=MAX_NECROMANCY_BASIS_POINTS).contains(&n))
    {
        return Err("a Necromancy's basis points are 1 to 10 000");
    }
    Ok(())
}

fn compile_buildings(
    scope: &Scope<'_>,
    faction: &str,
    defs: &[BuildingDef],
    creatures: &[CreatureLine],
) -> Result<Vec<Building>> {
    if defs.len() > MAX_BUILDINGS {
        return Err(invalid_town(faction, "has more than 64 buildings"));
    }
    let ids: Vec<BuildingId> = (0..defs.len()).filter_map(BuildingId::from_index).collect();
    let mut index: BTreeMap<&str, BuildingId> = BTreeMap::new();
    let mut slots = BTreeSet::new();
    let mut original_ids = BTreeSet::new();
    for (def, &id) in defs.iter().zip(&ids) {
        check_building(faction, def, creatures, &mut slots, &mut original_ids)?;
        if index.insert(def.key.as_str(), id).is_some() {
            return Err(invalid_building(
                faction,
                def,
                "a key is the faction's only one",
            ));
        }
    }
    let resolve = |def: &BuildingDef, key: &str, reason| {
        index
            .get(key)
            .copied()
            .ok_or_else(|| invalid_building(faction, def, reason))
    };
    let mut direct = Vec::with_capacity(defs.len());
    let mut forbidden = Vec::with_capacity(defs.len());
    let mut auto = Vec::with_capacity(defs.len());
    let mut required = Vec::with_capacity(defs.len());
    let mut costs = Vec::with_capacity(defs.len());
    let mut machines = Vec::with_capacity(defs.len());
    for (def, &id) in defs.iter().zip(&ids) {
        machines.push(war_machine(scope, faction, def)?);
        let mut set = BuildingSet::EMPTY;
        for key in &def.supersedes {
            set = set.with(resolve(
                def,
                key,
                "it supersedes a building the faction lacks",
            )?);
        }
        direct.push(set);
        let mut with = BuildingSet::EMPTY;
        for key in &def.auto_with {
            with = with.with(resolve(
                def,
                key,
                "it is built with a building the faction lacks",
            )?);
        }
        if with.contains(id) {
            return Err(invalid_building(faction, def, "it is built with itself"));
        }
        auto.push(with);
        let mut needs = BuildingSet::EMPTY;
        for key in &def.requires {
            needs = needs.with(resolve(
                def,
                key,
                "it requires a building the faction lacks",
            )?);
        }
        if needs.contains(id) {
            return Err(invalid_building(faction, def, "it requires itself"));
        }
        required.push(needs);
        // rule: TWN-BLD-006
        costs.push(scope.amounts(&def.cost)?.ok_or_else(|| {
            invalid_building(faction, def, "a cost names each resource once, at least 1")
        })?);
        forbidden.push(
            def.forbidden_with
                .as_deref()
                .map(|key| {
                    resolve(
                        def,
                        key,
                        "it is forbidden with a building the faction lacks",
                    )
                })
                .transpose()?,
        );
    }
    let closed = close(&ids, &direct);
    // rule: TWN-BLD-007
    let requires = close(&ids, &required);
    let mut buildings = Vec::with_capacity(defs.len());
    for (
        ((((((def, &id), &supersedes), &forbidden_with), &auto_with), &requires), cost),
        machine,
    ) in defs
        .iter()
        .zip(&ids)
        .zip(&closed)
        .zip(&forbidden)
        .zip(&auto)
        .zip(&requires)
        .zip(costs)
        .zip(machines)
    {
        if supersedes.contains(id) {
            return Err(invalid_building(
                faction,
                def,
                "it supersedes itself (a cycle)",
            ));
        }
        if requires.contains(id) {
            return Err(invalid_building(
                faction,
                def,
                "it requires itself through others (a cycle)",
            ));
        }
        if forbidden_cycle(&forbidden, id) {
            return Err(invalid_building(
                faction,
                def,
                "it is forbidden with itself (a cycle)",
            ));
        }
        buildings.push(Building {
            key: def.key.clone(),
            name: def.name.clone(),
            slot: def.slot,
            original_id: def.original_id,
            supersedes,
            forbidden_with,
            auto_with,
            requires,
            cost,
            roles: def.roles,
            war_machine: machine,
        });
    }
    Ok(buildings)
}

/// A building's war machine (TWN-TRD-001; E09 design §102): an artifact of the core with a
/// `war_machine` creature.
// rule: TWN-TRD-001
fn war_machine(
    scope: &Scope<'_>,
    faction: &str,
    def: &BuildingDef,
) -> Result<Option<ArtifactTypeId>> {
    let Some(key) = &def.war_machine else {
        return Ok(None);
    };
    let artifact = scope.artifact(key)?;
    if scope
        .core
        .artifact(artifact)
        .is_some_and(|a| a.war_machine.is_some())
    {
        Ok(Some(artifact))
    } else {
        Err(invalid_building(
            faction,
            def,
            "its war machine's artifact names no war machine creature",
        ))
    }
}

/// Each building's set closed (what it supersedes, or requires): its direct set and,
/// transitively, the direct sets of those in it.
fn close(ids: &[BuildingId], direct: &[BuildingSet]) -> Vec<BuildingSet> {
    direct
        .iter()
        .map(|&start| {
            let mut set = start;
            loop {
                let next = ids
                    .iter()
                    .zip(direct)
                    .filter(|(id, _)| set.contains(**id))
                    .fold(set, |acc, (_, d)| acc.union(*d));
                if next == set {
                    break set;
                }
                set = next;
            }
        })
        .collect()
}

/// Whether following `forbidden_with` from `start` comes back to it.
fn forbidden_cycle(forbidden: &[Option<BuildingId>], start: BuildingId) -> bool {
    let next = |b: BuildingId| forbidden.get(b.index()).copied().flatten();
    let mut current = next(start);
    for _ in 0..forbidden.len() {
        match current {
            Some(b) if b == start => return true,
            Some(b) => current = next(b),
            None => return false,
        }
    }
    false
}

/// The record's roles across its buildings: one building of each hall and fort level, one Grail,
/// one silo, at most one Shipyard, Portal of Summoning and week's building; at most
/// `MAX_TOWN_BONUSES` with a morale or luck change; each (line, step) dwelling once, the base
/// dwellings of lines 1 and 2 present (the standard start's, E18's CT-85); each (line, step)
/// horde once; at most one building of each guild level, one Library,
/// one Aurora Borealis and one Mana Vortex (TWN-GLD-001); at most one Marketplace, Artifact
/// Merchants, Freelancer's Guild, University and Transformer (TWN-TRD-001); at most one building
/// visited once, Stables, Lighthouse, Treasury, Mystic Pond and Cover of Darkness (TWN-HBL-001;
/// the Necromancy's buildings summed, any number); at most one Castle Gate (TWN-HBL-002; the
/// owner's morale and luck any number, the largest read).
fn check_roles(faction: &str, buildings: &[Building]) -> Result<()> {
    let count =
        |role: &dyn Fn(&BuildingRoles) -> bool| buildings.iter().filter(|b| role(&b.roles)).count();
    if (1..=4).any(|level| count(&|r| r.hall == Some(level)) != 1) {
        return Err(invalid_town(
            faction,
            "needs one building of each hall level 1 to 4",
        ));
    }
    if (1..=3).any(|level| count(&|r| r.fort == Some(level)) != 1) {
        return Err(invalid_town(
            faction,
            "needs one building of each fort level 1 to 3",
        ));
    }
    if count(&|r| r.grail) != 1 || count(&|r| r.silo) != 1 {
        return Err(invalid_town(
            faction,
            "needs one Grail building and one Resource Silo",
        ));
    }
    if count(&|r| r.shipyard) > 1 {
        return Err(invalid_town(faction, "has more than one Shipyard"));
    }
    if count(&|r| r.portal) > 1 || count(&|r| r.week_of.is_some()) > 1 {
        return Err(invalid_town(
            faction,
            "has more than one Portal of Summoning or week's building",
        ));
    }
    // A siege's bonuses name each such building (`h3_contracts::TownBonuses`, E09 T6b).
    if count(&|r| r.morale != 0 || r.luck != 0) > MAX_TOWN_BONUSES {
        return Err(invalid_town(
            faction,
            "has more than 8 buildings with a morale or luck change",
        ));
    }
    let mut dwellings = BTreeSet::new();
    for d in buildings.iter().filter_map(|b| b.roles.dwelling) {
        if !dwellings.insert((d.line, d.step)) {
            return Err(invalid_town(faction, "has a dwelling twice"));
        }
    }
    if !dwellings.contains(&(1, 0)) || !dwellings.contains(&(2, 0)) {
        return Err(invalid_town(
            faction,
            "needs the base dwellings of lines 1 and 2",
        ));
    }
    let mut hordes = BTreeSet::new();
    for h in buildings.iter().filter_map(|b| b.roles.horde) {
        if !hordes.insert((h.line, h.step)) {
            return Err(invalid_town(
                faction,
                "has a horde of one line and step twice",
            ));
        }
    }
    // rule: TWN-GLD-001
    if (1..=GUILD_LEVELS).any(|level| count(&|r| r.guild == Some(level)) > 1) {
        return Err(invalid_town(faction, "has two buildings of a guild level"));
    }
    if count(&|r| r.library) > 1 || count(&|r| r.aurora) > 1 || count(&|r| r.mana_vortex) > 1 {
        return Err(invalid_town(
            faction,
            "has more than one Library, Aurora Borealis or Mana Vortex",
        ));
    }
    // rule: TWN-TRD-001
    let trades: [&dyn Fn(&BuildingRoles) -> bool; 5] = [
        &|r| r.marketplace,
        &|r| r.artifact_merchants,
        &|r| r.freelancers,
        &|r| r.university,
        &|r| r.transformer,
    ];
    if trades.iter().any(|role| count(role) > 1) {
        return Err(invalid_town(
            faction,
            "has more than one Marketplace, Artifact Merchants, Freelancer's Guild, University or \
             Transformer",
        ));
    }
    // rule: TWN-HBL-001
    let heroes: [&dyn Fn(&BuildingRoles) -> bool; 6] = [
        &BuildingRoles::visited_once,
        &|r| r.stables,
        &|r| r.lighthouse,
        &|r| r.treasury.is_some(),
        &|r| r.pond,
        &|r| r.cover.is_some(),
    ];
    if heroes.iter().any(|role| count(role) > 1) {
        return Err(invalid_town(
            faction,
            "has more than one building visited once, Stables, Lighthouse, Treasury, Mystic Pond \
             or Cover of Darkness",
        ));
    }
    // rule: TWN-HBL-002
    if count(&|r| r.castle_gate) > 1 {
        return Err(invalid_town(faction, "has more than one Castle Gate"));
    }
    Ok(())
}

/// The record with its demoted Capitol's building (the parameters' key, a hall-3 building), its
/// tavern weights, which must weigh something (the draw would have nothing to weigh), and its
/// puzzle against the parameters'.
fn finish(params: &TownParams, entry: Entry) -> Result<TownRecord> {
    if entry.tavern.iter().all(|&w| w == 0) {
        return Err(invalid_town(&entry.key, "the tavern weights sum to 0"));
    }
    let puzzle = compile_puzzle(&params.puzzle, &entry.key, entry.puzzle)?;
    let capitol_demoted_to = entry
        .buildings
        .iter()
        .zip((0..MAX_BUILDINGS).filter_map(BuildingId::from_index))
        .find(|(b, _)| b.key == params.capitol_demoted_to && b.roles.hall == Some(3))
        .map(|(_, id)| id)
        .ok_or_else(|| {
            invalid_town(
                &entry.key,
                "the demoted Capitol's key is not its hall-3 building",
            )
        })?;
    Ok(TownRecord {
        faction: entry.faction,
        moat: entry.moat,
        siege_obstacles: entry.siege_obstacles,
        silo: entry.silo,
        creatures: entry.creatures,
        buildings: entry.buildings,
        capitol_demoted_to,
        roe: entry.roe,
        tavern: entry.tavern,
        guild: entry.guild,
        puzzle,
        names: entry.names,
    })
}
