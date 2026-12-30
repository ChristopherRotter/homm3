//! The published language: every message on the wire, in both directions (ADR-0018 points 4–7;
//! the catalogue in `docs/epics/E16-design.md` §2).
//!
//! These are the protocol's own types, never the engine's: [`crate::map`] translates, with
//! exhaustive matches, so a new engine variant needs its wire variant here (ADR-0018 point 5,
//! amended 2026-10-10). Serde's
//! default, externally tagged enum form with struct variants and `deny_unknown_fields`; no
//! `tag`, `untagged` or `flatten`, so the same types also encode in a format that is not
//! self-describing. Integers only; a 64-bit value travels as a string ([`WireU64`]); content
//! is named by the ruleset's dense handles, whose keys the [`Manifest`] carries. Stacks and
//! hexes are the engine's indices (hex `x + y × width`, the width in [`Field`]).
//!
//! Provisional (E16 M1 review): the message schema inside ADR-0018. The whole game's types are in
//! [`game`] (E16 M5), a game in setup's in [`setup`] (E24 M8 T7b1), a network game's save's in
//! [`save`] (E24 M8, v168).

pub mod game;
pub mod save;
pub mod setup;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A 64-bit value on the wire: a decimal string, since JavaScript clients lose precision above
/// 2^53 (ADR-0018 point 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WireU64(pub u64);

impl Serialize for WireU64 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for WireU64 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)
            .and_then(|text| text.parse().map(Self).map_err(D::Error::custom))
    }
}

impl fmt::Display for WireU64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A side of the battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The attacker (the left side).
    Attacker,
    /// The defender (the right side).
    Defender,
}

/// A hero's sex, as its map gave it (v35, CLT-Q6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    /// Male.
    Male,
    /// Female.
    Female,
}

/// What a connection asks to be in a game, and what it holds once joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seat {
    /// The attacker's seat.
    Attacker,
    /// The defender's seat.
    Defender,
    /// A spectator: no seat, what is public to both sides (E16 M2 T4, the battle's spectator
    /// viewer, SRV-Q4).
    Spectator,
}

/// What a spell or a command is aimed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Target {
    /// Nothing: a spell without a target, or no second target.
    None {},
    /// A stack, by its id.
    Stack {
        /// The stack's id.
        stack: u8,
    },
    /// A hex, by its index.
    Hex {
        /// The hex's index.
        hex: u8,
    },
}

/// A battle command, in both directions: a client sends one, the server lists the legal ones and
/// echoes the one it applied. It names no side: the actor is the connection's seat (ADR-0018
/// point 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Command {
    /// Walk to a hex.
    Move {
        /// The destination hex.
        to: u8,
    },
    /// Walk to `from` (or stay) and strike `target` in melee.
    Attack {
        /// The enemy stack.
        target: u8,
        /// The position to strike from (a two-hex stack's rear hex).
        from: u8,
    },
    /// Shoot at `target`.
    Shoot {
        /// The enemy stack.
        target: u8,
        /// The target's hex aimed at: its front hex, or (area shots) a two-hex target's rear hex.
        at: u8,
    },
    /// Postpone the turn to the wait phase.
    Wait {},
    /// End the turn with the Defend bonus.
    Defend {},
    /// Heal an allied stack with the commanded First Aid Tent.
    Heal {
        /// The allied stack.
        target: u8,
    },
    /// End the tactics phase.
    EndTactics {},
    /// Retreat from the battle.
    Retreat {},
    /// Surrender and pay the price.
    Surrender {},
    /// The hero casts a spell; the active stack's turn goes on.
    Cast {
        /// The spell's handle.
        spell: u16,
        /// What it is aimed at.
        target: Target,
        /// Its second target (Teleport's destination, Sacrifice's victim), else `None`.
        second: Target,
    },
    /// The active stack casts its own spell as its action.
    CreatureCast {
        /// What it is aimed at.
        target: Target,
    },
    /// The active stack shoots the town's walls at a wall-shot target (v31).
    ShootWall {
        /// The target's index (0 upper tower to 7 keep in the original's field).
        part: u8,
    },
    /// At the automatic Ballista's turn handed to its side, the machine acts on its own (v93,
    /// BAT-Q65 (b)); with `ask_no_more` the side is not asked again this battle (the original's
    /// question's Cancel).
    Automatic {
        /// Not asked again this battle.
        ask_no_more: bool,
    },
}

/// How a battle ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Outcome {
    /// The side won: the other has no living stacks.
    Victory {
        /// The winner.
        side: Side,
    },
    /// Neither side won.
    Draw {},
    /// The side retreated; the other wins.
    Retreat {
        /// The side that retreated.
        side: Side,
    },
    /// The side surrendered; the other wins.
    Surrender {
        /// The side that surrendered.
        side: Side,
    },
    /// The side's player stayed away beyond the ranked game's grace (E16 M4 T3a): the other wins,
    /// the battle left where it stood. Only in `GameEnded`.
    Forfeit {
        /// The side that forfeited.
        side: Side,
    },
    /// Both seats of the ranked game were empty when one's grace ran out (E16 M4 T3a): the game
    /// is void, a no-show each. Only in `GameEnded`.
    NoShow {},
    /// The ranked game did not verify (E16 M4 T3b; `E16-design.md` §8): void and unrated, its
    /// replay withheld. Only in `GameEnded`.
    Unverified {},
}

/// Why a command was rejected: the engine's errors one to one, then the session's own codes.
/// The text is the client's. A rejected command changed nothing.
#[allow(missing_docs)] // the engine's error names; their meaning is in `h3_battle::CommandError`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RejectCode {
    BattleOver,
    NotYourTurn,
    AlreadyWaited,
    InvalidHex,
    Unreachable,
    NoSuchTarget,
    NotAnEnemy,
    NotAdjacent,
    MustShoot,
    CannotShoot,
    NotOnTarget,
    NoMelee,
    CannotHeal,
    NotAPatient,
    InTacticsPhase,
    NoTacticsPhase,
    OutsideZone,
    CannotRetreat,
    CannotSurrender,
    CannotAffordSurrender,
    NotInSpellBook,
    NotACombatSpell,
    AlreadyCast,
    NotCastable,
    NotEnoughMana,
    InvalidSpellTarget,
    CannotCast,
    CastingForbidden,
    SpellLevelBarred,
    /// The stack cannot shoot the walls (v31).
    CannotShootWalls,
    /// No such standing wall part (v31).
    NoSuchPart,
    /// At the automatic Ballista's turn handed to its side only leaving or `Automatic` (v93).
    AutomaticOnly,
    /// No automatic turn awaits the side's decision (v93).
    NotAutomatic,
    /// The connection holds no seat that may act (a spectator, or not joined).
    NotSeated,
    /// The game has not started (a seat is still empty).
    NotStarted,
    /// The game is not over (the replay comes after it).
    NotOver,
    /// The game's journal did not re-run to the game as played: its replay is withheld (E16 M2
    /// T3).
    Unverified,
    /// Only the game's host may do this (E16 M2 T4c); a ranked game has none (E16 M4 T3a).
    NotHost,
    /// The game has started: its configuration is fixed (E16 M2 T4c).
    AlreadyStarted,
    /// Only a ranked game pauses by agreement (E16 M4 T6); an unranked one has its host's `Pause`.
    NotRanked,
    /// The seat asked for a pause already since the game last moved on, or a proposal waits for
    /// its answer (E16 M4 T6).
    AlreadyAsked,
    /// The seat proposed as many agreed pauses as its ladder allows in a game (E16 M4 T6).
    NoPausesLeft,
    /// The proposed pause is of no length, or longer than its ladder allows (E16 M4 T6).
    BadPauseLength,
    /// The other seat proposed no pause to answer (E16 M4 T6).
    NoProposal,
}

/// The flags of a strike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strike {
    /// A retaliation.
    pub retaliation: bool,
    /// A shot.
    pub ranged: bool,
    /// A hit beside the main target (a breath, a cloud, a cleave).
    pub secondary: bool,
    /// The Death Blow doubled it.
    pub death_blow: bool,
    /// Good luck raised it.
    pub lucky: bool,
    /// An ability doubled it.
    pub double_damage: bool,
}

/// What a spell's battlefield obstacle does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ObstacleKind {
    /// Blocks its hexes (Force Field).
    Wall {},
    /// Burns a stack in its hexes (Fire Wall).
    Fire {},
    /// Stops a walker; hidden from the other side (Quicksand).
    Pit {},
    /// Goes off under an enemy; hidden from the other side (Land Mine).
    Mine {},
}

/// One battle event, already projected for its viewer (ADR-0018 point 7). The fields are the
/// engine's (`h3_battle::EventKind`), with stacks and hexes as indices and content as handles.
#[allow(missing_docs)] // the variants and fields are documented on `h3_battle::EventKind`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Event {
    TacticsStarted {
        side: Side,
        columns: u8,
    },
    TacticsEnded {},
    RoundStarted {
        round: u16,
    },
    TurnStarted {
        stack: u8,
    },
    Moved {
        stack: u8,
        from: u8,
        to: u8,
    },
    Waited {
        stack: u8,
    },
    Defended {
        stack: u8,
    },
    Struck {
        attacker: u8,
        target: u8,
        damage: WireU64,
        kills: u32,
        flags: Strike,
    },
    Reflected {
        stack: u8,
        damage: WireU64,
        kills: u32,
    },
    LifeDrained {
        stack: u8,
        hit_points: WireU64,
        resurrected: u32,
    },
    DeathStared {
        attacker: u8,
        target: u8,
        kills: u32,
    },
    Regenerated {
        stack: u8,
        hit_points: u32,
    },
    Healed {
        healer: u8,
        target: u8,
        hit_points: u32,
    },
    GoodMorale {
        stack: u8,
    },
    BadMorale {
        stack: u8,
    },
    Frightened {
        stack: u8,
    },
    TurnPassed {
        stack: u8,
    },
    SpellCast {
        side: Side,
        spell: u16,
        target: Target,
        second: Target,
    },
    StackCast {
        stack: u8,
        spell: u16,
        target: Target,
    },
    PeriodicCast {
        stack: u8,
        spell: u16,
    },
    OpeningSpell {
        side: Side,
        spell: u16,
    },
    ManaChanneled {
        side: Side,
        mana: u16,
    },
    ManaDrained {
        stack: u8,
        side: Side,
        mana: u16,
    },
    CreatureRaise {
        stack: u8,
        target: u8,
    },
    RoseFromCorpse {
        stack: u8,
        corpse: u8,
        creature: u16,
        count: u32,
        hex: u8,
    },
    SpellDrawn {
        stack: u8,
        spell: u16,
    },
    SpellResisted {
        target: u8,
    },
    SpellRedirected {
        from: u8,
        to: u8,
    },
    StrikeSpell {
        striker: u8,
        target: u8,
        spell: u16,
    },
    StrikeDamage {
        striker: u8,
        target: u8,
        damage: WireU64,
        kills: u32,
    },
    Poisoned {
        stack: u8,
        hit_points: u32,
    },
    SpellDamage {
        target: u8,
        value: WireU64,
        caster: WireU64,
        damage: WireU64,
        kills: u32,
    },
    SpellHealed {
        target: u8,
        hit_points: u32,
    },
    EffectApplied {
        target: u8,
        spell: u16,
        rounds: Option<u16>,
    },
    EffectEnded {
        target: u8,
        spell: u16,
    },
    ObstaclePlaced {
        side: Side,
        spell: u16,
        hexes: Vec<u8>,
    },
    ObstacleRemoved {
        spell: u16,
        hexes: Vec<u8>,
    },
    NaturalObstacleRemoved {
        anchor: u8,
        hexes: Vec<u8>,
    },
    ObstacleRevealed {
        side: Side,
        spell: u16,
        hexes: Vec<u8>,
    },
    ObstacleTriggered {
        stack: u8,
        spell: u16,
        hex: u8,
    },
    SpellRaised {
        target: u8,
        hit_points: WireU64,
        creatures: u32,
        temporary: bool,
    },
    Sacrificed {
        victim: u8,
        creatures: u32,
    },
    Reborn {
        stack: u8,
        creatures: u32,
    },
    StackCreated {
        stack: u8,
        creature: u16,
        count: u32,
        hex: u8,
        original: Option<u8>,
    },
    NotCreated {
        side: Side,
        creature: u16,
        count: u32,
        original: Option<u8>,
    },
    TurnedSummoned {
        stack: u8,
        rounds: u16,
    },
    Vanished {
        stack: u8,
        creatures: u32,
    },
    Teleported {
        stack: u8,
        from: u8,
        to: u8,
    },
    GateOpened {},
    GateClosed {},
    MoatDamage {
        stack: u8,
        hex: u8,
        damage: WireU64,
        kills: u32,
    },
    /// A wall shot (v31): aimed at one wall part, it hit `part` for `damage` (0 to 2).
    WallShot {
        stack: u8,
        aimed: u8,
        part: u8,
        damage: u8,
    },
    /// Earthquake's hits on a wall part (v31).
    WallQuaked {
        part: u8,
        damage: u8,
    },
    /// A wall part was destroyed (v31).
    WallDestroyed {
        part: u8,
    },
    BattleEnded {
        result: Outcome,
    },
}

/// How a stack's damage rolls under Bless or Curse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DamageRoll {
    /// Rolled at random.
    Random {},
    /// Blessed: the maximum, raised by `value` percent.
    Maximum {
        /// The blessing's value.
        value: u16,
    },
    /// Cursed: the minimum, lowered by `value` percent.
    Minimum {
        /// The curse's value.
        value: u16,
    },
}

/// A timed effect on a stack. What the stack's effects change together (its protections, its
/// status, …) follows from its effects and the spells' data (BAT-MAG-011); the values a client
/// shows without the rules are on the stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    /// The spell's handle.
    pub spell: u16,
    /// Rounds left; `None` for the rest of the battle.
    pub rounds: Option<u16>,
    /// The first cast's mastery (0 none to 3 expert).
    pub mastery: u8,
    /// The spell's effect at that mastery.
    pub value: u16,
    /// What it added to the stack's attack (negative: took from it).
    pub attack: i16,
    /// What it added to the stack's defense.
    pub defense: i16,
    /// What it added to the stack's speed.
    pub speed: i16,
}

