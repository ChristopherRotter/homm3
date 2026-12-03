//! The scenario's conditions as the setup gives them (E10 increment 2, T10a1; GAM-VIC-001;
//! increment 2's design note `E10-design.md` §22 to §24, ADR-0017 point 1): the map's victory,
//! standard or one of the eleven special goals with its two flags, and its loss, standard or a
//! town, a hero or the days. A map's import fills them (`h3_map::import`, map import v32), a
//! hand-built setup names the standard ones. The setup's checks refuse a condition naming what
//! the game does not have ([`GameSetupError::Condition`]). Since E10 T10a2 the build settles them
//! as the original's start does ([`Conditions::settle`]: the standard flag's rewrite, the drops;
//! the victory artifact out of the draws, [`victory_artifact`]) and the state keeps them with
//! their two latches (design note §24, §25), and since T10a2b every viewer sees them
//! ([`ConditionsView`], the latches left out); the tests at the original's moments come with
//! T10b1 and T10b2.

use h3_adventure::AdventureState;
use h3_content::{ArtifactTypeId, CreatureTypeId, HeroTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_kernel::{CanonicalHash, StateHasher};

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
        /// for goals 0, 4, 5 and 10, GAM-VIC-002: [`Conditions::settle`]).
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
    /// 5: defeat a hero: the setup's placed hero by its `HeroId` (its index in
    /// [`GameSetup::heroes`]: the record the build places or draws, which a defeat and a re-hire
    /// keep, the original's "by type"), `None` when the map's tile names no placed hero (the
    /// build drops the goal, GAM-VIC-001).
    Hero(Option<HeroId>),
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

impl Goal {
    /// The goal's kind ([`GoalKind`]): what a game's end by it names (E10 T10b1).
    pub const fn kind(self) -> GoalKind {
        match self {
            Self::Artifact(_) => GoalKind::Artifact,
            Self::Creatures { .. } => GoalKind::Creatures,
            Self::Resources { .. } => GoalKind::Resources,
            Self::Upgrade { .. } => GoalKind::Upgrade,
            Self::Grail { .. } => GoalKind::Grail,
            Self::Hero(_) => GoalKind::Hero,
            Self::Capture(_) => GoalKind::Capture,
            Self::Monster(_) => GoalKind::Monster,
            Self::Dwellings => GoalKind::Dwellings,
            Self::Mines => GoalKind::Mines,
            Self::Transport { .. } => GoalKind::Transport,
        }
    }
}

/// A special victory goal's kind, without its fields ([`Goal::kind`]; E10 T10b1, increment 2's
/// design note §31): the goal a game's end names ([`crate::EndReason::Goal`]), the scenario's
/// conditions giving the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GoalKind {
    /// 0: acquire the artifact.
    Artifact,
    /// 1: accumulate creatures.
    Creatures,
    /// 2: accumulate a resource.
    Resources,
    /// 3: upgrade a town.
    Upgrade,
    /// 4: build the Grail's building.
    Grail,
    /// 5: defeat a hero.
    Hero,
    /// 6: capture the town.
    Capture,
    /// 7: defeat a monster.
    Monster,
    /// 8: flag every creature dwelling.
    Dwellings,
    /// 9: flag every mine.
    Mines,
    /// 10: carry an artifact to a town.
    Transport,
}

impl GoalKind {
    /// The kind of `code` ([`Self::code`]): 10 and past it the transport (the state's packed
    /// result, `crate::end::Ended`, holds only the codes it wrote).
    pub(crate) const fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Artifact,
            1 => Self::Creatures,
            2 => Self::Resources,
            3 => Self::Upgrade,
            4 => Self::Grail,
            5 => Self::Hero,
            6 => Self::Capture,
            7 => Self::Monster,
            8 => Self::Dwellings,
            9 => Self::Mines,
            _ => Self::Transport,
        }
    }

    /// The goal's code in the file and the original, 0 to 10 (the game state hash's and the
    /// wire's).
    pub const fn code(self) -> u8 {
        match self {
            Self::Artifact => 0,
            Self::Creatures => 1,
            Self::Resources => 2,
            Self::Upgrade => 3,
            Self::Grail => 4,
            Self::Hero => 5,
            Self::Capture => 6,
            Self::Monster => 7,
            Self::Dwellings => 8,
            Self::Mines => 9,
            Self::Transport => 10,
        }
    }
}

/// A special loss's kind beside the time's ([`crate::EndReason::Lost`]; E10 T10b1, increment 2's
/// design note §31): the time's loss ends the game as [`crate::EndReason::TimeOut`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LossKind {
    /// 0: the town lost.
    Town,
    /// 1: the hero lost.
    Hero,
}

