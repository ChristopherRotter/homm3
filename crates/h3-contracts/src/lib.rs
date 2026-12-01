//! Seam types exchanged between bounded contexts (docs/03-domain.md, "Seams").
//!
//! Logic crate: pure, deterministic, `no_std` + `alloc` (ADR-0003, ADR-0005). The lint header
//! below is required and checked by `cargo xtask check-arch`.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::float_arithmetic,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit
)]
#![warn(missing_docs)]

extern crate alloc;

mod hero;
mod ids;
mod siege;

use alloc::vec::Vec;

pub use hero::{
    BallistaControl, BattleEffect, BattleHero, BattleMagic, CatapultControl, DamageBonuses,
    EagleEye, EffectSource, FactionGroup, HeroSex, MAX_BATTLE_EFFECTS, MachineControl, Rate,
    StatOp, TentControl,
};
pub use ids::{HeroId, PlayerId, TownId};
pub use siege::{FortLevel, MAX_TOWN_BONUSES, Moat, Siege, TownBonus, TownBonuses};

use h3_content::{ContentKey, CreatureTypeId, Formation, SpellId, TerrainId};

/// The two sides of a battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BattleSide {
    /// The side that started the engagement (acts first on speed ties at the start, BAT-TRN-001).
    Attacker,
    /// The other side.
    Defender,
}

impl BattleSide {
    /// Both sides, attacker first.
    pub const BOTH: [Self; 2] = [Self::Attacker, Self::Defender];

    /// 0 for the attacker, 1 for the defender.
    pub const fn index(self) -> usize {
        match self {
            Self::Attacker => 0,
            Self::Defender => 1,
        }
    }

    /// The other side.
    pub const fn opponent(self) -> Self {
        match self {
            Self::Attacker => Self::Defender,
            Self::Defender => Self::Attacker,
        }
    }
}

/// One stack of an army: `count` creatures of one type in an army slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmyStack {
    /// Army slot (0-based; slot order decides placement and speed ties, BAT-SET-001/BAT-TRN-001).
    pub slot: u8,
    /// Creature type, a handle of the ruleset the battle runs with.
    pub creature: CreatureTypeId,
    /// Number of creatures (≥ 1).
    pub count: u32,
}

/// An army as it enters or leaves a battle.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Army {
    /// Stacks, in any order (slots must be distinct).
    pub stacks: Vec<ArmyStack>,
}

/// One natural obstacle of a battlefield (E03; as pieces since E04b T5b, OPEN-QUESTIONS Q55):
/// the hexes it blocks and, for a usual obstacle, its anchor hex, which makes it removable
/// (Remove Obstacle, BAT-MAG-034). An absolute obstacle has no anchor and cannot be removed. The
/// anchor (the obstacle's bottom-left hex, BAT-GEO-004) belongs to the obstacle even where the
/// obstacle does not block it, under quirk BAT-QUIRK-3 (BAT-GEO-003). Its type, when known,
/// names the obstacle type of the battle's ruleset that was placed (BAT-GEO-004): the battle keeps
/// it for viewers (which picture to draw), no rule reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Obstacle {
    /// The hexes it blocks (row-major hex indices of the battlefield).
    pub hexes: Vec<u8>,
    /// Its anchor hex, if it is a usual (removable) obstacle.
    pub anchor: Option<u8>,
    /// Its obstacle type's key (`base:obstacle_12`), if known: an absolute type without an
    /// anchor, a usual one with. By key, not by handle, because obstacle types belong to the
    /// battle's ruleset part (ADR-0015 point 3), which this crate does not depend on.
    pub kind: Option<ContentKey>,
}