/// One stack as its viewer sees it (the public stack values; the sim's observation encoding in
/// named fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stack {
    /// The stack's id (its index).
    pub id: u8,
    /// Its owner.
    pub side: Side,
    /// Who commands it now (the other side while it is hypnotized).
    pub controller: Side,
    /// Its army slot; 255 for a stack created in battle.
    pub slot: u8,
    /// Its creature's handle.
    pub creature: u16,
    /// Its position: its hex, or a two-hex stack's rear hex.
    pub hex: u8,
    /// Whether it has creatures left.
    pub alive: bool,
    /// Creatures in it.
    pub count: u32,
    /// Creatures at the battle's start, or when the battle created it (the resurrection limit).
    pub base_count: u32,
    /// The top creature's hit points.
    pub top_hp: u32,
    /// A creature's full hit points.
    pub max_hp: u32,
    /// Attack now, with the timed effects (without the melee or ranged bonus).
    pub attack: i32,
    /// Defense now, with the timed effects.
    pub defense: i32,
    /// The damage range's low end.
    pub damage_min: u16,
    /// The damage range's high end.
    pub damage_max: u16,
    /// Speed now, with the timed effects.
    pub speed: u8,
    /// Morale now, with its timed effects (Mirth, Sorrow), clamped to the roll levels.
    pub morale: i8,
    /// Luck now, with its timed effects (Fortune, Misfortune), clamped to the roll levels (0 and
    /// up).
    pub luck: i8,
    /// Morale before the roll levels' clamp, the stats dialog's value (v37, CLT-Q40), saturated to
    /// `i8`.
    pub unclamped_morale: i8,
    /// Luck before the roll levels' clamp, below 0 too (v37, CLT-Q40), saturated to `i8`.
    pub unclamped_luck: i8,
    /// Shots left.
    pub shots: u16,
    /// Retaliations per round (255: unlimited).
    pub retaliations: u8,
    /// Retaliations left this round (255: unlimited).
    pub retaliations_left: u8,
    /// Hit points regenerated at its turn's start.
    pub regeneration: u16,
    /// It has acted this round.
    pub acted: bool,
    /// It has waited this round.
    pub waited: bool,
    /// It has retaliated this round.
    pub retaliated: bool,
    /// It defends.
    pub defending: bool,
    /// It had good morale this round.
    pub had_morale: bool,
    /// Its turn has started this round.
    pub started: bool,
    /// It takes two hexes.
    pub two_hex: bool,
    /// It flies.
    pub flies: bool,
    /// It shoots.
    pub shooter: bool,
    /// It is a war machine.
    pub war_machine: bool,
    /// Its shots have no distance penalty.
    pub no_distance_penalty: bool,
    /// It shoots while an enemy stands next to it.
    pub shoots_when_adjacent: bool,
    /// It fights on its native terrain.
    pub native: bool,
    /// It was created in the battle.
    pub created: bool,
    /// It is a clone.
    pub clone: bool,
    /// It was raised from a corpse in the battle (a Pit Lord's Demons).
    pub raised: bool,
    /// A clone's rounds left (0: not a clone).
    pub clone_rounds: u16,
    /// For a clone its original, for a stack with a living clone that clone; a crowded original
    /// that became its own clone links to itself (quirk BAT-QUIRK-7).
    pub clone_link: Option<u8>,
    /// Its creatures raised for this battle only.
    pub temporary: u32,
    /// Its corpse: 0 while it lives or until its death is marked, then the order of its death
    /// among the battle's corpses; 65 535 if it left none.
    pub corpse: u16,
    /// The stacks whose strike bound it, by id, ascending.
    pub bound_by: Vec<u8>,
    /// The tenths of its hit points Poison took for good.
    pub poison: u8,
    /// A creature's hit points at the battle's start if Poison or Age changed them (0: unchanged).
    pub start_hp: u32,
    /// Its casts left.
    pub casts_left: u8,
    /// How many spells the active stack's cast could draw for it (its viewer's helpful caster).
    pub cast_candidates: u8,
    /// The melee attack bonus of its timed effects.
    pub melee_attack_bonus: u8,
    /// The ranged attack bonus of its timed effects.
    pub ranged_attack_bonus: u8,
    /// How its damage rolls (Bless, Curse).
    pub damage_roll: DamageRoll,
    /// Its speed share in percent (100: not slowed).
    pub speed_percent: u8,
    /// Its timed effects, by spell handle.
    pub effects: Vec<Effect>,
}

/// The public part of a hero leading a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    /// The hero type's handle.
    pub hero_type: u16,
    /// Attack skill.
    pub attack: u8,
    /// Defense skill.
    pub defense: u8,
    /// Spell power.
    pub power: u8,
    /// Knowledge.
    pub knowledge: u8,
    /// Mana now.
    pub mana: u16,
    /// Mana at most.
    pub max_mana: u16,
    /// Casts this round.
    pub casts: u8,
    /// It commands its Ballista.
    pub commands_ballista: bool,
    /// It commands its First Aid Tent.
    pub commands_tent: bool,
    /// It commands its Catapult in a siege (v31).
    pub commands_catapult: bool,
    /// It carries a spell book.
    pub spell_book: bool,
    /// Its sex where its map gave it one, for viewers (v35, CLT-Q6): `None` the hero type's own.
    pub sex: Option<Sex>,
}

/// The commanded Ballista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ballista {
    /// The hero's Artillery level, 1 to 3 (v33).
    pub level: u8,
    /// Shots per turn.
    pub shots: u8,
    /// Its double-damage chance in basis points.
    pub double_damage_chance_bp: u16,
}

/// A spell in the hero's book.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookSpell {
    /// The spell's handle.
    pub spell: u16,
    /// The hero's mastery of it (0 none to 3 expert).
    pub mastery: u8,
}

/// A single spell's damage bonus of a hero (a specialty).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellBonus {
    /// The spell's handle.
    pub spell: u16,
    /// More damage from the spell, in basis points.
    pub damage_bp: u32,
    /// A specialty's growth per hero level, in basis points.
    pub per_level_bp: u32,
    /// The hero's level for the specialty.
    pub level: u8,
}

/// What a hero adds to the immunity of the stacks it controls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defences {
    /// The spells they are never affected by, by handle.
    pub spells: Vec<u16>,
    /// The highest level of the spells they are never affected by (Dispel excepted).
    pub up_to_level: Option<u8>,
    /// They are immune to mind spells.
    pub mind: bool,
}

/// A spell a hero casts at its side's first activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningSpell {
    /// The spell's handle.
    pub spell: u16,
    /// Its mastery (0 none to 3 expert).
    pub mastery: u8,
    /// Its power, the duration of its effects.
    pub power: u16,
}

/// The private part of the viewer's own hero (ADR-0013 point 9), its hidden magic among it
/// (BAT-Q26).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnHero {
    /// Tactics level.
    pub tactics: u8,
    /// Ranged damage bonus in basis points.
    pub ranged_bonus_bp: u32,
    /// Melee damage bonus in basis points.
    pub melee_bonus_bp: u32,
    /// Damage reduction in basis points.
    pub damage_reduction_bp: u32,
    /// The commanded Ballista, if any.
    pub ballista: Option<Ballista>,
    /// The commanded tent's heal bonus in basis points, if it commands one.
    pub tent_heal_bonus_bp: Option<u32>,
    /// The commanded Catapult's Ballistics level, if it commands one (v31).
    pub catapult_level: Option<u8>,
    /// The surrender discount in basis points.
    pub surrender_discount_bp: u16,
    /// The gold it can pay.
    pub funds: u32,
    /// The price of surrendering now, if the side may.
    pub surrender_price: Option<u32>,
    /// Its spell book with the masteries, by spell handle.
    pub spell_book: Vec<BookSpell>,
    /// More damage from every spell, in basis points.
    pub spell_damage_bp: u32,
    /// More damage from the spells of each school, in basis points, by school handle.
    pub school_damage_bp: Vec<u32>,
    /// The damage bonuses of single spells.
    pub spell_bonuses: Vec<SpellBonus>,
    /// The resistance of its side's stacks to hostile spells, in basis points.
    pub magic_resistance_bp: u32,
    /// Rounds added to the duration of its timed spells.
    pub duration_bonus: u16,
    /// It forbids every cast in the battle.
    pub no_casting: bool,
    /// The highest spell level it allows in the battle, if it limits them.
    pub level_limit: Option<u8>,
    /// What it adds to the immunity of the stacks it controls.
    pub defences: Defences,
    /// It negates immunities and resistance.
    pub negates: bool,
    /// Its opening spells, in their order.
    pub opening: Vec<OpeningSpell>,
    /// Its side's first activation, when it casts them, is still to come.
    pub opening_due: bool,
    /// Its Eagle Eye's chance to pick a spell at a cast of the enemy hero, in percent.
    pub eagle_chance: u8,
    /// The spells its Eagle Eye may pick, by handle.
    pub eagle_spells: Vec<u16>,
    /// The spells its Eagle Eye picked so far, by handle.
    pub learned: Vec<u16>,
}

/// One side's public state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SideView {
    /// It may retreat, as the viewer knows it (BAT-FLE-001): at a town the defender's rests on its
    /// Escape Tunnel, which shows to the defender only, `false` (unknown) to the attacker and a
    /// spectator (BAT-SIE-024, BAT-Q50 (4)).
    pub may_retreat: bool,
    /// It may surrender at all (whether the viewer can pay is in [`OwnHero`]).
    pub may_surrender: bool,
    /// Round starts since its periodic casters cast (at most 255).
    pub periodic_rounds: u8,
    /// The creature's handle its Summon Elemental casts are bound to, once it cast one.
    pub summoned: Option<u16>,
    /// The change of its hero's spell costs from the creatures in the armies (0 without a hero).
    pub cost_change: i8,
    /// Its hero forbids every cast (the Orb of Inhibition, BAT-MAG-061; v69, the client lane's
    /// gap G1): public, as the original's spell book names the Orb's wearer to both sides.
    pub forbids_casting: bool,
    /// Its hero's spell level limit (Recanter's Cloak, BAT-MAG-062; v69, G1): `None` without one
    /// or without a hero; public, as the original's spell book shows it to both sides.
    pub spell_level_limit: Option<u8>,
    /// Its player is human (v32, ADR-0023 point 7).
    pub human: bool,
    /// It is still asked at its automatic Ballista's turn whether to leave the battle (v93,
    /// BAT-Q65 (b)): the setup marked it and its `Automatic { ask_no_more: true }` has not
    /// cleared it.
    pub leave_question: bool,
    /// Its player's colour, 0 red to 7 pink, for viewers (v35, CLT-Q6): `None` no player or not
    /// known (a viewer takes red for the attacker, blue for the defender).
    pub colour: Option<u8>,
    /// Its hero's public part, if a hero leads it.
    pub hero: Option<Hero>,
}

/// A running tactics phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tactics {
    /// The side that places its stacks.
    pub side: Side,
    /// Its zone in columns.
    pub columns: u8,
}

/// A natural obstacle a spell can remove.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovableObstacle {
    /// Its anchor hex.
    pub anchor: u8,
    /// The hexes it blocks.
    pub hexes: Vec<u8>,
    /// Its obstacle type's handle ([`KeyTables::obstacles`]), if the battle's setup named one
    /// (v22): which picture a client draws.
    pub kind: Option<u16>,
}

/// A spell's obstacle the viewer sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellObstacle {
    /// The spell's handle.
    pub spell: u16,
    /// What it does.
    pub kind: ObstacleKind,
    /// The side that placed it.
    pub side: Side,
    /// Its hexes.
    pub hexes: Vec<u8>,
    /// Rounds left.
    pub rounds: u8,
    /// Its damage, for the burning and exploding kinds.
    pub value: WireU64,
    /// Whether the other side sees it.
    pub revealed: bool,
}

/// The battle as one viewer, a side or a spectator, sees it (`h3_battle::observe_as`, ADR-0018
/// point 7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// The side this observation is for; the attacker for a spectator's.
    pub viewer: Side,
    /// A spectator's observation (E16 M2 T4): what is public to both sides, no side's private
    /// part.
    pub spectator: bool,
    /// The round (0 in the tactics phase).
    pub round: u16,
    /// The running tactics phase.
    pub tactics: Option<Tactics>,
    /// The round's wait phase has begun: only stacks that waited are left to act.
    pub wait_phase: bool,
    /// The stack whose turn it is.
    pub active: Option<u8>,
    /// The side the speed tie-break counts as activated last (BAT-TRN-001): the side of the last
    /// stack that took a turn, but the defender after the attacker's Catapult (BAT-SIE-011).
    pub last_side_acted: Option<Side>,
    /// How the battle ended, once it is over.
    pub result: Option<Outcome>,
    /// The spell the active stack drew, if it is a random caster the viewer commands.
    pub drawn: Option<u16>,
    /// The battlefield's terrain handle.
    pub terrain: Option<u16>,
    /// The special battlefield's handle ([`KeyTables::battlefields`]), if any (v28).
    pub battlefield: Option<u16>,
    /// The battle is at an anti-magic garrison: neither side casts (v28).
    pub anti_magic: bool,
    /// The game's difficulty, 0 (Easy) to 4 (Impossible) (v32, ADR-0023 point 7).
    pub difficulty: u8,
    /// The battlefield picture's variant, 0 to 2, for viewers (v35, CLT-Q4): `None` not known (a
    /// viewer takes 2).
    pub background: Option<u8>,
    /// The town the battle is fought at (v30, ADR-0023): its walls, gate and moat.
    pub siege: Option<Siege>,
    /// The attacker's and the defender's public state.
    pub sides: [SideView; 2],
    /// The attacker's and the defender's hero's morale and luck effects with their sources, in
    /// the setup's order; empty without a hero (v37, CLT-Q40: public, for viewers).
    pub morale_and_luck: [Vec<MoraleLuck>; 2],
    /// The private part of the viewer's own hero.
    pub own_hero: Option<OwnHero>,
    /// Every stack, by id.
    pub stacks: Vec<Stack>,
    /// The hexes natural obstacles block.
    pub obstacles: Vec<u8>,
    /// The anchor hexes that belong to their obstacles.
    pub obstacle_anchors: Vec<u8>,
    /// The natural obstacles a spell can remove.
    pub removable_obstacles: Vec<RemovableObstacle>,
    /// The absolute obstacle's type handle ([`KeyTables::obstacles`]), if the battle's setup named
    /// one (v22): its hexes are among [`Self::obstacles`], its place is its type's.
    pub absolute_obstacle: Option<u16>,
    /// The hexes a removal of a natural obstacle cleared: they lead to no obstacle any more.
    pub obstacles_cleared: Vec<u8>,
    /// The spell obstacles the viewer sees, in the order they were placed.
    pub spell_obstacles: Vec<SpellObstacle>,
}

