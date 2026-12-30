//! The adventure's files (E08 T9b, moved from `h3-cli` with the user's file crate, 2026-11-09;
//! adventure-owned, `lanes.toml`): the packs with their adventure, battle and town files and the
//! `.h3m` maps read from disk, and the adventure replay file format (TOML).
//!
//! Replay file format v42 (`fixtures/replays/adventure/*.toml` are examples; v2 added the
//! difficulty and the answers, E08 T14b: a v1 file has no difficulty, reads as normal and is
//! refused by its format version; a later file without one is malformed; v3 added the battle
//! commands, E08 T19b1, and names each command's actor: a player by its number; v4 the system
//! actor, `system`, whose commands are a battle's unowned side's, E08 T20b2; v5 a level-up's
//! answers, `answer first` and `answer second`, E08 T30; v6 the management commands, E08 T51a:
//! `army move|split|dismiss` naming slots as `<army>:<slot>`, the army a hero's id or `g` the
//! army dialog's group; `formation <hero> loose|tight`; `tactics <hero> on|off`; `artifact
//! <hero>:<place> <hero>:<place>`, a place `w<position>` worn or `b<index>` in the backpack;
//! `assemble` and `disassemble <hero> <position>`; v7 the answers typed by the decision's kind,
//! E08 T63a: `answer <kind> <answer>`, the kinds `offer accept|decline`, `level-up
//! first|second`, `chest gold|experience`, `arena attack|defense`, `school first|second|leave`,
//! `university buy <slot>|leave`, and `answer close` for a meeting or an army dialog; v8
//! `build-boat <type> <x>,<y>,<level>`, a Shipyard's boat without a visit, E08 T84b2: the
//! Shipyard by its object type's index in the adventure part and its anchor; v9 the town part's
//! hash, E09 T5a2; v10 a hire dialog's answers, E08 T95b; v11 `town build <town> <building>`, a
//! town's build without a hero, E09 T18b1: the town by its `TownId` and the building by its index
//! in the town's faction's record; v12 `revisit <hero>`, the entered object under the hero visited
//! again, E08 T105b2; v13 a map garrison's army in a slot, `m<index>:<slot>`, the garrison by its
//! object index, E08 T114a2: its exchange's army commands, and `answer close` closes an exchange
//! too; v14 the system actor's own commands for a player, E16 M5 T14: `system for <player>
//! end-turn`, `system for <player> answer default` (its first open decision's default answer),
//! `system for <player> battle <command>` (its side's); v15 `town recruit <town> <building>`, a
//! town's hire dialog opened at a building, E09 T27, its purchases the hire dialog's answers;
//! v16 `town heroes <town> enter|leave|swap`, a hero's move between a town's two bars, E09 T28a,
//! and the management lines naming a town's upper bar, `t<town>:<slot>` its garrison or a garrison
//! hero's army by the hero; v17 `town hire <town> <slot>`, a tavern hero hired at a town's Tavern,
//! E09 T38a1, the slot 0 or 1; v18 `dismiss <hero>`, a hero's dismissal, E09 T38b2; v19 a map
//! Tavern's answers, E09 T39a: `answer tavern hire <slot>|close`; v20 the players' choices over the
//! map's import, E27 M4 T3a (the client lane's with the user's consent, CLT-Q156 (a)): a
//! `[[players]]` table each, its colour, human flag, faction's choice and hero's pick, the players
//! it names none of the import's, as every file before v20 reads; v21 a market's answers, E08
//! T133b: `answer market trade <give> <take> <lots>`, `transfer <resource> <amount> <player>`,
//! `sell <slot> <take> <lots>`, `buy <entry> <pay>` and `leave`, each resource by its index in the
//! core's order; v22 an Altar of Sacrifice's answers, E08 T134a: `answer altar artifacts <place>
//! …` (the places as the management lines', `w<position>` and `b<index>`, the worn ones by
//! position, then the backpack's from the last index down), `creatures <amount> …` (seven, by
//! slot) and `leave`; v23 a Hill Fort's answers, E08 T134b1: `answer hill-fort upgrade <slot>`,
//! `all` and `leave`; v24 `town open <town>`, a town screen's opening, E09 T49a2; v25 `town book
//! <town>`, a spell book's purchase at its Mage Guild, E09 T49b; v26 `cast <hero> <spell>
//! [<x>,<y>,<level>]`, a cast on the adventure map by the core spell's index, the target tile for
//! Scuttle Boat and Dimension Door, E08 T142a; v27 `town market <town>`, a market window's opening
//! at a town, E09 T58a1; v28 `answer market sell-artifact <place> <take>`, a town's artifact sale,
//! the place as the management lines', E09 T58b; v29 `town machine <town> <building>`, a war
//! machine bought at the building, and `town boat <town>`, a boat built at its Shipyard, E09 T59a;
//! v30 `town university <town> <hero>`, a town's Magic University opened for its hero, E09
//! T59b1; v31 `town transform <town> visitor|garrison <slot>`, a stack of the town's visitor's
//! army or of its upper bar's transformed at its Skeleton Transformer, E09 T59b2; v32 `endless =
//! true` in `[replay]`, the game made endless, E10 T4 (decision 26, the fixtures' switch: it
//! defeats nobody and never ends), absent for a game that ends by the rules; v33 `system for
//! <player> hand-over`, the host's hand-over of a human player's colour to the computer, E10 T6a
//! (GAM-END-008); v34 `town upgrade <town> visitor|garrison <slot> <creature>`, a stack of the
//! town's visitor's army or of its upper bar's upgraded into the core creature, E09 T70; v35 the
//! players' starting bonus and handicap, E10 T15a; v36 a walk streamed and stopped, F5: `<player>
//! walk <hero> <x>,<y>,<level> …` (`MoveHero`'s first step at once, the rest a walk in progress),
//! `system for <player> step` (the host's next step), `<player> answer stop`; v37 `town gate
//! <town> <target>`, a town's visitor sent through its Castle Gate to the target town, E09 T79a;
//! v38 `system for <player> take-over`, the host's take-over of a computer's colour, E12 T9b
//! (GAM-END-009); v39 `dig <hero>`, a hero's dig on its tile, E09 T82 (TWN-DIG-001); v40 `town
//! switch <town>`, a town screen's switch to the town, its heroes learning the guild's spells
//! where a visitor stands, E09 T90b (TWN-GLD-005); v41 `<player> quick-combat on|off`, a player's
//! Quick Combat setting, E24 M8 T6c (GAM-BAT-017); v42 `<player> fly-to <hero> <stop>
//! <x>,<y>,<level> …`, a walk along the path stopped after its step `<stop>` (from 0), a flyer's,
//! E12 T39 (ADV-MOV-016); v43 a map garrison's slot is `m:<slot>`, the garrison of the player's
//! open exchange, without v13's object index, E12 T44; v44 `<player> upgrade <hero> <slot>
//! <creature>`, a specialist's upgrade of a stack of its army into its specialty's target away from
//! a town, E12 T46 (GAM-MAN-004); v45 `networked = true` in `[replay]`, a network game with allies,
//! absent for every other, and `<player> pass`, the action of a trade passed to its other player, E24
//! M6 T9 (GAM-TEM-005)):
//!
//! ```toml
//! commands = [                        # the game commands in order, each after its actor:
//!     "0 move 1 5,7,0 6,8,0",         #   `<player> move <hero> <x>,<y>,<level> …` (the path
//!     "0 end-turn",                   #   without the hero's own tile), `<player> end-turn`
//!     "0 walk 1 5,7,0 6,8,0",         #   `walk`: the move streamed (format 36), then
//!     "system for 0 step",            #   the host's steps and `answer stop`
//!     "0 fly-to 1 0 5,7,0 6,8,0",     #   `fly-to`: the walk and its stop at once (format 42)
//!     "1 answer offer accept",        #   `<player> answer <kind> …`: an answer to the
//!     "1 answer level-up first",      #   player's open decision, of its kind
//!     "0 answer hire buy 2 14",       #   (a hire dialog's: `buy <creature> <amount>`,
//!     "0 answer hire close",          #   `close`; format 10, E08 T95b)
//!     "1 battle attack 3 41",         #   `<player> battle <command>`: a command in its battle,
//!     "system battle wait",           #   the battle replays' text without the side letter;
//!                                     #   `system battle …`: the unowned side's
//!     "system for 1 answer default",  #   `system for <player> end-turn|answer default|battle
//!                                     #   …`: the system's for a player (format 14);
//!     "system for 1 hand-over",       #   `hand-over`: its colour to the computer (format 33)
//!     "system for 1 take-over",       #   `take-over`: a computer's colour made human (38)
//!     "0 army split 1:0 1:3 5",       #   `<player> army …` (`m:4`: a slot of the open
//!     "0 army move 1:2 m:4",          #   exchange's map garrison, format 43),
//!     "0 formation 1 tight",          #   `formation …`, `tactics …`,
//!     "0 artifact 1:b0 1:w2",         #   `artifact …`, `assemble …`, `disassemble …`,
//!     "0 dismiss 1",                  #   `dismiss <hero>` (format 18): a management command
//!     "0 build-boat 41 9,16,1",       #   `<player> build-boat <type> <x>,<y>,<level>`
//!     "0 town build 2 7",             #   `<player> town build <town> <building>` (format 11)
//!     "0 town recruit 2 30",          #   `<player> town recruit <town> <building>` (format 15)
//!     "0 town heroes 2 enter",        #   `<player> town heroes <town> enter|leave|swap` (16)
//!     "0 town hire 2 1",              #   `<player> town hire <town> <slot>` (format 17)
//!     "0 town open 2",                #   `<player> town open <town>` (format 24)
//!     "0 town book 2",                #   `<player> town book <town>` (format 25)
//!     "0 town switch 2",              #   `<player> town switch <town>` (format 40)
//!     "0 town machine 2 16",          #   `<player> town machine <town> <building>`, `<player>
//!     "0 town boat 2",                #   town boat <town>` (format 29)
//!     "0 town university 2 1",        #   `<player> town university <town> <hero>` (30)
//!     "0 town transform 2 garrison 0",#   `<player> town transform <town> visitor|garrison
//!                                     #   <slot>` (format 31)
//!     "0 revisit 1",                  #   `<player> revisit <hero>` (format 12)
//!     "0 dig 1",                      #   `<player> dig <hero>` (format 39)
//!     "0 cast 1 6",                   #   `<player> cast <hero> <spell> [<x>,<y>,<level>]`
//!     "0 cast 1 8 12,4,0",            #   (format 26)
//! ]
//! checkpoints = ["0x…"]               # state hash after every `checkpoint_every` commands
//!
//! [replay]
//! format = 40
//! engine = "0.1.0"
//! seed = "1"                          # u64 as a decimal string
//! difficulty = 1                      # the game's (GameSetup::difficulty), 1 the import's
//! endless = true                      # the fixtures' switch (format 32); absent: false
//! packs = [["base", "1.0.0"], ["ab", "1.0.0"], ["sod", "1.0.0"]]  # in load order: the ranking
//! profile = "base:faithful"
//! ruleset_hash = "0x…"                # the core ruleset's content hash
//! adventure_ruleset_hash = "0x…"      # the adventure part's
//! town_ruleset_hash = "0x…"           # the town part's (format 9, E09 T5a2)
//! rng = "xoshiro256starstar+splitmix64"
//! rng_version = 1
//! hash = "fnv1a64-le"
//! hash_version = 1
//! game_state_hash_version = 3
//! adventure_state_hash_version = 5
//! checkpoint_every = 25
//!
//! [replay.options]                    # the game options that differ from their defaults, by
//! "option.wog.commanders" = true      #   key (E18 T4; omitted when none, no format bump): a
//! "option.wog.bank_guard" = 150       #   bool, an integer or a choice's name, as the kind
//!
//! [map]                               # how the replay names its map (ADV-Q2)
//! path = "fixtures/maps/e08-duel-36.h3m"  # relative, resolved against the tool's root
//! hash = "0x…"                        # the file's content hash
//! import_version = 3                  # h3_map::MAP_IMPORT_VERSION
//!
//! [result]
//! day = 29                            # the day after the last command
//! final_hash = "0x…"
//!
//! [[players]]                         # each player's choices over the import (format 20):
//! colour = 0                          #   which player (`PlayerSetup::colour`)
//! human = true                        #   `PlayerSetup::human`
//! faction = 3                         #   the start's choice: a faction's index, or "random";
//!                                     #   absent without one
//! hero = 12                           #   the pick: a hero type's index; absent for the draw's
//! bonus = "random"                    #   the starting bonus (format 35): "artifact", "gold",
//!                                     #   "resource" or "random"; absent for none
//! handicap = "mild"                   #   the handicap (format 35): "mild" or "severe"; absent
//!                                     #   for none
//! ```

