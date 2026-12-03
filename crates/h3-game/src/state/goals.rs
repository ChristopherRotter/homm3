//! The scenario's tests at the original's moments (E10 T10b1a; increment 2's design note
//! `E10-design.md` §26 to §28, §30; survey `E10-conditions.md` §1.3): each goal and loss is tested
//! only where the original calls its test, for the current player, and a test met latches its
//! player in the state's conditions until the check's verdict reads it (`state/end.rs`,
//! GAM-VIC-015). A test changes nothing else and tells nothing (`docs/06-security.md`: a met goal
//! untold until the check).
//!
//! T10b1a marks the turn's two moments ([`Moment`]): the turn's end (goals 0 to 4) and a human's
//! turn start (goal 2 and the time's loss). T10b1b the moments inside play: a visit's end and an
//! event's (goals 1 and 2, held as a rest until the visit's decisions close, `state/rests.rs`),
//! an artifact gained ([`GameState::artifact_gained`], goal 0), a building built (goals 3 and 4),
//! a dwelling or a mine flagged (goals 8 and 9). T10b2 the moments of an event (§29, §30): a hero
//! defeated or gone from its player by a battle (goal 5, loss 1), a town captured with the
//! stackless garrison hero it releases (goal 6, losses 0 and 1), a wandering monster gone (goal
//! 7), a hero in its own town (goal 10); and the loss's hero kept from dismissal
//! ([`GameState::critical_hero`]) and named to the battle's computer (`RetreatFacts::wanted`,
//! [`GameState::wanted_hero`]).

use h3_adventure::{HeroOnMap, ObjectKind};
use h3_content::{ArtifactTypeId, Ruleset};
use h3_contracts::{ArmyStack, BattleSide, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::{BuildingId, BuildingRoles};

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
    /// An object visit's end, once whatever it opened is over (`visit_and_update` 0x4AAB80,
    /// 0x4AAB9C; `hero_visit_here` 0x4ACD31, 0x4ACD4F; a town's at its entry, decision 46): goals
    /// 1 and 2.
    Visit,
    /// A map event's end, after its rewards and whatever they opened (`event_fire` 0x4A0FD9,
    /// 0x4A0FF4): goals 1 and 2.
    Event,
    /// An artifact a hero of the player gained by a rule (`hero_give_artifact` 0x4E3384, its
    /// third argument set: a pickup, a reward, a purchase; not the battle's spoils, a meeting's
    /// swap, the hero screen's or the start's gifts; design note §28): goal 0.
    Artifact,
    /// A building built in a town, a command's or a town event's (`town_build_effects` 0x5BF0C9:
    /// goal 3; the Grail's building, `town_grail_build` 0x5D31D3: goal 4).
    Built {
        /// The town.
        town: TownId,
        /// The building.
        building: BuildingId,
    },
    /// A dwelling flagged (`set_dwelling_owner` 0x4C693B): goal 8.
    DwellingOwner,
    /// A mine, an abandoned mine or a Lighthouse flagged (`set_mine_owner` 0x4C6792): goal 9.
    MineOwner,
    /// A hero defeated in a battle between heroes (`adventure_battle` 0x4AD470's calls of
    /// `victory_hero_defeat_test` 0x5F2100): an attack won, the defender's hero by the attacker's
    /// side's owner; lost (a retreat and a surrender too), the attacker's by the defender's
    /// side's; both lost, both: goal 5.
    Defeated {
        /// The hero.
        hero: HeroId,
        /// The other side's owner.
        by: PlayerId,
    },
    /// A hero gone from its player: lost, retreated or surrendered in a battle (`adventure_battle`,
    /// `battle_aftermath` 0x4ACA6C, after it left the game), or the stackless garrison hero of a
    /// town an enemy entered (`town_visit` 0x4AB179), with its former owner (`loss_hero_test`
    /// 0x5F2E10): loss 1.
    Left {
        /// The hero.
        hero: HeroId,
        /// Its former owner.
        owner: PlayerId,
    },
    /// A town captured by the current player, from its former owner (none: a neutral town)
    /// (`town_change_owner` 0x4C6450's `victory_capture_town_met` 0x5F22A0; `town_visit`'s
    /// `loss_town_test` 0x4AB1D0, 0x4AB379): goal 6, loss 0.
    Captured {
        /// The town.
        town: TownId,
        /// Its former owner.
        from: Option<PlayerId>,
    },
    /// A wandering monster, by its object index, gone from the map by a hero of the current
    /// player: its battle won after its treasure, its flight let go, its join
    /// (`monster_victory_test` 0x5F2390; `h3_adventure::Moments::monster`): goal 7.
    MonsterGone {
        /// The monster's object index.
        index: u32,
    },
    /// A hero of the current player in a town: a visit's entry (an undefended capture's
    /// included), tested only in the player's own town (`town_visit` 0x4AB0A7, 0x4AB22A); Town
    /// Portal's arrival (0x41D905) marks it with E09's increment 7 (`ADV-STUB-20`): goal 10.
    Entered {
        /// The town.
        town: TownId,
        /// The hero.
        hero: HeroId,
    },
}