/// The town a battle is fought at as the battle shows it (`h3_battle::SiegeState`, v30; the
/// wall parts since v31).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Siege {
    /// The town's faction handle.
    pub faction: u16,
    /// Its fort level: 0 none, 1 Fort, 2 Citadel, 3 Castle.
    pub fort: u8,
    /// Its moat: 0 absent, 1 harmless, 2 damaging.
    pub moat: u8,
    /// The gate is open.
    pub gate_open: bool,
    /// The standing wall hexes, the gate's included until it is destroyed.
    pub walls: Vec<u8>,
    /// The moat's hexes now (the bridges only while the gate is closed).
    pub moat_hexes: Vec<u8>,
    /// Each wall part's hit points by index (v31; 0 destroyed or not set up).
    pub parts: Vec<u8>,
    /// The town's buildings that change its defender's morale and luck (v37, CLT-Q40).
    pub bonuses: Vec<TownBonus>,
}

/// A siege town's building that changes its defender's morale and luck (v37, CLT-Q40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownBonus {
    /// The building's index in the town's faction's town record.
    pub building: u8,
    /// Its morale change.
    pub morale: i8,
    /// Its luck change.
    pub luck: i8,
}

/// Whose stacks a hero's effect reaches (v37).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Affects {
    /// The hero's own side's.
    Own,
    /// The other side's.
    Enemy,
    /// Both sides'.
    Both,
}

/// Where a hero's morale or luck effect comes from (v37, CLT-Q40; `h3_contracts::EffectSource`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// A secondary skill at its level, 1 (Basic) to 3 (Expert).
    Skill {
        /// The skill's handle ([`KeyTables::skills`]).
        skill: u16,
        /// Its level.
        level: u8,
    },
    /// A worn artifact or a part of a worn combination, by handle ([`KeyTables::artifacts`]).
    Artifact {
        /// The artifact type's handle.
        artifact: u16,
    },
    /// The hero type's specialty.
    Specialty,
    /// An adventure-map object visited since the hero's last battle, by its once-mark.
    Visit {
        /// The once-mark.
        mark: u8,
    },
    /// A town building of the hero's owner (its Grail building).
    Building {
        /// The town's faction handle.
        faction: u16,
        /// The building's index in the faction's town record.
        index: u8,
    },
    /// What no other source names (the original's temporary lines).
    Temporary,
}

/// A hero's morale or luck effect with its source (v37, CLT-Q40; `h3_contracts::BattleEffect`'s
/// morale and luck kinds): public, for viewers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoraleLuck {
    /// A morale change.
    Morale {
        /// The change.
        amount: i8,
        /// Whose stacks.
        affects: Affects,
        /// Where it comes from.
        source: Source,
    },
    /// A luck change.
    Luck {
        /// The change.
        amount: i8,
        /// Whose stacks.
        affects: Affects,
        /// Where it comes from.
        source: Source,
    },
    /// A morale cap (the Spirit of Oppression).
    MoraleAtMost {
        /// The highest morale.
        value: i8,
        /// Whose stacks.
        affects: Affects,
        /// Where it comes from.
        source: Source,
    },
    /// A luck cap (the Hourglass of the Evil Hour).
    LuckAtMost {
        /// The highest luck.
        value: i8,
        /// Whose stacks.
        affects: Affects,
        /// Where it comes from.
        source: Source,
    },
    /// Factions that count as one alignment for the side's army-alignment morale (the Angelic
    /// Alliance).
    AlignmentGroup {
        /// The factions' handles.
        factions: Vec<u16>,
        /// Where it comes from.
        source: Source,
    },
}

/// A content pack the game is made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackRef {
    /// The pack's id.
    pub id: String,
    /// The pack's version.
    pub version: String,
}

/// A game option a game's ruleset sets off its default (E16 M7 T4; ADR-0031 points 5 and 6): its
/// key and value, as the replay header records it. A ruleset lists only those (in key order), so
/// a game at every default lists none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameOption {
    /// `option.<pack>.<name>`.
    pub key: String,
    /// Its value.
    pub value: OptionValue,
}

/// A game option's value, of the option's kind (`h3_content::OptionValue`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionValue {
    /// An on/off option's.
    Bool(bool),
    /// A choice option's: the choice's name.
    Choice(String),
    /// A bounded integer option's (its bounds are 32-bit).
    Int(i32),
}

/// An algorithm and its version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Algorithm {
    /// Its id.
    pub name: String,
    /// Its version.
    pub version: u32,
}

/// The battlefield's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Hexes per row.
    pub width: u8,
    /// Rows.
    pub height: u8,
}

/// The content keys by handle: entry `i` is the key of handle `i` (`base:pikeman`), so clients
/// find assets by key.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyTables {
    /// Creature types.
    pub creatures: Vec<String>,
    /// Spells.
    pub spells: Vec<String>,
    /// Secondary skills.
    pub skills: Vec<String>,
    /// Hero types.
    pub hero_types: Vec<String>,
    /// Artifact types.
    pub artifacts: Vec<String>,
    /// Factions.
    pub factions: Vec<String>,
    /// Terrains.
    pub terrains: Vec<String>,
    /// Obstacle types (v22; the battle's ruleset part).
    pub obstacles: Vec<String>,
    /// Special battlefields (v28; the battle's ruleset part).
    pub battlefields: Vec<String>,
}

/// What a game is made of, sent at join (ADR-0018 point 10): the replay header's fields, the
/// field's size and the key tables. A client previews with its own ruleset only when its hash
/// equals `ruleset_hash`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// [`crate::PROTOCOL_VERSION`].
    pub protocol: u32,
    /// The engine's version (informational).
    pub engine: String,
    /// The packs, in load order.
    pub packs: Vec<PackRef>,
    /// The profile's key.
    pub profile: String,
    /// The game options off their defaults, in key order (E16 M7 T4; the replay header's
    /// `options`).
    pub options: Vec<GameOption>,
    /// The core ruleset's content hash (the replay header's `ruleset_hash`).
    pub ruleset_hash: WireU64,
    /// The battle part's content hash (the replay header's `battle_ruleset_hash`; ADR-0015
    /// point 2: the manifest records every part's hash; protocol v21, R01).
    pub battle_ruleset_hash: WireU64,
    /// The random number generator.
    pub rng: Algorithm,
    /// The state hash.
    pub hash: Algorithm,
    /// The battle state hash's encoding version.
    pub battle_state_hash_version: u32,
    /// The battlefield's size.
    pub field: Field,
    /// The content keys by handle.
    pub keys: KeyTables,
}

/// A game configuration the server offers (E16 M2 T1): what a game created from it is made of,
/// shown before anyone joins. The scenario is the server's; a client names the offer by `id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// The offer's id, as `CreateGame` names it.
    pub id: String,
    /// The scenario's id.
    pub scenario: String,
    /// The packs, in load order.
    pub packs: Vec<PackRef>,
    /// The profile's key.
    pub profile: String,
    /// The game options off their defaults (the manifest's; E16 M7 T4).
    pub options: Vec<GameOption>,
    /// The core ruleset's content hash (the manifest's).
    pub ruleset_hash: WireU64,
    /// The battle part's content hash (the manifest's; protocol v21, R01).
    pub battle_ruleset_hash: WireU64,
    /// The seats the server's bot plays.
    pub bots: Vec<Seat>,
}

/// Where a game is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Not every seat was held at once yet.
    Waiting,
    /// Started and not over.
    Running,
    /// Over.
    Over,
    /// Paused (E16 M2 T3; a battle, since v168 no whole game): a seat's player resumes it by joining
    /// with the seat's token, or as the seat's account (E16 M3 T3).
    Paused,
}

/// A seat that belongs to an account, as the lobby shows it (E16 M3 T3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seated {
    /// The seat.
    pub seat: Seat,
    /// The account's display name.
    pub display: String,
    /// Whether the account is one of the server's bots (E16 M4 T5): its bot plays the seat.
    pub bot: bool,
}

/// One hosted game in the lobby's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameInfo {
    /// The game's id, as `Join` names it.
    pub game: u32,
    /// The offer it was created from.
    pub offer: String,
    /// Where it is.
    pub phase: Phase,
    /// The seats a newcomer may take without a token.
    pub open: Vec<Seat>,
    /// Whether it takes spectators (E16 M2 T4c): its host's setting, on a server that takes them
    /// at all; a game watched by as many as the server allows refuses more.
    pub spectators: bool,
    /// The seats that belong to accounts, with their display names (E16 M3 T3); a seat an
    /// anonymous player or a bot holds is not named.
    pub seated: Vec<Seated>,
    /// The ladder whose matchmaking created it (E16 M4 T2); `None` for a game a client created.
    pub ladder: Option<String>,
}

/// A ladder as `ListLadders` shows it (E16 M4 T2; ADR-0019 point 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LadderInfo {
    /// The ladder's id, as `Queue` names it.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its current season.
    pub season: u32,
    /// How many players wait in its queue, matched or not.
    pub waiting: u32,
    /// The display names of the server's bots that play on it (E16 M4 T5): a player who waited
    /// long enough without a match plays one of them.
    pub bots: Vec<String>,
}

/// An account's rating on a ladder as the wire carries it (E16 M4 T3b): Glicko-2's rating and
/// deviation rounded to whole points (`h3-protocol` holds no floats).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Points {
    /// The rating.
    pub rating: i32,
    /// How uncertain it is: the rating's deviation.
    pub deviation: u32,
}

/// Why a player is no longer in a ladder's queue without having asked (E16 M4 T2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnqueueReason {
    /// The player did not accept its match in time.
    Expired,
    /// The server drains (E16 M2 T5a): it makes no new match.
    Draining,
    /// Both accepted, but the server has as many open games as it allows.
    Full,
}

/// A question about the battle that only the server's rules answer (ADR-0018 point 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Query {
    /// The targets the seat's hero may cast `spell` at now.
    CastTargets {
        /// The spell's handle.
        spell: u16,
    },
    /// The second targets of `spell` cast at `target` (Teleport, Sacrifice).
    SecondTargets {
        /// The spell's handle.
        spell: u16,
        /// The first target.
        target: Target,
    },
    /// The targets of the active stack's own cast now (a `CreatureCast`, BAT-MAG-048): none if
    /// it is not the seat's or may not cast.
    CreatureCastTargets {},
}