/// Everything the battle context needs to start a battle (docs/03-domain.md, "Seams"). All
/// derived values are computed by the caller before the seam.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BattleSetup {
    /// The attacking army.
    pub attacker: Army,
    /// The defending army.
    pub defender: Army,
    /// The natural obstacles (E03; pieces with anchors since E04b T5b): every blocked hex once
    /// across all of them. Generated before the seam for a terrain (BAT-GEO-004).
    pub obstacles: Vec<Obstacle>,
    /// The hero leading each side, if any (indexed by [`BattleSide::index`]; ADR-0013 point 5).
    /// Without a hero a side gets no lucky strikes in profiles with the quirk
    /// `quirk.battle.no_luck_without_hero` (Q-0003). The battle checks a hero only for soundness
    /// (BAT-HER-001, OPEN-QUESTIONS Q31).
    pub heroes: [Option<BattleHero>; 2],
    /// The battlefield's terrain, if any: creatures of factions native to it get the native
    /// terrain bonus (BAT-TER-001). Obstacles for it are generated before the seam (BAT-GEO-004).
    pub terrain: Option<TerrainId>,
    /// The special battlefield, if any (E04c, ADR-0022; the shore, a magic field, a ship's deck,
    /// two boats). Every battle has a battlefield: `None` is the terrain's ordinary one (the
    /// original's −1), a key names a special one, a battlefield of the battle's ruleset part
    /// (`base:cursed_ground`), by key as an obstacle's type, because battlefields belong to the
    /// battle part (ADR-0015 point 3). Its rules are battle content (BAT-TER-002); the caller
    /// derives which one applies and draws the obstacles for it before the seam (BAT-GEO-004).
    /// Public.
    pub battlefield: Option<ContentKey>,
    /// The battle is at an anti-magic garrison (E04c): neither side casts (BAT-MAG-061). Public.
    pub anti_magic: bool,
    /// The battle is a creature bank's (E08 increment 13, ADR-0022 point 8; the original's battle
    /// +0x53C5): no tactics phase, no obstacles, no war machines on the field (an ammo supply
    /// kept), each side's stacks at the battle part's bank positions by their ordinal among the
    /// filled slots, the formation ignored. Set by whoever starts the battle from its cause (a
    /// bank's guards defending), never from the tile. Public, but not in the observation: each
    /// effect shows in the battle itself (ADR-0022 point 6).
    pub creature_bank: bool,
    /// The town, if the battle is fought at one (E04c, ADR-0023), with or without a fort: the
    /// defender is the town's side. Derived before the seam from the town's buildings and the
    /// map, as the battlefield is; the defending hero's town bonuses are already on its
    /// [`BattleHero`]. Public.
    pub siege: Option<Siege>,
    /// War machines per side (indexed by [`BattleSide::index`]): creature types with flag
    /// `war_machine`, at most one of each kind (E03, BAT-WAR-001); a hero's come from its
    /// artifacts (`h3_heroes::war_machines`).
    pub war_machines: [Vec<CreatureTypeId>; 2],
    /// Each side's formation (indexed by [`BattleSide::index`]), which decides the starting
    /// rows of its army (BAT-SET-001; E03, Q25). Default: loose.
    pub formations: [Formation; 2],
    /// What each side's owner can pay for a surrender (indexed by [`BattleSide::index`]), in the
    /// ruleset's surrender resource (BAT-FLE-002; ignored for a side without a hero). Private to
    /// the side.
    pub funds: [u32; 2],
    /// The game's difficulty, 0 (Easy) to 4 (Impossible), as the game setup has it (the original's
    /// `[game]+0x1F6D8`). The battle reads it only for the choices it makes for a side as the
    /// original's computer does (E04c T7d, ADR-0023 point 7: an automatic turret's desperate aim).
    /// Public.
    pub difficulty: u8,
    /// Whether each side's player is human (indexed by [`BattleSide::index`]; the original's
    /// battle byte +0x54A4, false for a side without a player: monsters, a neutral town). As
    /// `difficulty`, read for the computer's choices, and by the bad-morale let-off of a side
    /// without a human player (ADR-0023 point 7, BAT-MOR-004, with the quirk BAT-QUIRK-27); it
    /// does not decide who commands a side. Public.
    pub human: [bool; 2],
    /// What each side's hero would lose by a retreat and whether it could come back (indexed by
    /// [`BattleSide::index`]), as the original's computer weighs them (ADR-0027 point 14). Read
    /// only for the computer's choices, never by the battle's rules; ignored for a side without
    /// a hero. Private to the side.
    pub retreat: [RetreatFacts; 2],
    /// The special battlefield the attacking hero's own adventure tile gives, if any, by key as
    /// [`Self::battlefield`] (`None`: an ordinary one). The defending hero stands on the battle's
    /// tile, whose battlefield is [`Self::battlefield`]. The original's computer values a hero's
    /// damage spells at the mastery its own tile gives (ADR-0027 point 14, BAT-Q56); read only
    /// for the computer's choices. Public.
    pub attacker_ground: Option<ContentKey>,
    /// The battlefield picture's variant, for viewers (CLT-Q4; no battle rule reads it): on a
    /// terrain with several pictures (dirt, grass, snow) the original picks one by what stands
    /// around the battle on the adventure map (0x41ADB0: 0 where dead vegetation is the most, 1
    /// where mountains are, 2 for anything else, an empty surrounding included). `None`: not
    /// known (a viewer takes 2). Derived before the seam, as the battlefield is. Public.
    pub background: Option<u8>,
    /// Each side's player colour, for viewers (indexed by [`BattleSide::index`]; CLT-Q6; no
    /// battle rule reads it): the original's colour index, 0 red to 7 pink, by which it draws a
    /// hero's flag (`battle_load_heroes` 0x463370). `None`: a side without a player (a
    /// monster's, a neutral town's) or not known (a viewer takes red for the attacker, blue for
    /// the defender). Public.
    pub colours: [Option<u8>; 2],
    /// The sides asked at their automatic war machine's turn whether to leave the battle
    /// (indexed by [`BattleSide::index`]; BAT-Q65 (b), ADR-0013 point 7): a marked side with a
    /// hero decides at its automatic Ballista's turn between leaving (Retreat, Surrender where
    /// allowed) and letting the machine act (`Automatic`), as the original's computer asks its
    /// retreat test there and a human its question (GENRLTXT 414). The caller marks the sides
    /// whose controller answers: the original's computer, a human whose client copies the
    /// question. Unmarked (the default; the RL environment's), the machine acts at once as
    /// before. Public.
    pub leave_question: [bool; 2],
}