impl LossKind {
    /// The kind of `code` ([`Self::code`]): 0 the town, any other the hero.
    pub(crate) const fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Town,
            _ => Self::Hero,
        }
    }

    /// The loss's code in the file and the original, 0 or 1 (the game state hash's and the wire's).
    pub const fn code(self) -> u8 {
        match self {
            Self::Town => 0,
            Self::Hero => 1,
        }
    }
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
    /// 1: lose a hero: the setup's placed hero by its `HeroId` (as [`Goal::Hero`]), `None` when
    /// the map's tile names no placed hero (the build drops the loss).
    Hero(Option<HeroId>),
    /// 2: the time runs out: lost once the day number exceeds the days.
    Time {
        /// The days.
        days: u16,
    },
}

/// The scenario's conditions as every viewer sees them ([`crate::GameObservation::conditions`];
/// E10 T10a2b; GAM-VIC-001; increment 2's design note §25, `docs/06-security.md`): the victory
/// and the loss as the build settled them, as the original's scenario information and its end
/// messages show them. A hero is named by its type, a goal's monster by nothing (an object is
/// named by type and anchor, never by index); the latches never show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConditionsView {
    /// The settled victory.
    pub victory: VictoryView,
    /// The settled loss.
    pub loss: LossView,
}

/// The settled victory as a viewer sees it ([`Victory`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VictoryView {
    /// Defeat every other team.
    #[default]
    Standard,
    /// A special goal with its two flags, the standard one as the build rewrote it.
    Special {
        /// The goal.
        goal: GoalView,
        /// Whether the standard victory also counts.
        standard_also: bool,
        /// Whether a computer player meeting the goal counts too.
        computers_too: bool,
    },
}

/// A special victory goal as a viewer sees it ([`Goal`]), in the file's code order, 0 to 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalView {
    /// 0: acquire the artifact.
    Artifact(ArtifactTypeId),
    /// 1: accumulate creatures.
    Creatures {
        /// The creature.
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
        /// The hall's code (0 the Town Hall, 1 the City Hall, 2 the Capitol).
        hall: u8,
        /// The fort's code (0 the Fort, 1 the Citadel, 2 the Castle).
        fort: u8,
    },
    /// 4: build the Grail's building in the town, or in any town of the player's team (`None`).
    Grail {
        /// The town, if one.
        town: Option<TownId>,
    },
    /// 5: defeat a hero, by its type (a drawn random hero's as drawn, *agent's call*): always
    /// one, the build dropping a goal that names no placed hero.
    Hero(Option<HeroTypeId>),
    /// 6: capture the town.
    Capture(TownId),
    /// 7: defeat a monster, named by nothing (its messages take no value).
    Monster,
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

/// The settled loss as a viewer sees it ([`Loss`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LossView {
    /// The standard loss alone.
    #[default]
    Standard,
    /// 0: lose the town.
    Town(TownId),
    /// 1: lose a hero, by its type: always one, the build dropping a loss that names no placed
    /// hero.
    Hero(Option<HeroTypeId>),
    /// 2: lost once the day number exceeds the days.
    Time {
        /// The days.
        days: u16,
    },
}