/// A message from a client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ClientMessage {
    /// The first message: the client's protocol version and names, and what the welcome signs
    /// (E16 M6 T1, ADR-0021 point 1).
    Hello {
        /// [`crate::PROTOCOL_VERSION`] of the client.
        protocol: u32,
        /// The client program's name (informational).
        client: String,
        /// The player's display name.
        name: String,
        /// A fresh nonce of the client's, 32 bytes as lowercase hex, which the welcome signs.
        nonce: String,
        /// The address the client dialed (`ws://…` or `wss://…`): the welcome's id when it is one
        /// of the server's addresses.
        address: String,
    },
    /// The server's offers and games (E16 M2 T1).
    ListGames {
        /// The client's sequence number.
        seq: u32,
    },
    /// Create a game of one of the server's offers and take `seat` in it (E16 M2 T1); the
    /// answer is `GameCreated`, then the game's `Joined`, or `Refused`.
    CreateGame {
        /// The client's sequence number.
        seq: u32,
        /// The offer's id.
        offer: String,
        /// The seat the creator takes.
        seat: Seat,
        /// Whether the game takes spectators (E16 M2 T4c); `None`, or left out: it does. Its host
        /// may change it until the game starts (`SetSpectators`).
        #[serde(default)]
        spectators: Option<bool>,
    },
    /// Create a whole game of one of the server's map offers and take `player`'s seat in it (E16
    /// M5 T9a, v47): answered `GameCreated`, then the game's `GameJoined` and the player's
    /// `GameSnapshot`, or `Refused` (`NoSuchOffer`, `NoSuchSeat` for a player the map does not
    /// have, `BadComputers`, `TooManyGames`, `Draining`). The game starts when every human's seat
    /// is held.
    CreateMapGame {
        /// The client's sequence number.
        seq: u32,
        /// The map offer's id.
        offer: String,
        /// The player whose seat the creator takes: its index among the map's players.
        player: u8,
        /// Whether the game takes spectators, who see every player's view (E16 M5 T22a, v66;
        /// SRV-Q36); `None`, or left out: it does not. Its host, the creator, may change it until
        /// the game starts (`SetSpectators`).
        #[serde(default)]
        spectators: Option<bool>,
        /// The players the server's computer plays, by index among the map's players (E24 M8 T4b,
        /// v131; the original's scenario screen sets a colour to the computer): each built as a
        /// computer's colour (`PlayerSetup::human` false: the computer's starting resources, its
        /// sides not human), no seat of anyone's, played by the server's computer player as a
        /// handed-over colour's. Left out: none, every player a seat. Neither the creator's own
        /// nor one the map does not have, nor one twice (`BadComputers`).
        #[serde(default)]
        computers: Vec<u8>,
    },
    /// Upload a map file of one's own to create a whole game of it and take `player`'s seat in it
    /// (E24 M8 T2c2a, v118; ADR-0018 point 11 as amended at E24 M8 T2): the file's `size` in
    /// bytes, played under the server's rules for hosts' maps named `rules` (`Games`'
    /// `host_rules`, since v119). Answered
    /// `UploadReady`, then its pieces follow (`MapPiece`), the last of which creates the game; or
    /// `Refused` (`NoSuchRules`; `MapTooLarge` for a size beyond the server's bound,
    /// `MapUnreadable` for none; `UploadOpen` while the connection uploads another;
    /// `TooManyUploads`). Never ranked: the host knows its whole map.
    UploadMap {
        /// The client's sequence number, which the game's `GameCreated` echoes.
        seq: u32,
        /// The server's rules for hosts' maps it is played under: their id.
        rules: String,
        /// The file's size in bytes.
        size: u32,
        /// The player whose seat the creator takes: its index among the map's players.
        player: u8,
        /// Whether the game takes spectators, as `CreateMapGame`'s: `None`, or left out: it does
        /// not.
        #[serde(default)]
        spectators: Option<bool>,
        /// The players the server's computer plays, as `CreateMapGame`'s (E24 M8 T4b, v131):
        /// checked against the map once it is accepted, with `CreateMapGame`'s refusals.
        #[serde(default)]
        computers: Vec<u8>,
    },
    /// A piece of the map file the connection uploads (E24 M8 T2c2a, v118), in order from 0: its
    /// bytes as base64 text ([`crate::upload`]), at most `UploadReady`'s `piece` of them and no
    /// more than the file has left. Outside the message rates: the server reads an upload's
    /// pieces at its own pace. The last one ends the upload: the map is accepted and its game
    /// created (`GameCreated` with the upload's `seq`, then the game's `GameJoined` and the
    /// player's `GameSnapshot`), or `Refused` (`MapTooLarge` inflated beyond the server's bound,
    /// `MapUnreadable`, `MapUnimportable`, `MapCannotStart`, or `CreateMapGame`'s refusals). Any
    /// other piece is unanswered; one out of order, empty, not base64 or past the file's size is
    /// `Refused { BadPiece }` and ends the upload, one with no upload open `Refused { NoUpload }`.
    MapPiece {
        /// The piece's number, from 0.
        index: u32,
        /// Its bytes, in base64.
        data: String,
    },
    /// Take a seat in a game, or re-take it after a disconnect: with its token, or as the account
    /// it belongs to (E16 M3 T3: a seat a logged-in connection took is its account's).
    Join {
        /// The game.
        game: u32,
        /// The seat asked for.
        seat: Seat,
        /// The seat's token, to re-take a seat that belongs to no account.
        token: Option<String>,
    },
    /// A battle command; `seq` is the client's own counter, echoed in the answer.
    Command {
        /// The client's sequence number.
        seq: u32,
        /// The command.
        command: Command,
    },
    /// A question for the server's rules.
    Query {
        /// The client's sequence number.
        seq: u32,
        /// The question.
        query: Query,
    },
    /// Ask for the replay (participants, after the game).
    FetchReplay {
        /// The client's sequence number.
        seq: u32,
    },
    /// Ask for this viewer's record.
    FetchRecord {
        /// The client's sequence number.
        seq: u32,
    },
    /// Leave the game and close the connection.
    Leave {},
    /// Keep the connection alive.
    Ping {
        /// Echoed in the pong.
        nonce: u32,
    },
    /// Ask to pause the running game (E16 M2 T3): the host's ask (the seat its creator took)
    /// pauses it, another seat's is told to every viewer (`PauseAsked`). A battle's alone since v168
    /// (E24 M8): a whole game is saved ([`ClientMessage::SaveGame`]) and never pauses, and this is
    /// not answered there.
    Pause {
        /// The client's sequence number.
        seq: u32,
    },
    /// Open the game to spectators, or close it (E16 M2 T4c): the host's, until the game starts;
    /// closing it ends the spectators' watch. The answer is `SpectatorsSet`, or `Rejected`.
    SetSpectators {
        /// The client's sequence number.
        seq: u32,
        /// Whether the game takes spectators.
        open: bool,
    },
    /// List the server's archive of finished games (E16 M2 T5d, SRV-Q15): a page of its replays,
    /// newest first, from the `from`-th; answered `Replays`. Needs no game.
    ListReplays {
        /// The client's sequence number.
        seq: u32,
        /// How many of the newest to skip.
        from: u32,
    },
    /// Download a replay of the archive by its id (E16 M2 T5d): answered `Replay` (numbered 0), or
    /// `Refused { NoSuchReplay }`. Needs no game.
    FetchArchived {
        /// The client's sequence number.
        seq: u32,
        /// The replay's id, as `Replays` lists it.
        replay: String,
    },
    /// Download the map file of an archived replay by the replay's id (E24 M8 T2c3b, v121): a
    /// host's custom map, kept beside its replay. Answered `MapFile` (numbered 0), or `Refused`:
    /// `NoSuchReplay` for an id the archive does not list, `NoMapFile` for a replay whose map the
    /// server serves no file of (a shipped map's, an offer's, a battle's: the replay names its map
    /// by its content hash, a client resolves it from its installation). Needs no game.
    FetchArchivedMap {
        /// The client's sequence number.
        seq: u32,
        /// The replay's id, as `Replays` lists it.
        replay: String,
    },
    /// Log in to an account, or register one with a display name (E16 M3 T1; ADR-0019 point 1):
    /// the account's public key and its signature over [`crate::account::login_message`] (this
    /// server's id and this connection's challenge from the welcome). Answered `Account`, or
    /// `Refused`.
    Login {
        /// The client's sequence number.
        seq: u32,
        /// The login name ([`crate::account::is_login_name`]): it salted the key's derivation.
        login: String,
        /// The public key, 32 bytes as lowercase hex.
        key: String,
        /// The signature, 64 bytes as lowercase hex.
        signature: String,
        /// The display name to register the account with; `None` to log in to it.
        display: Option<String>,
    },
    /// Re-key the logged-in account after a password change (E16 M3 T1): the new public key,
    /// and the signatures of the old key and of the new over
    /// [`crate::account::rekey_message`]. Answered `Account`, or `Refused`.
    Rekey {
        /// The client's sequence number.
        seq: u32,
        /// The new public key, 32 bytes as lowercase hex.
        key: String,
        /// The signature by the account's key so far, 64 bytes as lowercase hex.
        by_old: String,
        /// The signature by the new key, 64 bytes as lowercase hex.
        by_new: String,
    },
    /// Change the logged-in account's display name on this server (E16 M3 T1). Answered
    /// `Account`, or `Refused`.
    Rename {
        /// The client's sequence number.
        seq: u32,
        /// The new display name ([`crate::account::is_display_name`]).
        display: String,
    },
    /// Whether the replays of the logged-in account's finished games may be listed in the
    /// archive (E16 M3 T1; ADR-0019 point 2). Answered `Account`.
    SetListed {
        /// The client's sequence number.
        seq: u32,
        /// Whether they may.
        listed: bool,
    },
    /// The server's ladders (E16 M4 T2): answered `Ladders`. Needs no game.
    ListLadders {
        /// The client's sequence number.
        seq: u32,
    },
    /// Wait in a ladder's queue for a match, as the logged-in account (E16 M4 T2; ADR-0019
    /// point 5): answered `Queued`, or `Refused`. An account waits in one queue at a time.
    Queue {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
        /// Whether the player may be matched with one of the ladder's bots (E16 M4 T5b, SRV-Q21);
        /// `None`, or left out: it may. `Some(false)`: it waits for a person, however long.
        #[serde(default)]
        bots: Option<bool>,
    },
    /// Leave the queue, or decline the match found: answered `Dequeued`, or `Refused`.
    Dequeue {
        /// The client's sequence number.
        seq: u32,
    },
    /// Accept the match found (`MatchFound`): once the other player accepts too, both hear
    /// `MatchReady`; until then nothing answers. `Refused { NoMatch }` without a match.
    AcceptMatch {
        /// The client's sequence number.
        seq: u32,
    },
    /// Decline the match found: answered `Dequeued` (the player leaves the queue), or `Refused`.
    DeclineMatch {
        /// The client's sequence number.
        seq: u32,
    },
    /// Propose to pause the running ranked game for `ms` milliseconds (E16 M4 T6; ADR-0019 point
    /// 8): within the ladder's longest pause and the seat's pauses left, once until the game moves
    /// on. Every viewer hears `PauseProposed`, or the seat `Rejected`.
    ProposePause {
        /// The client's sequence number.
        seq: u32,
        /// The pause's length, in milliseconds.
        ms: u64,
    },
    /// Answer the other seat's proposal (E16 M4 T6): every viewer hears `PauseAnswered`; agreed,
    /// the game pauses until the proposal's length is over, then a player not back is away.
    AnswerPause {
        /// The client's sequence number.
        seq: u32,
        /// Whether the seat agrees.
        accept: bool,
    },
    /// A page of a ladder's leaderboard (E16 M4 T4): the accounts that played a rated game in the
    /// season, by rating, the highest first; answered `LeaderboardPage`, or `Refused` (no such
    /// ladder, no such season). Needs no game, nor a login.
    Leaderboard {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
        /// The season; `None`, or left out: the current one.
        #[serde(default)]
        season: Option<u32>,
        /// The page, the first 0.
        page: u32,
    },
    /// The logged-in account's own row on a ladder's leaderboard in its current season (E16 M4
    /// T4): answered `OwnStanding`, or `Refused` (not logged in, no such ladder).
    Standing {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
    },
    /// The server's signed card (E16 M6 T2; ADR-0021 point 2): answered `Described`. Needs no game,
    /// nor a login.
    Describe {
        /// The client's sequence number.
        seq: u32,
    },
    /// The cards the server relays (E16 M6 T3; ADR-0021 point 3): its peers', as it fetched them;
    /// answered `Peers`, a page of at most [`crate::card::PAGE`] from the `from`th. Needs no game,
    /// nor a login.
    ListPeers {
        /// The client's sequence number.
        seq: u32,
        /// The page's first entry, the first 0.
        from: u32,
    },
    /// The lists of servers the server serves (E16 M6 T5; ADR-0021 point 5), each as its key
    /// signed it, so that a client checks a card relayed for a list against the list: answered
    /// `ListsAre`. Needs no game, nor a login.
    Lists {
        /// The client's sequence number.
        seq: u32,
    },
    /// Take a player's seat in a whole game, or re-take it after a disconnect (E16 M5 T8a, v45):
    /// as a battle's `Join`, with its token or as the account it belongs to. Answered
    /// `GameJoined`, then the player's `GameSnapshot` (and its `GameTurn` if it may act), or
    /// `Refused`.
    GameJoin {
        /// The game.
        game: u32,
        /// The player whose seat is asked for: its index among the map's players.
        player: u8,
        /// The seat's token, to re-take a seat that belongs to no account.
        token: Option<String>,
    },
    /// A command to the whole game, as the seat's player (E16 M5 T8a, v45); `seq` is the client's
    /// own counter, echoed in the answer (`GameAccepted` or `GameRejected`). Since v46 (E16 M5
    /// T8b) a seat's accepted commands take strictly increasing numbers, gaps allowed: one at or
    /// below the last taken (`GameJoined::last`) is a resend, applied no more, answered as the
    /// first time if the session keeps that answer, else `GameRejected { Stale }`. A rejected
    /// command takes no number.
    GameCommand {
        /// The client's sequence number.
        seq: u32,
        /// The command.
        command: game::GameCommand,
    },
    /// A question about a whole game for the seat's player (E16 M5 T11, v50; a battle's `Query`):
    /// answered `GameAnswer`, which takes no number; `GameRejected { NotSeated }` without a seat,
    /// `GameRejected { NotStarted }` in a game that does not run.
    GameQuery {
        /// The client's sequence number.
        seq: u32,
        /// The question.
        query: game::GameQuery,
    },
    /// Watch a whole game as a spectator (E16 M5 T22a, v66; SRV-Q36): every player's view, as
    /// each player's seat is sent it. Answered `GameWatching`, then each player's view
    /// (`GameWatched`), or `Refused`: `NoSuchGame`, `AlreadyJoined` for a connection in the game
    /// already, `NoSpectators` for a game that takes none (closed, or watched by as many as the
    /// server allows). A spectator sends no command (`GameRejected { NotSeated }`); `Leave` ends
    /// its watch.
    GameWatch {
        /// The game.
        game: u32,
    },
    /// Resign the seat's player from the running whole game (E16 M7 T3, v105; SRV-Q39 (a)): the
    /// server hands its colour to the computer at once (`SystemCommand::HandOver`, the system's;
    /// every player told `PlayerHandedOver`), answers `GameAccepted` with that command, then
    /// closes the connection with `Goodbye { HandedOver }`: the seat is no one's any more
    /// (`Refused { HandedOver }` to a join). The message names no player: only the seat's own is
    /// handed over. `GameRejected` as a command's (`NotSeated`, `NotStarted`, the engine's:
    /// `GameOver`, `Defeated`), the seat kept. Taken while another player's level-up holds the game,
    /// which stays that player's to answer (E24 M8; `WaitingForLevelUp` before).
    Resign {
        /// The client's sequence number.
        seq: u32,
    },
    /// Ask for the whole game's map file (E24 M8 T2c3b, v121; a seat's, once the game is over, as
    /// `FetchReplay`): a host's custom map, answered `MapFile` with the seat's last message's
    /// number; `GameRejected` before the end (`NotOver`), once the replay is withheld
    /// (`Unverified`) or for a game whose map the server serves no file of (`NoMapFile`: a shipped
    /// map's, an offer's).
    FetchMap {
        /// The client's sequence number.
        seq: u32,
    },
    /// A seat's chat line (E24 M8 T5b2c4a, v140; `docs/epics/E24-design-m8.md` §8.29): to every
    /// other player, or with `to` a whisper to that player alone (the original's F1 to F8). It
    /// takes no number, changes nothing of the game, is not journaled and enters no record: the
    /// server sends it on as `Said` to the connections that hold the other seats then (a
    /// whisper's to `to`'s alone, to nobody when no connection holds it), never back to its
    /// sender. `Refused { BadLine }` for a text that is no line ([`is_line`]) or a `to` that is
    /// not another player of the game; `GameRejected { NotSeated }` numbered 0 from a connection
    /// without a seat.
    Say {
        /// The player whispered to: its index among the map's players; none for everyone.
        to: Option<u8>,
        /// The line.
        text: String,
    },
    /// The artifact on the seat's cursor in its open trade (E24 M6 T9, v166; GAM-TEM-005, design-m6
    /// §6.61): the place of its trade's hero it was picked up at, none once nothing is held. The
    /// trade's other player alone is told it (`TradeHeld`), as the original sends the hero without it
    /// after the press (`swap_network_sync` 0x5AFBF0). No command: it takes no number, moves
    /// nothing, changes no state, is not journaled and enters no record. Heeded only of the player
    /// who acts in an open trade and for a place that holds an artifact, else nothing is held; the
    /// seat's next `GameCommand` ends it (said again if it is still held), as the loss of its
    /// connection does.
    /// `GameRejected { NotSeated }` numbered 0 from a connection without a seat.
    TradeHeld {
        /// The place; none: nothing is held.
        place: Option<game::ArtifactPlace>,
    },
    /// Auto Combat's request for the seat's battle turn (E24 M8 T6c, v148; design-m8 §8.39,
    /// MCL-Q98 (b) refined: one action at a time): the server's computer decides the seat's side,
    /// a human's, as the original's computer as of a human's side (`h3_battle_ai::Decision::human`,
    /// all-seeing, with the side's retreat facts), with `cast` (the client's Combat Auto Spells) its
    /// hero's cast first, and the retreat test, whose yes asks Auto Combat's question while the
    /// battle may still ask it (once a battle, the server's). A command is played as the seat's
    /// command numbered `seq` (`GameAccepted`, its frames; journaled as the seat's numbered
    /// command); a question is told `GameAsked` with `seq` and takes no number. `GameRejected` as a
    /// command's (`NotSeated`, a resend's, `NotStarted`, `GameOver`), `NotHost` on a server without
    /// a computer, `QuestionOpen` while the seat's question is open, `NoBattle` without the seat's
    /// battle, `NotYourSide` while its side is not to act, and the engine's and the bounds' for
    /// every command it tried (the computer's choice; refused, Defend, then the side's other legal
    /// commands but a retreat and a surrender).
    GameAuto {
        /// The client's sequence number.
        seq: u32,
        /// Whether the hero's cast is asked first (the client's Combat Auto Spells).
        cast: bool,
    },
    /// The answer to the seat's open question (`GameAsked`; E24 M8 T6c, v148): `ok` its OK. The
    /// question's Cancel plays the side's action and asks no more in the battle; its OK the
    /// computer's leaving (the Retreat, or the offer, asked in turn with `GameAsked`); the offer's
    /// OK the Surrender, its Cancel the Retreat. Each played as the seat's command numbered `seq`,
    /// as `GameAuto`'s; `NoQuestion` without an open question (the server keeps what it asked,
    /// never anything the client wrote), and a command's rejections.
    GameAutoAnswer {
        /// The client's sequence number.
        seq: u32,
        /// The answer: OK, else Cancel.
        ok: bool,
    },
    /// The seat's screen begins its player's turn of `day` (E24 M8 T10, v163; MCL-Q168 (b),
    /// MCL-Q167 (a); the original's turn's time starts on its player's screen): said once what
    /// comes before it was shown (the other players' walks, a battle's result, the last turn's
    /// "Your time has expired"), it starts the turn's timer, which waits for it 15 s at most
    /// (`GameClock::begins`). Unnumbered and unanswered but by the seat's `GameClock`; nothing for
    /// another day's turn or a timer that runs, `GameRejected { NotSeated }` numbered 0 for a
    /// connection without a seat. The seat's first accepted command of the turn says it too.
    TurnBegun {
        /// The day of the turn, as the seat's view has it.
        day: u32,
    },
    /// The seat's screen has begun what another timer than the turn's waits for (E24 M8, v170;
    /// design-m8 §8.68; the user, 2026-12-29: every timer gives a grace period): its battle against
    /// another player's side, the trade its hero was asked to, its level-up, named so that a late
    /// word begins no other. It starts that timer, which waits for it 15 s at most
    /// (`GameClock`); unnumbered and answered as `TurnBegun`, which a seat says again once the map
    /// is back after a battle against another player's side.
    ScreenBegun {
        /// What its screen has begun.
        screen: game::BegunScreen,
    },
    /// Open a game in setup (E24 M8 T7b1, v150; design-m8 §8.42): played under the server's rules
    /// for hosts' maps `rules` (`HostRules::id`; its difficulty the setup's first), named `name`,
    /// its host's slot 0 named `player`. Answered `SetupOpened`, then the state (`SetupState`,
    /// `Opened`), or `Refused`: `NoSuchRules`, `TooManyGames` (counted as a whole game's
    /// creation), `Draining`, `BadName` (a name that is not 1 to
    /// [`setup::NAME_CHARS`] characters or a `player` that is not 1 to [`setup::PLAYER_CHARS`],
    /// neither with a control character), `AlreadyJoined` for a
    /// connection in a game or a setup already. Never ranked, no spectators, never journaled.
    /// With `load` (v168; the original's load mode, [`save`]) its host's list holds saved games and
    /// its Begin is `SetupLoad`; refused `SavesOff` under rules without saves too.
    OpenSetup {
        /// The client's sequence number.
        seq: u32,
        /// The rules' id.
        rules: String,
        /// The game's name.
        name: String,
        /// The host's slot's name.
        player: String,
        /// Whether it loads a saved game (v168).
        load: bool,
    },
    /// Join the game in setup `game` (E24 M8 T7b1, v150) in its first free slot, named `player`:
    /// the state (`Joined`) told to every slot, then the host's list to the joiner (`SetupList`)
    /// and the selected map's heroes (`SetupHeroes`; v152). The server gives it its colour as the
    /// original's host while it shows the advanced options (v152, `scenario_new_player` 0x589FA0),
    /// whatever panel it shows (MCL-Q130 (b)): the first a human may play that no slot holds (of a
    /// selected save its humans' first while the options are hidden), nobody else's changed.
    /// `Refused`: `NoSuchGame` (none, or no longer in setup), `SetupFull`, `BadName`,
    /// `AlreadyJoined`.
    JoinSetup {
        /// The game.
        game: u32,
        /// The slot's name.
        player: String,
    },
    /// The host's list of maps (E24 M8 T7b1, v150; MCL-Q113 (a)), in pieces that each fit the
    /// frame bound: the entries from `from`, which is 0 (a new list: no selection, so no colour,
    /// every town and hero Random, the look's top row 0) or the list's length (appended), and
    /// whether it is whole with them (v152; the original's 1025). Told to the other slots as
    /// `SetupList`; the answer the state (`Changed`), to the sender alone where it did not change
    /// (v152, as every request of the setup's). `Refused`: `NotSetupHost`, `BadChoice` (another
    /// `from`, more than the server's `[limits] setup_list_entries` in all, a field past its
    /// bound: [`setup::MapSummary`]).
    SetupMaps {
        /// The index of the first entry.
        from: u32,
        /// The entries.
        entries: Vec<setup::MapSummary>,
        /// Whether the list is whole with them (v152).
        last: bool,
    },
    /// The host's selection (E24 M8 T7b1, v150): the list's entry `entry` and its map's heroes
    /// (their first part: [`ClientMessage::SetupHeroes`] adds the rest), told to the other slots
    /// as `ServerMessage::SetupHeroes` (v152); or none (v152: no map fits the look's filter), with
    /// no heroes. Every record's town and hero Random, its bonus and handicap kept (v152), and the
    /// colours given anew as the original does (v152, `scenario_players_init` 0x584C40): each
    /// colour a human may play, in colour order, to the next held slot. The state (`Changed`) to
    /// all. `Refused`: `NotSetupHost`, `BadChoice` (no such entry; an offer over
    /// [`setup::OFFER_TYPES`] types, a name past its bound, more than [`setup::CUSTOM_HEROES`]
    /// customised heroes; heroes without an entry).
    SetupSelect {
        /// The list's entry, none.
        entry: Option<u32>,
        /// Its map's heroes.
        heroes: Box<setup::SetupHeroes>,
    },
    /// More of the selected map's heroes (E24 M8 T7b1, v150): what did not fit the selection's
    /// frame, each colour's offers and main heroes' names where none was given yet, its customised
    /// heroes appended. Told to the other slots as `ServerMessage::SetupHeroes` (v152), the state
    /// to the sender. `Refused`: `NotSetupHost`, `BadChoice` (no selection, an offer or a name
    /// given already, a bound as `SetupSelect`'s).
    SetupHeroes {
        /// The heroes to add.
        heroes: Box<setup::SetupHeroes>,
    },
    /// The host gives every slot its colour, or none (v152, in place of v150's `SetupColour`: the
    /// original's flag press passes a colour on or exchanges two in one step): the slots' in their
    /// order, an empty slot's none. A slot whose colour changes has its town and hero Random, its
    /// bonus and handicap its own still. The state (`Changed`) to all. `Refused`, all of it:
    /// `NotSetupHost`, `BadChoice` (an empty slot's, one no human may play on the selected map,
    /// one twice).
    SetupColours {
        /// Each slot's colour, none.
        colours: [Option<u8>; setup::SLOTS],
    },
    /// How the host's screen shows its list (v152): the state (`Changed`) to all. `Refused`:
    /// `NotSetupHost`, `BadChoice` (a key past [`setup::SORT_KEYS`], a size not of
    /// [`setup::FILTER_SIZES`], a top row past `[limits] setup_list_entries`).
    SetupLook {
        /// The look.
        look: setup::SetupLook,
    },
    /// A change of colour `colour`'s record (E24 M8 T7b1, v150; since v152 the holder's own, or
    /// the computer's of a colour no slot holds): its town, hero and bonus by the slot that holds
    /// the colour; a colour no slot holds's town and bonus, and any colour's handicap, by the
    /// host. The state (`Changed`) to all. `Refused`: `NotYourRecord`,
    /// `BadChoice` (no selection, a colour no one plays on the map, a value the summary refuses).
    SetupSet {
        /// The colour.
        colour: u8,
        /// The change.
        choice: setup::SetupChoice,
    },
    /// The host's difficulty (0 to 4) and turn duration (a record below the server's
    /// `[limits] setup_durations`; E24 M8 T7b1, v150): the state (`Changed`) to all. `Refused`:
    /// `NotSetupHost`, `BadChoice`.
    SetupOptions {
        /// The game's difficulty.
        difficulty: u8,
        /// The turn's duration.
        duration: u8,
    },
    /// The host's open panel (0 none, 1 to 3; E24 M8 T7b1, v150), so that the guests' panels open
    /// and close with it: the state (`Changed`) to all. `Refused`: `NotSetupHost`, `BadChoice`.
    SetupPanel {
        /// The panel.
        panel: u8,
    },
    /// The host begins the game in setup (E24 M8 T7b2b, v151; design-m8 §8.44) with its selected
    /// map's file of `size` bytes. Answered `UploadReady`, the setup held as it is and closed to
    /// joiners (the state, `Beginning`, to all); then the file's [`ClientMessage::MapPiece`]s, as
    /// `UploadMap`'s. Once the file is whole and the map the guests saw, the setup is a whole game
    /// under the same id: each slot that holds a colour is seated (`GameJoined` with its token,
    /// `GameSnapshot`), one without a colour leaves (`Goodbye { NoColour }`). `Refused`, before the
    /// upload: `NoSuchGame` (in no setup), `NotSetupHost`, `SetupBeginning`, `NoSelection`,
    /// `NoColour`, `TooFewPlayers`, `UploadOpen`, `MapUnreadable` (`size` 0), `MapTooLarge`,
    /// `TooManyUploads`; after it, the setup going on (the state, `Changed`, to all): a piece's,
    /// `UploadExpired`, a host's map's, `OtherMap`, and `NoColour` or `TooFewPlayers` when a slot
    /// left meanwhile.
    SetupBegin {
        /// The client's sequence number.
        seq: u32,
        /// The file's size in bytes.
        size: u32,
    },
    /// Save the running whole game under `name` (E24 M8, v168; [`save`], design-m8 §8.63), by a
    /// seat, in its turn or while it waits: a mark of the server's in the game's journal as it
    /// stands. Answered `GameSaved` with `seq` to that seat alone; every seat, this one too, hears
    /// that it was made (`GameSavedBy`, v172) and the game goes on. The same name saved again by the same seat of a game replaces its save. `Refused`:
    /// `SavesOff`, `BadName` ([`save::is_save_name`]), `TooManySaves`, `SaveFailed` (what was saved
    /// under the name stays). `GameRejected` as a command's: `NotSeated`, `NotStarted`,
    /// `GameOver`.
    SaveGame {
        /// The client's sequence number.
        seq: u32,
        /// The save's name.
        name: String,
    },
    /// Drop the save `save` with its key (E24 M8, v168): its player deleted or overwrote the file,
    /// from any connection, in a game or not. Answered `SaveDropped` whether the server had it,
    /// with that key, or not.
    DropSave {
        /// The client's sequence number.
        seq: u32,
        /// The save's id (`GameSaved`).
        save: String,
        /// Its key.
        key: String,
    },
    /// The host's selection in a game in setup's load mode (E24 M8, v168): the list's entry
    /// `entry`, the saved game `save` with its key. The server puts its own summary in the entry's
    /// place (`SetupEntry`, to every slot, the host's too), tells the map's main and customised
    /// heroes (`SetupHeroes`, to every slot), takes the difficulty, the duration and the records
    /// of the save and gives the slots their colours, the save's humans' first in colour order, then
    /// the others a human may play (`scenario_players_init` 0x584CBB; MCL-Q198 (a): by nobody's
    /// name or old seat); then the state (`Changed`) to all. An empty
    /// selection is `SetupSelect`'s of no entry. `Refused`: `NotSetupHost`, `BadChoice` (no such
    /// entry, a setup that loads nothing), `NoSuchSave` (no such save or another key, alike),
    /// `SaveUnreadable`.
    SetupSelectSave {
        /// The list's entry.
        entry: u32,
        /// The save's id.
        save: String,
        /// Its key.
        key: String,
    },
    /// The host loads the selected save (E24 M8, v168; the original's Load,
    /// `scenario_begin_tail` 0x58BFC0): every slot that holds a colour is seated in one step in a
    /// new game that goes on from the save, under the setup's id; one without a colour leaves
    /// (`Goodbye { NoColour }`). As the original does without a word (MCL-Q199 (a)), a player's
    /// colour of the save that no slot holds is the computer's from then on, and a computer's
    /// colour that a slot holds is that player's: what the state shows of each colour is what
    /// becomes of it. First the state (`Beginning`) to all, then as at a begun game `GameJoined` and
    /// `GameSnapshot`. `Refused`: `NotSetupHost`, `SetupBeginning`, `BadChoice` (a setup that loads
    /// nothing), `NoSelection` (GENRLTXT 530), `TooFewPlayers` (83); nothing changed then. The
    /// host's own slot needs no colour (the original skips a new game's 531). Once it began, the
    /// setup going on (the state, `Changed`, to all): `SaveUnreadable`, `Draining`.
    SetupLoad {},
}