/// What a side's hero would lose by a retreat and whether it could be hired again, as the
/// original's computer weighs a retreat (its retreat test 0x41E570; ADR-0027 point 14). Derived
/// from the adventure before the seam. The default, nothing known, never retreats: no Tavern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetreatFacts {
    /// The hero's experience points.
    pub experience: u32,
    /// The worth of the hero's worn and carried artifacts as the original's computer counts it:
    /// per artifact the larger of the adventure AI's value of it (at least 10) and half its gold
    /// cost (rounded down), summed.
    pub artifacts: u32,
    /// The hero's player owns a town with a Tavern where the hero could be hired again: another
    /// town than the battle's when the hero defends that town.
    pub tavern: bool,
    /// The scenario's victory condition is to defeat this hero.
    pub wanted: bool,
}

impl BattleSetup {
    /// The army of `side`.
    pub fn army(&self, side: BattleSide) -> &Army {
        match side {
            BattleSide::Attacker => &self.attacker,
            BattleSide::Defender => &self.defender,
        }
    }
}

/// How a battle ended (BAT-END-001/002, BAT-FLE-001/002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BattleResult {
    /// The side that still has living stacks after the other side has none.
    Victory(BattleSide),
    /// Neither side won: both were wiped out by the same action (Q24), or the side still standing
    /// has only stacks created in the battle (summoned stacks, clones: both lose, as in the
    /// original; ADR-0014 point 6). A Pit Lord's Demons are no created stack: they win.
    Draw,
    /// The side retreated (BAT-FLE-001); the other side wins. The consequences (a retreating
    /// side loses its army) are the orchestrator's (ADR-0013 point 5). An opponent left with only
    /// stacks created in the battle (no army survivors, [`BattleOutcome::survivors`]) has lost
    /// too, as in the original (BAT-Q7).
    Retreat(BattleSide),
    /// The side surrendered (BAT-FLE-002); the other side wins. The consequences (a
    /// surrendering side pays and keeps its army) are the orchestrator's. An opponent left with
    /// only stacks created in the battle (no army survivors) has lost too and still receives the
    /// price, as in the original (BAT-Q7).
    Surrender(BattleSide),
}

impl BattleResult {
    /// The winning side, or `None` for a draw: the opponent of a side that retreated or
    /// surrendered.
    pub const fn winner(self) -> Option<BattleSide> {
        match self {
            Self::Victory(side) => Some(side),
            Self::Draw => None,
            Self::Retreat(side) | Self::Surrender(side) => Some(side.opponent()),
        }
    }
}

