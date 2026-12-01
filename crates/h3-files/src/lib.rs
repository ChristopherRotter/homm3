//! The project's own files on disk (the user, 2026-11-09, E16 M5 T3): the packs, scenarios and
//! maps read from their folders, the battle's and the adventure's replay files (TOML) and the
//! commands' text form they hold, and a replay file's verification. The replay models are
//! `h3-sim`'s (`Replay`, the adventure's `replay::Replay`); this crate is their file form. Used by
//! the `h3` tool (`h3-cli`), the server (`h3-server`) and tests that read the golden replays.
//! Moved out of `h3-cli`'s library, which the server and the tests had used for it (E16 M0's
//! provisional edge). The adventure's files are [`adventure`] (adventure-owned, `lanes.toml`).
//!
//! Replay file format v33 (`fixtures/replays/*.toml` are examples):
//!
//! ```toml
//! [replay]
//! format = 33
//! engine = "0.1.0"
//! scenario = "skirmish"
//! seed = "7"                      # u64 as a decimal string
//! packs = [["synthetic", "0.1.0"]] # in load order (verifying passes them as the ranking, E18)
//! profile = "synthetic:faithful"
//! ruleset_hash = "0x…"             # the core ruleset's content hash
//! battle_ruleset_hash = "0x…"      # the battle part's (format 22, the content split)
//! rng = "xoshiro256starstar+splitmix64"
//! rng_version = 1
//! hash = "fnv1a64-le"
//! hash_version = 1
//! battle_state_hash_version = 15
//! checkpoint_every = 25
//!
//! [replay.options]                # the game options that differ from their defaults, by key
//! "option.synthetic.growth" = "daily"  # (E18 T4; omitted when none, no format bump): a bool,
//! "option.synthetic.guard" = 150  #   an integer or a choice's name, as the option's kind
//!
//! [setup]                         # the rest of the setup (fields default when absent)
//! terrain = "base:grass"          # the battlefield's terrain (omitted when none)
//! battlefield = "base:shore"      # the special battlefield (format 25; omitted when none)
//! anti_magic = true               # at an anti-magic garrison (format 25; omitted when not)
//! attacker_war_machines = ["base:ballista"]  # war machines per side (omitted when none)
//! tight_formation = ["defender"]  # sides in tight formation (omitted when none)
//! attacker_funds = 2000           # what a side can pay for a surrender (format 10; omitted
//!                                 #   when 0)
//! difficulty = 2                  # the game's difficulty (format 28; omitted when 0)
//! human = ["attacker"]            # the sides whose player is human (format 28; omitted when
//!                                 #   none)
//! attacker_ground = "base:shore"  # the attacking hero's own special ground (format 30; omitted
//!                                 #   when none)
//! background = 1                  # the battlefield picture's variant, 0 to 2, for viewers
//!                                 #   (format 31, CLT-Q4; omitted when not known)
//! attacker_colour = 0             # each side's player colour, 0 red to 7 pink, for viewers
//!                                 #   (format 31, CLT-Q6; omitted when not known)
//! leave_question = ["defender"]   # the sides asked at their automatic Ballista's turn
//!                                 #   (format 33, BAT-WAR-009; omitted when none)
//!
//! [setup.attacker_retreat]        # what the side's hero would lose by a retreat (format 30;
//! experience = 5000               #   omitted when nothing is known): `RetreatEntry`, each
//! artifacts = 1200                #   field omitted when 0 or false
//! tavern = true
//! wanted = false
//!
//! [setup.siege]                   # the town the battle is fought at (format 26; omitted when
//! faction = "base:castle"         #   none): `h3_pack_battle::SiegeEntry`
//! fort = "citadel"                #   none | fort | citadel | castle
//! moat = "damaging"               #   absent | harmless | damaging
//! structures = 3                  #   each omitted when 0 or false
//! escape_tunnel = true
//! morale = 1
//! luck = 0
//!
//! [[setup.obstacles]]             # the natural obstacles (format 18: pieces; omitted when none)
//! hexes = [40, 41]                #   the hexes it blocks
//! anchor = 40                     #   a removable obstacle's anchor hex (omitted when none)
//! kind = "synthetic:boulder"      #   its obstacle type (format 23; omitted when unknown)
//!
//! [setup.attacker_hero]           # the battle hero per side (format 3; omitted when none):
//! hero_type = "base:orrin"        #   the fields of `h3_pack_battle::HeroEntry`
//! attack = 2
//! defense = 2
//! power = 1
//! knowledge = 1
//! tactics = 0
//! mana = 10
//! max_mana = 10
//! melee_bp = 1000                 # damage bonuses (format 5; each omitted when 0)
//! surrender_discount_bp = 4000    # surrender discount (format 10; omitted when 0)
//! sex = "female"                  # where its map gave it one, for viewers (format 31, CLT-Q6;
//!                                 #   omitted when the hero type's own)
//!
//! [setup.attacker_hero.ballista]  # the side commands its Ballista (format 6; omitted when not):
//! level = 1                       #   `h3_pack_battle::BallistaEntry` (the Artillery level:
//! shots = 1                       #   format 29)
//! double_damage_chance_bp = 5000
//!
//! [setup.attacker_hero.tent]      # the side commands its First Aid Tent (format 7; omitted
//! heal_bonus_bp = 10000           #   when not): `h3_pack_battle::TentEntry`
//!
//! [[setup.attacker_hero.effects]] # its battle effects (format 4; omitted when none):
//! kind = "morale"                 #   `h3_pack_battle::EffectEntry` (`no_retreat` format 9,
//! amount = 1                      #   `stack_stat` format 11, `regeneration`,
//!                                 #   `no_range_penalty`, `shoot_when_adjacent` format 12,
//!                                 #   `alignment_group` format 13)
//! affects = "own"
//!
//! [[attacker]]                    # the setup, by creature key
//! slot = 0
//! creature = "synthetic:spearman"
//! count = 30
//!
//! commands = ["A move 45", "D attack 3 57", "A shoot 4 120", "A wait", "D defend", "A heal 2",
//!             "A end-tactics", "D retreat", "A surrender"]  # tactics: move places, wait passes
//! checkpoints = ["0x…"]           # state hash after every `checkpoint_every` commands
//!
//! [result]
//! winner = "attacker"             # attacker | defender | draw | none (undecided) |
//!                                 # attacker-retreated | defender-surrendered | … (format 9)
//! final_hash = "0x…"
//! ```
//!
//! A scenario file (`h3_pack_battle::parse_scenario`'s format) may also choose its ruleset's
//! setup in its `[scenario]` table (E18 T4), read here and taken out before the battle adapter
//! parses the rest ([`load_scenario`]); a file without them loads as before, its `packs` order
//! no ranking:
//!
//! ```toml
//! [scenario]
//! ranking = ["ext-b", "ext-a"]     # pack ids, the later applied last (ADR-0031 point 2)
//!
//! [scenario.options]               # game options by key, typed as the option's kind
//! "option.ext-a.stack_experience" = true
//! ```
//!
//! A pack directory holds `core.toml`, and optionally `options.toml` (its game options,
//! `h3_pack::parse_options`) and `battle.toml`; the loaders compile the core once from a
//! `RulesetSetup` and the parts on it.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_battle::{CastTarget, Command, Hex, StackId};
use h3_content::{
    ContentKey, ContentPack, CreatureTypeId, OptionValue, Ruleset, RulesetSetup, SpellId,
};
use h3_content_battle::BattleRuleset;
use h3_contracts::{Army, ArmyStack, BattleHero, BattleResult, BattleSetup, BattleSide};
use h3_kernel::{Rng, StreamId};
use h3_pack::PackError;
use h3_pack_battle::{
    BattlePackError, HeroEntry, ObstacleEntry, RetreatEntry, ScenarioDef, SiegeEntry,
};
use h3_sim::{Replay, ReplayError, ReplayHeader};
use serde::{Deserialize, Serialize};