#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use h3_adventure::{AdventureCommand, AdventureRuleset, ObjectTypeId, Pos};
use h3_content::{
    ContentPack, CreatureTypeId, FactionId, Formation, HeroTypeId, ResourceId, Ruleset,
    RulesetSetup, SpellId,
};
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleSide, HeroId, PlayerId, TownId};
use h3_game::{
    ALTAR_SLOTS, Actor, AltarAnswer, AltarPlaces, Answer, ArenaChoice, ArmyCommand, ArmyRef,
    ArmySlot, ArtifactPlace, BonusChoice, BuildingId, ChestChoice, Consent, FactionChoice,
    GameCommand, GameRuleset, GameSetup, Handicap, HeldStep, HillFortAnswer, HireAnswer, Manage,
    MarketAnswer, Position, SchoolChoice, SkillOffer, SystemCommand, TavernAnswer, TownArmy,
    TownCommand, TownHeroChange, UniversityAnswer,
};
use h3_pack::PackError;
use h3_pack_adventure::AdventurePackError;
use h3_pack_battle::BattlePackError;
use h3_pack_towns::TownPackError;
use h3_sim::adventure::replay::{
    MapRef, PlayerChoices, RecordError, Replay, ReplayError, ReplayHeader, map_content_hash,
};
use h3_towns::TownRuleset;
use serde::{Deserialize, Serialize};

use crate::OptionEntry;

/// Errors of the adventure's files.
#[derive(Debug)]
pub enum AdventureFileError {
    /// File system error.
    Io(PathBuf, std::io::Error),
    /// A pack, its adventure file or the profile does not compile.
    Pack(PathBuf, String),
    /// The map file does not read or import.
    Map(PathBuf, String),
    /// The replay file is malformed.
    Format(String),
    /// The replay does not verify.
    Replay(ReplayError),
    /// The setup does not start a game.
    Setup(h3_game::GameSetupError),
    /// A game could not be recorded.
    Record(RecordError),
}

impl fmt::Display for AdventureFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(p, e) => write!(f, "{}: {e}", p.display()),
            Self::Pack(p, e) | Self::Map(p, e) => write!(f, "{}: {e}", p.display()),
            Self::Format(e) => write!(f, "replay format: {e}"),
            Self::Replay(e) => write!(f, "{e}"),
            Self::Setup(e) => write!(f, "setup: {e}"),
            Self::Record(e) => write!(f, "record: {e}"),
        }
    }
}

impl std::error::Error for AdventureFileError {}

type Result<T> = std::result::Result<T, AdventureFileError>;

fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|e| AdventureFileError::Io(path.to_path_buf(), e))
}

fn read_text(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| AdventureFileError::Io(path.to_path_buf(), e))
}

/// Loads `<packs_dir>/<id>/core.toml` and, where they exist, `<id>/options.toml`,
/// `<id>/adventure.toml`, `<id>/battle.toml` and `<id>/towns.toml` for each id and compiles them
/// with `profile` (no ranking, every option at its default) into the game's rules (the battle part
/// since E08 T19a, the town part since E09 T5a2): [`load_rules_setup`] with
/// `RulesetSetup::new(profile)`. Ids come from replay files, so they must be valid pack ids (no
/// paths).
///
/// # Errors
///
/// An invalid id, an unreadable file, or the packs' compile error.
pub fn load_rules(packs_dir: &Path, ids: &[String], profile: &str) -> Result<GameRuleset> {
    load_rules_setup(packs_dir, ids, &RulesetSetup::new(profile))
}

/// Like [`load_rules`] with a game's ruleset `setup` (E18 T4): the core compiled once from the
/// packs' core and options files with the setup's profile, ranking and options, then the
/// adventure, battle and town parts on it.
///
/// # Errors
///
/// An invalid id, an unreadable file, or the packs' compile error.
pub fn load_rules_setup(
    packs_dir: &Path,
    ids: &[String],
    setup: &RulesetSetup,
) -> Result<GameRuleset> {
    let mut texts = Vec::new();
    for id in ids {
        h3_content::ContentKey::new(id, "pack")
            .map_err(|_| AdventureFileError::Format(format!("invalid pack id `{id}`")))?;
        let dir = packs_dir.join(id);
        let optional = |name: &str| {
            let path = dir.join(name);
            if path.is_file() {
                read_text(&path)
            } else {
                Ok(String::new())
            }
        };
        texts.push(PackTexts {
            core: read_text(&dir.join("core.toml"))?,
            options: optional("options.toml")?,
            adventure: optional("adventure.toml")?,
            battle: optional("battle.toml")?,
            towns: optional("towns.toml")?,
        });
    }
    let pack_error = |e: String| AdventureFileError::Pack(packs_dir.to_path_buf(), e);
    let (core_packs, core, adventure) =
        adventure_part(&texts, setup).map_err(|e| pack_error(e.to_string()))?;
    let core = Arc::new(core);
    let battle = battle_part(&core, &core_packs, &texts).map_err(|e| pack_error(e.to_string()))?;
    let towns = town_part(&core, &core_packs, &texts).map_err(|e| pack_error(e.to_string()))?;
    GameRuleset::new(core, Arc::new(adventure), Arc::new(battle), Arc::new(towns))
        .map_err(|e| pack_error(e.to_string()))
}