/// Where a battle stack came from ([`StackRecord::origin`]; ADR-0014 point 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackOrigin {
    /// A stack of the side's army, by army slot.
    Army(u8),
    /// One of the side's war machines.
    WarMachine,
    /// A stack the battle created for the side (a summoned stack or a clone, or an army stack a
    /// Clone turned into one under quirk BAT-QUIRK-7): it ends with the battle and gives no
    /// experience; Necromancy counts its killed creatures (BAT-Q7).
    Created,
    /// A Pit Lord's Demons, raised from a dead stack of the side's army slot (or from Demons
    /// raised there before): a stack of that army slot from then on, which stays after the battle
    /// (BAT-Q13).
    Raised(u8),
}

/// What became of one battle stack (BAT-END-003). The creatures it lost are `start - end`, the
/// original's count for the battle's experience and Necromancy (per stack).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackRecord {
    /// Where it came from.
    pub origin: StackOrigin,
    /// Creature type.
    pub creature: CreatureTypeId,
    /// Creatures when it entered the battle: at the battle's start, or when the battle created or
    /// raised it.
    pub start: u32,
    /// Creatures it had when the battle ended, whatever the result, without those raised only for
    /// the battle; a created stack that vanished (a clone whose rounds ran out) keeps those it
    /// vanished with, which were not killed.
    pub end: u32,
}

/// What became of a side's hero in battle (BAT-END-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroOutcome {
    /// Spell points left.
    pub mana: u16,
    /// The spells the hero's Eagle Eye picked in the battle (E04b T8d, BAT-MAG-069): those of
    /// [`EagleEye::spells`] for which one of the enemy hero's casts hit its chance, by spell
    /// handle, each once. Whether the hero learns them is the orchestrator's (BAT-Q24).
    pub learned: Vec<SpellId>,
}

