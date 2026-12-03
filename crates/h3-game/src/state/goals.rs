//! The scenario's tests at the original's moments (E10 T10b1a; increment 2's design note
//! `E10-design.md` §26 to §28, §30; survey `E10-conditions.md` §1.3): each goal and loss is tested
//! only where the original calls its test, for the current player, and a test met latches its
//! player in the state's conditions until the check's verdict reads it (`state/end.rs`,
//! GAM-VIC-015). A test changes nothing else and tells nothing (`docs/06-security.md`: a met goal
//! untold until the check).
//!
//! T10b1a marks the turn's two moments ([`Moment`]): the turn's end (goals 0 to 4) and a human's
//! turn start (goal 2 and the time's loss). The moments inside play (a visit's end, an event, an
//! artifact gained, a building built, a dwelling or mine flagged) and goals 5 to 10 and losses 0
//! and 1 come with T10b1b and T10b2.

use h3_content::ArtifactTypeId;
use h3_contracts::{ArmyStack, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::BuildingRoles;

use super::GameState;
use crate::GameRuleset;
use crate::conditions::{Conditions, Goal, Loss, Victory};

/// The hall level of each hall code of goal 3 (survey `E10-conditions.md` §1.3: the original's
/// buildings 11, 12, 13, the Town Hall, the City Hall and the Capitol: the town pack's hall
/// roles 2 to 4); a higher code names none and is never met.
const HALL_LEVELS: [u8; 3] = [2, 3, 4];
/// The fort level of each fort code of goal 3 (the original's 7, 8, 9: the Fort, the Citadel,
/// the Castle, the fort roles 1 to 3).
const FORT_LEVELS: [u8; 3] = [1, 2, 3];

/// Where the game marks the original's test of a goal or loss (design note §26's table, as read
/// before T10b1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Moment {
    /// The outgoing player's turn's end, after `TurnEnded` and before its check
    /// (`next_player_turn` 0x4C6FFD, 0x4C7004): goals 0, 1, 2, 3, 4.
    TurnEnd,
    /// A human's turn start, after `TurnStarted` and before its check and the day's timed events,
    /// never at the game's first turn (`player_turn_start` 0x4CC816, 0x4CC823; A-57): goal 2, the
    /// time's loss.
    HumanTurnStart,
}

impl GameState {
    /// The original's tests at `moment` for the current `player` (design note §26): the settled
    /// goal's when the moment tests it, then the settled loss's, each latching its player when met
    /// and unset (a latch once set is kept until the verdict reads it). A game with the standard
    /// victory and loss returns at once (every fixture, 108 of the 160 shipped maps), as does a
    /// defeated player (every test first requires the current player not defeated). Changes
    /// nothing else and tells nothing.
    // rule: GAM-VIC-003, GAM-LOS-003
    pub(crate) fn moment(&mut self, rules: &GameRuleset, moment: Moment, player: PlayerId) {
        let Some(calendar) = self.calendar.as_deref() else {
            return;
        };
        let conditions = calendar.conditions;
        if conditions == Conditions::default() || self.defeated(player).is_some() {
            return;
        }
        if conditions.victory_met.is_none()
            && let Victory::Special {
                goal,
                computers_too,
                ..
            } = conditions.victory
            && let Some(met) = self.goal_met(rules, moment, goal, computers_too, player)
        {
            self.latch(|c| c.victory_met = Some(met));
        }
        if conditions.loss_met.is_none()
            && let Loss::Time { days } = conditions.loss
            && moment == Moment::HumanTurnStart
            // rule: GAM-LOS-003
            && self.day > u32::from(days)
        {
            self.latch(|c| c.loss_met = Some(player));
        }
    }

    /// Writes a latch into the calendar's block (copied when a fork shares it): only a moment's
    /// test calls it, on a game whose block holds special conditions.
    fn latch(&mut self, write: impl FnOnce(&mut Conditions)) {
        if let Some(calendar) = self.calendar.as_mut() {
            write(&mut alloc::sync::Arc::make_mut(calendar).conditions);
        }
    }