/// A pack's files as text (`""` for a missing optional one).
struct PackTexts {
    core: String,
    options: String,
    adventure: String,
    battle: String,
    towns: String,
}

/// The core packs, the core ruleset compiled once with `setup`, and the adventure part on it
/// (what `h3_pack_adventure::compile` does with a profile alone).
fn adventure_part(
    texts: &[PackTexts],
    setup: &RulesetSetup,
) -> std::result::Result<(Vec<ContentPack>, Ruleset, AdventureRuleset), AdventurePackError> {
    let core_packs = texts
        .iter()
        .map(|t| crate::core_pack(&t.core, &t.options))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let core = Ruleset::compile_setup(&core_packs, setup).map_err(PackError::from)?;
    let packs = core_packs
        .iter()
        .zip(texts)
        .map(|(c, t)| h3_pack_adventure::parse_adventure(&c.manifest, &t.adventure))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let part = AdventureRuleset::compile(&core, &packs)?;
    Ok((core_packs, core, part))
}

/// The battle part on `core` (what `h3_pack_battle::compile` does on a core of its own).
fn battle_part(
    core: &Arc<Ruleset>,
    core_packs: &[ContentPack],
    texts: &[PackTexts],
) -> std::result::Result<BattleRuleset, BattlePackError> {
    let packs = core_packs
        .iter()
        .zip(texts)
        .map(|(c, t)| h3_pack_battle::parse_battle(&c.manifest, &t.battle))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(BattleRuleset::compile(Arc::clone(core), &packs)?)
}

/// The town part on `core` (what `h3_pack_towns::compile` does on a core of its own).
fn town_part(
    core: &Ruleset,
    core_packs: &[ContentPack],
    texts: &[PackTexts],
) -> std::result::Result<TownRuleset, TownPackError> {
    let packs = core_packs
        .iter()
        .zip(texts)
        .map(|(c, t)| h3_pack_towns::parse_towns(&c.manifest, &t.towns))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(TownRuleset::compile(core, &packs)?)
}

/// Checks that a map path from the command line or a replay file is relative and stays below the
/// directory it is resolved against (a replay file is untrusted input).
fn check_map_path(path: &str) -> Result<()> {
    let ok = !path.is_empty()
        && Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if ok {
        Ok(())
    } else {
        Err(AdventureFileError::Format(format!(
            "map path `{path}` must be relative, without `..`"
        )))
    }
}

/// A map file below `root`: its bytes and how a replay names it. The path must be relative and
/// stay below `root` once links are resolved, and the file within `h3-map`'s size limit, checked
/// before it is read (a replay file is untrusted input).
///
/// # Errors
///
/// A path that is not relative or leaves `root`, an unreadable or too large file.
pub fn read_map(root: &Path, path: &str) -> Result<(Vec<u8>, MapRef)> {
    check_map_path(path)?;
    let joined = root.join(path);
    let canonical = |p: &Path| {
        p.canonicalize()
            .map_err(|e| AdventureFileError::Io(p.to_path_buf(), e))
    };
    let file = canonical(&joined)?;
    if !file.starts_with(canonical(root)?) {
        return Err(AdventureFileError::Format(format!(
            "map path `{path}` leads outside {}",
            root.display()
        )));
    }
    let max = h3_map::Limits::default().max_file_bytes;
    let size = std::fs::metadata(&file)
        .map_err(|e| AdventureFileError::Io(file.clone(), e))?
        .len();
    if usize::try_from(size).map_or(true, |size| size > max) {
        return Err(AdventureFileError::Map(
            joined,
            format!("{size} bytes, over the limit of {max}"),
        ));
    }
    let bytes = read_bytes(&file)?;
    let map = MapRef {
        path: path.to_owned(),
        content_hash: map_content_hash(&bytes),
        import_version: h3_map::MAP_IMPORT_VERSION,
    };
    Ok((bytes, map))
}

/// Reads a map file's bytes ([`read_map`]) and imports them with `rules`.
fn import_map(root: &Path, path: &str, bytes: &[u8], rules: &GameRuleset) -> Result<GameSetup> {
    let map_error = |e: String| AdventureFileError::Map(root.join(path), e);
    let raw =
        h3_map::read(bytes, &h3_map::Limits::default()).map_err(|e| map_error(e.to_string()))?;
    h3_map::import(&raw, rules).map_err(|e| map_error(e.to_string()))
}

/// Reads the map at `path` (relative to `root`, [`read_map`]) and imports it with `rules`: how a
/// replay names it, and the game's setup.
///
/// # Errors
///
/// [`read_map`]'s errors, or the map's read or import error.
pub fn load_map(root: &Path, path: &str, rules: &GameRuleset) -> Result<(MapRef, GameSetup)> {
    let (bytes, map) = read_map(root, path)?;
    let setup = import_map(root, path, &bytes, rules)?;
    Ok((map, setup))
}

fn hex64(v: u64) -> String {
    format!("{v:#018x}")
}

fn parse_hex64(s: &str) -> Result<u64> {
    s.strip_prefix("0x")
        .and_then(|h| u64::from_str_radix(h, 16).ok())
        .ok_or_else(|| AdventureFileError::Format(format!("bad hash `{s}`")))
}

