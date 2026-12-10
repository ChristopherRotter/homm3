//! The committed gap-fill file (`data/gapfill.toml`): facts the installation cannot tell, each with
//! a labelled source.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// The gap-fill file shipped with the harvester.
pub const GAPFILL: &str = include_str!("../data/gapfill.toml");

/// Parsed gap-fill file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapFill {
    /// Labelled sources.
    pub source: Vec<Source>,
    /// What Armageddon's Blade added.
    pub ab: AbAdditions,
    /// RoE creatures whose level/faction differ in RoE.
    #[serde(default)]
    pub roe_creature: Vec<RoeCreature>,
    /// Classified rows that differ between the AB-era and SoD tables.
    #[serde(default)]
    pub table_change: Vec<TableChange>,
    /// Battle parameters of `base`.
    pub battle: Battle,
    /// Creature abilities (E03 T2; ADR-0012): behaviour the original hard-codes per creature.
    #[serde(default)]
    pub creature_abilities: Vec<CreatureAbilities>,
    /// Creature abilities outside battle (E08 T81b, pack format v50): the core file's
    /// `abilities_outside_battle`, whose `resource` the harvester qualifies.
    #[serde(default)]
    pub creature_abilities_outside_battle: Vec<CreatureAbilities>,
    /// Native terrains of the factions (E03 T7, BAT-TER-001).
    #[serde(default)]
    pub native_terrain: Vec<NativeTerrain>,
    /// Special battlefields (E04c T2b): their rules and their field numbers in the executable's
    /// obstacle tables, which give the obstacle types (BAT-GEO-004).
    pub battlefield: Vec<BattlefieldSpec>,
    /// War machines harvested like creatures (E03 T8).
    pub war_machines: WarMachines,
    /// Hero content (E04a T3).
    pub heroes: Heroes,
    /// Artifact facts (E04a T3b).
    pub artifacts: Artifacts,
    /// What spells do in battle beyond the executable's flags (E04b T2a).
    #[serde(default)]
    pub spells: Spells,
    /// Data quirks and their fixes (E04b T8e).
    #[serde(default)]
    pub data_quirks: DataQuirks,
    /// The town part's facts the executable's tables do not hold (E09 T5b2b2): required by the
    /// town harvest ([`crate::towns`]), optional for the rest.
    #[serde(default)]
    pub towns: Option<Towns>,
}

/// The town part's facts beside the executable's tables (E09 T5b2b2; `h3-pack-towns`' format).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Towns {
    /// The `[town_params]` the code reading gives.
    pub params: TownParams,
    /// The moat and the siege's natural obstacles by edition.
    pub moat: TownMoats,
    /// The buildings' roles (the dwellings' come from their ids).
    pub role: Vec<TownRole>,
    /// Visions for the towns (E09 T8c2).
    pub visions: TownVisions,
    /// The growth's parameters (E09 T25a, design §38).
    pub growth: TownGrowth,
    /// The town's two rows' parameter (E09 T28a, design §53).
    pub rows: TownRows,
    /// The tavern's parameter (E09 T36, design §60).
    pub tavern: TownTavern,
    /// The Thieves' Guild's parameter (E09 T39b1, design §73).
    pub guild: TownGuild,
    /// The mage guild's parameters (E09 T46, design §83).
    pub mage_guild: TownMageGuild,
    /// The trades' parameters and war machines (E09 T56, design §102).
    pub trades: TownTrades,
    /// The Mystic Pond's parameters (E09 T66, design §122).
    pub pond: TownPond,
    /// The puzzle's parameters (E09 T77a, design §142).
    pub puzzle: TownPuzzle,
    /// The Castle Gate's computer points (E09 T88, design §166).
    pub castle_gate: TownCastleGate,
}

/// What the original computer's Castle Gate jump takes of its hero's movement points (E09 T88,
/// design §166; survey `E09-last-rules.md` §5.1: `ai_hero_walk` 0x4304A3 to 0x4304C2, the points
/// less 100, at least 0), the `[town_params]`' `castle_gate_computer_points` (TWN-CGT-002).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownCastleGate {
    /// Source ids.
    pub sources: Vec<String>,
    /// The movement points the jump takes.
    pub computer_points: u32,
}

/// The puzzle map's parameters the code reading gives (E09 T77a, design §142; survey
/// `E09-travel-grail.md` §5): a tile's side, the view's shown size and its origin on the screen
/// (`puzzle_map_show` 0x41A7F0's saved and dissolved rectangle), the Grail's tile in the view
/// (`puzzle_origin` 0x4CEA70).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownPuzzle {
    /// Source ids.
    pub sources: Vec<String>,
    /// A tile's side in pixels.
    pub tile: u16,
    /// The view's shown width and height in pixels.
    pub view: [u16; 2],
    /// The view's top-left on the screen, which the pieces' positions count from.
    pub origin: [u16; 2],
    /// The Grail's column and row in the view from its origin.
    pub grail: [u8; 2],
}

/// The Mystic Pond's draw (E09 T66, design §122; survey `E09-hero-buildings.md` §4.2): the
/// resources of the table 0x63E668 in its order, by `RESTYPES.TXT` name, and the amount's bounds
/// (`new_day` 0x4C818D, 0x4C81A6).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownPond {
    /// Source ids.
    pub sources: Vec<String>,
    /// The resources in draw order, by `RESTYPES.TXT` name.
    pub resources: Vec<String>,
    /// The amount's least and most.
    pub amount: [u8; 2],
}