/// The view of the state's settled conditions (E10 T10a2b; increment 2's design note §25): every
/// field as the state holds it but a hero, named by its type (`hero_type`: a `HeroId`'s), and a
/// monster, named by nothing; the latches left out.
// rule: GAM-VIC-001
pub(crate) fn view(
    victory: Victory,
    loss: Loss,
    hero_type: impl Fn(HeroId) -> Option<HeroTypeId>,
) -> ConditionsView {
    let victory = match victory {
        Victory::Standard => VictoryView::Standard,
        Victory::Special {
            goal,
            standard_also,
            computers_too,
        } => VictoryView::Special {
            goal: match goal {
                Goal::Artifact(artifact) => GoalView::Artifact(artifact),
                Goal::Creatures { creature, count } => GoalView::Creatures { creature, count },
                Goal::Resources { resource, amount } => GoalView::Resources { resource, amount },
                Goal::Upgrade { town, hall, fort } => GoalView::Upgrade { town, hall, fort },
                Goal::Grail { town } => GoalView::Grail { town },
                Goal::Hero(hero) => GoalView::Hero(hero.and_then(&hero_type)),
                Goal::Capture(town) => GoalView::Capture(town),
                Goal::Monster(_) => GoalView::Monster,
                Goal::Dwellings => GoalView::Dwellings,
                Goal::Mines => GoalView::Mines,
                Goal::Transport { artifact, town } => GoalView::Transport { artifact, town },
            },
            standard_also,
            computers_too,
        },
    };
    let loss = match loss {
        Loss::Standard => LossView::Standard,
        Loss::Town(town) => LossView::Town(town),
        Loss::Hero(hero) => LossView::Hero(hero.and_then(&hero_type)),
        Loss::Time { days } => LossView::Time { days },
    };
    ConditionsView { victory, loss }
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
    let hero = |hero: Option<HeroId>| hero.is_none_or(|hero| hero.index() < setup.heroes.len());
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

/// The artifact the victory names for goals 0 and 10, which no random draw of the build gives
/// (GAM-VIC-016; the original's `hero_pool_init` 0x4C4EF4 marks it banned before the given marks
/// copy the bans): joined to the setup's banned artifacts whatever their list.
// rule: GAM-VIC-016
pub(crate) const fn victory_artifact(victory: Victory) -> Option<ArtifactTypeId> {
    match victory {
        Victory::Special {
            goal: Goal::Artifact(artifact) | Goal::Transport { artifact, .. },
            ..
        } => Some(artifact),
        _ => None,
    }
}

/// The scenario's conditions as the build settled them, with the two latches the tests set
/// (E10 T10a2; increment 2's design note §24, §25; ADR-0017 point 1): kept by the state, hashed
/// with it (game state hash v44), never told while a latch is set (`docs/06-security.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Conditions {
    /// The settled victory: a dropped goal is [`Victory::Standard`], the standard flag rewritten
    /// (GAM-VIC-002).
    pub(crate) victory: Victory,
    /// The settled loss: a dropped one is [`Loss::Standard`].
    pub(crate) loss: Loss,
    /// The player whose test met the goal, until the check reads it (the original's met flag
    /// and colour, game +0x48 and +0x49): set from E10 T10b1.
    pub(crate) victory_met: Option<PlayerId>,
    /// The player whose test met the loss, until the check reads it (game +0x22 and +0x23): set
    /// from E10 T10b1.
    pub(crate) loss_met: Option<PlayerId>,
}

impl Conditions {
    /// The build's settling of the setup's conditions (GAM-VIC-001, -002; survey
    /// `E10-conditions.md` §1.2, the original's `victory_standard_set` 0x4BF780 called with 1 by
    /// `new_game_heroes` once the heroes are placed and drawn), on the built adventure (each
    /// town's owner as the build left it). The standard flag first: goal 5 sets it, goals 0, 4
    /// and 10 clear it when the game has one player and set it otherwise (D-87; the original's
    /// branch for a campaign's ids is E20's), the others keep the map's. Then the drops, each to
    /// the standard one, in the original's order: goal 5 when the map's tile names no placed
    /// hero or the hero's owner's team holds a human (A-59 fixed, `ADV-QUIRK-63`: the original
    /// compares a human's team with the owner's colour number); goal 7 when the tile names no
    /// monster; goal 6 when the town's owner's team holds a human; loss 1 when the tile names no
    /// placed hero, when two or more teams hold a human (D-89) or when the hero's owner's team
    /// holds none; loss 0 when two or more teams hold a human, when the town is unowned or when
    /// its owner's team holds none. "Holds a human": one of the team's players has
    /// [`crate::PlayerSetup::human`] set. A placed hero's `HeroId` is already the record the
    /// build placed or drew (step 4 of §24), and every placed hero has an owner (an unowned one,
    /// which the original's loss keeps, never reaches the setup).
    // rule: GAM-VIC-001, GAM-VIC-002
    pub(crate) fn settle(setup: &GameSetup, adventure: &AdventureState) -> Self {
        let human_team = |team: u8| {
            setup
                .players
                .iter()
                .any(|player| player.human && player.team == team)
        };
        let owner_human = |owner: PlayerId| {
            setup
                .players
                .get(owner.index())
                .is_some_and(|player| human_team(player.team))
        };
        let hero_owner = |hero: HeroId| setup.heroes.get(hero.index()).map(|hero| hero.owner);
        let town_owner = |town: TownId| {
            adventure
                .map()
                .town_object(town)
                .and_then(|index| adventure.owner(index))
        };
        // Two or more teams with a human: a team counts once, at its first human player.
        let human_teams = setup
            .players
            .iter()
            .enumerate()
            .filter(|&(index, player)| {
                player.human
                    && !setup.players[..index]
                        .iter()
                        .any(|earlier| earlier.human && earlier.team == player.team)
            })
            .count();
        let victory = match setup.victory {
            Victory::Special {
                goal,
                standard_also,
                computers_too,
            } => {
                // rule: GAM-VIC-002
                let standard_also = match goal {
                    Goal::Artifact(_) | Goal::Grail { .. } | Goal::Transport { .. } => {
                        setup.players.len() != 1
                    }
                    Goal::Hero(_) => true,
                    _ => standard_also,
                };
                let dropped = match goal {
                    Goal::Hero(hero) => hero.and_then(hero_owner).is_none_or(owner_human),
                    Goal::Monster(monster) => monster.is_none(),
                    Goal::Capture(town) => town_owner(town).is_some_and(owner_human),
                    _ => false,
                };
                if dropped {
                    Victory::Standard
                } else {
                    Victory::Special {
                        goal,
                        standard_also,
                        computers_too,
                    }
                }
            }
            Victory::Standard => Victory::Standard,
        };
        let kept = match setup.loss {
            Loss::Hero(hero) => {
                human_teams < 2 && hero.and_then(hero_owner).is_some_and(owner_human)
            }
            Loss::Town(town) => human_teams < 2 && town_owner(town).is_some_and(owner_human),
            Loss::Standard | Loss::Time { .. } => true,
        };
        Self {
            victory,
            loss: if kept { setup.loss } else { Loss::Standard },
            victory_met: None,
            loss_met: None,
        }
    }
}

