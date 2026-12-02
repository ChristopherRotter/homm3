//! The scenario's conditions as the setup gives them (E10 increment 2, T10a1; GAM-VIC-001;
//! increment 2's design note `E10-design.md` §22 to §24, ADR-0017 point 1): the map's victory,
//! standard or one of the eleven special goals with its two flags, and its loss, standard or a
//! town, a hero or the days. A map's import fills them (`h3_map::import`, map import v31), a
//! hand-built setup names the standard ones. The setup's checks refuse a condition naming what
//! the game does not have ([`GameSetupError::Condition`]); the build's settling, the state's
//! conditions and their latches come with E10 T10a2, the tests at the original's moments with
//! T10b1 and T10b2.

use h3_content::{ArtifactTypeId, CreatureTypeId, ResourceId};
use h3_contracts::TownId;

use crate::{GameRuleset, GameSetup, GameSetupError};

/// The scenario's victory condition (GAM-VIC-001).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Victory {
    /// Defeat every other team: the conquest alone (GAM-END-004).
    #[default]
    Standard,
    /// A special goal with the map's two flags.
    Special {
        /// The goal.
        goal: Goal,
        /// Whether the standard victory also counts (the map's flag, which the build rewrites
        /// for goals 0, 4, 5 and 10 from E10 T10a2, GAM-VIC-002).
        standard_also: bool,
        /// Whether a computer player meeting the goal counts too (the map's flag; goals 3, 4, 5
        /// and 7 skip the human test whatever it says, GAM-VIC-003).
        computers_too: bool,
    },
}

/// A special victory goal, in the file's code order, 0 to 10 (survey `E10-conditions.md` §1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// 0: acquire the artifact.
    Artifact(ArtifactTypeId),
    /// 1: accumulate creatures.
    Creatures {
        /// The creature (its upgrade not counted).
        creature: CreatureTypeId,
        /// How many.
        count: u32,
    },
    /// 2: accumulate a resource.
    Resources {
        /// The resource.
        resource: ResourceId,
        /// How much.
        amount: u32,
    },
    /// 3: upgrade a town.
    Upgrade {
        /// The town.
        town: TownId,
        /// The hall's code: 0 the Town Hall, 1 the City Hall, 2 the Capitol (a higher code is
        /// never met).
        hall: u8,
        /// The fort's code: 0 the Fort, 1 the Citadel, 2 the Castle.
        fort: u8,
    },
    /// 4: build the Grail's building.
    Grail {
        /// The town, or any town of the player's team (`None`).
        town: Option<TownId>,
    },
    /// 5: defeat a hero: the setup's placed hero by its index in [`GameSetup::heroes`] (its
    /// `HeroId` at the build), `None` when the map's tile names no placed hero (the build drops
    /// the goal, GAM-VIC-001).
    Hero(Option<u32>),
    /// 6: capture the town.
    Capture(TownId),
    /// 7: defeat a monster: a wandering monster of the static map by its index in its objects (a
    /// random monster's object, whose creature the build draws in place), `None` when the map's
    /// tile names none (the build drops the goal).
    Monster(Option<u32>),
    /// 8: flag every creature dwelling.
    Dwellings,
    /// 9: flag every mine.
    Mines,
    /// 10: carry an artifact to a town.
    Transport {
        /// The artifact.
        artifact: ArtifactTypeId,
        /// The town.
        town: TownId,
    },
}

/// The scenario's loss condition beside the standard one (GAM-VIC-001).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Loss {
    /// The standard loss alone: no hero and no town, or the seven days run out (GAM-END-001,
    /// -002).
    #[default]
    Standard,
    /// 0: lose the town.
    Town(TownId),
    /// 1: lose a hero: the setup's placed hero by its index in [`GameSetup::heroes`], `None` when
    /// the map's tile names no placed hero (the build drops the loss).
    Hero(Option<u32>),
    /// 2: the time runs out: lost once the day number exceeds the days.
    Time {
        /// The days.
        days: u16,
    },
}

/// Checks the setup's conditions (GAM-VIC-001; increment 2's design note §24): each artifact,
/// creature and resource the ruleset's, each town one of the setup's towns, each hero one of its
/// placed heroes and each monster a wandering monster of its static map (*agent's call*: a hero's
/// or a monster's index out of range refused as a town's; the import names a missing one by
/// `None`). The counts, amounts, codes and days are not checked: none breaks the game.
///
/// # Errors
///
/// [`GameSetupError::Condition`] for a victory or a loss naming what the game does not have.
// rule: GAM-VIC-001
pub(crate) fn check(setup: &GameSetup, rules: &GameRuleset) -> Result<(), GameSetupError> {
    let core = rules.core();
    let town = |town: TownId| town.index() < setup.towns.len();
    let hero = |hero: Option<u32>| {
        hero.is_none_or(|index| index_of(index) < setup.heroes.len())
    };
    let artifact = |artifact| core.artifact(artifact).is_some();
    let victory = match setup.victory {
        Victory::Standard => true,
        Victory::Special { goal, .. } => match goal {
            Goal::Artifact(a) => artifact(a),
            Goal::Creatures { creature, .. } => core.creature(creature).is_some(),
            Goal::Resources { resource, .. } => {
                usize::from(resource.raw()) < core.resources().len()
            }
            Goal::Upgrade { town: t, .. } | Goal::Capture(t) => town(t),
            Goal::Grail { town: t } => t.is_none_or(town),
            Goal::Hero(h) => hero(h),
            Goal::Monster(monster) => monster.is_none_or(|index| {
                let objects = &setup.map.objects;
                objects
                    .get(index_of(index))
                    .is_some_and(|object| object.monster.is_some())
            }),
            Goal::Dwellings | Goal::Mines => true,
            Goal::Transport {
                artifact: a,
                town: t,
            } => artifact(a) && town(t),
        },
    };
    let loss = match setup.loss {
        Loss::Standard | Loss::Time { .. } => true,
        Loss::Town(t) => town(t),
        Loss::Hero(h) => hero(h),
    };
    if victory && loss {
        Ok(())
    } else {
        Err(GameSetupError::Condition)
    }
}

/// An index as a `usize`, saturating (never on the targets the engine builds for).
fn index_of(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}