/// The trades' facts (E09 T56, design §102; survey `E09-trades.md` §3.1, §4, §5.3, §6.3, §6.4,
/// §7.5): the building whose war machine `blacksmith_machine_creatures` 0x642E90 gives by faction,
/// the buildings selling another faction's Blacksmith machine, and the `[town_params]` the code
/// holds (the Skeleton Transformer's table is the executable's, `skeleton_transformer_targets`
/// 0x6412FC).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownTrades {
    /// Source ids.
    pub sources: Vec<String>,
    /// The Blacksmith's id: each faction whose list holds it sells its table's machine there.
    pub blacksmith: u8,
    /// Buildings selling another faction's Blacksmith machine (the Stronghold's Ballista Yard:
    /// `town_blacksmith_buy` with faction 0).
    pub machine_of: Vec<TownMachineOf>,
    /// The Artifact Merchants' stock, a class word an entry (`h3-pack-towns`' words).
    pub merchants_stock: Vec<String>,
    /// A boat's price at a town's Shipyard, by `RESTYPES.TXT` name.
    pub boat_price: BTreeMap<String, u32>,
    /// The type of the boat a town's Shipyard builds.
    pub boat_type: u8,
    /// The University's skills by `SSTRAITS.TXT` index, in its slots' order.
    pub university_skills: Vec<usize>,
    /// Each skill's price, in gold.
    pub university_price: u32,
}

/// A building selling another faction's Blacksmith machine.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownMachineOf {
    /// Town name (as in `TownType.txt`).
    pub faction: String,
    /// The building id.
    pub building: u8,
    /// The town whose Blacksmith machine it sells.
    pub machine_of: String,
}

/// The mage guild's `[town_params]` (E09 T46, design §83; survey `E09-guild.md` §3.3, §13, §15):
/// the slots a level shows, the spell book's price in the parameters' gold, the Mana Vortex's
/// factor (the records' guild weights are `SPTRAITS.TXT`'s).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownMageGuild {
    /// Source ids.
    pub sources: Vec<String>,
    /// The slots a guild level shows, levels 1 to 5.
    pub guild_slots: [u8; 5],
    /// The spell book's price, in gold.
    pub spell_book_price: u32,
    /// What the Mana Vortex multiplies a hero's maximum spell points by.
    pub vortex_factor: u8,
}

/// The Thieves' Guild's `[town_params]` (E09 T39b1, design §73, decision 152; survey
/// `E09-tavern.md` §6, §13): the resources its rows 2 to 4 sum, by `RESTYPES.TXT`'s index (the
/// treasury's, as `thieves_guild_row_value` 0x5DEE70 reads it), written as the resources' keys.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownGuild {
    /// Source ids.
    pub sources: Vec<String>,
    /// Each row's resources by index.
    pub resources: [Vec<usize>; 3],
}

/// The tavern's `[town_params]` (E09 T36, design §60; survey `E09-tavern.md` §3): the hire's
/// price, in the parameters' gold (the records' tavern weights are `HCTRAITS.TXT`'s).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownTavern {
    /// Source ids.
    pub sources: Vec<String>,
    /// A hero's price at a tavern, in gold.
    pub hire_price: u32,
}

/// The two rows' `[town_params]` (E09 T28a, design §53; survey `E09-growth.md` §9).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownRows {
    /// Source ids.
    pub sources: Vec<String>,
    /// The most heroes a player has on the map; a garrison hero comes out only below it.
    pub most_heroes: u8,
}

/// The growth's `[town_params]` (E09 T25a, design §38; survey `E09-growth.md` §2, §4): the week's
/// creature chance and bonus, a neutral town's garrison week.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownGrowth {
    /// Source ids.
    pub sources: Vec<String>,
    /// A week of a creature: numerator and denominator.
    pub week_creature_chance: [u16; 2],
    /// What a week's creature's dwellings grow more.
    pub week_creature_bonus: u16,
    /// A neutral town's garrison week.
    pub garrison_week: TownGarrisonWeek,
}

/// A neutral town's garrison week (`h3-pack-towns`' `garrison_week`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownGarrisonWeek {
    /// The odds without and with a standing fort level.
    pub odds: [u16; 2],
    /// The draw's denominator.
    pub out_of: u16,
    /// The levels' weights.
    pub weights: Vec<u8>,
    /// The most weeks counted.
    pub weeks: u8,
    /// The upgrade's chance in 100.
    pub upgrade: u8,
}

/// Visions for the towns (TWN-VEW-003, E09 T8c2): its factor and least radius go into the
/// `[town_params]`, its creatures into their own pack's `[town_visions]`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownVisions {
    /// Source ids.
    pub sources: Vec<String>,
    /// Visions' expert factor, tiles per point of Power.
    pub factor: u8,
    /// Its least radius.
    pub min_radius: u8,
    /// The ids of the creatures that give a hero's army Visions at its expert level.
    pub creatures: Vec<u16>,
}

/// The `[town_params]` fields the tables do not hold (the level-2 dwelling's chance and the
/// neutral garrison are the executable's tables').
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownParams {
    /// Source ids.
    pub sources: Vec<String>,
    /// The resource the halls and the Grail pay, as in `RESTYPES.TXT`.
    pub gold: String,
    /// The gold a day by the highest standing hall, 1 to 4.
    pub hall_gold: [u32; 4],
    /// The gold a day more with a Grail building ever built.
    pub grail_gold: u32,
    /// The start's and a capture's reveal radius.
    pub reveal_radius: u8,
    /// The building id a demoted Capitol becomes (the City Hall).
    pub capitol_demoted_to: u8,
}