/// The most characters of a chat line (E24 M8 T5b2c4a): the original's chat edit's room, 127
/// with the terminator (`chat_edit_create` 0x5541A0).
pub const LINE_CHARS: usize = 126;

/// Whether `text` is a chat line (`Say`): 1 to [`LINE_CHARS`] characters, none of them a control
/// character.
pub fn is_line(text: &str) -> bool {
    (1..=LINE_CHARS).contains(&text.chars().count()) && !text.chars().any(char::is_control)
}

/// Why a join, a game's creation or an account's request was refused; the connection stays open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// No game has this id.
    NoSuchGame,
    /// The seat is taken: a bot's, one taken before (re-taken with its token), or one that belongs
    /// to another account (E16 M3 T3).
    SeatTaken,
    /// The token does not belong to the seat.
    BadToken,
    /// The connection is in a game already.
    AlreadyJoined,
    /// The game takes no more spectators (its limit), or none here: a game's creation, a paused
    /// game.
    NoSpectators,
    /// The server offers nothing under this id.
    NoSuchOffer,
    /// The server, or the client's address, has as many open games as it allows.
    TooManyGames,
    /// The server is draining (E16 M2 T5a): it takes no new game while the open ones finish.
    Draining,
    /// The archive holds no replay under this id (E16 M2 T5d), or no more.
    NoSuchReplay,
    /// The login does not hold (E16 M3 T1): a key or a signature that does not read or verify,
    /// or a login name that belongs to another key; all alike.
    BadLogin,
    /// A login name or a display name breaks its rules (E16 M3 T1).
    BadName,
    /// Another account has the display name on this server (E16 M3 T1).
    NameTaken,
    /// The request needs a logged-in account (E16 M3 T1), and so does joining or creating a game
    /// on a server that takes no anonymous players.
    NotLoggedIn,
    /// The connection is logged in already (E16 M3 T1).
    AlreadyLoggedIn,
    /// The server has no ladder under this id (E16 M4 T2).
    NoSuchLadder,
    /// The account waits in a queue already, or for a match's answers (E16 M4 T2).
    AlreadyQueued,
    /// The account's ranked game on this ladder is not over (E16 M4 T2; ADR-0019 point 8).
    InRankedGame,
    /// The account waits in no queue (E16 M4 T2).
    NotQueued,
    /// The account has no match to answer (E16 M4 T2).
    NoMatch,
    /// The ladder has no season of this number yet (E16 M4 T4): its seasons count from 1.
    NoSuchSeason,
    /// The whole game has no such player (E16 M5 T8a, v45): its seats are the map's players.
    NoSuchSeat,
    /// The whole game's player was handed to the computer (E16 M7 T3, v105): its seat resigned,
    /// or stayed away beyond the server's grace; it is no one's any more. Told only to the seat's
    /// own claim, its token or account (v107, M7's review): another's is refused as at any seat.
    HandedOver,
    /// The server has no rules for hosts' maps under this id (E24 M8 T2c2a, v118); with none at
    /// all it takes no host's map.
    NoSuchRules,
    /// A host's map is larger than the server takes (E24 M8 T2c2a): its file, or inflated.
    MapTooLarge,
    /// A host's map does not read (E24 M8 T2c2a): no map file the game writes (an empty one too),
    /// or past the reader's counts.
    MapUnreadable,
    /// A host's map does not import under the rules (E24 M8 T2c2a): a feature the engine lacks,
    /// content the rules do not have.
    MapUnimportable,
    /// A host's map's game does not start under the rules (E24 M8 T2c2a).
    MapCannotStart,
    /// The connection uploads a map already (E24 M8 T2c2a).
    UploadOpen,
    /// The server, or the client's address, has as many uploads open as it allows (E24 M8 T2c2a).
    TooManyUploads,
    /// A map's piece with no upload open (E24 M8 T2c2a).
    NoUpload,
    /// A map's piece out of order, empty, not base64, or past the file's size (E24 M8 T2c2a): the
    /// upload ends.
    BadPiece,
    /// The upload did not finish within the server's time (E24 M8 T2c2a): it ends.
    UploadExpired,
    /// `FetchArchivedMap` of a replay whose map the server serves no file of (E24 M8 T2c3b): a
    /// shipped map's or an offer's game, a battle, or a file past the server's bound on a host's
    /// map.
    NoMapFile,
    /// `CreateMapGame`'s or `UploadMap`'s computers name a player the map does not have, the
    /// creator's own, or one twice (E24 M8 T4b, v131).
    BadComputers,
    /// `Say`'s text is no chat line ([`is_line`]), or its `to` is not another player of the game
    /// (E24 M8 T5b2c4a, v140); in a game in setup, a whisper (E24 M8 T7b1, v150).
    BadLine,
    /// A request of a game in setup's host's from another slot (E24 M8 T7b1, v150).
    NotSetupHost,
    /// A game in setup's request names what the setup or its map does not allow (E24 M8 T7b1,
    /// v150): no selection, an entry, a slot, a colour or a value out of place, a field past its
    /// bound.
    BadChoice,
    /// Every slot of the game in setup is taken (E24 M8 T7b1, v150).
    SetupFull,
    /// A change of a record that is neither the sender's own (its colour's) nor the host's to
    /// make (E24 M8 T7b1, v150).
    NotYourRecord,
    /// The game in setup begins (E24 M8 T7b2b, v151): it takes no joiner and no request but a line
    /// or a leaving until its host's map is accepted or refused.
    SetupBeginning,
    /// `SetupBegin` with no map selected (E24 M8 T7b2b, v151; GENRLTXT 530).
    NoSelection,
    /// `SetupBegin` while the host's slot holds no colour (E24 M8 T7b2b, v151; GENRLTXT 531).
    NoColour,
    /// `SetupBegin` with fewer than two slots holding a colour (E24 M8 T7b2b, v151; GENRLTXT 83).
    TooFewPlayers,
    /// `SetupBegin`'s file is not the map its host's summary showed the guests (E24 M8 T7b2b,
    /// v151; MCL-Q113 (a)).
    OtherMap,
    /// `Say` past the lines the server passes on from one connection (`[limits]
    /// lines_per_second`; v152): this one went nowhere.
    TooManyLines,
    /// The game's rules keep no saves (E24 M8, v168; the operator's `saves = false`).
    SavesOff,
    /// `SaveGame` past the saves the server keeps, of the seat, of the game's creator's address or
    /// in all, or past the bytes of the games it keeps for them (E24 M8, v168; `[limits]
    /// saves_per_seat`, `saves_per_address`, `saves`, `saves_bytes`).
    TooManySaves,
    /// The server could not write the save (E24 M8, v168; its disk): nothing was saved.
    SaveFailed,
    /// The server has no save of that id with that key (E24 M8, v168), whichever is wrong.
    NoSuchSave,
    /// The save's game does not go on on this server (E24 M8, v168): another version of it played
    /// it, or it lacks its rules or its map now. The save stays as it is.
    SaveUnreadable,
    /// The whole game stopped because nobody was left in it (E24 M8, v168; `[limits]
    /// whole_empty_ms`): it goes on only by being loaded, from its seats' automatic saves. Told
    /// only to a seat's own token; to another `NoSuchGame`.
    GameStopped,
}