impl CanonicalHash for Conditions {
    /// The game state hash's conditions (v44, E10 T10a2): the victory (0 the standard, else 1,
    /// the goal's code 0 to 10, its fields: an artifact, creature or resource by its id, a count,
    /// amount or monster's index as a `u32`, a town's or hero's id as a `u16`, the hall's and the
    /// fort's codes, an optional town or hero as 0 for none, else 1 and the id; then the standard
    /// and computers-too flags), the loss (0 the standard, else 1 and its code, 0 a town and its
    /// id, 1 a hero as an optional id, 2 the days), then each latch (0 for none, else 1 and the
    /// player).
    fn hash_into(&self, h: &mut StateHasher) {
        let option_u16 = |id: Option<u16>, h: &mut StateHasher| match id {
            None => h.write_u8(0),
            Some(id) => {
                h.write_u8(1);
                h.write_u16(id);
            }
        };
        match self.victory {
            Victory::Standard => h.write_u8(0),
            Victory::Special {
                goal,
                standard_also,
                computers_too,
            } => {
                h.write_u8(1);
                match goal {
                    Goal::Artifact(artifact) => {
                        h.write_u8(0);
                        artifact.hash_into(h);
                    }
                    Goal::Creatures { creature, count } => {
                        h.write_u8(1);
                        creature.hash_into(h);
                        h.write_u32(count);
                    }
                    Goal::Resources { resource, amount } => {
                        h.write_u8(2);
                        resource.hash_into(h);
                        h.write_u32(amount);
                    }
                    Goal::Upgrade { town, hall, fort } => {
                        h.write_u8(3);
                        h.write_u16(town.raw());
                        h.write_u8(hall);
                        h.write_u8(fort);
                    }
                    Goal::Grail { town } => {
                        h.write_u8(4);
                        option_u16(town.map(TownId::raw), h);
                    }
                    Goal::Hero(hero) => {
                        h.write_u8(5);
                        option_u16(hero.map(HeroId::raw), h);
                    }
                    Goal::Capture(town) => {
                        h.write_u8(6);
                        h.write_u16(town.raw());
                    }
                    Goal::Monster(monster) => {
                        h.write_u8(7);
                        match monster {
                            None => h.write_u8(0),
                            Some(index) => {
                                h.write_u8(1);
                                h.write_u32(index);
                            }
                        }
                    }
                    Goal::Dwellings => h.write_u8(8),
                    Goal::Mines => h.write_u8(9),
                    Goal::Transport { artifact, town } => {
                        h.write_u8(10);
                        artifact.hash_into(h);
                        h.write_u16(town.raw());
                    }
                }
                h.write_bool(standard_also);
                h.write_bool(computers_too);
            }
        }
        match self.loss {
            Loss::Standard => h.write_u8(0),
            Loss::Town(town) => {
                h.write_u8(1);
                h.write_u8(0);
                h.write_u16(town.raw());
            }
            Loss::Hero(hero) => {
                h.write_u8(1);
                h.write_u8(1);
                option_u16(hero.map(HeroId::raw), h);
            }
            Loss::Time { days } => {
                h.write_u8(1);
                h.write_u8(2);
                h.write_u16(days);
            }
        }
        for latch in [self.victory_met, self.loss_met] {
            match latch {
                None => h.write_u8(0),
                Some(player) => {
                    h.write_u8(1);
                    h.write_u8(player.raw());
                }
            }
        }
    }
}