/// The moat and the natural obstacles as RoE and AB play them (the `base` and `ab` records) and
/// as SoD does (the `sod` overrides).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownMoats {
    /// Source ids.
    pub sources: Vec<String>,
    /// Every faction's under RoE and AB rules, but those of `faction`.
    pub roe_ab: TownSiege,
    /// Every faction's under SoD rules, but those of `faction`.
    pub sod: TownSiege,
    /// The factions of other values.
    #[serde(default)]
    pub faction: Vec<FactionSiege>,
}

/// A town record's siege fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownSiege {
    /// `absent`, `harmless` or `damaging`.
    pub moat: TownMoat,
    /// Natural obstacles in a walled siege.
    #[serde(default)]
    pub siege_obstacles: bool,
}

/// A moat's kind (`h3-pack-towns`' `moat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TownMoat {
    /// None (a Stronghold under RoE and AB rules).
    Absent,
    /// Slows, does not damage.
    Harmless,
    /// Damages.
    Damaging,
}

impl TownMoat {
    /// The format's word.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Harmless => "harmless",
            Self::Damaging => "damaging",
        }
    }
}

/// A faction's siege fields by edition.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionSiege {
    /// Town name (as in `TownType.txt`).
    pub faction: String,
    /// Under RoE and AB rules.
    pub roe_ab: TownSiege,
    /// Under SoD rules.
    pub sod: TownSiege,
}

/// Roles of a building of every faction or of one (`h3-pack-towns`' role fields but `dwelling`,
/// written as given; the entries of one building merge, each role once).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownRole {
    /// Source ids.
    pub sources: Vec<String>,
    /// Town name (as in `TownType.txt`), or every faction when absent.
    pub faction: Option<String>,
    /// The building id (`docs/formats/installation.md` §7.61).
    pub building: u8,
    /// The role fields and their values.
    pub roles: BTreeMap<String, toml::Value>,
}

/// Data quirks (E04b T8e; ADR-0007, amendment E04b T8e): the packs keep the executable's value,
/// and an override gated by the quirk's flag carries the fix.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataQuirks {
    /// Upgrades that get their base creature's level.
    #[serde(default)]
    pub base_level: Vec<BaseLevelFix>,
    /// Creature specialists whose specialty names another creature.
    #[serde(default)]
    pub specialty_creature: Vec<SpecialtyCreatureFix>,
    /// Hero classes whose level-up intervals are not their group's (E08 T26b).
    #[serde(default)]
    pub class_intervals: Vec<ClassIntervalsFix>,
    /// Template zone ids a generator table gives as decimals (E14 T2b; RMG-QUIRK-22, 8XM8's).
    #[serde(default)]
    pub rmg_zone_ids: Vec<RmgZoneIdsFix>,
    /// Heroes whose starting skill levels are not their kind's (E12 T4c; ADV-QUIRK-76, Uland's).
    #[serde(default)]
    pub hero_skills: Vec<HeroSkillsFix>,
}

/// A hero whose record gives a starting skill another level than every hero of its kind
/// (ADV-QUIRK-76: Uland's Advanced Wisdom): the fixed list, for a hero override gated by the
/// quirk's flag (`h3-harvest`'s `heroes`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroSkillsFix {
    /// The quirk's flag (`quirk.content.<name>`).
    pub flag: String,
    /// The quirk's id, for the override's comment.
    pub quirk: String,
    /// The hero, by name.
    pub hero: String,
    /// The fixed starting skills, in the record's order (the whole list).
    pub skills: Vec<FixedSkill>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// One starting skill of a [`HeroSkillsFix`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedSkill {
    /// The skill, by name (as in `SSTRAITS.TXT`).
    pub skill: String,
    /// Its level, 1 (Basic) to 3 (Expert).
    pub level: u8,
}

/// A template of `rmg.txt` whose connection rows give their first zone as a decimal, which
/// `c_atoi` cuts to its integer part (RMG-QUIRK-22): the fixed first zones, one per such row in row
/// order, for an override of the rmg part gated by the quirk's flag (`h3-harvest`'s `rmg`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RmgZoneIdsFix {
    /// The quirk's flag (`quirk.content.<name>`).
    pub flag: String,
    /// The quirk's id, for the override's comment.
    pub quirk: String,
    /// The template, by name (it must be in AB's table once).
    pub template: String,
    /// The fixed first zone of each such row.
    pub first_zones: Vec<i32>,
}

/// A hero class the executable leaves on the other group's intervals (ADV-QUIRK-10: the
/// Elementalist on the might classes').
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassIntervalsFix {
    /// The quirk's flag (`quirk.content.<name>`).
    pub flag: String,
    /// The quirk's id, for the override's comment.
    pub quirk: String,
    /// The class, by name.
    pub class: String,
    /// The fixed intervals, `[wisdom, school]`.
    pub intervals: [u8; 2],
    /// Source ids.
    pub sources: Vec<String>,
}