/// The result of a finished battle, applied back by the orchestrator (BAT-END-003). It reports
/// facts; the consequences (casualties, a retreating side's lost army, a surrender's payment,
/// captured artifacts, experience, Necromancy) are the orchestrator's (ADR-0013 point 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleOutcome {
    /// How the battle ended: a victory of one side, a draw, a retreat or a surrender.
    pub result: BattleResult,
    /// Surviving stacks per side (indexed by [`BattleSide::index`]), in slot order: the army and
    /// raised stacks of [`BattleOutcome::stacks`] with creatures left (a raised stack in the army
    /// slot of the dead stack it rose from).
    pub survivors: [Army; 2],
    /// Surviving war machines per side (indexed by [`BattleSide::index`]): the war machines of
    /// [`BattleOutcome::stacks`] with creatures left.
    pub war_machines: [Vec<CreatureTypeId>; 2],
    /// Every stack of each side (indexed by [`BattleSide::index`]) in stack order, dead ones
    /// included: army stacks in slot order (one a Clone turned into a created stack keeps its
    /// place, BAT-QUIRK-7), war machines, then the stacks the battle created or raised, in the
    /// order of the battle's stack slots. A slot a later created or raised stack took over
    /// reports only that one, as the original's records (ADR-0014 point 6).
    pub stacks: [Vec<StackRecord>; 2],
    /// What the side that surrendered pays (BAT-FLE-002); `None` for any other result.
    pub surrender_cost: Option<u32>,
    /// What became of each side's hero (indexed by [`BattleSide::index`]).
    pub heroes: [Option<HeroOutcome>; 2],
    /// The last round started (0 if the battle ended in the tactics phase, BAT-TAC-001).
    pub rounds: u16,
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn sides() {
        assert_eq!(BattleSide::Attacker.index(), 0);
        assert_eq!(BattleSide::Defender.index(), 1);
        assert_eq!(BattleSide::Attacker.opponent(), BattleSide::Defender);
        assert_eq!(BattleSide::Defender.opponent(), BattleSide::Attacker);
        assert_eq!(
            BattleSide::BOTH,
            [BattleSide::Attacker, BattleSide::Defender]
        );
    }

    #[test]
    fn results() {
        assert_eq!(
            BattleResult::Victory(BattleSide::Defender).winner(),
            Some(BattleSide::Defender)
        );
        assert_eq!(BattleResult::Draw.winner(), None);
        assert_eq!(
            BattleResult::Retreat(BattleSide::Attacker).winner(),
            Some(BattleSide::Defender)
        );
        assert_eq!(
            BattleResult::Surrender(BattleSide::Defender).winner(),
            Some(BattleSide::Attacker)
        );
    }

    #[test]
    fn new_battle_hero_is_neutral() {
        let hero = BattleHero::new(h3_content::HeroTypeId::from_raw(3));
        assert_eq!(hero.hero_type.raw(), 3);
        assert_eq!(
            [hero.attack, hero.defense, hero.power, hero.knowledge],
            [0; 4]
        );
        assert_eq!(hero.tactics, 0);
        assert_eq!(hero.damage, DamageBonuses::default());
        assert_eq!(hero.damage.melee, Rate::bp(0));
        assert_eq!(hero.war_machines, MachineControl::default());
        assert_eq!(hero.surrender_discount_bp, 0);
        assert!(hero.effects.is_empty());
        assert_eq!(hero.magic, BattleMagic::default());
        assert_eq!(hero.sex, None);
        // The viewers' facts default to "not known" (CLT-Q4, CLT-Q6).
        let setup = BattleSetup::default();
        assert_eq!((setup.background, setup.colours), (None, [None, None]));
    }

    #[test]
    fn setup_armies() {
        let stack = ArmyStack {
            slot: 0,
            creature: CreatureTypeId::from_raw(1),
            count: 5,
        };
        let setup = BattleSetup {
            attacker: Army {
                stacks: vec![stack],
            },
            defender: Army::default(),
            obstacles: vec![Obstacle {
                hexes: vec![40, 41],
                anchor: Some(40),
                kind: ContentKey::parse("base:obstacle_0").ok(),
            }],
            heroes: [
                Some(BattleHero::new(h3_content::HeroTypeId::from_raw(0))),
                None,
            ],
            terrain: None,
            battlefield: ContentKey::parse("base:cursed_ground").ok(),
            anti_magic: true,
            siege: Some(Siege {
                faction: h3_content::FactionId::from_raw(7),
                fort: FortLevel::Castle,
                moat: Moat::Damaging,
                structures: 12,
                escape_tunnel: false,
                bonuses: TownBonuses::new(&[TownBonus {
                    building: 5,
                    morale: 1,
                    luck: 0,
                }])
                .unwrap_or_default(),
            }),
            war_machines: [vec![], vec![]],
            formations: [Formation::Tight, Formation::Loose],
            funds: [1000, 0],
            ..BattleSetup::default()
        };
        assert_eq!(setup.army(BattleSide::Attacker).stacks, [stack]);
        assert!(setup.army(BattleSide::Defender).stacks.is_empty());
        assert!(setup.heroes[0].is_some() && setup.heroes[1].is_none());
        assert_eq!(setup.obstacles[0].anchor, Some(40));
        assert_eq!(Obstacle::default().anchor, None);
        assert!(setup.anti_magic && setup.battlefield.is_some());
        let plain = BattleSetup::default();
        assert!(!plain.anti_magic && plain.battlefield.is_none() && plain.siege.is_none());
        assert_eq!(setup.siege.map(|siege| siege.fort), Some(FortLevel::Castle));
        assert!(FortLevel::None < FortLevel::Fort && FortLevel::Fort < FortLevel::Citadel);
        assert!(Moat::Absent < Moat::Harmless && Moat::Harmless < Moat::Damaging);
        let town = setup.siege.unwrap_or(plain.siege.unwrap_or(Siege {
            faction: h3_content::FactionId::from_raw(0),
            fort: FortLevel::None,
            moat: Moat::Absent,
            structures: 0,
            escape_tunnel: false,
            bonuses: TownBonuses::NONE,
        }));
        assert_eq!((town.morale(), town.luck()), (1, 0));
        assert_eq!(
            town.bonuses.iter().map(|b| b.building).collect::<Vec<_>>(),
            [5]
        );
        assert_eq!(TownBonuses::NONE, TownBonuses::default());
        assert!(TownBonuses::new(&[TownBonus::default(); MAX_TOWN_BONUSES + 1]).is_none());
    }
}