/// A command as a replay file writes it (format v8, the module's docs): its actor, then the
/// command; a battle command (E08 T19b1) as the battle replays write it ([`crate::format_command`])
/// without the side, which is the actor's in its battle; a management command (E08 T51a) by its
/// own words ([`format_manage`]); an answer (E08 T63a) by its kind and words ([`format_answer`]);
/// a `BuildBoat` (E08 T84b2) by its Shipyard's type index and anchor; a town's build (format v11,
/// E09 T18b1) by its town and building; a `Revisit` (format v12, E08 T105b2) by its hero; a
/// system command (format v14, E16 M5 T14) by `for`, its player and its words; a town's
/// recruitment (format v15, E09 T27) by its town and building; a hero's move between a town's
/// bars (format v16, E09 T28a) by its town and move; a town's hire (format v17, E09 T38a1) by its
/// town and slot; a town screen's opening (format v24, E09 T49a2) by its town; a cast on the
/// map (format v26, E08 T142a) by its hero, its spell's index and its target, if any; a town's
/// University (format v30, E09 T59b1) by its town and hero; a town's transformation (format v31,
/// E09 T59b2) by its town, army and slot; the host's hand-over (format v33, E10 T6a) by `for`, its
/// player and `hand-over`; a town's Castle Gate (format v37, E09 T79a) by its town and target; a
/// dig (format v39, E09 T82) by its hero; a player's Quick Combat setting (format v41, E24 M8
/// T6c) by `quick-combat` and `on` or `off`.
pub fn format_command(actor: Actor, command: &GameCommand) -> String {
    let player = match actor {
        Actor::Player(player) => player.raw().to_string(),
        // Format v4 (E08 T20b2): the system actor's commands, a monster's side's.
        Actor::System => "system".to_owned(),
    };
    match command {
        GameCommand::Battle(command) => format!("{player} battle {}", format_battle(*command)),
        GameCommand::EndTurn => format!("{player} end-turn"),
        // Format v14 (E16 M5 T14): the system actor's own commands, for the player they name.
        GameCommand::System(command) => {
            let words = match command {
                SystemCommand::EndTurn { .. } => "end-turn".to_owned(),
                SystemCommand::Answer { .. } => "answer default".to_owned(),
                SystemCommand::Battle { command, .. } => {
                    format!("battle {}", format_battle(*command))
                }
                // Format v33 (E10 T6a, GAM-END-008).
                SystemCommand::HandOver { .. } => "hand-over".to_owned(),
                // Format v36 (F5, GAM-SYS-004).
                SystemCommand::Step { .. } => "step".to_owned(),
                // Format v38 (E12 T9b, GAM-END-009).
                SystemCommand::TakeOver { .. } => "take-over".to_owned(),
            };
            format!("{player} for {} {words}", command.player().raw())
        }
        // E08 T14b: an answer to the player's open decision (format v2; typed since v7, T63a).
        GameCommand::Answer(answer) => format!("{player} answer {}", format_answer(*answer)),
        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }) => {
            format_path(format!("{player} move {}", hero.raw()), path)
        }
        // Format v36 (F5, GAM-DEC-014).
        GameCommand::Adventure(AdventureCommand::Walk { hero, path }) => {
            format_path(format!("{player} walk {}", hero.raw()), path)
        }
        // Format v42 (E12 T39, ADV-MOV-016).
        GameCommand::Adventure(AdventureCommand::FlyTo { hero, path, stop }) => {
            format_path(format!("{player} fly-to {} {stop}", hero.raw()), path)
        }
        // Format v8 (E08 T84b2).
        GameCommand::Adventure(AdventureCommand::BuildBoat {
            object_type,
            anchor,
        }) => format!(
            "{player} build-boat {} {},{},{}",
            object_type.raw(),
            anchor.x,
            anchor.y,
            anchor.level
        ),
        // Format v12 (E08 T105b2).
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            format!("{player} revisit {}", hero.raw())
        }
        // Format v39 (E09 T82).
        GameCommand::Adventure(AdventureCommand::Dig { hero }) => {
            format!("{player} dig {}", hero.raw())
        }
        GameCommand::Manage(command) => format!("{player} {}", format_manage(command)),
        // Format v11 (E09 T18b1).
        GameCommand::Town(TownCommand::Build { town, building }) => {
            format!("{player} town build {} {}", town.raw(), building.index())
        }
        // Format v15 (E09 T27).
        GameCommand::Town(TownCommand::Heroes { town, change }) => {
            let change = match change {
                TownHeroChange::Enter => "enter",
                TownHeroChange::Leave => "leave",
                TownHeroChange::Swap => "swap",
            };
            format!("{player} town heroes {} {change}", town.raw())
        }
        GameCommand::Town(TownCommand::Recruit { town, building }) => {
            format!("{player} town recruit {} {}", town.raw(), building.index())
        }
        // Format v17 (E09 T38a1).
        GameCommand::Town(TownCommand::Hire { town, slot }) => {
            format!("{player} town hire {} {slot}", town.raw())
        }
        // Format v24 (E09 T49a2).
        GameCommand::Town(TownCommand::Open { town }) => {
            format!("{player} town open {}", town.raw())
        }
        // Format v25 (E09 T49b).
        GameCommand::Town(TownCommand::BuySpellBook { town }) => {
            format!("{player} town book {}", town.raw())
        }
        // Format v27 (E09 T58a1).
        GameCommand::Town(TownCommand::Market { town }) => {
            format!("{player} town market {}", town.raw())
        }
        // Format v29 (E09 T59a).
        GameCommand::Town(TownCommand::BuyWarMachine { town, building }) => {
            format!("{player} town machine {} {}", town.raw(), building.index())
        }
        GameCommand::Town(TownCommand::BuildBoat { town }) => {
            format!("{player} town boat {}", town.raw())
        }
        // Format v30 (E09 T59b1).
        GameCommand::Town(TownCommand::University { town, hero }) => {
            format!("{player} town university {} {}", town.raw(), hero.raw())
        }
        // Format v31 (E09 T59b2).
        GameCommand::Town(TownCommand::Transform { town, army, slot }) => {
            let army = army_word(*army);
            format!("{player} town transform {} {army} {slot}", town.raw())
        }
        // Format v34 (E09 T70).
        GameCommand::Town(TownCommand::Upgrade {
            town,
            army,
            slot,
            target,
        }) => {
            let army = army_word(*army);
            let target = target.raw();
            format!(
                "{player} town upgrade {} {army} {slot} {target}",
                town.raw()
            )
        }
        // Format v37 (E09 T79a).
        GameCommand::Town(TownCommand::CastleGate { town, target }) => {
            format!("{player} town gate {} {}", town.raw(), target.raw())
        }
        // Format v40 (E09 T90b).
        GameCommand::Town(TownCommand::Switch { town }) => {
            format!("{player} town switch {}", town.raw())
        }
        // Format v41 (E24 M8 T6c, GAM-BAT-017).
        GameCommand::QuickCombat { on } => {
            format!("{player} quick-combat {}", if *on { "on" } else { "off" })
        }
        // Format v26 (E08 T142a).
        GameCommand::Cast {
            hero,
            spell,
            target,
        } => {
            let mut text = format!("{player} cast {} {}", hero.raw(), spell.raw());
            if let Some(pos) = target {
                text.push_str(&format!(" {},{},{}", pos.x, pos.y, pos.level));
            }
            text
        }
    }
}

/// `text` with a move's or a walk's path after it, each tile `<x>,<y>,<level>`.
fn format_path(mut text: String, path: &[Pos]) -> String {
    for pos in path {
        text.push_str(&format!(" {},{},{}", pos.x, pos.y, pos.level));
    }
    text
}

/// The word of a town's army (E09 T59b2's `town transform`, T70's `town upgrade`).
const fn army_word(army: TownArmy) -> &'static str {
    match army {
        TownArmy::Visitor => "visitor",
        TownArmy::Garrison => "garrison",
    }
}

/// An answer's words (format v7, E08 T63a): its kind, then the kind's answer.
fn format_answer(answer: Answer) -> String {
    let words = match answer {
        Answer::Offer(Consent::Accept) => "offer accept",
        Answer::Offer(Consent::Decline) => "offer decline",
        Answer::LevelUp(SkillOffer::First) => "level-up first",
        Answer::LevelUp(SkillOffer::Second) => "level-up second",
        Answer::Chest(ChestChoice::Gold) => "chest gold",
        Answer::Chest(ChestChoice::Experience) => "chest experience",
        Answer::Arena(ArenaChoice::Attack) => "arena attack",
        Answer::Arena(ArenaChoice::Defense) => "arena defense",
        Answer::School(SchoolChoice::First) => "school first",
        Answer::School(SchoolChoice::Second) => "school second",
        Answer::School(SchoolChoice::Leave) => "school leave",
        Answer::University(UniversityAnswer::Buy(slot)) => {
            return format!("university buy {slot}");
        }
        Answer::University(UniversityAnswer::Leave) => "university leave",
        // Format v10 (E08 T95b).
        Answer::Hire(HireAnswer::Buy { creature, amount }) => {
            return format!("hire buy {} {amount}", creature.raw());
        }
        Answer::Hire(HireAnswer::Close) => "hire close",
        // Format v19 (E09 T39a).
        Answer::Tavern(TavernAnswer::Hire { slot }) => return format!("tavern hire {slot}"),
        Answer::Tavern(TavernAnswer::Close) => "tavern close",
        // Format v21 (E08 T133b): resources by their index in the core's order.
        Answer::Market(MarketAnswer::Trade { give, take, lots }) => {
            return format!("market trade {} {} {lots}", give.raw(), take.raw());
        }
        Answer::Market(MarketAnswer::Transfer {
            resource,
            amount,
            to,
        }) => return format!("market transfer {} {amount} {}", resource.raw(), to.raw()),
        // Format v47 (E24 L5b).
        Answer::Market(MarketAnswer::Ask { resource, to }) => {
            return format!("market ask {} {}", resource.raw(), to.raw());
        }
        Answer::Market(MarketAnswer::Sell { slot, take, lots }) => {
            return format!("market sell {slot} {} {lots}", take.raw());
        }
        Answer::Market(MarketAnswer::Buy { entry, pay }) => {
            return format!("market buy {entry} {}", pay.raw());
        }
        // Format v28 (E09 T58b): the place as the management lines' (`w<position>`, `b<index>`).
        Answer::Market(MarketAnswer::SellArtifact { place, take }) => {
            return format!("market sell-artifact {} {}", place_word(place), take.raw());
        }
        Answer::Market(MarketAnswer::Leave) => "market leave",
        // Format v22 (E08 T134a): the places as the management lines' (`w<position>`,
        // `b<index>`) in the change's order; the seven amounts by slot.
        Answer::Altar(AltarAnswer::Artifacts(places)) => {
            let words: Vec<String> = places.places().map(place_word).collect();
            return ["altar artifacts".to_owned()]
                .into_iter()
                .chain(words)
                .collect::<Vec<_>>()
                .join(" ");
        }
        Answer::Altar(AltarAnswer::Creatures(amounts)) => {
            let words: Vec<String> = amounts.iter().map(u32::to_string).collect();
            return format!("altar creatures {}", words.join(" "));
        }
        Answer::Altar(AltarAnswer::Leave) => "altar leave",
        // Format v23 (E08 T134b1).
        Answer::HillFort(HillFortAnswer::Upgrade(slot)) => {
            return format!("hill-fort upgrade {slot}");
        }
        Answer::HillFort(HillFortAnswer::All) => "hill-fort all",
        Answer::HillFort(HillFortAnswer::Leave) => "hill-fort leave",
        Answer::Close => "close",
        // Format v36 (F5, GAM-DEC-014).
        Answer::Stop => "stop",
    };
    words.to_owned()
}