/// What a capture's moments read before the capture changes them (E10 T10b2, [`GameState::
/// before_capture`]): the town's garrison hero, which the capture releases (only a stackless one
/// stays to it, `TWN-QUIRK-11`), and the town's former owner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BeforeCapture {
    released: Option<(HeroId, PlayerId)>,
    from: Option<PlayerId>,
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
        self.test_at(moment, player, |state, goal, computers_too| {
            state.goal_met(rules, moment, goal, computers_too, player)
        });
    }

    /// The artifact moment ([`Moment::Artifact`]) for `player`, whose hero gained an artifact by a
    /// rule (`hero_give_artifact` 0x4E3384; `state/battle.rs`' `change_hero`, which has the core
    /// alone): goal 0's test (GAM-VIC-004), as [`Self::moment`].
    // rule: GAM-VIC-004
    pub(crate) fn artifact_gained(&mut self, core: &Ruleset, player: PlayerId) {
        self.test_at(
            Moment::Artifact,
            player,
            |state, goal, computers_too| match goal {
                Goal::Artifact(artifact) => ((computers_too || state.team_holds_human(player))
                    && state.holds_artifact(core, player, artifact))
                .then_some(player),
                _ => None,
            },
        );
    }

    /// A battle's moments for the heroes that `left` their players (E10 T10b2; design note §29,
    /// §30), as `end_battle` returned them, after the outcome whole: each hero's loss (loss 1, for
    /// its former owner) and, in a battle between heroes, its defeat by the other side's owner
    /// (goal 5); tested for the attacker's owner, the current player (`owners` the sides' seats,
    /// `heroes` their heroes). Nothing without a special condition.
    // rule: GAM-VIC-009, GAM-LOS-002
    pub(crate) fn battle_moments(
        &mut self,
        rules: &GameRuleset,
        (owners, heroes): ([Option<PlayerId>; 2], [Option<HeroId>; 2]),
        left: &[HeroOnMap],
    ) {
        let Some(current) = owners[BattleSide::Attacker.index()] else {
            return;
        };
        if !self.has_conditions() {
            return;
        }
        let between_heroes = heroes.iter().all(Option::is_some);
        for gone in left {
            let side = BattleSide::BOTH
                .into_iter()
                .find(|side| heroes[side.index()] == Some(gone.id));
            let by = side
                .filter(|_| between_heroes)
                .and_then(|side| owners[side.opponent().index()]);
            if let Some(by) = by {
                let defeated = Moment::Defeated { hero: gone.id, by };
                self.moment(rules, defeated, current);
            }
            let left = Moment::Left {
                hero: gone.id,
                owner: gone.owner,
            };
            self.moment(rules, left, current);
        }
    }

    /// What the capture of `town` changes that its moments read (E10 T10b2): its garrison hero,
    /// released by the capture, and its owner; none without a special condition.
    pub(crate) fn before_capture(&self, town: TownId) -> Option<BeforeCapture> {
        self.has_conditions().then(|| BeforeCapture {
            released: (self.adventure.town_hero(town)).map(|hero| (hero.id, hero.owner)),
            from: self.town_owner(town),
        })
    }

    /// The capture's moments for the capturing current `player` (E10 T10b2; design note §29,
    /// §30; `town_visit` 0x4AB179 to 0x4AB1D0): the released stackless garrison hero's loss
    /// first, then the town's capture (goal 6, loss 0).
    // rule: GAM-VIC-010, GAM-LOS-001, GAM-LOS-002
    pub(crate) fn captured(
        &mut self,
        rules: &GameRuleset,
        (town, player): (TownId, PlayerId),
        before: BeforeCapture,
    ) {
        if let Some((hero, owner)) = before.released {
            self.moment(rules, Moment::Left { hero, owner }, player);
        }
        let from = before.from;
        self.moment(rules, Moment::Captured { town, from }, player);
    }

    /// The hero the settled loss keeps (loss 1, `hero_mission_critical` 0x5F2A40 outside a
    /// campaign): its dismissal is refused (E10 T10b2, decision 40; `ManageError::Critical`).
    pub(crate) fn critical_hero(&self) -> Option<HeroId> {
        match self.conditions().loss {
            Loss::Hero(hero) => hero,
            _ => None,
        }
    }

    /// The hero the settled goal wants defeated (goal 5), whatever the flags or its latch: the
    /// battle's retreat fact `wanted` for its side (E10 T10b2, design note §34; `ai_retreat_test`
    /// 0x41E570).
    pub(crate) fn wanted_hero(&self) -> Option<HeroId> {
        match self.conditions().victory {
            Victory::Special {
                goal: Goal::Hero(hero),
                ..
            } => hero,
            _ => None,
        }
    }

    /// Whether the game holds a special condition (a calendar block with one): the event moments'
    /// callers read their facts only then.
    fn has_conditions(&self) -> bool {
        (self.calendar.as_deref())
            .is_some_and(|calendar| calendar.conditions != Conditions::default())
    }

    /// Whether an object visit's or a map event's end may meet the settled goal (E10 T10b1b):
    /// goal 1 or 2, unlatched. The game holds the visit's tests as a rest only then, so a game
    /// without them holds nothing (every fixture, the standard maps).
    pub(crate) fn tests_visits(&self) -> bool {
        self.calendar.as_deref().is_some_and(|calendar| {
            let conditions = calendar.conditions;
            conditions.victory_met.is_none()
                && matches!(
                    conditions.victory,
                    Victory::Special {
                        goal: Goal::Creatures { .. } | Goal::Resources { .. },
                        ..
                    }
                )
        })
    }

    /// The tests at `moment` for `player` (design note §26): nothing without a special condition;
    /// the settled goal's by `met` (its goal and its computers-too flag) unless its latch is set
    /// or the current player is defeated (every goal's test first requires it not, survey §1.3),
    /// then the settled loss's ([`Self::loss_met`]: the losses' tests read no defeat), each
    /// latching its player.
    fn test_at(
        &mut self,
        moment: Moment,
        player: PlayerId,
        met: impl FnOnce(&Self, Goal, bool) -> Option<PlayerId>,
    ) {
        let Some(calendar) = self.calendar.as_deref() else {
            return;
        };
        let conditions = calendar.conditions;
        if conditions == Conditions::default() {
            return;
        }
        if conditions.victory_met.is_none()
            && let Victory::Special {
                goal,
                computers_too,
                ..
            } = conditions.victory
            && self.defeated(player).is_none()
            && let Some(met) = met(self, goal, computers_too)
        {
            self.latch(|c| c.victory_met = Some(met));
        }
        if conditions.loss_met.is_none()
            && let Some(lost) = self.loss_met(moment, conditions.loss, player)
        {
            self.latch(|c| c.loss_met = Some(lost));
        }
    }

    /// The player whose loss `moment` meets, for the current `player` (design note §30): the
    /// time's at a human's turn start past the days, the current player's; the town's at its
    /// capture, its former owner's (a neutral town's none); the hero's when it leaves its player,
    /// its former owner's.
    fn loss_met(&self, moment: Moment, loss: Loss, player: PlayerId) -> Option<PlayerId> {
        match (loss, moment) {
            // rule: GAM-LOS-003
            (Loss::Time { days }, Moment::HumanTurnStart) => {
                (self.day > u32::from(days)).then_some(player)
            }
            // rule: GAM-LOS-001
            (Loss::Town(lost), Moment::Captured { town, from }) if lost == town => from,
            // rule: GAM-LOS-002
            (Loss::Hero(Some(lost)), Moment::Left { hero, owner }) if lost == hero => Some(owner),
            _ => None,
        }
    }

    /// Writes a latch into the calendar's block (copied when a fork shares it): a moment's test
    /// and the verdict's clearing call it, on a game whose block holds special conditions (none
    /// written without a block).
    pub(super) fn latch(&mut self, write: impl FnOnce(&mut Conditions)) {
        if let Some(calendar) = self.calendar.as_mut() {
            write(&mut alloc::sync::Arc::make_mut(calendar).conditions);
        }
    }

    /// The player whose test of `goal` at `moment` met it, if the moment tests the goal and it
    /// is met (design note §26 to §28): goals 0 to 4 at the turn's end; goal 0 also at an
    /// artifact gained ([`Self::artifact_gained`]); goals 1 and 2 at a visit's or an event's end,
    /// goal 2 at a human's turn start; goal 3 at every building built, goal 4 at the Grail's;
    /// goal 8 at a dwelling flagged, goal 9 at a mine flagged. The human test first for goals 0,
    /// 1, 2, 8 and 9 (GAM-VIC-003; A-61 accepted, `ADV-QUIRK-65`); goals 3 and 4 never test it.
    fn goal_met(
        &self,
        rules: &GameRuleset,
        moment: Moment,
        goal: Goal,
        computers_too: bool,
        player: PlayerId,
    ) -> Option<PlayerId> {
        let turn_end = moment == Moment::TurnEnd;
        let visit_end = matches!(moment, Moment::TurnEnd | Moment::Visit | Moment::Event);
        let built = |grail: bool| match moment {
            Moment::TurnEnd => true,
            Moment::Built { town, building } => !grail || self.is_grail(rules, town, building),
            _ => false,
        };
        // rule: GAM-VIC-003
        let counts = || computers_too || self.team_holds_human(player);
        match goal {
            // rule: GAM-VIC-004
            Goal::Artifact(artifact) if turn_end => {
                (counts() && self.holds_artifact(rules.core(), player, artifact)).then_some(player)
            }
            // rule: GAM-VIC-005
            Goal::Creatures { creature, count } if visit_end => {
                let held = |army: &[ArmyStack]| {
                    (army.iter())
                        .filter(|stack| stack.creature == creature)
                        .map(|stack| u64::from(stack.count))
                        .sum::<u64>()
                };
                let adventure = &self.adventure;
                // A garrison hero's army once, in its town's bar: the original's too (a garrison
                // hero leaves its player's hero list; batch GAM-2 row 1 refuted A-60, E10 T11).
                let total = (adventure.heroes().iter())
                    .filter(|hero| hero.owner == player)
                    .map(|hero| held(&hero.army))
                    .chain(adventure.upper_bars(player).map(held))
                    .sum::<u64>();
                (counts() && total >= u64::from(count)).then_some(player)
            }
            // rule: GAM-VIC-006
            Goal::Resources { resource, amount }
                if visit_end || moment == Moment::HumanTurnStart =>
            {
                let held = (self.treasury(player))
                    .and_then(|treasury| treasury.get(usize::from(resource.raw())))
                    .copied()
                    .unwrap_or(0);
                (counts() && held >= amount).then_some(player)
            }
            // rule: GAM-VIC-007
            Goal::Upgrade { town, hall, fort } if built(false) => {
                let owner = self.town_owner(town)?;
                let hall = Some(*HALL_LEVELS.get(usize::from(hall))?);
                let fort = Some(*FORT_LEVELS.get(usize::from(fort))?);
                (self.town_built(rules, town, |roles| roles.hall == hall)
                    && self.town_built(rules, town, |roles| roles.fort == fort))
                .then_some(owner)
            }
            // rule: GAM-VIC-008
            Goal::Grail { town } if built(true) => {
                let team = self.team(player);
                let towns = (0..=u16::MAX).map(TownId::new).take(self.towns.len());
                towns
                    .filter(|&id| town.is_none_or(|town| town == id))
                    .filter_map(|id| self.town_owner(id).map(|owner| (id, owner)))
                    .filter(|&(id, owner)| {
                        self.team(owner) == team && self.town_built(rules, id, |roles| roles.grail)
                    })
                    .min_by_key(|&(id, owner)| (self.colour(owner), id))
                    .map(|(_, owner)| owner)
            }
            // rule: GAM-VIC-012
            Goal::Dwellings if moment == Moment::DwellingOwner => {
                let dwelling = |kind: &ObjectKind| matches!(kind, ObjectKind::Dwelling { .. });
                (counts() && self.team_owns_every(rules, player, dwelling)).then_some(player)
            }
            // rule: GAM-VIC-013
            Goal::Mines if moment == Moment::MineOwner => {
                // D-85: the Lighthouses with the mines (the original's mines vector).
                let mine = |kind: &ObjectKind| {
                    matches!(
                        kind,
                        ObjectKind::Mine { .. }
                            | ObjectKind::AbandonedMine { .. }
                            | ObjectKind::Lighthouse { .. }
                    )
                };
                (counts() && self.team_owns_every(rules, player, mine)).then_some(player)
            }
            // rule: GAM-VIC-009
            // No human test: the verdict counts it only for a team holding a human (A-62 fixed).
            Goal::Hero(wanted) => match moment {
                Moment::Defeated { hero, by } if wanted == Some(hero) => Some(by),
                _ => None,
            },
            // rule: GAM-VIC-010
            Goal::Capture(wanted) => match moment {
                Moment::Captured { town, .. } if town == wanted => counts().then_some(player),
                _ => None,
            },
            // rule: GAM-VIC-011
            Goal::Monster(wanted) => match moment {
                Moment::MonsterGone { index } if wanted == Some(index) => Some(player),
                _ => None,
            },
            // rule: GAM-VIC-014
            Goal::Transport {
                artifact,
                town: wanted,
            } => match moment {
                Moment::Entered { town, hero }
                    if town == wanted && self.town_owner(town) == Some(player) =>
                {
                    let carries = (self.hero(hero))
                        .is_some_and(|details| carries(rules.core(), details, artifact));
                    (counts() && carries).then_some(player)
                }
                _ => None,
            },
            // Each goal at a moment that does not test it.
            _ => None,
        }
    }

    /// Whether every ownable object of a kind `pick` takes is owned by `player`'s team
    /// (`victory_dwellings_test` 0x5F2600 over the dwellings' records, classes 17 and 20;
    /// `victory_mines_test` 0x5F2720 over the mines' vector): an unowned one fails it. Only a flag
    /// of such an object calls it, so the map holds one.
    fn team_owns_every(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        pick: impl Fn(&ObjectKind) -> bool,
    ) -> bool {
        let (adventure, part) = (&self.adventure, rules.adventure());
        let team = self.team(player);
        (adventure.map().ownables().iter())
            .filter(|&&index| {
                (adventure.object(index))
                    .and_then(|object| object.object_type)
                    .and_then(|id| part.object_type(id))
                    .is_some_and(|ty| pick(&ty.kind))
            })
            .all(|&index| {
                adventure
                    .owner(index)
                    .is_some_and(|owner| self.team(owner) == team)
            })
    }

    /// Whether `building` is the Grail's in `town`'s faction (the town pack's `grail` role).
    fn is_grail(&self, rules: &GameRuleset, town: TownId, building: BuildingId) -> bool {
        (self.towns.get(town))
            .and_then(|record| rules.towns().town(record.faction()))
            .and_then(|part| part.buildings.get(building.index()))
            .is_some_and(|definition| definition.roles.grail)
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
    fn holds_artifact(&self, core: &Ruleset, player: PlayerId, artifact: ArtifactTypeId) -> bool {
        let adventure = &self.adventure;
        let mut heroes = (adventure.heroes().iter())
            .chain(adventure.town_heroes().iter().map(|(_, hero)| hero))
            .filter(|hero| hero.owner == player)
            .filter_map(|hero| self.hero(hero.id));
        heroes.any(|details| carries(core, details, artifact))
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
                    .filter_map(|(_, index)| BuildingId::from_index(index))
                    .any(|id| built.contains(id))
            })
        })
    }
}

/// Whether `details` hold `artifact`, or every part of its set for a combination (goals 0 and 10:
/// `scenario_conditions_test` 0x5F1610, `victory_town_visit_test` 0x5F2860).
fn carries(core: &Ruleset, details: &HeroDetails, artifact: ArtifactTypeId) -> bool {
    let parts = (core.artifact(artifact)).map_or(&[][..], |definition| &definition.parts[..]);
    holds(details, artifact)
        || (!parts.is_empty() && parts.iter().all(|&part| holds(details, part)))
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