/// Why the server closes the connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoodbyeReason {
    /// The client speaks another protocol version.
    Protocol,
    /// A message did not decode.
    Malformed,
    /// A message exceeded the frame size.
    TooLarge,
    /// Too many messages per second.
    RateLimited,
    /// No message within the idle timeout.
    IdleTimeout,
    /// The client did not read its messages fast enough.
    TooSlow,
    /// The client left.
    Left,
    /// Another connection took the seat with its token, or as its account (E16 M3 T3).
    Replaced,
    /// The server shuts down.
    Shutdown,
    /// The battle paused (E16 M2 T3); a seat's player resumes it by joining with the token.
    Paused,
    /// The host closed the game to spectators (E16 M2 T4c).
    SpectatorsClosed,
    /// The account re-keyed on another connection (E16 M3 T3): a connection logged in with its
    /// former key closes; the player logs in again with the new one.
    Rekeyed,
    /// The game reached the server's limit of commands without an end (E16 M3 T4a): it is void,
    /// with no result and no replay. Since v65 (E16 M5 T20) a whole game too, when the server's
    /// own commands in one of its battles reached their limit with the battle still open (a battle
    /// both of whose sides the server's computer played, which it did not end).
    CommandLimit,
    /// The game had not started and none of its seats is held any more (E16 M3 T4a), or a whole one
    /// ran and nobody was left in it (E24 M8, v168; [`Refusal::GameStopped`]): it is gone, and its
    /// spectators with it.
    Abandoned,
    /// The seat's player resigned from the whole game (E16 M7 T3, v105): its colour is the
    /// computer's, its seat no one's. The connection closes; the client may come back on a new one
    /// to watch, where the game takes spectators.
    HandedOver,
    /// The game in setup began and the connection's slot held no colour (E24 M8 T7b2b, v151;
    /// GENRLTXT 525).
    NoColour,
}