pub mod adventure;

/// Errors of the files' reading, parsing and verification.
#[derive(Debug)]
pub enum FileError {
    /// File system error.
    Io(PathBuf, std::io::Error),
    /// Pack or scenario error.
    Pack(PathBuf, BattlePackError),
    /// The replay file is malformed.
    Format(String),
    /// The replay does not verify.
    Replay(ReplayError),
    /// The setup does not start a battle.
    Setup(h3_battle::SetupError),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(p, e) => write!(f, "{}: {e}", p.display()),
            Self::Pack(p, e) => write!(f, "{}: {e}", p.display()),
            Self::Format(e) => write!(f, "replay format: {e}"),
            Self::Replay(e) => write!(f, "{e}"),
            Self::Setup(e) => write!(f, "setup: {e}"),
        }
    }
}

impl std::error::Error for FileError {}

fn read(path: &Path) -> Result<String, FileError> {
    std::fs::read_to_string(path).map_err(|e| FileError::Io(path.to_path_buf(), e))
}

/// A file's text, or `""` when it does not exist (a pack's optional files).
fn read_optional(path: &Path) -> Result<String, FileError> {
    if path.is_file() {
        read(path)
    } else {
        Ok(String::new())
    }
}

/// A pack's core definitions: its `core.toml` with the game options of its `options.toml` (`""`
/// when it has none; E18 T4).
pub(crate) fn core_pack(core: &str, options: &str) -> Result<ContentPack, PackError> {
    let mut pack = h3_pack::parse_pack(core)?;
    pack.options = h3_pack::parse_options(options)?;
    Ok(pack)
}

/// Loads `<packs_dir>/<id>/core.toml` and, where they exist, `<id>/options.toml` and
/// `<id>/battle.toml` for each id and compiles them with `profile` (no ranking, every option at
/// its default): [`load_ruleset_setup`] with `RulesetSetup::new(profile)`. Ids come from scenario
/// and replay files, so they must be valid pack ids (no paths).
pub fn load_ruleset(
    packs_dir: &Path,
    ids: &[String],
    profile: &str,
) -> Result<BattleRuleset, FileError> {
    load_ruleset_setup(packs_dir, ids, &RulesetSetup::new(profile))
}

/// Like [`load_ruleset`] with a game's ruleset `setup` (E18 T4): the core compiled once from the
/// packs' core and options files with the setup's profile, ranking and options, then the battle
/// part on it.
pub fn load_ruleset_setup(
    packs_dir: &Path,
    ids: &[String],
    setup: &RulesetSetup,
) -> Result<BattleRuleset, FileError> {
    let mut texts = Vec::new();
    for id in ids {
        ContentKey::new(id, "pack")
            .map_err(|_| FileError::Format(format!("invalid pack id `{id}`")))?;
        let dir = packs_dir.join(id);
        let battle = read_optional(&dir.join("battle.toml"))?;
        let core = read(&dir.join("core.toml"))?;
        texts.push([core, read_optional(&dir.join("options.toml"))?, battle]);
    }
    compile_battle(&texts, setup).map_err(|e| FileError::Pack(packs_dir.to_path_buf(), e))
}

/// Compiles `[core.toml, options.toml, battle.toml]` texts with `setup`: the core ruleset, then
/// the battle part on it (what `h3_pack_battle::compile` does with a profile alone).
fn compile_battle(
    texts: &[[String; 3]],
    setup: &RulesetSetup,
) -> Result<BattleRuleset, BattlePackError> {
    let core_packs = texts
        .iter()
        .map(|[core, options, _]| core_pack(core, options))
        .collect::<Result<Vec<_>, _>>()?;
    let battle_packs = core_packs
        .iter()
        .zip(texts)
        .map(|(core, [_, _, battle])| h3_pack_battle::parse_battle(&core.manifest, battle))
        .collect::<Result<Vec<_>, _>>()?;
    let core = Arc::new(Ruleset::compile_setup(&core_packs, setup)?);
    Ok(BattleRuleset::compile(core, &battle_packs)?)
}

/// A game option's value in a file (E18 T4): a TOML bool, integer or string (a choice's name),
/// as the option's kind takes it ([`OptionValue`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum OptionEntry {
    Bool(bool),
    Int(i64),
    Choice(String),
}

/// The options of a header or a setup as a file's table, by key.
pub(crate) fn option_entries(options: &[(String, OptionValue)]) -> BTreeMap<String, OptionEntry> {
    options
        .iter()
        .map(|(key, value)| {
            let entry = match value {
                OptionValue::Bool(on) => OptionEntry::Bool(*on),
                OptionValue::Int(v) => OptionEntry::Int(*v),
                OptionValue::Choice(name) => OptionEntry::Choice(name.clone()),
            };
            (key.clone(), entry)
        })
        .collect()
}