/// Parses the words of an answer after `answer` (format v7, [`format_answer`]; a hire dialog's
/// since v10, a map Tavern's since v19, a market's since v21, an Altar's since v22, a Hill
/// Fort's since v23); none for others.
fn parse_answer<'w>(mut words: impl Iterator<Item = &'w str>) -> Option<Answer> {
    let answer = match (words.next()?, words.next()) {
        ("offer", Some("accept")) => Answer::Offer(Consent::Accept),
        ("offer", Some("decline")) => Answer::Offer(Consent::Decline),
        ("level-up", Some("first")) => Answer::LevelUp(SkillOffer::First),
        ("level-up", Some("second")) => Answer::LevelUp(SkillOffer::Second),
        ("chest", Some("gold")) => Answer::Chest(ChestChoice::Gold),
        ("chest", Some("experience")) => Answer::Chest(ChestChoice::Experience),
        ("arena", Some("attack")) => Answer::Arena(ArenaChoice::Attack),
        ("arena", Some("defense")) => Answer::Arena(ArenaChoice::Defense),
        ("school", Some("first")) => Answer::School(SchoolChoice::First),
        ("school", Some("second")) => Answer::School(SchoolChoice::Second),
        ("school", Some("leave")) => Answer::School(SchoolChoice::Leave),
        ("university", Some("buy")) => {
            Answer::University(UniversityAnswer::Buy(words.next()?.parse().ok()?))
        }
        ("university", Some("leave")) => Answer::University(UniversityAnswer::Leave),
        ("hire", Some("buy")) => Answer::Hire(HireAnswer::Buy {
            creature: CreatureTypeId::from_raw(words.next()?.parse().ok()?),
            amount: words.next()?.parse().ok()?,
        }),
        ("hire", Some("close")) => Answer::Hire(HireAnswer::Close),
        ("tavern", Some("hire")) => Answer::Tavern(TavernAnswer::Hire {
            slot: words.next()?.parse().ok()?,
        }),
        ("tavern", Some("close")) => Answer::Tavern(TavernAnswer::Close),
        ("market", Some("trade")) => Answer::Market(MarketAnswer::Trade {
            give: ResourceId::from_raw(words.next()?.parse().ok()?),
            take: ResourceId::from_raw(words.next()?.parse().ok()?),
            lots: words.next()?.parse().ok()?,
        }),
        ("market", Some("transfer")) => Answer::Market(MarketAnswer::Transfer {
            resource: ResourceId::from_raw(words.next()?.parse().ok()?),
            amount: words.next()?.parse().ok()?,
            to: PlayerId::new(words.next()?.parse().ok()?),
        }),
        ("market", Some("ask")) => Answer::Market(MarketAnswer::Ask {
            resource: ResourceId::from_raw(words.next()?.parse().ok()?),
            to: PlayerId::new(words.next()?.parse().ok()?),
        }),
        ("market", Some("sell")) => Answer::Market(MarketAnswer::Sell {
            slot: words.next()?.parse().ok()?,
            take: ResourceId::from_raw(words.next()?.parse().ok()?),
            lots: words.next()?.parse().ok()?,
        }),
        ("market", Some("buy")) => Answer::Market(MarketAnswer::Buy {
            entry: words.next()?.parse().ok()?,
            pay: ResourceId::from_raw(words.next()?.parse().ok()?),
        }),
        ("market", Some("sell-artifact")) => Answer::Market(MarketAnswer::SellArtifact {
            place: parse_place_word(words.next()?)?,
            take: ResourceId::from_raw(words.next()?.parse().ok()?),
        }),
        ("market", Some("leave")) => Answer::Market(MarketAnswer::Leave),
        ("altar", Some("artifacts")) => {
            // Each place once, every word a place (the words end the answer).
            let set = words.try_fold(AltarPlaces::NONE, |set, word| {
                let place = parse_place_word(word)?;
                set.with(place).filter(|_| !set.contains(place))
            })?;
            return Some(Answer::Altar(AltarAnswer::Artifacts(set)));
        }
        ("altar", Some("creatures")) => {
            let mut amounts = [0; ALTAR_SLOTS];
            for amount in &mut amounts {
                *amount = words.next()?.parse().ok()?;
            }
            Answer::Altar(AltarAnswer::Creatures(amounts))
        }
        ("altar", Some("leave")) => Answer::Altar(AltarAnswer::Leave),
        ("hill-fort", Some("upgrade")) => {
            Answer::HillFort(HillFortAnswer::Upgrade(words.next()?.parse().ok()?))
        }
        ("hill-fort", Some("all")) => Answer::HillFort(HillFortAnswer::All),
        ("hill-fort", Some("leave")) => Answer::HillFort(HillFortAnswer::Leave),
        ("close", None) => return Some(Answer::Close),
        // Format v36 (F5).
        ("stop", None) => return Some(Answer::Stop),
        _ => return None,
    };
    words.next().is_none().then_some(answer)
}

/// An army slot as `<army>:<slot>`: the army a hero's id, `g` for the group, `t<town>` for a
/// town's garrison (E09 T8b2b: the garrison's merge's events; no command names it), or `m` for the
/// map garrison of the player's open exchange (E08 T114a2; since format v43 without its object
/// index, v13's `m<index>`).
fn format_slot(at: ArmySlot) -> String {
    match at.army {
        ArmyRef::Hero(hero) => format!("{}:{}", hero.raw(), at.slot),
        ArmyRef::Group => format!("g:{}", at.slot),
        ArmyRef::Garrison(town) => format!("t{}:{}", town.raw(), at.slot),
        ArmyRef::MapGarrison => format!("m:{}", at.slot),
    }
}

/// A hero's artifact place as `<hero>:w<position>` or `<hero>:b<index>`.
fn format_place((hero, place): (HeroId, ArtifactPlace)) -> String {
    format!("{}:{}", hero.raw(), place_word(place))
}

/// An artifact place as `w<position>` or `b<index>` (a management line's after its hero; since
/// format v22 an Altar's places).
fn place_word(place: ArtifactPlace) -> String {
    match place {
        ArtifactPlace::Worn(at) => format!("w{}", at.0),
        ArtifactPlace::Backpack(index) => format!("b{index}"),
    }
}

/// A management command's words (format v6, E08 T51a), without its actor.
fn format_manage(command: &Manage) -> String {
    match *command {
        Manage::Army(ArmyCommand::Move { from, to }) => {
            format!("army move {} {}", format_slot(from), format_slot(to))
        }
        Manage::Army(ArmyCommand::Split { from, to, count }) => {
            format!(
                "army split {} {} {count}",
                format_slot(from),
                format_slot(to)
            )
        }
        Manage::Army(ArmyCommand::Dismiss { at }) => format!("army dismiss {}", format_slot(at)),
        Manage::Formation { hero, formation } => {
            let word = match formation {
                Formation::Loose => "loose",
                Formation::Tight => "tight",
            };
            format!("formation {} {word}", hero.raw())
        }
        Manage::Tactics { hero, on } => {
            format!("tactics {} {}", hero.raw(), if on { "on" } else { "off" })
        }
        Manage::Artifact { from, to } => {
            format!("artifact {} {}", format_place(from), format_place(to))
        }
        Manage::Assemble { hero, at } => format!("assemble {} {}", hero.raw(), at.0),
        Manage::Disassemble { hero, at } => format!("disassemble {} {}", hero.raw(), at.0),
        // Format v18 (E09 T38b2): a hero's dismissal.
        Manage::Dismiss { hero } => format!("dismiss {}", hero.raw()),
        // Format v44 (E12 T46): a specialist's upgrade away from a town.
        Manage::Upgrade { hero, slot, target } => {
            format!("upgrade {} {slot} {}", hero.raw(), target.raw())
        }
        // Format v45 (E24 M6 T9): a trade's action passed.
        Manage::Pass => "pass".into(),
        // Format v46 (E24 M6 T9): a held artifact's steps, each two words after the place it is
        // taken from.
        Manage::Held { from, ref steps } => {
            let mut words = format!("held {}", format_place(from));
            for step in steps {
                let (kind, place) = match *step {
                    HeldStep::Drop { hero, at } => ("drop", format_place((hero, at))),
                    HeldStep::Assemble { hero, at } => {
                        ("assemble", format!("{}:{}", hero.raw(), at.0))
                    }
                    HeldStep::Disassemble { hero, at } => {
                        ("disassemble", format!("{}:{}", hero.raw(), at.0))
                    }
                };
                words.push_str(&format!(" {kind} {place}"));
            }
            words
        }
    }
}