/// A message from the server. `n` counts the messages a viewer received from its game, so a gap
/// shows a lost message and nothing about other viewers (ADR-0018 point 7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    clippy::large_enum_variant,
    reason = "a message is built once per send; boxing `Snapshot`'s observation and `Joined`'s \
              manifest would change every match on them across the lanes for no measured gain (v37)"
)]
pub enum ServerMessage {
    /// The answer to a hello in the server's protocol version.
    Welcome {
        /// [`crate::PROTOCOL_VERSION`] of the server.
        protocol: u32,
        /// The server program's name and version (informational).
        server: String,
        /// The server's id (E16 M3 T1): the address its clients dial. A client signs a login
        /// only if it is the address it dialed.
        id: String,
        /// This connection's challenge for a login (E16 M3 T1), 32 bytes as lowercase hex.
        challenge: String,
        /// The server's public key (E16 M6 T1, ADR-0021 point 1), 32 bytes as lowercase hex: the
        /// server's identity across its addresses, which a client pins on first contact.
        key: String,
        /// The key's signature over the id, the hello's nonce and the challenge
        /// ([`crate::account::welcome_message`]), 64 bytes as lowercase hex.
        signature: String,
    },
    /// The connection closes.
    Goodbye {
        /// Why.
        reason: GoodbyeReason,
    },
    /// The connection holds a seat now.
    Joined {
        /// The game.
        game: u32,
        /// The seat it holds.
        seat: Seat,
        /// The token that re-takes the seat after a disconnect: none for a spectator, nor for a
        /// seat that belongs to an account (E16 M3 T3), which its account re-takes.
        token: Option<String>,
        /// What the game is made of.
        manifest: Manifest,
    },
    /// The join was refused.
    Refused {
        /// Why.
        reason: Refusal,
    },
    /// The whole battle as the viewer sees it (after a join, on request, and as it ended, before
    /// `GameEnded`: v38).
    Snapshot {
        /// The viewer's message number.
        n: u32,
        /// The observation.
        observation: Observation,
    },
    /// The seat may act: its legal commands and the spells its hero may cast.
    YourTurn {
        /// The viewer's message number.
        n: u32,
        /// The legal commands (casts are listed by spell in `castable`).
        legal: Vec<Command>,
        /// The handles of the spells the hero may cast now.
        castable: Vec<u16>,
    },
    /// The command was applied, as echoed.
    Accepted {
        /// The viewer's message number.
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The command applied.
        command: Command,
    },
    /// The command (or the request) was rejected; nothing changed.
    Rejected {
        /// The viewer's message number (0 for a connection that holds no seat: it is no viewer).
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// Why.
        code: RejectCode,
    },
    /// The answer to a query.
    QueryResult {
        /// The viewer's message number.
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The targets.
        targets: Vec<Target>,
    },
    /// What happened, as the viewer may see it.
    Events {
        /// The viewer's message number.
        n: u32,
        /// The events, in order.
        events: Vec<Event>,
    },
    /// The battle is over.
    GameEnded {
        /// The viewer's message number.
        n: u32,
        /// How it ended.
        result: Outcome,
    },
    /// The replay: the CLI's replay file (participants, after the game; ADR-0018 point 8).
    Replay {
        /// The number of the viewer's last numbered message (this one takes none).
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The replay file's text.
        replay: String,
    },
    /// The viewer's record: its own message log, not re-runnable. Its first line is a
    /// [`RecordHeader`] (a whole game's seat's: a [`game::GameRecordHeader`], E16 M5 T9b), then
    /// one line per numbered message the viewer was sent, in order, from message
    /// [`RecordHeader::first`] to message `n`: the record keeps a viewer's latest messages within a
    /// bound in bytes (E16 M2 T5c), its oldest go first.
    Record {
        /// The number of the viewer's last numbered message (this one takes none).
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The record's text.
        record: String,
    },
    /// A whole game's map file (E24 M8 T2c3b, v121): a host's custom map, the answer to a seat's
    /// `FetchMap` once the game is over or to `FetchArchivedMap` (numbered 0). The client plays its
    /// replay with the file named as the replay's `[map]` names it (`<hash>.h3m`, the content
    /// hash).
    MapFile {
        /// The number of the viewer's last numbered message (this one takes none).
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The file's bytes as base64 text ([`crate::upload`]).
        data: String,
    },
    /// The answer to a ping.
    Pong {
        /// The ping's nonce.
        nonce: u32,
    },
    /// The server's offers and its games (E16 M2 T1); its map offers and whole games since v47
    /// (E16 M5 T9a); its rules for hosts' maps since v119 (E24 M8 T2c2b); its games in setup since
    /// v150 (E24 M8 T7b1).
    Games {
        /// The client's sequence number.
        seq: u32,
        /// What a battle may be created from.
        offers: Vec<Offer>,
        /// The hosted battles, by id.
        games: Vec<GameInfo>,
        /// What a whole game may be created from (`CreateMapGame`).
        maps: Vec<game::MapOffer>,
        /// What a host's own map may be played on (`UploadMap`'s `rules`); none: the server takes
        /// no host's map.
        host_rules: Vec<game::HostRules>,
        /// The hosted whole games, by id (one id space with the battles).
        map_games: Vec<game::MapGameInfo>,
        /// The games in setup, by id (one id space with the games; E24 M8 T7b1, v150).
        setups: Vec<setup::SetupInfo>,
    },
    /// A game was created; the game's `Joined` follows, a whole game's `GameJoined` (E16 M5 T9a).
    GameCreated {
        /// The client's sequence number.
        seq: u32,
        /// The new game's id.
        game: u32,
    },
    /// A map's upload opened (`UploadMap`; E24 M8 T2c2a, v118): its pieces may follow, each of at
    /// most `piece` bytes of the file (what the server's frame bound holds:
    /// [`crate::upload::piece_bytes`]). The upload ends unless its last piece arrives within the
    /// server's time (`Refused { UploadExpired }`).
    UploadReady {
        /// The upload's sequence number.
        seq: u32,
        /// The most bytes of the file a piece carries.
        piece: u32,
    },
    /// A seat proposed to pause the ranked game for `ms` milliseconds (E16 M4 T6): the other seat
    /// answers with `AnswerPause` before the game moves on, or the proposal lapses.
    PauseProposed {
        /// The viewer's message number.
        n: u32,
        /// The seat that proposed.
        seat: Seat,
        /// The pause's length, in milliseconds.
        ms: u64,
    },
    /// A seat answered the other's proposal to pause (E16 M4 T6); agreed, the game pauses
    /// (`Goodbye { Paused }` follows).
    PauseAnswered {
        /// The viewer's message number.
        n: u32,
        /// The seat that answered.
        seat: Seat,
        /// Whether it agreed.
        accept: bool,
    },
    /// A seat asked to pause the game (E16 M2 T3); the host's ask pauses it.
    PauseAsked {
        /// The viewer's message number.
        n: u32,
        /// The seat that asked.
        seat: Seat,
    },
    /// The host's `SetSpectators` is done (E16 M2 T4c): whether the game takes spectators now.
    SpectatorsSet {
        /// The viewer's message number.
        n: u32,
        /// The request's sequence number.
        seq: u32,
        /// Whether the game takes spectators.
        open: bool,
    },
    /// A page of the archive (E16 M2 T5d): `ListReplays`'s answer, newest first.
    Replays {
        /// The client's sequence number.
        seq: u32,
        /// How many replays the archive holds.
        total: u32,
        /// The page.
        replays: Vec<ReplayInfo>,
    },
    /// The logged-in account as it stands (E16 M3 T1): the answer to `Login`, `Rekey`, `Rename`
    /// and `SetListed`. The login name and the key are the client's own already.
    Account {
        /// The request's sequence number.
        seq: u32,
        /// Its display name on this server.
        display: String,
        /// Whether its finished games' replays may be listed.
        listed: bool,
    },
    /// The server's ladders (E16 M4 T2): `ListLadders`'s answer.
    Ladders {
        /// The client's sequence number.
        seq: u32,
        /// The ladders, by id.
        ladders: Vec<LadderInfo>,
    },
    /// The account waits in the ladder's queue (E16 M4 T2).
    Queued {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
    },
    /// The account left its queue, as it asked (`Dequeue`, `DeclineMatch`; E16 M4 T2).
    Dequeued {
        /// The client's sequence number.
        seq: u32,
    },
    /// A match (E16 M4 T2): accept it (`AcceptMatch`) within `accept_ms`, or the player leaves the
    /// queue.
    MatchFound {
        /// The ladder's id.
        ladder: String,
        /// How long the player has to accept, in milliseconds.
        accept_ms: u64,
        /// Whether the opponent is one of the ladder's bots (E16 M4 T5b, SRV-Q21).
        bot: bool,
    },
    /// The match will not be played: the other player declined, did not accept in time or went
    /// away (E16 M4 T2). The player waits in the queue again, its waiting time kept.
    MatchCancelled {},
    /// Both accepted (E16 M4 T2): the game is created, the seat the account's; take it with
    /// `Join` (no token).
    MatchReady {
        /// The ladder's id.
        ladder: String,
        /// The game.
        game: u32,
        /// The account's seat.
        seat: Seat,
    },
    /// The player is out of its queue without having asked (E16 M4 T2).
    Unqueued {
        /// Why.
        reason: UnqueueReason,
    },
    /// The seat's account was rated for the ranked game that just ended (E16 M4 T3b): its rating
    /// on the game's ladder before and after it. Follows the game's `GameEnded`.
    Rating {
        /// The viewer's message number.
        n: u32,
        /// The ladder's id.
        ladder: String,
        /// The rating before the game.
        before: Points,
        /// The rating after it.
        after: Points,
    },
    /// A page of a ladder's leaderboard (E16 M4 T4): `Leaderboard`'s answer.
    LeaderboardPage {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
        /// The season.
        season: u32,
        /// How many accounts the season's leaderboard lists.
        total: u32,
        /// The page's rows, by rank; none past the last page.
        rows: Vec<LeaderboardRow>,
    },
    /// The logged-in account's own row on a ladder's leaderboard (E16 M4 T4): `Standing`'s answer.
    OwnStanding {
        /// The client's sequence number.
        seq: u32,
        /// The ladder's id.
        ladder: String,
        /// The current season.
        season: u32,
        /// How many accounts the season's leaderboard lists.
        total: u32,
        /// The account's row; `None` before its first rated game of the season.
        row: Option<LeaderboardRow>,
    },
    /// The server's card, as its key signed it (E16 M6 T2): `Describe`'s answer.
    Described {
        /// The client's sequence number.
        seq: u32,
        /// The signed card.
        card: SignedCard,
    },
    /// A page of the cards the server relays (E16 M6 T3): `ListPeers`' answer.
    Peers {
        /// The client's sequence number.
        seq: u32,
        /// The page's first entry, as asked.
        from: u32,
        /// How many cards the server relays.
        total: u32,
        /// The page's cards, in the server's order (its peers in its configuration's); none past
        /// the last page.
        entries: Vec<RelayedCard>,
    },
    /// The lists of servers the server serves, as their keys signed them (E16 M6 T5): `Lists`'
    /// answer, at most [`crate::list::MAX_LISTS`].
    ListsAre {
        /// The client's sequence number.
        seq: u32,
        /// The lists that hold, in the server's order.
        lists: Vec<SignedList>,
    },
    /// The whole game as the viewer sees it (E16 M5 T5a, v39): when the game starts. A battle
    /// inside the game comes as the battle's own `Snapshot` when it opens for the viewer
    /// (SRV-Q27 (1)), after the `GameEvents` that open it, and as its last `Snapshot` (the battle
    /// as the viewer's side saw it when it ended, v43) right after the `GameEvents` that end it,
    /// unless they open another battle for the viewer.
    GameSnapshot {
        /// The viewer's message number.
        n: u32,
        /// The observation.
        observation: game::GameObservation,
    },
    /// What happened in the whole game, as the viewer may see it (E16 M5 T5a, v39): after every
    /// accepted command, to every player, also an empty list, so that what a viewer receives does
    /// not depend on what it may not see. The viewer keeps its observation current by them
    /// ([`game::GameObservation::fold`]; the design note §14: events only).
    GameEvents {
        /// The viewer's message number.
        n: u32,
        /// The events, in order.
        events: Vec<game::GameEvent>,
    },
    /// What the game's start told the viewer (E09 T92a, v143; MCL-Q311 (a)): the first group's
    /// day-1 turn start, which runs inside the game's build (`h3_game::GameState::start_events`:
    /// the treasury's changes, `TimedEventFired` and `TownEventFired` with their texts, each town
    /// event's `TownBuilt` with its views and visits, the creatures added and their views, since
    /// v158 last its own heroes' movement and marks they changed), as the viewer may see
    /// it and as a later turn start's `GameEvents` tells it, but its `TurnStarted` (the snapshot
    /// shows the turn under way). Once, when the game starts, right after the viewer's first
    /// `GameSnapshot` (and its `GameClock`), before the turns, to a viewer that may see any of it;
    /// a restore and a re-taken seat never. **Told, not folded:** the snapshot before it already
    /// shows what the events made, so a viewer shows them (the first day's boxes) and leaves its
    /// observation as it is.
    GameStartEvents {
        /// The viewer's message number.
        n: u32,
        /// The events, in order.
        events: Vec<game::GameEvent>,
    },
    /// What the viewer sees now that it did not see when it was last told its explored tiles (E16
    /// M5 T5c, v43; SRV-Q26 (a)): after a command's `GameEvents` (and a battle's last `Snapshot`)
    /// to each viewer whose explored tiles grew with it, before a battle's opening `Snapshot` and
    /// the turns. The viewer folds
    /// it after the events ([`game::GameObservation::reveal`]).
    GameReveal {
        /// The viewer's message number.
        n: u32,
        /// What it newly sees.
        reveal: game::GameReveal,
    },
    /// The player's open decision as it sees it now (E24 M8 T3a, v123; SRV-STUB-5 lifted;
    /// `h3_game::decision`): its offer's, choice's, University's, hire's, market's, Altar's or
    /// Hill Fort's view, which the events that open and change them do not carry, any other's as
    /// its events tell it; none once it has none. After a command's `GameEvents` (its battle's
    /// last `Snapshot`, its `GameReveal`) to each player whose decision is not what it was last
    /// told (by this message or a `GameSnapshot`), before a battle's opening `Snapshot` and the
    /// turns. The viewer replaces its view's decision with it
    /// ([`game::GameObservation::decision_told`]).
    GameDecision {
        /// The viewer's message number.
        n: u32,
        /// The decision, none when it has none.
        decision: Option<game::Decision>,
    },
    /// The player's own heroes' facts that changed (E24 M8 T3c, v127; `MCL-STUB-100` lifted;
    /// `h3_game::own_facts`): each hero whose facts as the engine projects them for it now are not
    /// what it was last told (by this message or a `GameSnapshot`'s `HeroInfo::facts`), by hero in
    /// order: its morale and luck with their sources, its primary skills, its most spell points and
    /// its stacks' numbers, which no event carries. Since v133 (E24 M6 T4b3a, GAM-TEM-003) its open
    /// meeting's ally's hero's facts too, after its own heroes', when they are not what it was last
    /// told (`h3_game::hero_facts_of`: as the ally has them); the meeting's close ends them in the
    /// fold, told nothing. Right after its `GameDecision` (or where that would be), before a
    /// battle's opening `Snapshot` and the turns. The viewer puts each into its hero's `HeroInfo`
    /// ([`game::GameObservation::facts_told`]).
    GameFacts {
        /// The viewer's message number.
        n: u32,
        /// The heroes whose facts changed, by hero.
        facts: Vec<game::FactsTold>,
    },
    /// The player's own heroes' armies that changed (E24 M8 T3d, v129; `SRV-STUB-9` lifted): each
    /// hero of its own whose army, by slot, is not what it was when the player was last told (by
    /// this message or a snapshot), a hero new to it with its army, by hero in order: what no
    /// event places whole (a battle's survivors, the creatures a hire, a dwelling, a monster or
    /// Necromancy joined, `CreaturesJoined` and `CreaturesRaised` naming no slot). Right after its
    /// `GameFacts` (or where that would be), before a battle's opening `Snapshot` and the turns.
    /// The viewer puts each into its hero's `OwnMapHero::army`
    /// ([`game::GameObservation::armies_told`]).
    GameArmies {
        /// The viewer's message number.
        n: u32,
        /// The heroes whose armies changed, by hero.
        armies: Vec<game::ArmyTold>,
    },
    /// The player's own heroes' details that changed (E24 M8 T3e1, v130; `SRV-STUB-7`, `-8`
    /// lifted, `-6` for an own hero): each hero of its own whose details are not what they were
    /// when the player was last told (by this message or a snapshot), a hero new to it with its
    /// details, by hero in order, each whole: what no event carries (the spell points a new day
    /// restores, where an added artifact lands, the levels a level-up's answer last offered
    /// Wisdom and a magic school at). Right after its `GameArmies` (or where that would be), before
    /// a battle's opening `Snapshot` and the turns. The viewer puts each into its hero's
    /// `HeroInfo::details` ([`game::GameObservation::details_told`]).
    GameDetails {
        /// The viewer's message number.
        n: u32,
        /// The heroes whose details changed, by hero.
        details: Vec<game::DetailsTold>,
    },
    /// The player's quest log as it is now (E12 T17, v136; ADV-QST-011;
    /// `h3_adventure::AdventureState::quest_log`), whole: the quests still held that its heroes
    /// visited, its own, never another player's. After every command (anyone's: another player's
    /// completion of a quest removes it from the log with no event told to this one) to each player
    /// whose log is not what it was last told (by this message or a `GameSnapshot`'s
    /// `GameObservation::quests`). Right after its `GameDetails` (or where that would be), before a
    /// battle's opening `Snapshot` and the turns. The viewer replaces its view's log with it
    /// ([`game::GameObservation::quests_told`]).
    GameQuests {
        /// The viewer's message number.
        n: u32,
        /// The quest log, whole.
        quests: Vec<game::QuestLogEntry>,
    },
    /// The player may act in the whole game (E16 M5 T5a, v39): its legal commands but its moves
    /// (`h3_game::legal_commands`: in its turn, an open decision's answers, its battle side's
    /// commands while that side is to act, also outside its turn). Sent when the game starts and
    /// after every accepted command to each player that may act then. Past one of the host's
    /// bounds (E16 M5 T18, v62) it leaves out what the session would reject: its map commands
    /// once its turn's reached `TurnLimit`, its battle commands once its battle's reached
    /// `BattleLimit` (the computer plays that side then; none left: no `GameTurn`).
    GameTurn {
        /// The viewer's message number.
        n: u32,
        /// The legal commands (a battle's casts are listed by spell in `castable`, as in
        /// `YourTurn`).
        legal: Vec<game::GameCommand>,
        /// The handles of the spells the player's hero may cast now in its battle: none unless
        /// its side is to act.
        castable: Vec<u16>,
    },
    /// The player's command to the whole game was applied, as echoed (E16 M5 T5a, v39).
    GameAccepted {
        /// The viewer's message number.
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The command applied.
        command: game::GameCommand,
    },
    /// The player's command to the whole game was rejected; nothing changed (E16 M5 T5a, v39).
    /// Numbered 0 for a connection that holds no seat of the game (v45): it is no viewer.
    GameRejected {
        /// The viewer's message number.
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// Why.
        code: game::GameReject,
    },
    /// The connection holds a player's seat in a whole game now (E16 M5 T8a, v45): the answer to
    /// `GameJoin`, before the player's `GameSnapshot`.
    GameJoined {
        /// The game.
        game: u32,
        /// The player whose seat it holds.
        player: u8,
        /// The token that re-takes the seat after a disconnect: none for a seat that belongs to an
        /// account, which its account re-takes.
        token: Option<String>,
        /// What the game is made of.
        manifest: game::GameManifest,
        /// The number of the seat's last accepted command, its client's (E16 M5 T8b, v46): a
        /// command numbered at or below it is a resend and applies nothing; none before the
        /// seat's first.
        last: Option<u32>,
        /// Whether the game may be watched (E16 M5 T24, v68, SRV-Q38): its spectator setting
        /// (the creator's, the host's until the start, then the one it started with) on a server
        /// that takes spectators, as the lobby lists it; taking the seat agrees to it.
        spectators: bool,
        /// The players' names, by index (E24 M8, v168): as the game's setup had them, so that a
        /// player who comes back reads them again; empty for a computer's colour and where the
        /// server knows none (a game created otherwise).
        names: Vec<String>,
        /// Whether the game may be saved (E24 M8, v168; `SaveGame`): its rules' `saves`.
        saves: bool,
    },
    /// The host changed the whole game's spectator setting before the start (E16 M5 T24, v68,
    /// SRV-Q38): told to every other player, numbered in its sequence, so that a seat which does
    /// not agree leaves before the start (the host is answered `SpectatorsSet`).
    GameSpectators {
        /// The viewer's message number.
        n: u32,
        /// Whether the game takes spectators now.
        open: bool,
    },
    /// A player asked to pause the whole game (E16 M5 T8b, v46): told to every player, for the host
    /// to decide. An older record's: none is sent since v168 (E24 M8), which has no such pause.
    GamePauseAsked {
        /// The viewer's message number.
        n: u32,
        /// The player that asked: its index among the map's players.
        player: u8,
    },
    /// What the player sees of the game's clock now (E16 M5 T16, v58; `game::GameClock`): after
    /// a join's or a record's `GameSnapshot` when it holds a timer or the game waits, and
    /// whenever it changes otherwise than by counting down (a timer started, stopped, run out or
    /// given its increment; the game waiting for another player's level-up or no longer): after
    /// a command's other messages, before the turns, or alone when a timer ran out.
    GameClock {
        /// The viewer's message number.
        n: u32,
        /// The clock as the player may see it.
        clock: game::GameClock,
    },
    /// The answer to a seat's `GameQuery` (E16 M5 T11, v50), as the game stood after the
    /// player's message `n`: it takes no number and is not recorded, as `Record` (a query
    /// changes nothing the player is told).
    GameAnswer {
        /// The number of the player's last message.
        n: u32,
        /// The client's sequence number.
        seq: u32,
        /// The answer.
        answer: game::GameAnswer,
    },
    /// The connection watches a whole game now (E16 M5 T22a, v66): the answer to `GameWatch`,
    /// before every player's view (`GameWatched`).
    GameWatching {
        /// The game.
        game: u32,
        /// What the game is made of.
        manifest: game::GameManifest,
    },
    /// One of a player's messages, as the spectator sees the player's view (E16 M5 T22a, v66;
    /// SRV-Q36): numbered in the spectator's own sequence, `message` as the player's seat was sent
    /// it, its own number the player's. A watch begins with each player's `GameSnapshot`, its
    /// `GameClock` when it holds a timer or the game waits, and its `GameTurn` if it may act,
    /// each numbered as the player's last message (they are no message of the player's: the
    /// player's own follow from its next number); then every message any player is sent.
    GameWatched {
        /// The spectator's message number.
        n: u32,
        /// The player whose view it is: its index among the map's players.
        player: u8,
        /// The player's message.
        message: Box<ServerMessage>,
    },
    /// Another player's chat line (E24 M8 T5b2c4a, v140; its `Say`): unnumbered and unrecorded,
    /// as `GameAnswer`; sent only to the connections that held a seat when it came, never again
    /// (a re-join does not bring it back).
    Said {
        /// The player who said it: its index among the map's players, its seat's (never anything
        /// the sender wrote).
        from: u8,
        /// Whether it was whispered to this player alone.
        whisper: bool,
        /// The line.
        text: String,
    },
    /// What the acting player of the receiver's open trade holds on its cursor (E24 M6 T9, v166; its
    /// `TradeHeld`; GAM-TEM-005): its hero as if the artifact were off it, none once nothing is held.
    /// Unnumbered and unrecorded, as `Said`; to the trade's other player alone, whenever it changes, a
    /// drop's after the drop's own messages, and to a joiner after its `GameJoined`. The game holds
    /// the artifact where it was: nothing but that it is held is new to the receiver, who sees the
    /// hero whole.
    TradeHeld {
        /// The hero without it.
        held: Option<Box<game::TradeHeld>>,
    },
    /// Another player's seat lost its connection in the running game (E24 M8 T8b, v157;
    /// design-m8 §8.50, MCL-Q150 (a)), however it went: unnumbered and unrecorded, as `Said`. To
    /// every connection that holds another seat, once; to a joiner after its `GameJoined` for each
    /// seat away then. Never of a defeated player's or a handed-over one's (its hand-over is its
    /// `PlayerHandedOver`, its defeat its `PlayerDefeated`: neither is a `SeatBack`), never after
    /// the end; nothing of the connection itself (no address, no account).
    SeatAway {
        /// The player whose seat it is: its index among the map's players.
        player: u8,
        /// What is left of its grace as the message goes, in milliseconds (at most `u32::MAX`):
        /// past it the server's computer takes the player over. It runs while another seat is held
        /// (the receiver's is). None: a server without a grace, whose seats wait for their players
        /// however long.
        grace_ms: Option<u32>,
    },
    /// The seat a `SeatAway` told away is held again (E24 M8 T8b, v157): to every connection it
    /// was told to, unnumbered and unrecorded.
    SeatBack {
        /// The player whose seat it is.
        player: u8,
    },
    /// The host's role passed on (E24 M8 T8b, v157; the original's 1015, GENRLTXT 471 in the new
    /// host's chat): the host's player was handed over or defeated, and the next human in the game
    /// by index hosts it. To every connection that holds a seat, after
    /// the command's messages; to a joiner after its `GameJoined` once the role passed on, before
    /// that the host is the game's creator. Unnumbered and unrecorded.
    GameHost {
        /// The player who hosts the game now: its index among the map's players.
        player: u8,
    },
    /// The server's computer asks the player's side, a human's, Auto Combat's question or its
    /// offer (E24 M8 T6c, v148; design-m8 §8.39): in reply to the seat's `GameAuto` or
    /// `GameAutoAnswer` numbered `seq`, or of its own in a hidden battle (Quick Combat,
    /// GAM-BAT-017: the server plays its human sides; `seq` none), whose side waits for the answer
    /// (`GameAutoAnswer`). Numbered and recorded; told again after a join's snapshot while it is
    /// open. A side's time running out answers it as its Cancel (MCL-Q110 (a)).
    GameAsked {
        /// The viewer's message number.
        n: u32,
        /// The number of the seat's message it answers; none for a hidden battle's.
        seq: Option<u32>,
        /// The question.
        question: game::GameQuestion,
    },
    /// A game in setup was opened (E24 M8 T7b1, v150; `OpenSetup`): its state follows.
    SetupOpened {
        /// The client's sequence number.
        seq: u32,
        /// The new game's id.
        game: u32,
    },
    /// A game in setup's state as the slot sees it, and why it is told (E24 M8 T7b1, v150): at
    /// each change, to every slot; unnumbered and unrecorded (a setup is no game yet).
    SetupState {
        /// What the client shows.
        cause: setup::SetupCause,
        /// The state.
        state: Box<setup::SetupView>,
    },
    /// The host's list of maps from its entry `from` (E24 M8 T7b1, v150): to a joiner whole
    /// (`from` 0), to the other slots as the host sends it (0: a new list, else appended).
    SetupList {
        /// The index of the first entry.
        from: u32,
        /// The entries.
        entries: Vec<setup::MapSummary>,
        /// Whether the list is whole with them (v152; the original's 1025, which ends the guest's
        /// wait): the host's word.
        last: bool,
    },
    /// The selected map's heroes (v152; until then in the state): at a selection and each further
    /// piece to every slot but the host's, just before the state it answers with; to a joiner the
    /// whole, after the list. A state without a selection has none.
    SetupHeroes {
        /// Whether they begin the selection's (the ones before are gone), else added to them.
        first: bool,
        /// The heroes.
        heroes: Box<setup::SetupHeroes>,
    },
    /// The server's own summary in the place of the list's entry `entry` (E24 M8, v168; the load
    /// mode's `SetupSelectSave`): to every slot, the host's too, before the state that selects it.
    SetupEntry {
        /// The entry.
        entry: u32,
        /// Its summary, with its save.
        summary: Box<setup::MapSummary>,
    },
    /// The game was saved (E24 M8, v168; [`save`]): to the seat whose save it is alone, unnumbered
    /// and unrecorded, as `Said`. What the seat's client writes into its file.
    GameSaved {
        /// The request's sequence number; none for the seat's automatic save, told at the game's
        /// start and at the end of each of its turns, whose file is `AUTOSAVE.GM<n>`
        /// ([`save::SavedGame::began`]).
        seq: Option<u32>,
        /// The save's id: at most [`save::SAVE_ID_CHARS`] characters, letters, digits and dashes.
        /// A seat's automatic save keeps its id for the game's life.
        save: String,
        /// Its key: whoever has it may load the save, or drop it. The automatic save's is the
        /// seat's token.
        key: String,
        /// What a list shows of it: the map's summary, its `save` told.
        summary: Box<setup::MapSummary>,
    },
    /// Another player, or the receiver, saved the running game under a name (E24 M8, v172;
    /// design-m8 §8.70, the user's wish, the original tells nobody): the server's own word, no
    /// player's line. To every connection that holds a seat, the saver's after its `GameSaved`; to a
    /// seat away then at its next join, once for each who saved meanwhile. Unnumbered and unrecorded, as `Said`; nothing of the save itself. Never of an
    /// automatic save, nor of a refused one.
    GameSavedBy {
        /// The player who saved: its index among the map's players.
        player: u8,
    },
    /// `DropSave`'s answer (E24 M8, v168), whether there was such a save or not.
    SaveDropped {
        /// The request's sequence number.
        seq: u32,
    },
}

