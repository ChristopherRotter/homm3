//! The import of the scenario's conditions (GAM-VIC-001, E10 T10a1, map import v32; increment
//! 2's design note `E10-design.md` §23, survey `E10-conditions.md` §2 and §4): the map's victory
//! and loss, each tile resolved to what the game names it by. A town is the town whose entrance
//! the tile is (the anchor less two columns); a hero is the placed hero standing on it, after a
//! hero right of a town's entrance has moved onto it (TWN-SET-010: Wings of War's, whose
//! condition names the entrance), a random hero included (Thousand Islands'); a monster is the
//! wandering monster anchored on it, a random monster included. The reader refuses codes 11 and
//! 12 (the campaigns' and HotA's: E20, E34).

use h3_adventure::{ObjectSetup, Pos};
use h3_contracts::{HeroId, TownId};
use h3_game::{GameHeroSetup, GameRuleset, Goal, Loss, Victory};

use super::{ImportError, artifact, codes, creature, entrances, resource};
use crate::model::{self, RawMap, VictoryGoal};

/// The column the reader gives a Grail goal's "any town" (`0xFF` bytes, which the original reads
/// as -1): past every map's tiles.
const ANY_TOWN: u8 = 0xFF;

/// What a condition's tile may name: the towns' footprints in `TownId` order, the placed heroes
/// as the import gives them (moved onto a town's entrance, TWN-SET-010) and the static map's
/// objects.
pub(super) struct Places<'a> {
    /// The towns' footprints, in `TownId` order.
    pub(super) towns: &'a [ObjectSetup],
    /// The placed heroes, in the setup's order.
    pub(super) heroes: &'a [GameHeroSetup],
    /// The static map's objects.
    pub(super) objects: &'a [ObjectSetup],
}

impl Places<'_> {
    /// The town whose entrance is `pos`.
    fn town(&self, pos: model::Pos) -> Option<TownId> {
        let pos = tile(pos);
        self.towns
            .iter()
            .zip(0..=u16::MAX)
            .find(|(town, _)| entrances(town).any(|entrance| entrance == pos))
            .map(|(_, id)| TownId::new(id))
    }

    /// The placed hero standing on `pos`, by its `HeroId` (its index among the setup's heroes).
    fn hero(&self, pos: model::Pos) -> Option<HeroId> {
        let pos = tile(pos);
        self.heroes
            .iter()
            .zip(0..=u16::MAX)
            .find(|(hero, _)| hero.pos == pos)
            .map(|(_, id)| HeroId::new(id))
    }

    /// The first wandering monster in object order anchored on `pos`, by its index among the
    /// static map's objects.
    fn monster(&self, pos: model::Pos) -> Option<u32> {
        let pos = tile(pos);
        index(
            self.objects
                .iter()
                .position(|object| object.monster.is_some() && object.anchor == pos),
        )
    }
}

/// The map's victory condition with its tiles resolved and its codes the ruleset's (GAM-VIC-001):
/// its two flags as the file gives them (the build rewrites the first, GAM-VIC-002, from E10
/// T10a2); goal 5's hero and goal 7's monster `None` when the tile names none (the build drops
/// the goal, as the original's start does).
///
/// # Errors
///
/// An unknown or missing artifact, creature or resource code; [`ImportError::VictoryAmount`] for
/// a negative count or amount; [`ImportError::VictoryTown`] for a town named by a tile that is
/// no town's entrance (goals 3, 6, 10, and 4 but for any town).
// rule: GAM-VIC-001
pub(super) fn victory(
    map: &RawMap,
    rules: &GameRuleset,
    places: &Places<'_>,
) -> Result<Victory, ImportError> {
    let model::Victory::Special {
        allow_standard,
        applies_to_ai,
        goal,
    } = map.victory
    else {
        return Ok(Victory::Standard);
    };
    let town = |pos| places.town(pos).ok_or(ImportError::VictoryTown);
    let amount = |value: i32| u32::try_from(value).map_err(|_| ImportError::VictoryAmount);
    let goal = match goal {
        VictoryGoal::AcquireArtifact { artifact: code } => Goal::Artifact(artifact(rules, code)?),
        VictoryGoal::AccumulateCreatures {
            creature: code,
            count,
        } => Goal::Creatures {
            creature: creature(rules, code)?,
            count: amount(count)?,
        },
        VictoryGoal::AccumulateResources {
            resource: code,
            amount: value,
        } => {
            let key = codes::RESOURCES.get(usize::from(code)).copied().ok_or(
                ImportError::UnknownCode {
                    what: "resource",
                    code: code.into(),
                },
            )?;
            Goal::Resources {
                resource: resource(rules, key)?,
                amount: amount(value)?,
            }
        }
        VictoryGoal::UpgradeTown { pos, hall, castle } => Goal::Upgrade {
            town: town(pos)?,
            hall,
            fort: castle,
        },
        VictoryGoal::BuildGrail { pos } => Goal::Grail {
            town: if pos.x == ANY_TOWN {
                None
            } else {
                Some(town(pos)?)
            },
        },
        VictoryGoal::DefeatHero { pos } => Goal::Hero(places.hero(pos)),
        VictoryGoal::CaptureTown { pos } => Goal::Capture(town(pos)?),
        VictoryGoal::DefeatMonster { pos } => Goal::Monster(places.monster(pos)),
        VictoryGoal::FlagDwellings => Goal::Dwellings,
        VictoryGoal::FlagMines => Goal::Mines,
        VictoryGoal::TransportArtifact {
            artifact: code,
            pos,
        } => Goal::Transport {
            artifact: artifact(rules, code.into())?,
            town: town(pos)?,
        },
    };
    Ok(Victory::Special {
        goal,
        standard_also: allow_standard,
        computers_too: applies_to_ai,
    })
}

/// The map's loss condition with its tile resolved (GAM-VIC-001): the hero's `None` when the tile
/// names no placed hero (the build drops the loss).
///
/// # Errors
///
/// [`ImportError::LossTown`] for a town loss whose tile is no town's entrance.
// rule: GAM-VIC-001
pub(super) fn loss(map: &RawMap, places: &Places<'_>) -> Result<Loss, ImportError> {
    Ok(match map.loss {
        model::Loss::Standard => Loss::Standard,
        model::Loss::LoseTown { pos } => Loss::Town(places.town(pos).ok_or(ImportError::LossTown)?),
        model::Loss::LoseHero { pos } => Loss::Hero(places.hero(pos)),
        model::Loss::TimeExpires { days } => Loss::Time { days },
    })
}

/// The file's tile as the setup's.
fn tile(pos: model::Pos) -> Pos {
    Pos::new(u16::from(pos.x), u16::from(pos.y), pos.z)
}

/// A list's index as a condition names it.
fn index(found: Option<usize>) -> Option<u32> {
    found.and_then(|index| u32::try_from(index).ok())
}