/// Parses an army slot written by [`format_slot`].
fn parse_slot(word: &str) -> Option<ArmySlot> {
    let (army, slot) = word.split_once(':')?;
    let army = match army {
        "g" => ArmyRef::Group,
        "m" => ArmyRef::MapGarrison,
        id => match id.strip_prefix('t') {
            Some(town) => ArmyRef::Garrison(TownId::new(town.parse().ok()?)),
            None => ArmyRef::Hero(HeroId::new(id.parse().ok()?)),
        },
    };
    Some(ArmySlot {
        army,
        slot: slot.parse().ok()?,
    })
}

/// Parses a place written by [`format_place`].
fn parse_place(word: &str) -> Option<(HeroId, ArtifactPlace)> {
    let (hero, place) = word.split_once(':')?;
    let hero = HeroId::new(hero.parse().ok()?);
    Some((hero, parse_place_word(place)?))
}

/// Parses an artifact place written by [`place_word`].
fn parse_place_word(word: &str) -> Option<ArtifactPlace> {
    Some(match word.split_at_checked(1)? {
        ("w", at) => ArtifactPlace::Worn(Position(at.parse().ok()?)),
        ("b", index) => ArtifactPlace::Backpack(index.parse().ok()?),
        _ => return None,
    })
}

/// Parses a management command's words written by [`format_manage`], its kind's word first.
fn parse_manage<'a>(kind: &str, words: &mut impl Iterator<Item = &'a str>) -> Option<Manage> {
    let mut next = || words.next();
    let hero = |word: Option<&str>| word?.parse().ok().map(HeroId::new);
    let command = match kind {
        "army" => {
            let army = match next()? {
                "move" => ArmyCommand::Move {
                    from: parse_slot(next()?)?,
                    to: parse_slot(next()?)?,
                },
                "split" => ArmyCommand::Split {
                    from: parse_slot(next()?)?,
                    to: parse_slot(next()?)?,
                    count: next()?.parse().ok()?,
                },
                "dismiss" => ArmyCommand::Dismiss {
                    at: parse_slot(next()?)?,
                },
                _ => return None,
            };
            Manage::Army(army)
        }
        "formation" => Manage::Formation {
            hero: hero(next())?,
            formation: match next()? {
                "loose" => Formation::Loose,
                "tight" => Formation::Tight,
                _ => return None,
            },
        },
        "tactics" => Manage::Tactics {
            hero: hero(next())?,
            on: match next()? {
                "on" => true,
                "off" => false,
                _ => return None,
            },
        },
        "artifact" => Manage::Artifact {
            from: parse_place(next()?)?,
            to: parse_place(next()?)?,
        },
        "assemble" => Manage::Assemble {
            hero: hero(next())?,
            at: Position(next()?.parse().ok()?),
        },
        "disassemble" => Manage::Disassemble {
            hero: hero(next())?,
            at: Position(next()?.parse().ok()?),
        },
        "upgrade" => Manage::Upgrade {
            hero: hero(next())?,
            slot: next()?.parse().ok()?,
            target: CreatureTypeId::from_raw(next()?.parse().ok()?),
        },
        "pass" => Manage::Pass,
        "held" => {
            let from = parse_place(next()?)?;
            let mut steps = Vec::new();
            while let Some(kind) = next() {
                let place = next()?;
                let position = || {
                    let (hero, at) = place.split_once(':')?;
                    let hero = HeroId::new(hero.parse().ok()?);
                    Some((hero, Position(at.parse().ok()?)))
                };
                steps.push(match kind {
                    "drop" => {
                        let (hero, at) = parse_place(place)?;
                        HeldStep::Drop { hero, at }
                    }
                    "assemble" => {
                        let (hero, at) = position()?;
                        HeldStep::Assemble { hero, at }
                    }
                    "disassemble" => {
                        let (hero, at) = position()?;
                        HeldStep::Disassemble { hero, at }
                    }
                    _ => return None,
                });
            }
            Manage::Held { from, steps }
        }
        _ => Manage::Dismiss {
            hero: hero(next())?,
        },
    };
    Some(command)
}

/// A tile as a replay file writes it: `<x>,<y>,<level>`.
fn parse_pos(word: &str) -> Option<Pos> {
    let mut n = word.split(',');
    let (x, y, level) = (n.next()?, n.next()?, n.next()?);
    if n.next().is_some() {
        return None;
    }
    Some(Pos::new(
        x.parse().ok()?,
        y.parse().ok()?,
        level.parse().ok()?,
    ))
}

/// A battle command as the battle replays write it ([`crate::format_command`]) without the side.
fn format_battle(command: h3_battle::Command) -> String {
    let text = crate::format_command(BattleSide::Attacker, command);
    let (_, text) = text.split_once(' ').unwrap_or_default();
    text.to_owned()
}

/// The rest of `words` as a battle command written by [`format_battle`].
fn parse_battle<'a>(words: impl Iterator<Item = &'a str>) -> Option<h3_battle::Command> {
    let rest: Vec<&str> = words.collect();
    crate::parse_command(&format!("A {}", rest.join(" ")))
        .ok()
        .map(|(_, command)| command)
}

/// A system command's words after `for` (format v14, E16 M5 T14): the player, then `end-turn`,
/// `answer default` or `battle <command>`; since format v33 (E10 T6a) `hand-over`; since v36
/// (F5) `step`; since v38 (E12 T9b) `take-over`.
fn parse_system<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<SystemCommand> {
    let player = PlayerId::new(words.next()?.parse().ok()?);
    match words.next()? {
        "end-turn" => Some(SystemCommand::EndTurn { player }),
        "answer" => (words.next()? == "default").then_some(SystemCommand::Answer { player }),
        "battle" => parse_battle(words).map(|command| SystemCommand::Battle { player, command }),
        "hand-over" => Some(SystemCommand::HandOver { player }),
        // Format v36 (F5, GAM-SYS-004).
        "step" => Some(SystemCommand::Step { player }),
        // Format v38 (E12 T9b, GAM-END-009).
        "take-over" => Some(SystemCommand::TakeOver { player }),
        _ => None,
    }
}