/// A file's options table as (key, value), in key order.
pub(crate) fn option_values(entries: &BTreeMap<String, OptionEntry>) -> Vec<(String, OptionValue)> {
    entries
        .iter()
        .map(|(key, entry)| {
            let value = match entry {
                OptionEntry::Bool(on) => OptionValue::Bool(*on),
                OptionEntry::Int(v) => OptionValue::Int(*v),
                OptionEntry::Choice(name) => OptionValue::Choice(name.clone()),
            };
            (key.clone(), value)
        })
        .collect()
}

/// The ruleset choices a scenario file may give in its `[scenario]` table beside the battle
/// adapter's fields (E18 T4): an explicit `ranking` and the game `options`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioRules {
    #[serde(default)]
    ranking: Vec<String>,
    #[serde(default)]
    options: BTreeMap<String, OptionEntry>,
}

/// Takes `ranking` and `options` out of a scenario file's `[scenario]` table: the choices and the
/// text the battle adapter parses, the file itself when it has neither (or is no TOML document
/// with a `[scenario]` table: the adapter reports that).
fn scenario_rules(text: &str) -> Result<(ScenarioRules, Cow<'_, str>), String> {
    let mut doc = text.parse::<toml::Table>().unwrap_or_default();
    let mut rules = toml::Table::new();
    if let Some(toml::Value::Table(scenario)) = doc.get_mut("scenario") {
        for key in ["ranking", "options"] {
            if let Some(value) = scenario.remove(key) {
                rules.insert(key.to_owned(), value);
            }
        }
    }
    if rules.is_empty() {
        return Ok((ScenarioRules::default(), Cow::Borrowed(text)));
    }
    let rules: ScenarioRules = rules
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string())?;
    Ok((rules, Cow::Owned(doc.to_string())))
}

/// Loads a scenario file, its packs and its setup. A scenario with `random_obstacles` gets
/// obstacles generated for its terrain from stream `OBSTACLES` of `seed` (BAT-GEO-004). Its
/// `[scenario]` table may rank the packs (`ranking`, pack ids, the later applied last) and choose
/// game options (`[scenario.options]`, by key; E18 T4): the ruleset is compiled with them, the
/// listed `packs` order is no ranking.
pub fn load_scenario(
    path: &Path,
    packs_dir: &Path,
    seed: u64,
) -> Result<(ScenarioDef, BattleRuleset, BattleSetup), FileError> {
    let text = read(path)?;
    let (rules, text) = scenario_rules(&text)
        .map_err(|e| FileError::Pack(path.to_path_buf(), BattlePackError::Syntax(e)))?;
    let def = h3_pack_battle::parse_scenario(&text)
        .map_err(|e| FileError::Pack(path.to_path_buf(), e))?;
    let setup = RulesetSetup::new(def.profile.as_str())
        .with_ranking(rules.ranking)
        .with_options(option_values(&rules.options));
    let ruleset = load_ruleset_setup(packs_dir, &def.packs, &setup)?;
    let mut setup = def
        .resolve(&ruleset)
        .map_err(|e| FileError::Pack(path.to_path_buf(), e))?;
    if def.random_obstacles {
        let mut rng = Rng::for_stream(seed, StreamId::OBSTACLES);
        setup.obstacles = h3_battle::generate_setup_obstacles(&ruleset, &setup, &mut rng);
    }
    Ok((def, ruleset, setup))
}

