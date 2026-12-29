//! A player's management of its heroes on the map (ADR-0017 points 1 and 6, GAM-MAN-001; E08 T51a,
//! T51b; increment 6's design note §10 in `E08-log.md`): the army commands of the adventure
//! (ADR-0016 point 3), the formation and the tactics flag, and the artifact commands of `h3-heroes`
//! (ADR-0013 point 14), since E09 T38b2 a hero's dismissal (GAM-MAN-003), and since E12 T46 a
//! specialist's upgrade away from a town (GAM-MAN-004). The game checks the actor, its turn and
//! its open decision, which armies may meet (two heroes in their meeting, a hero and the group in
//! its army dialog), then the context's rules, before anything changes; the commands themselves
//! apply in `state/manage.rs`, the per-hero listing is [`crate::legal_management`].

use alloc::vec::Vec;
use core::fmt;

use h3_adventure::{ArmyCommand, ArmyCommandError};
use h3_content::{CreatureTypeId, Formation, SkillId, SpellId};
use h3_contracts::{ArmyStack, HeroId};
use h3_heroes::{
    ArtifactInstance, ArtifactPlace, CombineError, HeldError, HeldStep, HeroDetails, MoveError,
    OfferLevels, Position,
};

/// A part of the meeting's ally's hero as the visitor's owner sees it while the meeting is open
/// (GAM-TEM-003; E10 T3b1; [`crate::GameEvent::MeetingPartSeen`]): the hero's details whole and
/// its army, as the exchange screen shows the other hero (the user's call at T3b's start: its
/// skills, artifacts and army; the details' other fields ride with them, one type for the
/// details). Told one per part in this order: the head, the army's stacks by slot, the secondary
/// skills in order, the worn artifacts by position, the backpack's in order, the spells in the
/// details' order ([`Self::of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeetingPart {
    /// What no list holds (first, once): the level, the experience, the base primary skills,
    /// the spell points, the levels a level-up last offered Wisdom and a school (HER-LVL-004) and
    /// how many positions its worn artifacts have.
    Head {
        /// Its level.
        level: u8,
        /// Its experience.
        experience: u32,
        /// Its base primary skills (attack, defense, power, knowledge).
        primary: [u8; 4],
        /// Its spell points.
        mana: u16,
        /// The levels last offered.
        offered: OfferLevels,
        /// The positions' count.
        positions: u8,
    },
    /// A stack of its army.
    Stack(ArmyStack),
    /// A secondary skill with its level (1 Basic to 3 Expert).
    Skill {
        /// The skill.
        skill: SkillId,
        /// Its level.
        level: u8,
    },
    /// An artifact at its place: a worn position, or the backpack's index.
    Artifact {
        /// Where it is.
        place: ArtifactPlace,
        /// The artifact.
        artifact: ArtifactInstance,
    },
    /// A spell it has learned.
    Spell(SpellId),
}

impl MeetingPart {
    /// The parts of a hero with `army` and `details`, in their order.
    pub fn of<'a>(
        army: &'a [ArmyStack],
        details: &'a HeroDetails,
    ) -> impl Iterator<Item = Self> + 'a {
        let head = Self::Head {
            level: details.level,
            experience: details.experience,
            primary: details.primary,
            mana: details.mana,
            offered: details.offered,
            positions: u8::try_from(details.worn.len()).unwrap_or(u8::MAX),
        };
        let worn = details.worn.iter().enumerate().filter_map(|(at, worn)| {
            worn.map(|artifact| Self::Artifact {
                place: ArtifactPlace::Worn(Position(at)),
                artifact,
            })
        });
        let carried = details
            .backpack
            .iter()
            .enumerate()
            .map(|(at, &artifact)| Self::Artifact {
                place: ArtifactPlace::Backpack(at),
                artifact,
            });
        core::iter::once(head)
            .chain(army.iter().map(|&stack| Self::Stack(stack)))
            .chain(
                details
                    .skills
                    .iter()
                    .map(|&(skill, level)| Self::Skill { skill, level }),
            )
            .chain(worn)
            .chain(carried)
            .chain(details.spells.iter().map(|&spell| Self::Spell(spell)))
    }
}