/// Parses a command written by [`format_command`].
///
/// # Errors
///
/// [`AdventureFileError::Format`] naming the text.
pub fn parse_command(text: &str) -> Result<(Actor, GameCommand)> {
    let bad = || AdventureFileError::Format(format!("bad command `{text}`"));
    let mut words = text.split_whitespace();
    let actor = match words.next() {
        Some("system") => Actor::System,
        word => word
            .and_then(|w| w.parse().ok())
            .map(|p| Actor::Player(PlayerId::new(p)))
            .ok_or_else(bad)?,
    };
    let command = match words.next() {
        Some("end-turn") => GameCommand::EndTurn,
        Some("answer") => GameCommand::Answer(parse_answer(words.by_ref()).ok_or_else(bad)?),
        Some("battle") => GameCommand::Battle(parse_battle(words.by_ref()).ok_or_else(bad)?),
        // Format v14 (E16 M5 T14): the system actor's own commands.
        Some("for") => GameCommand::System(parse_system(words.by_ref()).ok_or_else(bad)?),
        // Format v36 (F5): `walk`, a streamed move; format v42 (E12 T39): `fly-to`, with its stop
        // before the path.
        Some(word @ ("move" | "walk" | "fly-to")) => {
            let hero = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(HeroId::new)
                .ok_or_else(bad)?;
            let stop = match word {
                "fly-to" => words.next().and_then(|w| w.parse().ok()).ok_or_else(bad)?,
                _ => 0,
            };
            let path = words
                .by_ref()
                .map(parse_pos)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(bad)?;
            GameCommand::Adventure(match word {
                "walk" => AdventureCommand::Walk { hero, path },
                "fly-to" => AdventureCommand::FlyTo { hero, path, stop },
                _ => AdventureCommand::MoveHero { hero, path },
            })
        }
        // Format v8 (E08 T84b2): a Shipyard's boat without a visit.
        Some("build-boat") => {
            let object_type = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(ObjectTypeId::from_raw)
                .ok_or_else(bad)?;
            let anchor = words.next().and_then(parse_pos).ok_or_else(bad)?;
            GameCommand::Adventure(AdventureCommand::BuildBoat {
                object_type,
                anchor,
            })
        }
        // Format v26 (E08 T142a): a cast on the map, its target if it names one.
        Some("cast") => {
            let hero = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(HeroId::new)
                .ok_or_else(bad)?;
            let spell = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(SpellId::from_raw)
                .ok_or_else(bad)?;
            let target = words
                .next()
                .map(|w| parse_pos(w).ok_or_else(bad))
                .transpose()?;
            GameCommand::Cast {
                hero,
                spell,
                target,
            }
        }
        // Format v12 (E08 T105b2): the entered object under a hero visited again.
        Some("revisit") => {
            let hero = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(HeroId::new)
                .ok_or_else(bad)?;
            GameCommand::Adventure(AdventureCommand::Revisit { hero })
        }
        // Format v41 (E24 M8 T6c): a player's Quick Combat setting.
        Some("quick-combat") => GameCommand::QuickCombat {
            on: match words.next() {
                Some("on") => true,
                Some("off") => false,
                _ => return Err(bad()),
            },
        },
        // Format v39 (E09 T82): a hero's dig on its tile.
        Some("dig") => {
            let hero = words
                .next()
                .and_then(|w| w.parse().ok())
                .map(HeroId::new)
                .ok_or_else(bad)?;
            GameCommand::Adventure(AdventureCommand::Dig { hero })
        }
        // Format v16 (E09 T28a): a hero's move between a town's two bars.
        Some("town") if words.clone().next() == Some("heroes") => {
            let (_, Some(town), Some(change)) = (words.next(), words.next(), words.next()) else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let change = match change {
                "enter" => TownHeroChange::Enter,
                "leave" => TownHeroChange::Leave,
                "swap" => TownHeroChange::Swap,
                _ => return Err(bad()),
            };
            GameCommand::Town(TownCommand::Heroes { town, change })
        }
        // Format v17 (E09 T38a1): a tavern hero hired at a town's Tavern.
        Some("town") if words.clone().next() == Some("hire") => {
            let (_, Some(town), Some(slot)) = (words.next(), words.next(), words.next()) else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let slot = slot.parse().map_err(|_| bad())?;
            GameCommand::Town(TownCommand::Hire { town, slot })
        }
        // Format v37 (E09 T79a): a town's visitor sent through its Castle Gate to a target town.
        Some("town") if words.clone().next() == Some("gate") => {
            let (_, Some(town), Some(target)) = (words.next(), words.next(), words.next()) else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let target = target.parse().map(TownId::new).map_err(|_| bad())?;
            GameCommand::Town(TownCommand::CastleGate { town, target })
        }
        // Format v30 (E09 T59b1): a town's Magic University opened for its hero.
        Some("town") if words.clone().next() == Some("university") => {
            let (_, Some(town), Some(hero)) = (words.next(), words.next(), words.next()) else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let hero = hero.parse().map(HeroId::new).map_err(|_| bad())?;
            GameCommand::Town(TownCommand::University { town, hero })
        }
        // Format v31 (E09 T59b2): a stack of a town's army transformed at its Transformer; v34
        // (E09 T70) upgraded into the town's upgrade of its creature.
        Some("town") if matches!(words.clone().next(), Some("transform" | "upgrade")) => {
            let (Some(kind), Some(town), Some(army), Some(slot)) =
                (words.next(), words.next(), words.next(), words.next())
            else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let army = match army {
                "visitor" => TownArmy::Visitor,
                "garrison" => TownArmy::Garrison,
                _ => return Err(bad()),
            };
            let slot = slot.parse().map_err(|_| bad())?;
            if kind == "transform" {
                GameCommand::Town(TownCommand::Transform { town, army, slot })
            } else {
                let target = words.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
                let target = CreatureTypeId::from_raw(target);
                GameCommand::Town(TownCommand::Upgrade {
                    town,
                    army,
                    slot,
                    target,
                })
            }
        }
        // Format v24 (E09 T49a2): a town screen's opening; v25 (E09 T49b) a spell book's
        // purchase at its Mage Guild; v27 (E09 T58a1) a market window's opening; v29 (E09 T59a)
        // a boat built at its Shipyard; v40 (E09 T90b) a town screen's switch.
        Some("town")
            if matches!(
                words.clone().next(),
                Some("open" | "book" | "market" | "boat" | "switch")
            ) =>
        {
            let (Some(kind), Some(town)) = (words.next(), words.next()) else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            GameCommand::Town(match kind {
                "open" => TownCommand::Open { town },
                "book" => TownCommand::BuySpellBook { town },
                "market" => TownCommand::Market { town },
                "switch" => TownCommand::Switch { town },
                _ => TownCommand::BuildBoat { town },
            })
        }
        // Format v11 (E09 T18b1): a town's build, without a hero; v15 (E09 T27) its recruitment;
        // v29 (E09 T59a) a war machine's purchase.
        Some("town") => {
            let (Some(kind @ ("build" | "recruit" | "machine")), Some(town), Some(building)) =
                (words.next(), words.next(), words.next())
            else {
                return Err(bad());
            };
            let town = town.parse().map(TownId::new).map_err(|_| bad())?;
            let building = building
                .parse()
                .ok()
                .and_then(BuildingId::from_index)
                .ok_or_else(bad)?;
            GameCommand::Town(match kind {
                "build" => TownCommand::Build { town, building },
                "recruit" => TownCommand::Recruit { town, building },
                _ => TownCommand::BuyWarMachine { town, building },
            })
        }
        // Format v6 (E08 T51a): the management commands; v18 (E09 T38b2) the dismissal.
        Some(
            kind @ ("army" | "formation" | "tactics" | "artifact" | "assemble" | "disassemble"
            | "dismiss" | "upgrade" | "pass" | "held"),
        ) => GameCommand::Manage(parse_manage(kind, &mut words).ok_or_else(bad)?),
        _ => return Err(bad()),
    };
    if words.next().is_some() {
        return Err(bad());
    }
    Ok((actor, command))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayFile {
    commands: Vec<String>,
    checkpoints: Vec<String>,
    replay: Meta,
    map: MapEntry,
    result: ResultEntry,
    /// Since format v20 (E27 M4 T3a); none: the import's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    players: Vec<PlayerEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    format: u32,
    engine: String,
    seed: String,
    /// Since format v2 ([`DIFFICULTY_SINCE`]); a v1 file has none.
    #[serde(default)]
    difficulty: Option<u8>,
    /// Since format v32 (E10 T4, decision 26): the game made endless, the fixtures' switch;
    /// written only when set, absent: false.
    #[serde(default, skip_serializing_if = "crate::is_false")]
    endless: bool,
    /// Since format v45 (E24 M6 T9, GAM-TEM-005): a network game with allies; written only when
    /// set, absent: false.
    #[serde(default, skip_serializing_if = "crate::is_false")]
    networked: bool,
    packs: Vec<[String; 2]>,
    profile: String,
    /// The game options that differ from their defaults, by key (E18 T4); written only when
    /// there are some, absent: none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    options: BTreeMap<String, OptionEntry>,
    ruleset_hash: String,
    adventure_ruleset_hash: String,
    /// Since format v9 (E09 T5a2); an older file has none: read as 0, it is refused by its
    /// version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    town_ruleset_hash: Option<String>,
    rng: String,
    rng_version: u32,
    hash: String,
    hash_version: u32,
    game_state_hash_version: u32,
    adventure_state_hash_version: u32,
    checkpoint_every: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapEntry {
    path: String,
    hash: String,
    import_version: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultEntry {
    day: u32,
    final_hash: String,
}

/// A player's choices as the file names them (format v20, E27 M4 T3a; [`PlayerChoices`]).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerEntry {
    colour: u8,
    human: bool,
    /// The faction's choice: its index, or `"random"`; absent without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faction: Option<FactionEntry>,
    /// The starting hero's pick by its hero type's index; absent for the draw's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hero: Option<u16>,
    /// The starting bonus's choice (format v35, E10 T15a); absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bonus: Option<BonusEntry>,
    /// The handicap (format v35, E10 T15a); absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handicap: Option<HandicapEntry>,
}

/// A starting bonus's choice as the file names it (format v35).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum BonusEntry {
    Artifact,
    Gold,
    Resource,
    Random,
}

/// A handicap as the file names it (format v35); none is absent.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum HandicapEntry {
    Mild,
    Severe,
}

/// A faction's choice as the file names it: a fixed faction's index, or the word `random`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum FactionEntry {
    Fixed(u16),
    Word(String),
}

/// The word of [`FactionChoice::Random`] in a replay file.
const RANDOM: &str = "random";