/// Upgrades whose level in the executable differs from their base creature's (BAT-QUIRK-19).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseLevelFix {
    /// The quirk's flag (`quirk.content.<name>`).
    pub flag: String,
    /// The upgrades, by singular name.
    pub creatures: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A creature specialist whose record names the wrong creature (Q-0006).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecialtyCreatureFix {
    /// The quirk's flag (`quirk.content.<name>`).
    pub flag: String,
    /// The hero, by name.
    pub hero: String,
    /// The creature the fixed specialty names, by singular name.
    pub creature: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Spell facts the executable's spell table does not hold (E04b T2a).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spells {
    /// Areas, chains and target conditions, per spell.
    #[serde(default)]
    pub targeting: Vec<SpellTargeting>,
    /// What timed spells change (E04b T3a), per spell.
    #[serde(default)]
    pub timed: Vec<SpellTimed>,
    /// Stack spells of the other effect kinds (dispel and heal, E04b T3b1b; teleport, T5a), per
    /// spell.
    #[serde(default)]
    pub other: Vec<SpellOther>,
    /// Spells that place battlefield obstacles (E04b T5a), per spell.
    #[serde(default)]
    pub obstacle: Vec<SpellObstacle>,
    /// Spells that remove the obstacle on a hex (E04b T5b), per spell.
    #[serde(default)]
    pub remove: Vec<SpellRemove>,
    /// Spells that summon a creature (E04b T6b), per spell.
    #[serde(default)]
    pub summon: Vec<SpellSummon>,
    /// What specialists in some spells add by a rule of the spell's own (E04b T3c).
    #[serde(default)]
    pub specialist: Vec<SpellSpecialist>,
    /// When some spells are useful for a helpful caster (E04b T7b2b).
    #[serde(default)]
    pub useful: Vec<SpellUseful>,
    /// The order in which the original checks a damage spell's schools for the target's
    /// protections (school names; E04b T3b1, `installation.md` §7.8, §7.10): written as the
    /// schools' `protection_rank`.
    #[serde(default)]
    pub protection_order: Vec<String>,
    /// Sources of `protection_order`.
    #[serde(default)]
    pub protection_sources: Vec<String>,
}