// ------------------------------------------------------------------ replay file format

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayFile {
    replay: Meta,
    #[serde(default)]
    setup: SetupEntry,
    attacker: Vec<StackEntry>,
    defender: Vec<StackEntry>,
    commands: Vec<String>,
    checkpoints: Vec<String>,
    result: ResultEntry,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    format: u32,
    engine: String,
    scenario: String,
    seed: String,
    packs: Vec<[String; 2]>,
    profile: String,
    /// The game options that differ from their defaults, by key (E18 T4); written only when
    /// there are some, absent: none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    options: BTreeMap<String, OptionEntry>,
    ruleset_hash: String,
    battle_ruleset_hash: String,
    rng: String,
    rng_version: u32,
    hash: String,
    hash_version: u32,
    battle_state_hash_version: u32,
    checkpoint_every: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SetupEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terrain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    battlefield: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    anti_magic: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attacker_war_machines: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    defender_war_machines: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tight_formation: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    attacker_funds: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    defender_funds: u32,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    difficulty: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    human: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attacker_ground: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    background: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attacker_colour: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    defender_colour: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    leave_question: Vec<String>,
    // Tables last: TOML writes values before tables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    siege: Option<SiegeEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    obstacles: Vec<ObstacleEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attacker_hero: Option<HeroEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    defender_hero: Option<HeroEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attacker_retreat: Option<RetreatEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    defender_retreat: Option<RetreatEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StackEntry {
    slot: u8,
    creature: String,
    count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultEntry {
    winner: String,
    final_hash: String,
}

fn hex64(v: u64) -> String {
    format!("{v:#018x}")
}

fn parse_hex64(s: &str) -> Result<u64, FileError> {
    s.strip_prefix("0x")
        .and_then(|h| u64::from_str_radix(h, 16).ok())
        .ok_or_else(|| FileError::Format(format!("`{s}` is not a 0x-prefixed 64-bit hex value")))
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn side_letter(side: BattleSide) -> &'static str {
    match side {
        BattleSide::Attacker => "A",
        BattleSide::Defender => "D",
    }
}

/// Text form of one replay command: `"<A|D> move <hex>"`, `"<A|D> attack <stack> <hex>"`,
/// `"<A|D> shoot <stack> <hex>"`, `"<A|D> wait"`, `"<A|D> defend"`, `"<A|D> heal <stack>"`
/// (format 7), `"<A|D> end-tactics"` (format 8), `"<A|D> retreat"` (format 9),
/// `"<A|D> surrender"` (format 10), `"<A|D> cast <spell> none"`, `"<A|D> cast <spell> stack
/// <stack>"` and `"<A|D> cast <spell> hex <hex>"` with the spell's handle (format 14), and a
/// second target after the first, `"<A|D> cast <spell> stack <stack> hex <hex>"` (Teleport,
/// format 17), and a stack's cast, `"<A|D> creature-cast stack <stack>"` (or `none`, `hex <hex>`;
/// format 19), and a wall shot, `"<A|D> shoot-wall <part>"` (format 27), and the automatic
/// Ballista's own turn, `"<A|D> automatic"` (`"<A|D> automatic ask-no-more"` with the question's
/// Cancel; format 33, BAT-WAR-009).
pub fn format_command(side: BattleSide, command: Command) -> String {
    let s = side_letter(side);
    let text = |t| match t {
        CastTarget::None => "none".to_owned(),
        CastTarget::Stack(id) => format!("stack {}", id.0),
        CastTarget::Hex(h) => format!("hex {}", h.0),
    };
    match command {
        Command::Move { to } => format!("{s} move {}", to.0),
        Command::Attack { target, from } => format!("{s} attack {} {}", target.0, from.0),
        Command::Shoot { target, at } => format!("{s} shoot {} {}", target.0, at.0),
        Command::Wait => format!("{s} wait"),
        Command::Defend => format!("{s} defend"),
        Command::Heal { target } => format!("{s} heal {}", target.0),
        Command::EndTactics => format!("{s} end-tactics"),
        Command::Retreat => format!("{s} retreat"),
        Command::Surrender => format!("{s} surrender"),
        Command::Cast {
            spell,
            target,
            second,
        } => {
            let second = match second {
                CastTarget::None => String::new(),
                other => format!(" {}", text(other)),
            };
            format!("{s} cast {} {}{second}", spell.raw(), text(target))
        }
        Command::CreatureCast { target } => format!("{s} creature-cast {}", text(target)),
        Command::ShootWall { part } => format!("{s} shoot-wall {part}"),
        Command::Automatic { ask_no_more: false } => format!("{s} automatic"),
        Command::Automatic { ask_no_more: true } => format!("{s} automatic ask-no-more"),
    }
}

/// Parses the text form produced by [`format_command`].
pub fn parse_command(text: &str) -> Result<(BattleSide, Command), FileError> {
    let bad = || FileError::Format(format!("bad command `{text}`"));
    let parts: Vec<&str> = text.split_whitespace().collect();
    let side = match parts.first() {
        Some(&"A") => BattleSide::Attacker,
        Some(&"D") => BattleSide::Defender,
        _ => return Err(bad()),
    };
    let num = |i: usize| {
        parts
            .get(i)
            .and_then(|p| p.parse::<u8>().ok())
            .ok_or_else(bad)
    };
    let target = |i: usize| match parts.get(i).copied() {
        Some("stack") => Ok(CastTarget::Stack(StackId(num(i + 1)?))),
        Some("hex") => Ok(CastTarget::Hex(Hex(num(i + 1)?))),
        _ => Err(bad()),
    };
    let command = match (parts.get(1).copied(), parts.len()) {
        (Some("move"), 3) => Command::Move { to: Hex(num(2)?) },
        (Some("attack"), 4) => Command::Attack {
            target: StackId(num(2)?),
            from: Hex(num(3)?),
        },
        (Some("shoot"), 4) => Command::Shoot {
            target: StackId(num(2)?),
            at: Hex(num(3)?),
        },
        (Some("wait"), 2) => Command::Wait,
        (Some("defend"), 2) => Command::Defend,
        (Some("heal"), 3) => Command::Heal {
            target: StackId(num(2)?),
        },
        (Some("end-tactics"), 2) => Command::EndTactics,
        (Some("retreat"), 2) => Command::Retreat,
        (Some("surrender"), 2) => Command::Surrender,
        (Some("cast"), 4 | 5 | 7) => {
            let spell = parts
                .get(2)
                .and_then(|p| p.parse::<u16>().ok())
                .map(SpellId::from_raw)
                .ok_or_else(bad)?;
            let (target, second) = match (parts.get(3).copied(), parts.len()) {
                (Some("none"), 4) => (CastTarget::None, CastTarget::None),
                (_, 5) => (target(3)?, CastTarget::None),
                _ => (target(3)?, target(5)?),
            };
            Command::Cast {
                spell,
                target,
                second,
            }
        }
        (Some("creature-cast"), 3) if parts.get(2) == Some(&"none") => Command::CreatureCast {
            target: CastTarget::None,
        },
        (Some("creature-cast"), 4) => Command::CreatureCast { target: target(2)? },
        (Some("shoot-wall"), 3) => Command::ShootWall { part: num(2)? },
        (Some("automatic"), 2) => Command::Automatic { ask_no_more: false },
        (Some("automatic"), 3) if parts.get(2) == Some(&"ask-no-more") => {
            Command::Automatic { ask_no_more: true }
        }
        _ => return Err(bad()),
    };
    Ok((side, command))
}

/// The `winner` text of a result: the winning side, `draw`, the side that retreated or
/// surrendered (`attacker-retreated`, …, format 9), or `none` (undecided).
pub fn result_text(r: Option<BattleResult>) -> &'static str {
    match r {
        Some(BattleResult::Victory(BattleSide::Attacker)) => "attacker",
        Some(BattleResult::Victory(BattleSide::Defender)) => "defender",
        Some(BattleResult::Draw) => "draw",
        Some(BattleResult::Retreat(BattleSide::Attacker)) => "attacker-retreated",
        Some(BattleResult::Retreat(BattleSide::Defender)) => "defender-retreated",
        Some(BattleResult::Surrender(BattleSide::Attacker)) => "attacker-surrendered",
        Some(BattleResult::Surrender(BattleSide::Defender)) => "defender-surrendered",
        None => "none",
    }
}

fn parse_result(s: &str) -> Result<Option<BattleResult>, FileError> {
    match s {
        "attacker" => Ok(Some(BattleResult::Victory(BattleSide::Attacker))),
        "defender" => Ok(Some(BattleResult::Victory(BattleSide::Defender))),
        "draw" => Ok(Some(BattleResult::Draw)),
        "attacker-retreated" => Ok(Some(BattleResult::Retreat(BattleSide::Attacker))),
        "defender-retreated" => Ok(Some(BattleResult::Retreat(BattleSide::Defender))),
        "attacker-surrendered" => Ok(Some(BattleResult::Surrender(BattleSide::Attacker))),
        "defender-surrendered" => Ok(Some(BattleResult::Surrender(BattleSide::Defender))),
        "none" => Ok(None),
        other => Err(FileError::Format(format!("bad winner `{other}`"))),
    }
}