    /// The player whose test of `goal` at `moment` met it, if the moment tests the goal and it
    /// is met (design note §26 to §28): goals 0 to 4 at the turn's end, goal 2 also at a human's
    /// turn start. The human test first for goals 0, 1 and 2 (GAM-VIC-003; A-61 accepted,
    /// `ADV-QUIRK-65`); goals 3 and 4 never test it.
    fn goal_met(
        &self,
        rules: &GameRuleset,
        moment: Moment,
        goal: Goal,
        computers_too: bool,
        player: PlayerId,
    ) -> Option<PlayerId> {
        let tests = match moment {
            Moment::TurnEnd => matches!(
                goal,
                Goal::Artifact(_)
                    | Goal::Creatures { .. }
                    | Goal::Resources { .. }
                    | Goal::Upgrade { .. }
                    | Goal::Grail { .. }
            ),
            Moment::HumanTurnStart => matches!(goal, Goal::Resources { .. }),
        };
        if !tests {
            return None;
        }
        // rule: GAM-VIC-003
        let counts = || computers_too || self.team_holds_human(player);
        match goal {
            // rule: GAM-VIC-004
            Goal::Artifact(artifact) => {
                (counts() && self.holds_artifact(rules, player, artifact)).then_some(player)
            }
            // rule: GAM-VIC-005
            Goal::Creatures { creature, count } => {
                let held = |army: &[ArmyStack]| {
                    (army.iter())
                        .filter(|stack| stack.creature == creature)
                        .map(|stack| u64::from(stack.count))
                        .sum::<u64>()
                };
                let adventure = &self.adventure;
                // A-60 fixed (`ADV-QUIRK-64`): a garrison hero's army once, in its town's bar.
                let total = (adventure.heroes().iter())
                    .filter(|hero| hero.owner == player)
                    .map(|hero| held(&hero.army))
                    .chain(adventure.upper_bars(player).map(held))
                    .sum::<u64>();
                (counts() && total >= u64::from(count)).then_some(player)
            }
            // rule: GAM-VIC-006
            Goal::Resources { resource, amount } => {
                let held = (self.treasury(player))
                    .and_then(|treasury| treasury.get(usize::from(resource.raw())))
                    .copied()
                    .unwrap_or(0);
                (counts() && held >= amount).then_some(player)
            }
            // rule: GAM-VIC-007
            Goal::Upgrade { town, hall, fort } => {
                let owner = self.town_owner(town)?;
                let hall = Some(*HALL_LEVELS.get(usize::from(hall))?);
                let fort = Some(*FORT_LEVELS.get(usize::from(fort))?);
                (self.town_built(rules, town, |roles| roles.hall == hall)
                    && self.town_built(rules, town, |roles| roles.fort == fort))
                .then_some(owner)
            }
            // rule: GAM-VIC-008
            Goal::Grail { town } => {
                let team = self.team(player)?;
                let towns = (0..=u16::MAX).map(TownId::new).take(self.towns.len());
                towns
                    .filter(|&id| town.is_none_or(|town| town == id))
                    .filter_map(|id| self.town_owner(id).map(|owner| (id, owner)))
                    .filter(|&(id, owner)| {
                        self.team(owner) == Some(team)
                            && self.town_built(rules, id, |roles| roles.grail)
                    })
                    .min_by_key(|&(id, owner)| (self.colour(owner), id))
                    .map(|(_, owner)| owner)
            }
            Goal::Hero(_)
            | Goal::Capture(_)
            | Goal::Monster(_)
            | Goal::Dwellings
            | Goal::Mines
            | Goal::Transport { .. } => None,
        }
    }

    /// Whether `player`'s team holds a human (GAM-VIC-003): one of its players' `human` flags as
    /// they stand (a handed-over colour no longer counts, GAM-END-008).
    pub(super) fn team_holds_human(&self, player: PlayerId) -> bool {
        let team = self.team(player);
        (self.players.iter()).any(|p| p.human && Some(p.team) == team)
    }

    /// Whether a hero of `player` (on the map, a town's visitor or garrison hero) holds
    /// `artifact`, worn or in its backpack (`hero_has_artifact` 0x4D91B0), or, for a combination,
    /// holds every part of its set (GAM-VIC-004; no shipped map's goal is one).
    fn holds_artifact(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        artifact: ArtifactTypeId,
    ) -> bool {
        let adventure = &self.adventure;
        let mut heroes = (adventure.heroes().iter())
            .chain(adventure.town_heroes().iter().map(|(_, hero)| hero))
            .filter(|hero| hero.owner == player)
            .filter_map(|hero| self.hero(hero.id));
        let parts =
            (rules.core().artifact(artifact)).map_or(&[][..], |definition| &definition.parts[..]);
        heroes.any(|details| {
            holds(details, artifact)
                || (!parts.is_empty() && parts.iter().all(|&part| holds(details, part)))
        })
    }

    /// The owner of `town`, if it has one.
    fn town_owner(&self, town: TownId) -> Option<PlayerId> {
        let adventure = &self.adventure;
        (adventure.map().town_object(town)).and_then(|index| adventure.owner(index))
    }

    /// Whether `town` has ever built a building whose roles `pick` takes (the original's
    /// every-built set +0x158: [`h3_towns::Town::built`]; the original's ids 7 to 9, 11 to 13 and
    /// 26 are each faction's buildings of fort level 1 to 3, hall level 2 to 4 and the Grail's
    /// role); false for a town the store lacks.
    fn town_built(
        &self,
        rules: &GameRuleset,
        town: TownId,
        pick: impl Fn(&BuildingRoles) -> bool,
    ) -> bool {
        self.towns.get(town).is_some_and(|record| {
            let built = record.built();
            (rules.towns().town(record.faction())).is_some_and(|part| {
                (part.buildings.iter().zip(0..))
                    .filter(|(building, _)| pick(&building.roles))
                    .filter_map(|(_, index)| h3_towns::BuildingId::from_index(index))
                    .any(|id| built.contains(id))
            })
        })
    }
}

/// Whether `details` hold `artifact`, worn or in the backpack (`hero_has_artifact` 0x4D91B0).
fn holds(details: &HeroDetails, artifact: ArtifactTypeId) -> bool {
    (details.worn.iter().flatten())
        .chain(&details.backpack)
        .any(|held| held.artifact == artifact)
}

#[cfg(test)]
impl GameState {
    /// The latches: the players whose tests met the goal and the loss (tests of E10 T10b1a).
    pub(crate) fn latches(&self) -> (Option<PlayerId>, Option<PlayerId>) {
        let conditions = self.conditions();
        (conditions.victory_met, conditions.loss_met)
    }

    /// Sets both latches, as an event's test would (tests of the verdict's goals and losses
    /// before T10b1b and T10b2 test them in play).
    pub(crate) fn set_latches(&mut self, victory: Option<PlayerId>, loss: Option<PlayerId>) {
        self.latch(|c| (c.victory_met, c.loss_met) = (victory, loss));
    }
}