/// A management command (GAM-MAN-001): what a player does to its heroes on the map at no cost,
/// any number of times in its turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Manage {
    /// An army command (ADV-ARM-001 to -005): a stack moved, split or dismissed.
    Army(ArmyCommand),
    /// Sets a hero's formation (ADV-ARM-006).
    Formation {
        /// The hero.
        hero: HeroId,
        /// The formation.
        formation: Formation,
    },
    /// Sets a hero's tactics flag (ADV-ARM-006; GAM-BAT-009 reads it).
    Tactics {
        /// The hero.
        hero: HeroId,
        /// Whether the flag is on.
        on: bool,
    },
    /// Moves an artifact from a place of a hero to a place of the same hero, or of the hero it
    /// meets (HER-ART-005): a worn position or a backpack index, the target's artifact swapped
    /// back.
    Artifact {
        /// The hero and the place the artifact is taken from.
        from: (HeroId, ArtifactPlace),
        /// The hero and the place it goes to.
        to: (HeroId, ArtifactPlace),
    },
    /// Takes an artifact up and does with it what the original does with the one on the mouse's
    /// cursor until nothing is on it (HER-ART-009; E24 M6 T9, MCL-Q264): each drop, what lay there
    /// in hand then, the combinations built and taken apart meanwhile. All of it or none: the
    /// exchange of three artifacts that no order of [`Self::Artifact`]s makes where no backpack has
    /// room. The player's own heroes' alone, two of them only in their open meeting; no list of
    /// legal commands names one ([`crate::legal_management`]).
    Held {
        /// The hero and the place the artifact is taken from.
        from: (HeroId, ArtifactPlace),
        /// What is done with it, in order, at most [`MOST_HELD_STEPS`]; nothing in hand after the
        /// last.
        steps: Vec<HeldStep>,
    },
    /// Assembles the combination the artifact worn at `at` completes (HER-ART-006).
    Assemble {
        /// The hero.
        hero: HeroId,
        /// The position of a part.
        at: Position,
    },
    /// Disassembles the combination worn at `at` (HER-ART-006).
    Disassemble {
        /// The hero.
        hero: HeroId,
        /// The combination's position.
        at: Position,
    },
    /// Dismisses a hero (GAM-MAN-003; E09 T38b2, the town lane's design note `E09-design.md`
    /// §69): it leaves the game with every artifact it holds, its type free in the hero pool
    /// (TWN-TAV-006). Only outside a decision.
    Dismiss {
        /// The hero.
        hero: HeroId,
    },
    /// Upgrades the stack in a slot of a hero's army into the target of the hero's upgrade
    /// specialty (GAM-MAN-004, HER-ADV-010; E12 T46: Gelu's Archers into Sharpshooters), its count
    /// kept, for the cost difference times the count, wherever the hero is: the original's
    /// creature dialog opened with the hero and no town (its screen, a meeting, an army dialog, a
    /// map garrison's exchange). A town's upgrade is `h3_towns::TownCommand::Upgrade`.
    Upgrade {
        /// The hero, whose specialty it is.
        hero: HeroId,
        /// The slot of its army.
        slot: u8,
        /// The creature the stack becomes: checked against the specialty's, never trusted.
        target: CreatureTypeId,
    },
    /// Passes the action of the open trade, a network game's meeting of two humans' heroes, to its
    /// other player (GAM-TEM-005; E24 M6 T9: the exchange screen's button 302): the acting player's
    /// alone, the visited hero's owner's too, whose turn it is not.
    Pass,
}

/// The most steps of a held artifact ([`Manage::Held`], and its read, [`crate::held_artifact`]): a
/// bound on a client's list, above what two heroes' positions ask for.
pub const MOST_HELD_STEPS: usize = 64;

/// Why a management command was rejected; nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManageError {
    /// A hero the command names is not the player's on the map.
    NotYourHero(HeroId),
    /// The command names two armies (two heroes, or a hero and an army dialog's group), and no
    /// meeting or army dialog holds them together (ADR-0017 point 6).
    NotTogether,
    /// The adventure refused the army command.
    Army(ArmyCommandError),
    /// The hero model refused the artifact's move.
    Artifact(MoveError),
    /// The hero model refused the assembly or the disassembly.
    Combine(CombineError),
    /// A held artifact's steps end with one still in hand (HER-ART-009).
    InHand,
    /// More steps of a held artifact than [`MOST_HELD_STEPS`].
    TooManySteps,
    /// The hero to dismiss is the player's garrison hero, not on the map: no command's since E24
    /// L10 (GAM-MAN-003), kept for the wire's numbering.
    NotOnMap,
    /// The hero to dismiss visits a town, standing on its entrance (GAM-MAN-003, TD-22).
    InTown,
    /// The hero to dismiss is the one the scenario's loss condition names (GAM-LOS-002; E10
    /// T10b2, decision 40: the original's hero screen disables the dismissal).
    Critical,
    /// The hero to dismiss is the player's one hero on the map, and it owns no town (GAM-MAN-003).
    LastHero,
    /// The hero's specialty does not upgrade the stack's creature into the target (GAM-MAN-004;
    /// E12 T46): a hero without an upgrade specialty, a creature it does not upgrade, another
    /// target than its own (a town's upgrade too).
    NoUpgrade,
    /// The action passed with no trade open (GAM-TEM-005; E24 M6 T9): the actor meets no other
    /// human's hero in a network game.
    NoTrade,
    /// The trade's other player acts (GAM-TEM-005): nothing is moved until it passes the action.
    NotActing,
}

impl ManageError {
    /// The adventure's refusal, a hero not the player's named as the game names it.
    pub(crate) const fn of_army(error: ArmyCommandError) -> Self {
        match error {
            ArmyCommandError::NotYourHero(hero) => Self::NotYourHero(hero),
            error => Self::Army(error),
        }
    }

    /// The hero model's refusal of a held artifact's steps: a hero that takes no part is not
    /// together with the first.
    pub(crate) const fn of_held(error: HeldError) -> Self {
        match error {
            HeldError::Hero(_) => Self::NotTogether,
            HeldError::Move(error) => Self::Artifact(error),
            HeldError::Combine(error) => Self::Combine(error),
        }
    }
}

impl fmt::Display for ManageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotYourHero(hero) => {
                write!(f, "hero {} is not the player's on the map", hero.raw())
            }
            Self::NotTogether => f.write_str("the two armies are not together"),
            Self::Army(error) => write!(f, "{error}"),
            Self::Artifact(error) => write!(f, "{error}"),
            Self::Combine(error) => write!(f, "{error}"),
            Self::InHand => f.write_str("an artifact is still in hand after the last step"),
            Self::TooManySteps => f.write_str("the held artifact's steps are too many"),
            Self::NotOnMap => f.write_str("the hero is in a town's garrison, not on the map"),
            Self::InTown => f.write_str("the hero visits a town"),
            Self::Critical => f.write_str("the scenario is lost with the hero"),
            Self::LastHero => {
                f.write_str("the hero is the player's last on the map, and it owns no town")
            }
            Self::NoUpgrade => {
                f.write_str("the hero's specialty does not upgrade the stack into that creature")
            }
            Self::NoTrade => f.write_str("no meeting with another player's hero to pass"),
            Self::NotActing => f.write_str("the meeting's other player acts"),
        }
    }
}

impl core::error::Error for ManageError {}