/// Serialises a replay to TOML.
pub fn replay_to_toml(
    replay: &Replay,
    scenario: &str,
    ruleset: &BattleRuleset,
) -> Result<String, FileError> {
    let stacks = |army: &Army| -> Vec<StackEntry> {
        army.stacks
            .iter()
            .map(|s| StackEntry {
                slot: s.slot,
                creature: ruleset
                    .creature_key(s.creature)
                    .map(|k| k.as_str().to_owned())
                    .unwrap_or_default(),
                count: s.count,
            })
            .collect()
    };
    let keys = |machines: &[CreatureTypeId]| -> Vec<String> {
        machines
            .iter()
            .map(|&c| {
                ruleset
                    .creature_key(c)
                    .map(|k| k.as_str().to_owned())
                    .unwrap_or_default()
            })
            .collect()
    };
    let hero = |hero: &Option<BattleHero>| -> Result<Option<HeroEntry>, FileError> {
        hero.as_ref()
            .map(|h| HeroEntry::of(h, ruleset))
            .transpose()
            .map_err(|e| FileError::Format(e.to_string()))
    };
    let h = &replay.header;
    let file = ReplayFile {
        replay: Meta {
            format: h.format_version,
            engine: h.engine_version.clone(),
            scenario: scenario.to_owned(),
            seed: replay.seed.to_string(),
            packs: h
                .packs
                .iter()
                .map(|(id, v)| [id.clone(), v.clone()])
                .collect(),
            profile: h.profile.clone(),
            options: option_entries(&h.options),
            ruleset_hash: hex64(h.ruleset_hash),
            battle_ruleset_hash: hex64(h.battle_ruleset_hash),
            rng: h.rng_algorithm.clone(),
            rng_version: h.rng_version,
            hash: h.hash_algorithm.clone(),
            hash_version: h.hash_version,
            battle_state_hash_version: h.battle_state_hash_version,
            checkpoint_every: replay.checkpoint_every,
        },
        setup: SetupEntry {
            obstacles: replay
                .setup
                .obstacles
                .iter()
                .map(ObstacleEntry::of)
                .collect(),
            terrain: replay
                .setup
                .terrain
                .and_then(|t| ruleset.terrains().get(t.index()))
                .map(|t| t.key.as_str().to_owned()),
            battlefield: replay
                .setup
                .battlefield
                .as_ref()
                .map(|k| k.as_str().to_owned()),
            anti_magic: replay.setup.anti_magic,
            siege: replay
                .setup
                .siege
                .as_ref()
                .map(|s| SiegeEntry::of(s, ruleset))
                .transpose()
                .map_err(|e| FileError::Format(e.to_string()))?,
            attacker_war_machines: keys(&replay.setup.war_machines[0]),
            defender_war_machines: keys(&replay.setup.war_machines[1]),
            tight_formation: h3_pack_battle::tight_sides(replay.setup.formations),
            attacker_funds: replay.setup.funds[0],
            defender_funds: replay.setup.funds[1],
            difficulty: replay.setup.difficulty,
            human: h3_pack_battle::side_names(replay.setup.human),
            attacker_ground: replay
                .setup
                .attacker_ground
                .as_ref()
                .map(|k| k.as_str().to_owned()),
            background: replay.setup.background,
            attacker_colour: replay.setup.colours[0],
            defender_colour: replay.setup.colours[1],
            leave_question: h3_pack_battle::side_names(replay.setup.leave_question),
            attacker_hero: hero(&replay.setup.heroes[0])?,
            defender_hero: hero(&replay.setup.heroes[1])?,
            attacker_retreat: RetreatEntry::of(replay.setup.retreat[0]),
            defender_retreat: RetreatEntry::of(replay.setup.retreat[1]),
        },
        attacker: stacks(&replay.setup.attacker),
        defender: stacks(&replay.setup.defender),
        commands: replay
            .commands
            .iter()
            .map(|(s, c)| format_command(*s, *c))
            .collect(),
        checkpoints: replay.checkpoints.iter().map(|h| hex64(*h)).collect(),
        result: ResultEntry {
            winner: result_text(replay.result).to_owned(),
            final_hash: hex64(replay.final_hash),
        },
    };
    toml::to_string_pretty(&file).map_err(|e| FileError::Format(e.to_string()))
}

/// A replay file parsed from TOML, before its ruleset is loaded.
#[derive(Debug)]
pub struct ReplayDoc {
    file: ReplayFile,
}

impl ReplayDoc {
    /// Parses TOML.
    pub fn parse(text: &str) -> Result<Self, FileError> {
        toml::from_str(text)
            .map(|file| Self { file })
            .map_err(|e| FileError::Format(e.to_string()))
    }

    /// Pack ids the replay needs, in load order.
    pub fn pack_ids(&self) -> Vec<String> {
        self.file
            .replay
            .packs
            .iter()
            .map(|[id, _]| id.clone())
            .collect()
    }

    /// The profile key.
    pub fn profile(&self) -> &str {
        &self.file.replay.profile
    }

    /// The game options the replay records (those that differ from their defaults), in key
    /// order (E18 T4).
    pub fn options(&self) -> Vec<(String, OptionValue)> {
        option_values(&self.file.replay.options)
    }

    /// The ruleset setup the replay was recorded with (E18 T4): its profile, its packs' load
    /// order as the ranking (which reproduces it) and its options.
    pub fn setup(&self) -> RulesetSetup {
        RulesetSetup::new(self.profile())
            .with_ranking(self.pack_ids())
            .with_options(self.options())
    }

    /// The scenario id.
    pub fn scenario(&self) -> &str {
        &self.file.replay.scenario
    }