/// A card a server relays (E16 M6 T3; `E16-design.md` §12): as its key signed it, with the keys
/// that vouch for it, which a client checks against the cards themselves ([`crate::card::chain`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelayedCard {
    /// The card.
    pub card: SignedCard,
    /// The keys from the relaying server's peer down to the server that vouches for the card, 32
    /// bytes as lowercase hex each; none for a card of the relaying server's own peers, which its
    /// own card names.
    pub via: Vec<String>,
    /// The key of the list the card was fetched for (E16 M6 T5), whose signed list `ListsAre`
    /// gives ([`crate::list::names`]); `None` for a peer's card.
    pub list: Option<String>,
}

/// A server's description of itself (E16 M6 T2; ADR-0021 point 2, `E16-design.md` §12), signed by
/// its key: what a client shows before it connects to play, and what servers relay for each other.
/// It travels as [`SignedCard`], whose text a relayer passes on verbatim; [`crate::card`] bounds
/// and reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerCard {
    /// The server's public key, 32 bytes as lowercase hex: its identity, which signs the card and
    /// its welcomes.
    pub key: String,
    /// The server's name.
    pub name: String,
    /// What it is about, in its operator's words (lines end in `\n`).
    pub description: String,
    /// The addresses its clients dial (`ws://…` or `wss://…`), its public one first.
    pub addresses: Vec<String>,
    /// [`crate::PROTOCOL_VERSION`] of the server.
    pub protocol: u32,
    /// The engine's version (informational).
    pub engine: String,
    /// The content its games are made of: each ruleset of its offers and ladders once.
    pub content: Vec<CardContent>,
    /// Its ladders.
    pub ladders: Vec<CardLadder>,
    /// Its open connections when it signed the card; `None` on a server that keeps its counts off
    /// its card, or a card signed with no server running.
    pub players_online: Option<u32>,
    /// Its games that wait for players or run; `None` as `players_online`.
    pub games_open: Option<u32>,
    /// Whether a game may be joined or created without a login.
    pub anonymous: bool,
    /// How its operator is reached (free text).
    pub operator: String,
    /// When the card was signed, in milliseconds since the Unix epoch.
    pub issued: WireU64,
    /// When it expires, likewise: a client and a relayer drop it then.
    pub expires: WireU64,
    /// The servers it vouches for (E16 M6 T3), its configuration's peers in its order.
    pub peers: Vec<CardPeer>,
}

/// A ruleset a server's games are made of, as its card names it (E16 M6 T2): the manifest's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardContent {
    /// The packs, in load order.
    pub packs: Vec<PackRef>,
    /// The profile's key.
    pub profile: String,
    /// The game options off their defaults (E16 M7 T4).
    pub options: Vec<GameOption>,
    /// The core ruleset's content hash.
    pub ruleset_hash: WireU64,
    /// The battle part's content hash.
    pub battle_ruleset_hash: WireU64,
}

/// A ladder as a server's card names it (E16 M6 T2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardLadder {
    /// The ladder's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its current season.
    pub season: u32,
    /// The accounts on its current season's leaderboard; `None` as the card's `players_online`.
    pub players: Option<u32>,
}

/// A server another vouches for (E16 M6 T3): its key and the address its operator configured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardPeer {
    /// Its public key, 32 bytes as lowercase hex.
    pub key: String,
    /// Its address (`ws://…` or `wss://…`).
    pub address: String,
}

/// A server's card as it travels (E16 M6 T2): `card` is the card's JSON text exactly as its key
/// signed it ([`crate::account::card_message`]), parsed only to read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedCard {
    /// The card's text.
    pub card: String,
    /// The key's signature over it, 64 bytes as lowercase hex.
    pub signature: String,
}

/// A list of servers (E16 M6 T5; ADR-0021 point 5, `E16-design.md` §12), signed by the list's
/// key: whoever holds the key names each server by its key and the address it answers at. Anyone
/// may make one (a community's, a tournament's); a client chooses which list keys to trust. It
/// travels as [`SignedList`], whose text a server passes on verbatim; [`crate::list`] bounds and
/// reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerList {
    /// The list's public key, 32 bytes as lowercase hex, which signs it.
    pub key: String,
    /// The list's name.
    pub name: String,
    /// When it was signed, in milliseconds since the Unix epoch.
    pub issued: WireU64,
    /// When it stops holding, in milliseconds since the Unix epoch.
    pub expires: WireU64,
    /// The servers it names, each at most once.
    pub servers: Vec<ListedServer>,
}

/// A server a list names (E16 M6 T5): its key and an address it answers at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListedServer {
    /// Its public key, 32 bytes as lowercase hex.
    pub key: String,
    /// A WebSocket address it answers at ([`crate::card::is_address`]), as its own id.
    pub address: String,
}

/// A list of servers as it travels (E16 M6 T5): `list` is the list's JSON text exactly as its key
/// signed it ([`crate::account::list_message`]), parsed only to read it; on disk, the same.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedList {
    /// The list's text.
    pub list: String,
    /// The key's signature over it, 64 bytes as lowercase hex.
    pub signature: String,
}

/// An account's row on a ladder's leaderboard in a season (E16 M4 T4): rows go by rating, the
/// highest first, ties by the accounts' login names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeaderboardRow {
    /// Its place, the first 1.
    pub rank: u32,
    /// The account's display name as it stands.
    pub display: String,
    /// Its rating after its last game of the season.
    pub rating: Points,
    /// The games it played in the season, rated.
    pub games: u32,
    /// Of them, won.
    pub wins: u32,
    /// Lost.
    pub losses: u32,
    /// Drawn.
    pub draws: u32,
    /// Whether the account is one of the server's bots.
    pub bot: bool,
}

/// One finished game in the archive (E16 M2 T5d).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayInfo {
    /// Its id, as `FetchArchived` names it.
    pub id: String,
    /// The offer the game was created from.
    pub offer: String,
    /// The game's id while it ran (unique for the server's life since E16 M4 T3b; an older
    /// server's ids may repeat across restarts, the replay's id does not).
    pub game: u32,
}

/// The first line of a record (the `Record` message; `docs/epics/E16-design.md` §6): what the
/// game is made of and whose record it is. Every further line is one numbered server message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordHeader {
    /// [`crate::RECORD_FORMAT_VERSION`].
    pub format: u32,
    /// The game.
    pub game: u32,
    /// The seat whose messages these are.
    pub seat: Seat,
    /// What the game is made of.
    pub manifest: Manifest,
    /// The number of the record's first message (E16 M2 T5c, format 2): 1 while the record holds
    /// every message, higher once its bound let the oldest go; one more than the last number when
    /// it holds none.
    pub first: u32,
}