fn player_entry(choices: &PlayerChoices) -> PlayerEntry {
    PlayerEntry {
        colour: choices.colour,
        human: choices.human,
        faction: choices.faction.map(|choice| match choice {
            FactionChoice::Random => FactionEntry::Word(RANDOM.to_owned()),
            FactionChoice::Fixed(faction) => FactionEntry::Fixed(faction.raw()),
        }),
        hero: choices.hero.map(HeroTypeId::raw),
        bonus: choices.bonus.map(|bonus| match bonus {
            BonusChoice::Artifact => BonusEntry::Artifact,
            BonusChoice::Gold => BonusEntry::Gold,
            BonusChoice::Resource => BonusEntry::Resource,
            BonusChoice::Random => BonusEntry::Random,
        }),
        handicap: match choices.handicap {
            Handicap::None => None,
            Handicap::Mild => Some(HandicapEntry::Mild),
            Handicap::Severe => Some(HandicapEntry::Severe),
        },
    }
}

fn parse_player(entry: PlayerEntry) -> Result<PlayerChoices> {
    let faction = match entry.faction {
        None => None,
        Some(FactionEntry::Fixed(index)) => Some(FactionChoice::Fixed(FactionId::from_raw(index))),
        Some(FactionEntry::Word(word)) if word == RANDOM => Some(FactionChoice::Random),
        Some(FactionEntry::Word(word)) => {
            return Err(AdventureFileError::Format(format!(
                "bad faction `{word}` of colour {}",
                entry.colour
            )));
        }
    };
    Ok(PlayerChoices {
        colour: entry.colour,
        human: entry.human,
        faction,
        hero: entry.hero.map(HeroTypeId::from_raw),
        bonus: entry.bonus.map(|bonus| match bonus {
            BonusEntry::Artifact => BonusChoice::Artifact,
            BonusEntry::Gold => BonusChoice::Gold,
            BonusEntry::Resource => BonusChoice::Resource,
            BonusEntry::Random => BonusChoice::Random,
        }),
        handicap: match entry.handicap {
            None => Handicap::None,
            Some(HandicapEntry::Mild) => Handicap::Mild,
            Some(HandicapEntry::Severe) => Handicap::Severe,
        },
    })
}

/// The first format version whose files name the game's difficulty: an earlier file has none and
/// reads as the import's (it is refused by its version), a later one without it is malformed.
const DIFFICULTY_SINCE: u32 = 2;

/// The replay as TOML, in this build's format ([`h3_sim::adventure::replay::REPLAY_FORMAT_VERSION`],
/// the module's docs).
///
/// # Errors
///
/// The serializer's error (none for a replay this tool recorded).
pub fn replay_to_toml(replay: &Replay) -> Result<String> {
    let h = &replay.header;
    let file = ReplayFile {
        commands: replay
            .commands
            .iter()
            .map(|(p, c)| format_command(*p, c))
            .collect(),
        checkpoints: replay.checkpoints.iter().map(|h| hex64(*h)).collect(),
        replay: Meta {
            format: h.format_version,
            engine: h.engine_version.clone(),
            seed: replay.seed.to_string(),
            difficulty: Some(replay.difficulty),
            endless: replay.endless,
            networked: replay.networked,
            packs: h
                .packs
                .iter()
                .map(|(id, v)| [id.clone(), v.clone()])
                .collect(),
            profile: h.profile.clone(),
            options: crate::option_entries(&h.options),
            ruleset_hash: hex64(h.ruleset_hash),
            adventure_ruleset_hash: hex64(h.adventure_ruleset_hash),
            town_ruleset_hash: Some(hex64(h.town_ruleset_hash)),
            rng: h.rng_algorithm.clone(),
            rng_version: h.rng_version,
            hash: h.hash_algorithm.clone(),
            hash_version: h.hash_version,
            game_state_hash_version: h.game_state_hash_version,
            adventure_state_hash_version: h.adventure_state_hash_version,
            checkpoint_every: replay.checkpoint_every,
        },
        map: MapEntry {
            path: replay.map.path.clone(),
            hash: hex64(replay.map.content_hash),
            import_version: replay.map.import_version,
        },
        result: ResultEntry {
            day: replay.final_day,
            final_hash: hex64(replay.final_hash),
        },
        players: replay.players.iter().map(player_entry).collect(),
    };
    toml::to_string_pretty(&file).map_err(|e| AdventureFileError::Format(e.to_string()))
}

/// Parses a replay file of any format version (an earlier file parses as far as its fields go,
/// the module's docs, and [`ReplayHeader::check`] refuses it by its version).
/// Its rules and map are loaded by [`verify_file`].
///
/// # Errors
///
/// [`AdventureFileError::Format`]: malformed TOML, an unknown key, a bad number, hash or command,
/// no difficulty in a file of format v2 or later.
pub fn parse_replay(text: &str) -> Result<Replay> {
    let f: ReplayFile =
        toml::from_str(text).map_err(|e| AdventureFileError::Format(e.to_string()))?;
    let m = f.replay;
    let difficulty = match m.difficulty {
        Some(difficulty) => difficulty,
        None if m.format < DIFFICULTY_SINCE => h3_game::DEFAULT_DIFFICULTY,
        None => {
            return Err(AdventureFileError::Format(format!(
                "format {} needs a difficulty",
                m.format
            )));
        }
    };
    Ok(Replay {
        header: ReplayHeader {
            format_version: m.format,
            engine_version: m.engine,
            packs: m.packs.into_iter().map(|[id, v]| (id, v)).collect(),
            profile: m.profile,
            options: crate::option_values(&m.options),
            ruleset_hash: parse_hex64(&m.ruleset_hash)?,
            adventure_ruleset_hash: parse_hex64(&m.adventure_ruleset_hash)?,
            town_ruleset_hash: m.town_ruleset_hash.as_deref().map_or(Ok(0), parse_hex64)?,
            rng_algorithm: m.rng,
            rng_version: m.rng_version,
            hash_algorithm: m.hash,
            hash_version: m.hash_version,
            game_state_hash_version: m.game_state_hash_version,
            adventure_state_hash_version: m.adventure_state_hash_version,
        },
        map: MapRef {
            path: f.map.path,
            content_hash: parse_hex64(&f.map.hash)?,
            import_version: f.map.import_version,
        },
        seed: m
            .seed
            .parse()
            .map_err(|_| AdventureFileError::Format(format!("bad seed `{}`", m.seed)))?,
        difficulty,
        endless: m.endless,
        networked: m.networked,
        players: f
            .players
            .into_iter()
            .map(parse_player)
            .collect::<Result<_>>()?,
        commands: f
            .commands
            .iter()
            .map(|c| parse_command(c))
            .collect::<Result<_>>()?,
        checkpoint_every: m.checkpoint_every,
        checkpoints: f
            .checkpoints
            .iter()
            .map(|h| parse_hex64(h))
            .collect::<Result<_>>()?,
        final_day: f.result.day,
        final_hash: parse_hex64(&f.result.final_hash)?,
    })
}

/// Result of verifying a replay file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// The map's path.
    pub map: String,
    /// Number of commands.
    pub commands: usize,
    /// The final day.
    pub day: u32,
    /// Final state hash.
    pub final_hash: u64,
}

/// Loads a replay file, its packs from `packs_dir` with the setup its header records (its load
/// order as the ranking, its options; E18 T4) and its map below `root`, and verifies it at the
/// replay's difficulty.
///
/// # Errors
///
/// The first [`AdventureFileError`].
pub fn verify_file(path: &Path, packs_dir: &Path, root: &Path) -> Result<Verified> {
    let replay = parse_replay(&read_text(path)?)?;
    let ids: Vec<String> = replay
        .header
        .packs
        .iter()
        .map(|(id, _)| id.clone())
        .collect();
    // The header's load order as the ranking reproduces it, with its options (E18 T4).
    let setup = RulesetSetup::new(replay.header.profile.as_str())
        .with_ranking(&ids)
        .with_options(replay.header.options.iter().cloned());
    let rules = load_rules_setup(packs_dir, &ids, &setup)?;
    // The header first: a replay of other rules is refused before its map is read.
    replay
        .header
        .check(&rules)
        .map_err(AdventureFileError::Replay)?;
    // The map by its hash before its bytes are parsed: an untrusted file is read only when it is
    // the one the replay names.
    let (bytes, map) = read_map(root, &replay.map.path)?;
    if map.content_hash != replay.map.content_hash {
        return Err(AdventureFileError::Replay(ReplayError::Incompatible(
            "map.hash",
        )));
    }
    let setup = import_map(root, &replay.map.path, &bytes, &rules)?;
    replay
        .verify(&rules, &map, &setup)
        .map_err(AdventureFileError::Replay)?;
    Ok(Verified {
        map: replay.map.path,
        commands: replay.commands.len(),
        day: replay.final_day,
        final_hash: replay.final_hash,
    })
}

#[cfg(test)]
mod tests;