    /// Converts into a [`Replay`], resolving creature keys against `ruleset`.
    pub fn into_replay(self, ruleset: &BattleRuleset) -> Result<Replay, FileError> {
        let f = self.file;
        let m = f.replay;
        let army = |entries: &[StackEntry]| -> Result<Army, FileError> {
            let stacks = entries
                .iter()
                .map(|e| {
                    let creature = ruleset.creature_by_key(&e.creature).ok_or_else(|| {
                        FileError::Format(format!("unknown creature `{}`", e.creature))
                    })?;
                    Ok(ArmyStack {
                        slot: e.slot,
                        creature,
                        count: e.count,
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?;
            Ok(Army { stacks })
        };
        let machines = |keys: &[String]| -> Result<Vec<CreatureTypeId>, FileError> {
            keys.iter()
                .map(|k| {
                    ruleset
                        .creature_by_key(k)
                        .ok_or_else(|| FileError::Format(format!("unknown creature `{k}`")))
                })
                .collect()
        };
        let hero = |entry: Option<&HeroEntry>| -> Result<Option<BattleHero>, FileError> {
            entry
                .map(|e| e.resolve(ruleset))
                .transpose()
                .map_err(|e| FileError::Format(e.to_string()))
        };
        let header = ReplayHeader {
            format_version: m.format,
            engine_version: m.engine,
            packs: m.packs.into_iter().map(|[id, v]| (id, v)).collect(),
            profile: m.profile,
            options: option_values(&m.options),
            ruleset_hash: parse_hex64(&m.ruleset_hash)?,
            battle_ruleset_hash: parse_hex64(&m.battle_ruleset_hash)?,
            rng_algorithm: m.rng,
            rng_version: m.rng_version,
            hash_algorithm: m.hash,
            hash_version: m.hash_version,
            battle_state_hash_version: m.battle_state_hash_version,
        };
        Ok(Replay {
            header,
            seed: m
                .seed
                .parse()
                .map_err(|_| FileError::Format(format!("bad seed `{}`", m.seed)))?,
            setup: BattleSetup {
                attacker: army(&f.attacker)?,
                defender: army(&f.defender)?,
                obstacles: f
                    .setup
                    .obstacles
                    .iter()
                    .map(ObstacleEntry::to_obstacle)
                    .collect::<Result<_, _>>()
                    .map_err(|e| FileError::Format(e.to_string()))?,
                heroes: [
                    hero(f.setup.attacker_hero.as_ref())?,
                    hero(f.setup.defender_hero.as_ref())?,
                ],
                terrain: f
                    .setup
                    .terrain
                    .as_ref()
                    .map(|t| {
                        ruleset
                            .terrain_by_key(t)
                            .ok_or_else(|| FileError::Format(format!("unknown terrain `{t}`")))
                    })
                    .transpose()?,
                battlefield: f
                    .setup
                    .battlefield
                    .as_deref()
                    .map(ContentKey::parse)
                    .transpose()
                    .map_err(|e| FileError::Format(e.to_string()))?,
                anti_magic: f.setup.anti_magic,
                // No bank battle reaches a battle replay or a scenario yet: the key is the battle lane's
                // to add when one first needs it (E08 increment 13's design note §13).
                creature_bank: false,
                siege: f
                    .setup
                    .siege
                    .as_ref()
                    .map(|s| s.to_siege(ruleset))
                    .transpose()
                    .map_err(|e| FileError::Format(e.to_string()))?,
                war_machines: [
                    machines(&f.setup.attacker_war_machines)?,
                    machines(&f.setup.defender_war_machines)?,
                ],
                formations: h3_pack_battle::formations(&f.setup.tight_formation)
                    .map_err(|e| FileError::Format(e.to_string()))?,
                funds: [f.setup.attacker_funds, f.setup.defender_funds],
                difficulty: f.setup.difficulty,
                human: h3_pack_battle::parse_sides(&f.setup.human)
                    .map_err(|e| FileError::Format(e.to_string()))?,
                retreat: [
                    RetreatEntry::facts(f.setup.attacker_retreat),
                    RetreatEntry::facts(f.setup.defender_retreat),
                ],
                attacker_ground: f
                    .setup
                    .attacker_ground
                    .as_deref()
                    .map(ContentKey::parse)
                    .transpose()
                    .map_err(|e| FileError::Format(e.to_string()))?,
                background: f.setup.background,
                colours: [f.setup.attacker_colour, f.setup.defender_colour],
                leave_question: h3_pack_battle::parse_sides(&f.setup.leave_question)
                    .map_err(|e| FileError::Format(e.to_string()))?,
            },
            commands: f
                .commands
                .iter()
                .map(|c| parse_command(c))
                .collect::<Result<_, _>>()?,
            checkpoint_every: m.checkpoint_every,
            checkpoints: f
                .checkpoints
                .iter()
                .map(|h| parse_hex64(h))
                .collect::<Result<_, _>>()?,
            final_hash: parse_hex64(&f.result.final_hash)?,
            result: parse_result(&f.result.winner)?,
        })
    }
}

/// Result of verifying a replay file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// Scenario id.
    pub scenario: String,
    /// Number of commands.
    pub commands: usize,
    /// Final state hash.
    pub final_hash: u64,
}

/// Loads a replay file, its packs from `packs_dir` with the setup it records
/// ([`ReplayDoc::setup`]: its load order and options), and verifies it.
pub fn verify_file(path: &Path, packs_dir: &Path) -> Result<Verified, FileError> {
    let doc = ReplayDoc::parse(&read(path)?)?;
    let ruleset = load_ruleset_setup(packs_dir, &doc.pack_ids(), &doc.setup())?;
    let scenario = doc.scenario().to_owned();
    let replay = doc.into_replay(&ruleset)?;
    replay.verify(&ruleset).map_err(FileError::Replay)?;
    Ok(Verified {
        scenario,
        commands: replay.commands.len(),
        final_hash: replay.final_hash,
    })
}

/// A temporary folder for a test's files, removed at the end of the test.
#[cfg(test)]
pub(crate) struct TempDir(pub(crate) PathBuf);

#[cfg(test)]
impl TempDir {
    pub(crate) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("h3-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub(crate) fn write(&self, path: &str, text: &str) -> PathBuf {
        let file = self.0.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    }
}

#[cfg(test)]
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_round_trip() {
        let cases = [
            (
                BattleSide::Attacker,
                Command::Move { to: Hex(45) },
                "A move 45",
            ),
            (
                BattleSide::Defender,
                Command::Attack {
                    target: StackId(3),
                    from: Hex(57),
                },
                "D attack 3 57",
            ),
            (BattleSide::Attacker, Command::Wait, "A wait"),
            (BattleSide::Defender, Command::Defend, "D defend"),
            (
                BattleSide::Attacker,
                Command::Heal { target: StackId(2) },
                "A heal 2",
            ),
            (BattleSide::Defender, Command::EndTactics, "D end-tactics"),
            (BattleSide::Attacker, Command::Retreat, "A retreat"),
            (BattleSide::Defender, Command::Surrender, "D surrender"),
            (
                BattleSide::Attacker,
                Command::Automatic { ask_no_more: false },
                "A automatic",
            ),
            (
                BattleSide::Defender,
                Command::Automatic { ask_no_more: true },
                "D automatic ask-no-more",
            ),
            (
                BattleSide::Attacker,
                Command::Cast {
                    spell: SpellId::from_raw(15),
                    target: CastTarget::Stack(StackId(9)),
                    second: CastTarget::None,
                },
                "A cast 15 stack 9",
            ),
            (
                BattleSide::Attacker,
                Command::Cast {
                    spell: SpellId::from_raw(63),
                    target: CastTarget::Stack(StackId(2)),
                    second: CastTarget::Hex(Hex(80)),
                },
                "A cast 63 stack 2 hex 80",
            ),
            (
                BattleSide::Defender,
                Command::Cast {
                    spell: SpellId::from_raw(21),
                    target: CastTarget::Hex(Hex(100)),
                    second: CastTarget::None,
                },
                "D cast 21 hex 100",
            ),
            (
                BattleSide::Attacker,
                Command::Cast {
                    spell: SpellId::from_raw(26),
                    target: CastTarget::None,
                    second: CastTarget::None,
                },
                "A cast 26 none",
            ),
            (
                BattleSide::Defender,
                Command::CreatureCast {
                    target: CastTarget::Stack(StackId(4)),
                },
                "D creature-cast stack 4",
            ),
            (
                BattleSide::Attacker,
                Command::CreatureCast {
                    target: CastTarget::Hex(Hex(60)),
                },
                "A creature-cast hex 60",
            ),
            (
                BattleSide::Attacker,
                Command::CreatureCast {
                    target: CastTarget::None,
                },
                "A creature-cast none",
            ),
        ];
        for (side, cmd, text) in cases {
            assert_eq!(format_command(side, cmd), text);
            assert_eq!(parse_command(text).unwrap(), (side, cmd));
        }
        for bad in [
            "",
            "X wait",
            "A jump",
            "A move",
            "A move 300",
            "A wait now",
            "A attack 1",
            "A heal",
            "A heal 300",
            "A end-tactics now",
            "A automatic now",
            "A cast",
            "A cast x none",
            "A cast 1",
            "A cast 1 none 2",
            "A cast 1 stack",
            "A cast 1 stack 300",
            "A cast 1 hex x",
            "A cast 1 obstacle 2",
            "A cast 1 stack 2 hex",
            "A cast 1 stack 2 hex 300",
            "A cast 1 stack 2 obstacle 3",
            "A cast 1 none 2 3 4",
            "A cast 70000 none",
            "A creature-cast",
            "A creature-cast stack",
            "A creature-cast stack 300",
            "A creature-cast all",
            "A creature-cast stack 2 3",
        ] {
            assert!(parse_command(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn format_errors() {
        assert!(matches!(
            ReplayDoc::parse("x = 1"),
            Err(FileError::Format(_))
        ));
        assert!(parse_hex64("12").is_err());
        assert!(parse_hex64("0xzz").is_err());
        assert_eq!(parse_hex64("0x10").unwrap(), 16);
        assert!(parse_result("nobody").is_err());
        assert_eq!(parse_result("none").unwrap(), None);
        for r in [
            None,
            Some(BattleResult::Draw),
            Some(BattleResult::Victory(BattleSide::Attacker)),
            Some(BattleResult::Victory(BattleSide::Defender)),
            Some(BattleResult::Retreat(BattleSide::Attacker)),
            Some(BattleResult::Retreat(BattleSide::Defender)),
            Some(BattleResult::Surrender(BattleSide::Attacker)),
            Some(BattleResult::Surrender(BattleSide::Defender)),
        ] {
            assert_eq!(parse_result(result_text(r)).unwrap(), r);
        }
        let missing =
            load_ruleset(Path::new("/nonexistent"), &["x".to_owned()], "x:y").unwrap_err();
        assert!(missing.to_string().contains("core.toml"));
        for id in ["../synthetic", "/etc", "a/b"] {
            let err = load_ruleset(Path::new("packs"), &[id.to_owned()], "x:y").unwrap_err();
            assert_eq!(
                err.to_string(),
                format!("replay format: invalid pack id `{id}`")
            );
        }
    }

    const SYNTHETIC_OPTIONS: &str = "[[option]]\nname = \"growth\"\nkind = \"choice\"\n\
        choices = [\"none\", \"weekly\", \"daily\"]\ndefault = \"weekly\"\n\n\
        [[option]]\nname = \"guard\"\nkind = \"int\"\nmin = 50\nmax = 200\ndefault = 100\n";

    /// Packs `synthetic` (with game options) and `zeta` (independent, one option) in a temporary
    /// folder.
    fn option_packs(name: &str) -> TempDir {
        let dir = TempDir::new(name);
        dir.write("synthetic/core.toml", h3_pack::SYNTHETIC_CORE);
        dir.write("synthetic/battle.toml", h3_pack_battle::SYNTHETIC_PACK.1);
        dir.write("synthetic/options.toml", SYNTHETIC_OPTIONS);
        dir.write("zeta/core.toml", "[pack]\nid = \"zeta\"\nversion = \"1\"\n");
        dir.write(
            "zeta/options.toml",
            "[[option]]\nname = \"fast\"\nkind = \"bool\"\ndefault = false\n",
        );
        dir
    }

    /// E18 T4: a scenario's ranking and options reach the ruleset, the replay records the options
    /// (typed, by key) and its load order, and verifying gives both back; a file without them
    /// loads as before.
    #[test]
    fn options_and_the_ranking_round_trip_through_the_battle_files() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = option_packs("battle-options");
        let packs = dir.0.clone();
        let skirmish = read(&root.join("packs/synthetic/scenarios/skirmish.toml")).unwrap();
        let chosen = skirmish.replacen(
            "packs = [\"synthetic\"]\n",
            "packs = [\"synthetic\", \"zeta\"]\nranking = [\"zeta\", \"synthetic\"]\n\
             options = { \"option.synthetic.growth\" = \"daily\", \"option.zeta.fast\" = true, \
             \"option.synthetic.guard\" = 100 }\n",
            1,
        );
        let scenario = dir.write("skirmish.toml", &chosen);
        let (def, ruleset, setup) = load_scenario(&scenario, &packs, 7).unwrap();
        assert_eq!(def.packs, ["synthetic", "zeta"]);
        let order: Vec<&str> = ruleset.packs().iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(order, ["zeta", "synthetic"]);
        let differing = vec![
            (
                "option.synthetic.growth".to_owned(),
                OptionValue::Choice("daily".into()),
            ),
            ("option.zeta.fast".to_owned(), OptionValue::Bool(true)),
        ];
        assert_eq!(ruleset.options_differing(), differing);
        let replay = Replay::record_random(&ruleset, setup, 7, 1, 30, 10).unwrap();
        assert_eq!(replay.header.options, differing);
        let text = replay_to_toml(&replay, "skirmish", &ruleset).unwrap();
        assert!(
            text.contains(
                "[replay.options]\n\"option.synthetic.growth\" = \"daily\"\n\"option.zeta.fast\" = true\n"
            ),
            "{text}"
        );
        let doc = ReplayDoc::parse(&text).unwrap();
        assert_eq!(doc.options(), differing);
        let expected = RulesetSetup::new("synthetic:faithful")
            .with_ranking(["zeta", "synthetic"])
            .with_options(differing.clone());
        assert_eq!(doc.setup(), expected);
        assert_eq!(doc.into_replay(&ruleset).unwrap(), replay);
        let file = dir.write("skirmish-replay.toml", &text);
        let verified = verify_file(&file, &packs).unwrap();
        assert_eq!(verified.final_hash, replay.final_hash);
        // Without its options the replay is another ruleset's.
        let start = text.find("[replay.options]").unwrap();
        let end = start + text[start..].find("\n\n").unwrap() + 2;
        let bare = format!("{}{}", &text[..start], &text[end..]);
        let file = dir.write("bare.toml", &bare);
        assert!(matches!(
            verify_file(&file, &packs),
            Err(FileError::Replay(ReplayError::Incompatible("ruleset_hash")))
        ));
        // A scenario without the fields: the listed order is no ranking, every option at its
        // default, and its replay has no options table.
        let plain = dir.write(
            "plain.toml",
            &skirmish.replacen("[\"synthetic\"]", "[\"synthetic\", \"zeta\"]", 1),
        );
        let (_, ruleset, setup) = load_scenario(&plain, &packs, 7).unwrap();
        let order: Vec<&str> = ruleset.packs().iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(order, ["synthetic", "zeta"]);
        let replay = Replay::record_random(&ruleset, setup, 7, 1, 30, 10).unwrap();
        let text = replay_to_toml(&replay, "skirmish", &ruleset).unwrap();
        assert!(!text.contains("options"), "{text}");
        assert!(ReplayDoc::parse(&text).unwrap().options().is_empty());
    }

    /// E18 T4: the scenario's choices, the options files and each step of the battle loader's
    /// compile report their errors.
    #[test]
    fn the_battle_loader_reports_its_errors() {
        let dir = option_packs("battle-errors");
        let packs = dir.0.clone();
        let skirmish = "[scenario]\nid = \"s\"\npacks = [\"synthetic\"]\n\
                        profile = \"synthetic:faithful\"\n";
        let scenario = |name: &str, extra: &str| {
            let text = skirmish.replacen("\n", &format!("\n{extra}"), 1);
            load_scenario(&dir.write(name, &text), &packs, 1).map(|_| ())
        };
        for (name, extra) in [
            ("ranking.toml", "ranking = 3\n"),
            (
                "options.toml",
                "options = { \"option.synthetic.guard\" = 1.5 }\n",
            ),
        ] {
            assert!(
                matches!(
                    scenario(name, extra),
                    Err(FileError::Pack(_, BattlePackError::Syntax(_)))
                ),
                "{name}"
            );
        }
        let err = scenario(
            "range.toml",
            "options = { \"option.synthetic.guard\" = 300 }\n",
        );
        assert!(
            matches!(
                err,
                Err(FileError::Pack(
                    _,
                    BattlePackError::Compile(h3_content::CompileError::OptionValueMisfit { .. })
                ))
            ),
            "{err:?}"
        );
        let err = scenario("unknown.toml", "ranking = [\"nope\"]\n");
        assert!(
            matches!(
                err,
                Err(FileError::Pack(
                    _,
                    BattlePackError::Compile(h3_content::CompileError::UnknownRankedPack(_))
                ))
            ),
            "{err:?}"
        );
        // Not a scenario: the adapter says so, as before.
        for (name, text) in [("bad.toml", "[["), ("other.toml", "x = 1\n")] {
            assert!(matches!(
                load_scenario(&dir.write(name, text), &packs, 1),
                Err(FileError::Pack(_, BattlePackError::Syntax(_)))
            ));
        }
        dir.write("zeta/options.toml", "[[option]]\nname = 1\n");
        let ids = ["zeta".to_owned()];
        assert!(matches!(
            load_ruleset(&packs, &ids, "x:y"),
            Err(FileError::Pack(_, BattlePackError::Syntax(_)))
        ));
        // Each step of the compile.
        let core = h3_pack::SYNTHETIC_CORE.to_owned();
        let battle = h3_pack_battle::SYNTHETIC_PACK.1.to_owned();
        let setup = RulesetSetup::new("synthetic:faithful");
        let compile = |texts: [&str; 3], setup: &RulesetSetup| {
            compile_battle(&[texts.map(str::to_owned)], setup).unwrap_err()
        };
        assert!(matches!(
            compile(["x", "", ""], &setup),
            BattlePackError::Syntax(_)
        ));
        assert!(matches!(
            compile([&core, "", "x = 1"], &setup),
            BattlePackError::Syntax(_)
        ));
        assert!(matches!(
            compile([&core, "", &battle], &RulesetSetup::new("synthetic:nope")),
            BattlePackError::Compile(_)
        ));
        assert!(matches!(
            compile([&core, "", ""], &setup),
            BattlePackError::Battle(_)
        ));
    }
}