/// The timed effects of one spell (pack format v5, `packs/README.md`; the original's code,
/// `docs/formats/installation.md` §7.9). Target, side, mass version, mind and the war-machine
/// exclusion come from the flag word.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellTimed {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// Timed change names (`speed`, `attack_loss`, …).
    pub changes: Vec<String>,
    /// Spells (by name) whose effects a cast ends.
    #[serde(default)]
    pub counters: Vec<String>,
    /// `permanent` for spells that last the battle, `own_turn` for Frenzy.
    #[serde(default)]
    pub duration: Option<String>,
    /// Whether a cast on an affected stack applies the changes again.
    #[serde(default)]
    pub cumulative: bool,
    /// `damaged` for effects that any damage ends (Blind).
    #[serde(default)]
    pub ends: Option<String>,
    /// The mastery of the mass version without quirk Q-0011 (Forgetfulness: `expert`).
    #[serde(default)]
    pub fixed_mass: Option<String>,
    /// Creature flags a stack needs (Forgetfulness: `shooter`).
    #[serde(default)]
    pub requires: Vec<String>,
    /// Creature flags a stack may not have, besides `war_machine` from the flag word.
    #[serde(default)]
    pub excludes: Vec<String>,
    /// A stack's creature needs a maximum damage above 0 (Bless, Curse, Fortune, Misfortune,
    /// Slayer; pack format v32).
    #[serde(default)]
    pub needs_damage: bool,
    /// The rounds of `duration = "fixed"` (Berserk: 255).
    #[serde(default)]
    pub fixed_rounds: Option<u16>,
    /// `area = { inner, radius }` of an area timed spell (flag `0x80`: Berserk), copied verbatim.
    #[serde(default)]
    pub area: Option<toml::Value>,
    /// The side an area timed spell reaches (`any`, `enemy` or `own`; Berserk: `any`).
    #[serde(default)]
    pub side: Option<String>,
    /// A stack's full hit points must not exceed the cast's value (Hypnotize).
    #[serde(default)]
    pub health_limit: bool,
    /// Timed change names whose active effects keep a stack from being a target (Hypnotize:
    /// `magic_mirror`).
    #[serde(default)]
    pub refuses: Vec<String>,
    /// The effect values by mastery the original's code uses for a creature ability whose
    /// table row holds none (Disease: 2; Paralyze: Blind's Advanced 25; pack format v20).
    #[serde(default)]
    pub effect: Option<[u16; 4]>,
    /// No immunity, resistance or aura applies; after a strike, no test at all (Bind, Acid
    /// Breath; pack format v21).
    #[serde(default)]
    pub ignores_immunity: bool,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A stack spell with effects other than damage and timed changes (pack format v7,
/// `packs/README.md`; the original's code, `docs/formats/installation.md` §7.10). Target and
/// mass version come from the flag word, the side from the polarity unless given.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellOther {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// Effect kind names (`dispel`, `heal`), in order.
    pub effects: Vec<String>,
    /// The side (`own` or `enemy`) of a neutral spell.
    #[serde(default)]
    pub side: Option<String>,
    /// The mastery from which it reaches either side.
    #[serde(default)]
    pub any_side: Option<String>,
    /// A stack it is aimed at needs an active effect.
    #[serde(default)]
    pub needs_effect: bool,
    /// No immunity, resistance or aura applies.
    #[serde(default)]
    pub ignores_immunity: bool,
    /// Its dispel effect ends only positive spells' effects (Dispel Helpful Spells; v19).
    #[serde(default)]
    pub dispels_positive: bool,
    /// A cast first gives back Poison's lost hit points (Cure; v20).
    #[serde(default)]
    pub restores_health: bool,
    /// Spells (by name) whose effects alone its dispel effect ends.
    #[serde(default)]
    pub dispels: Vec<String>,
    /// Spells (by name) whose effects its dispel effect spares.
    #[serde(default)]
    pub spares: Vec<String>,
    /// The mastery from which a cast also removes every spell obstacle (Dispel: `expert`).
    #[serde(default)]
    pub clears_obstacles: Option<String>,
    /// Creature flag names a stack it reaches needs (Resurrection: `alive`; pack format v17).
    #[serde(default)]
    pub requires: Vec<String>,
    /// Creature flag names a stack it reaches may not have (Sacrifice: `undead`; v17).
    #[serde(default)]
    pub excludes: Vec<String>,
    /// The mastery from which its raise lasts after the battle (Resurrection: `advanced`; v17).
    #[serde(default)]
    pub temporary_below: Option<String>,
    /// The raise spell (by name) whose target test its sacrifice effect's target takes under
    /// quirk BAT-QUIRK-5 (Sacrifice: `Resurrection`; v17).
    #[serde(default)]
    pub tests_as: Option<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A spell that places battlefield obstacles (pack format v13, `packs/README.md`; the original's
/// code, `docs/formats/installation.md` §7.15, §7.16). The target hex comes from the flag word;
/// a random shape (v14) has none.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellObstacle {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// The obstacle kind (`wall`, `fire`, `pit`, `mine`).
    pub obstacle: String,
    /// `{ steps, hexes, random, mirrored, separate, rounds }`, copied verbatim.
    pub shape: toml::Value,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A spell that summons a stack of a creature on the caster's side (pack format v18,
/// `packs/README.md`; the original's code, `docs/formats/installation.md` §7.19). It has no
/// target, which the flag word must confirm.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellSummon {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// The original id of the creature it summons.
    pub creature: i32,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A spell that removes the obstacle on its target hex (pack format v16, `packs/README.md`; the
/// original's code, `docs/formats/installation.md` §7.15). The target hex comes from the flag
/// word (`0x100`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellRemove {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// `removes = { fire = "advanced", … }` in pack syntax, copied verbatim.
    pub removes: toml::Value,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The bonus a specialist in some spells adds to their value by a rule of the spells' own (pack
/// format v9, `packs/README.md`; the original's code, `docs/formats/installation.md` §7.12).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellSpecialist {
    /// Spell names (as in `SPTRAITS.TXT`).
    pub spells: Vec<String>,
    /// `bonus = { kind, … }` in pack syntax, copied verbatim.
    pub bonus: toml::Value,
    /// Source ids.
    pub sources: Vec<String>,
}

/// When some spells are useful on a stack for a creature that draws among useful spells (pack
/// format v24, `packs/README.md`; the original's code, `docs/formats/installation.md` §7.21).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellUseful {
    /// Spell names (as in `SPTRAITS.TXT`).
    pub spells: Vec<String>,
    /// The usefulness name (`enemy_melee`, …), copied verbatim.
    pub when: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The targeting of one spell beyond its harvested target kind (pack syntax, `packs/README.md`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellTargeting {
    /// Spell name (as in `SPTRAITS.TXT`).
    pub spell: String,
    /// `area = { inner, radius }`, copied verbatim.
    #[serde(default)]
    pub area: Option<toml::Value>,
    /// `chain = { targets, factor_bp }`, copied verbatim.
    #[serde(default)]
    pub chain: Option<toml::Value>,
    /// Creature flags a stack needs.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Creature flags a stack may not have.
    #[serde(default)]
    pub excludes: Vec<String>,
    /// The side a stack spell may be aimed at (`enemy` or `own`) when the flag word and the
    /// polarity do not give it (Chain Lightning: the original's targeting code, E04b T2e).
    #[serde(default)]
    pub side: Option<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Hero content the installation does not hold (E04a T3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heroes {
    /// Upgrades the pairing rule cannot find, as (creature, upgrade) singular names.
    pub upgrades: Vec<[String; 2]>,
    /// Source ids of `upgrades`.
    pub upgrade_sources: Vec<String>,
    /// Parameters of creature specialties.
    pub creature_specialty: CreatureSpecialty,
    /// Parameters of spell specialties (E04b T2a).
    pub spell_specialty: SpellSpecialty,
    /// Effects of skills without a value table in the executable.
    pub skill_effects: Vec<SkillEffects>,
    /// Effects added after a skill's own at each level, its value table's or `skill_effects`'
    /// (E08 T19a2b: Necromancy's `raises`).
    #[serde(default)]
    pub skill_extra: Vec<SkillEffects>,
    /// Specialty parts the executable's records cannot hold.
    #[serde(default)]
    pub specialty_extra: Vec<SpecialtyExtra>,
    /// Limits of a hero's details (E04a T4a).
    pub params: HeroParams,
    /// The resource specialty's income (specialty kind 2; E08 T81b).
    pub resource_specialty: ResourceSpecialty,
    /// The level-up's intervals by class (E08 T26b).
    pub offer_intervals: OfferIntervals,
}

/// The levels after which a level-up offers Wisdom and a magic school (E08 T26b, pack format
/// v44; HER-LVL-004): the classes the executable lists get the short intervals, every other the
/// long ones.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfferIntervals {
    /// The listed classes' intervals, `[wisdom, school]`.
    pub short: [u8; 2],
    /// Every other class's.
    pub long: [u8; 2],
    /// The listed classes, by name.
    pub short_classes: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The pack's `[hero_params]` (E04a T4a).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroParams {
    /// Lowest effective primary skills.
    pub primary_min: [u8; 4],
    /// Highest primary skill.
    pub primary_max: u8,
    /// Backpack capacity.
    pub backpack: u16,
    /// The highest spell level a hero may learn without Wisdom (E08 T19a2b).
    pub learn_level: u8,
    /// The experience of the first levels (E08 T26b).
    pub experience: Vec<u32>,
    /// The highest level (E08 T26b).
    pub max_level: u8,
    /// The skill offered on the Wisdom interval, by name (E08 T26b).
    pub wisdom: String,
    /// The skills drawn on the school interval, by name (E08 T26b).
    pub schools: Vec<String>,
    /// The most spell points a reward record leaves a hero (E08 T59).
    pub mana_ceiling: u16,
    /// The day's spell point regain without a source (E08 T81b).
    pub base_mana_regain: u16,
    /// Added to a regain grown by a skill specialty on its skill (E08 T81b).
    pub regain_specialist_bonus: u16,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The income of a resource specialty (specialty kind 2, E08 T81b): a `daily_resource` of the
/// table's resource.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceSpecialty {
    /// A day's amount of a resource from wood to gems.
    pub amount: u32,
    /// A day's gold.
    pub gold: u32,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Parameters of creature specialties (specialty kind 1).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureSpecialty {
    /// Growth per step, basis points.
    pub bp_per_step: u16,
    /// Speed bonus.
    pub speed: u8,
    /// Speed bonus for war machines.
    pub war_machine_speed: u8,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Parameters of spell specialties (specialty kind 3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellSpecialty {
    /// Growth per hero level before the division by the target's level, basis points.
    pub bp_per_level: u16,
    /// Heroes whose specialty is a fixed damage bonus for their spell instead.
    #[serde(default)]
    pub fixed: Vec<FixedSpellSpecialty>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A spell specialist with a fixed damage bonus.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedSpellSpecialty {
    /// Hero name (as in `HOTRAITS.TXT`).
    pub hero: String,
    /// Bonus in basis points.
    pub bp: u16,
}

/// The effects of one skill's levels, in pack syntax (`kind` plus parameters, no references).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillEffects {
    /// Skill name (as in `SSTRAITS.TXT`).
    pub skill: String,
    /// Basic.
    pub basic: Vec<AbilitySpec>,
    /// Advanced.
    pub advanced: Vec<AbilitySpec>,
    /// Expert.
    pub expert: Vec<AbilitySpec>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// An extra `creature_stat` effect of a hero's specialty.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecialtyExtra {
    /// Hero name (as in `HOTRAITS.TXT`).
    pub hero: String,
    /// Creature singular name (the effect applies to it and its upgrades).
    pub creature: String,
    /// Statistic (pack name).
    pub stat: String,
    /// Change.
    pub amount: i16,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The war machines the battle supports (E03 T8, BAT-WAR-001); the others (siege machines)
/// stay unharvested.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarMachines {
    /// Singular names (as in `CRTRAITS.TXT`).
    pub harvest: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// The native terrain of a faction.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeTerrain {
    /// Town name (as in `TownType.txt`).
    pub faction: String,
    /// Terrain name (as in `TERRNAME.txt`).
    pub terrain: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A special battlefield (E04c T2b; pack syntax `[[battlefield]]`, `packs/README.md`): its pack,
/// the original's field number, its rules; factions by `TownType.txt` name, schools by key.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    missing_docs,
    reason = "field names mirror the pack format (packs/README.md)"
)]
pub struct BattlefieldSpec {
    pub id: String,
    /// `base` or `sod`.
    pub pack: String,
    /// The original's special field (0 the shore, 1–9 the magic fields; the obstacle types'
    /// field bit): the battlefield has its own obstacles. None: the terrain's.
    pub field: Option<u8>,
    /// Its blocked hexes are the executable's table for two boats (no random obstacles).
    #[serde(default)]
    pub boats: bool,
    #[serde(default)]
    pub morale: Vec<FactionChangeSpec>,
    #[serde(default)]
    pub luck: Vec<FactionChangeSpec>,
    #[serde(default)]
    pub no_morale: bool,
    #[serde(default)]
    pub no_luck: bool,
    #[serde(default)]
    pub no_native: bool,
    pub max_spell_level: Option<u8>,
    #[serde(default)]
    pub no_creature_casts: bool,
    #[serde(default)]
    pub expert_schools: Vec<String>,
    #[serde(default)]
    pub expert_other_casts: bool,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A morale or luck change for the creatures of some towns.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactionChangeSpec {
    /// Town names (as in `TownType.txt`).
    pub towns: Vec<String>,
    /// The change.
    pub amount: i8,
}

/// The abilities of one creature (`packs/README.md`, "Abilities").
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureAbilities {
    /// Singular name (as in `CRTRAITS.TXT`).
    pub creature: String,
    /// The abilities, in pack order.
    pub abilities: Vec<AbilitySpec>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// One ability as written in the gap-fill file: the pack syntax, except that a referenced
/// creature is named by its singular name. The harvester turns the name into a key; the other
/// parameters are copied verbatim (the generated packs are compiled, which validates them).
#[derive(Debug, Clone, Deserialize)]
pub struct AbilitySpec {
    /// Ability kind (`hate`, `jousting`, …).
    pub kind: String,
    /// Referenced creature (`hate`), by singular name.
    #[serde(default)]
    pub creature: Option<String>,
    /// The other parameters.
    #[serde(flatten)]
    pub params: BTreeMap<String, toml::Value>,
}

/// A labelled source (docs/04-rules-and-sources.md).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Id used by entries.
    pub id: String,
    /// Source kind (`wiki`, `vcmi`, …).
    pub kind: String,
    /// Page or file and what it says, in our words.
    #[serde(rename = "ref")]
    pub reference: String,
    /// Link.
    pub url: String,
    /// Retrieval date.
    pub retrieved: String,
}

/// Artifact facts the tables do not hold (E04a T3b). Artifacts are named as in the SoD
/// `ARTRAITS.TXT`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifacts {
    /// The AB-era table's artifacts that are not RoE ones.
    pub ab: Vec<String>,
    /// Source ids for `ab`.
    pub ab_sources: Vec<String>,
    /// SoD rows that are not artifacts of the game (not harvested).
    pub unused: Vec<String>,
    /// Source ids for `unused`.
    pub unused_sources: Vec<String>,
    /// Slot kinds whose artifacts never go to the backpack (E04a T4a).
    pub no_backpack: Vec<String>,
    /// Source ids for `no_backpack`.
    pub no_backpack_sources: Vec<String>,
    /// The Grail by name (E09 T76; HER-ART-004): the artifact the dig finds and the Grail's
    /// building takes (pack flag `grail`).
    #[serde(default)]
    pub grail: Option<String>,
    /// Source ids for `grail`.
    #[serde(default)]
    pub grail_sources: Vec<String>,
    /// Artifacts that place a war machine.
    #[serde(default)]
    pub war_machines: Vec<ArtifactWarMachine>,
    /// Combination artifacts and their parts.
    #[serde(default)]
    pub combinations: Vec<Combination>,
    /// Effects beyond the executable's primary skills.
    #[serde(default)]
    pub effects: Vec<ArtifactEffects>,
    /// Artifacts with effects no epic has modelled yet.
    #[serde(default)]
    pub pending: Vec<Pending>,
}

/// An artifact that places a war machine.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactWarMachine {
    /// Artifact name.
    pub artifact: String,
    /// The war machine's singular name (`CRTRAITS.TXT`).
    pub creature: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A combination artifact.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combination {
    /// Artifact name.
    pub artifact: String,
    /// Its parts' names.
    pub parts: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Effects of one or more artifacts that share them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactEffects {
    /// Artifact names.
    pub artifacts: Vec<String>,
    /// Hero effects (`packs/README.md`); `creatures = { creature = "<name>" }` and
    /// `factions = ["<town name>", …]` are translated to keys.
    pub effects: Vec<AbilitySpec>,
    /// The secondary skill (`SSTRAITS.TXT` name) the effects need.
    #[serde(default)]
    pub needs_skill: Option<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Artifacts whose effects wait for a later epic (a note in the pack, checked for coverage).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pending {
    /// The epic that models the effects.
    pub epic: String,
    /// What waits, in a few words.
    pub what: String,
    /// Artifact names.
    pub artifacts: Vec<String>,
}

/// Content added by Armageddon's Blade.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbAdditions {
    /// Source ids.
    pub sources: Vec<String>,
    /// Town names (as in `TownType.txt`).
    pub factions: Vec<String>,
    /// Creature singular names (as in `CRTRAITS.TXT`).
    pub creatures: Vec<String>,
}

/// A RoE creature that was neutral in RoE at a different level.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoeCreature {
    /// Singular name.
    pub name: String,
    /// RoE level (1-based).
    pub level: u8,
    /// Source ids.
    pub sources: Vec<String>,
}

/// When a changed table row took effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Since {
    /// Shipped in the latest RoE/AB patches too.
    Base,
    /// SoD only.
    Sod,
}

/// A classified row difference.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableChange {
    /// Singular name.
    pub name: String,
    /// When the SoD values took effect.
    pub since: Since,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Battle parameters of `base` (written verbatim into the pack).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    missing_docs,
    reason = "field names mirror the pack format (packs/README.md)"
)]
pub struct Battle {
    pub field_width: u8,
    pub field_height: u8,
    pub side_columns: u8,
    pub army_slots: u8,
    pub damage_roll_samples: u8,
    pub attack_bonus_per_point_percent: u16,
    pub attack_bonus_cap_percent: u16,
    pub defense_reduction_per_point_permille: u16,
    pub defense_reduction_cap_permille: u16,
    pub defend_bonus_percent: u16,
    pub defend_bonus_min: u16,
    pub ranged_full_damage_distance: u8,
    pub ranged_penalty_percent: u8,
    pub melee_penalty_percent: u8,
    pub morale_dice: u8,
    pub good_morale_chances: Vec<u8>,
    pub bad_morale_chances: Vec<u8>,
    pub luck_dice: u8,
    pub good_luck_chances: Vec<u8>,
    pub war_machine_positions: Vec<[u8; 2]>,
    pub loose_formation: Vec<Vec<u8>>,
    pub tight_formation: Vec<Vec<u8>>,
    pub formation_sources: Vec<String>,
    pub tactics_zone_columns: Vec<u8>,
    pub tactics_sources: Vec<String>,
    pub surrender: Surrender,
    pub surrender_sources: Vec<String>,
    pub hero_casts_per_round: u8,
    pub magic_sources: Vec<String>,
    /// A side creates stacks only while it has fewer (BAT-MAG-037; the original's 20).
    pub side_stack_limit: u8,
    pub stack_limit_sources: Vec<String>,
}

/// The surrender price parameters of `base` (BAT-FLE-002).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surrender {
    /// The resource the price is paid in (a key of `base`).
    pub resource: String,
    /// The share of the stacks' cost, percent.
    pub cost_percent: u16,
}

impl GapFill {
    /// Parses a gap-fill file and checks that every referenced source exists and has a URL and
    /// retrieval date.
    ///
    /// # Errors
    /// Syntax errors, unknown source ids, sources without URL (an `original-data` source may
    /// name a `docs/` file instead) or date, unused sources.
    pub fn parse(text: &str) -> Result<Self, String> {
        let g: Self = toml::from_str(text).map_err(|e| format!("gapfill: {e}"))?;
        let ids: BTreeSet<&str> = g.source.iter().map(|s| s.id.as_str()).collect();
        if ids.len() != g.source.len() {
            return Err("gapfill: duplicate source id".into());
        }
        for s in &g.source {
            // Code reading is cited by the repository document that records it.
            let url = s.url.starts_with("https://")
                || (s.kind == "original-data" && s.url.starts_with("docs/"));
            if !url || s.retrieved.len() != 10 {
                return Err(format!(
                    "gapfill: source `{}` needs an https URL and a YYYY-MM-DD date",
                    s.id
                ));
            }
        }
        let mut used = BTreeSet::new();
        let refs =
            g.ab.sources
                .iter()
                .chain(g.roe_creature.iter().flat_map(|r| &r.sources))
                .chain(g.table_change.iter().flat_map(|t| &t.sources))
                .chain(&g.battle.formation_sources)
                .chain(&g.battle.tactics_sources)
                .chain(&g.battle.surrender_sources)
                .chain(&g.battle.magic_sources)
                .chain(&g.battle.stack_limit_sources)
                .chain(g.creature_abilities.iter().flat_map(|a| &a.sources))
                .chain(g.native_terrain.iter().flat_map(|n| &n.sources))
                .chain(g.battlefield.iter().flat_map(|b| &b.sources))
                .chain(&g.war_machines.sources)
                .chain(&g.heroes.upgrade_sources)
                .chain(&g.heroes.creature_specialty.sources)
                .chain(&g.heroes.spell_specialty.sources)
                .chain(&g.heroes.params.sources)
                .chain(&g.heroes.offer_intervals.sources)
                .chain(g.heroes.skill_effects.iter().flat_map(|e| &e.sources))
                .chain(g.heroes.skill_extra.iter().flat_map(|e| &e.sources))
                .chain(g.heroes.specialty_extra.iter().flat_map(|e| &e.sources))
                .chain(&g.artifacts.ab_sources)
                .chain(&g.artifacts.unused_sources)
                .chain(&g.artifacts.no_backpack_sources)
                .chain(&g.artifacts.grail_sources)
                .chain(g.artifacts.war_machines.iter().flat_map(|w| &w.sources))
                .chain(g.artifacts.combinations.iter().flat_map(|c| &c.sources))
                .chain(g.artifacts.effects.iter().flat_map(|e| &e.sources))
                .chain(g.spells.targeting.iter().flat_map(|t| &t.sources))
                .chain(g.spells.timed.iter().flat_map(|t| &t.sources))
                .chain(g.spells.other.iter().flat_map(|t| &t.sources))
                .chain(g.spells.obstacle.iter().flat_map(|t| &t.sources))
                .chain(g.spells.remove.iter().flat_map(|t| &t.sources))
                .chain(g.spells.summon.iter().flat_map(|t| &t.sources))
                .chain(g.spells.specialist.iter().flat_map(|t| &t.sources))
                .chain(g.spells.useful.iter().flat_map(|t| &t.sources))
                .chain(&g.spells.protection_sources)
                .chain(g.data_quirks.base_level.iter().flat_map(|f| &f.sources))
                .chain(
                    g.data_quirks
                        .specialty_creature
                        .iter()
                        .flat_map(|f| &f.sources),
                )
                .chain(
                    g.data_quirks
                        .class_intervals
                        .iter()
                        .flat_map(|f| &f.sources),
                )
                .chain(g.data_quirks.hero_skills.iter().flat_map(|f| &f.sources))
                .chain(g.towns.iter().flat_map(|t| {
                    t.params
                        .sources
                        .iter()
                        .chain(&t.moat.sources)
                        .chain(&t.visions.sources)
                        .chain(&t.growth.sources)
                        .chain(&t.rows.sources)
                        .chain(&t.tavern.sources)
                        .chain(&t.guild.sources)
                        .chain(&t.mage_guild.sources)
                        .chain(&t.trades.sources)
                        .chain(&t.pond.sources)
                        .chain(&t.puzzle.sources)
                        .chain(&t.castle_gate.sources)
                        .chain(t.role.iter().flat_map(|r| &r.sources))
                }));
        for r in refs {
            if !ids.contains(r.as_str()) {
                return Err(format!("gapfill: unknown source `{r}`"));
            }
            used.insert(r.as_str());
        }
        if let Some(unused) = ids.difference(&used).next() {
            return Err(format!("gapfill: source `{unused}` is not used"));
        }
        Ok(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_file_parses() {
        let g = GapFill::parse(GAPFILL).unwrap();
        assert_eq!(g.ab.factions, ["Conflux"]);
        assert_eq!(g.roe_creature.len(), 4);
        assert_eq!(
            g.battle.loose_formation.len(),
            usize::from(g.battle.army_slots)
        );
        assert_eq!(
            g.battle.tight_formation.len(),
            usize::from(g.battle.army_slots)
        );
        assert_eq!(g.artifacts.combinations.len(), 12);
        assert_eq!(g.artifacts.war_machines.len(), 4);
    }

    #[test]
    fn source_references_are_checked() {
        let unknown = GAPFILL.replace("sources = [\"wiki-cerberus\"]", "sources = [\"nope\"]");
        assert!(
            GapFill::parse(&unknown)
                .unwrap_err()
                .contains("unknown source `nope`")
        );
        let unused = GAPFILL.replace(
            "formation_sources = [\"vcmi-layouts\", \"vcmi-layouts-tight\", \"wiki-combat\"]",
            "formation_sources = [\"wiki-angel\"]",
        );
        assert!(GapFill::parse(&unused).unwrap_err().contains("not used"));
        let no_url = GAPFILL.replace("https://heroes.thelazy.net/index.php/Cerberus", "n/a");
        assert!(GapFill::parse(&no_url).unwrap_err().contains("https URL"));
        // Only code reading may cite a repository document.
        let doc = GAPFILL.replace(
            "https://heroes.thelazy.net/index.php/Cerberus",
            "docs/formats/installation.md",
        );
        assert!(GapFill::parse(&doc).unwrap_err().contains("https URL"));
        assert!(GAPFILL.contains("kind = \"original-data\"\nref"));
    }
}
