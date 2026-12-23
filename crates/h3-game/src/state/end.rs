//! The game's end in the state (E10 T4; increment 1's design note `E10-design.md` §8 to §13): the
//! check at the original's moments (GAM-END-006), elimination and the seven days (GAM-END-001,
//! -002), a defeated player (GAM-END-003, its steps in `end/defeat.rs`), the verdict
//! (GAM-END-004, -005), after the end (GAM-END-007) and the host's hand-over (GAM-END-008, E10
//! T6a).
//!
//! The moments (design note §9): after every accepted command and system command but `EndTurn`
//! ([`crate::apply`]), at each turn's end after `TurnEnded` and before the outgoing player's
//! count-down ([`GameState::end_turn`]), and at a human player's turn start after `TurnStarted`
//! and before the turn's timed events, never at the game's first turn (`GameState::start_group`;
//! A-57, `ADV-QUIRK-61`).
//!
//! *Agent's calls* (E10 T4, worker A):
//! - **No check while a battle is open:** the engine's battle spans several commands where the
//!   original's is one action, which its check follows; the command that ends the battle is
//!   checked. So a check never meets a battle decision (a defeat never drops a battle, the end
//!   never closes one), at any moment.
//! - **A defeated player's own open decisions and held rests are dropped** with its defeat,
//!   before its steps: else a level-up it won in an enemy's turn would hold the game (GAM-DEC-002)
//!   and a held rest would run for a hero now in the pool.
//! - **A game built with no human player** ([`GameState::new`] keeps whether one was) never ends
//!   by GAM-END-005: it plays to one team, which then wins by conquest (GAM-END-004 without its
//!   human). The flag is the build's, so the hand-over's cleared `human` flags (GAM-END-008)
//!   still end a game built with humans once none is left.
//! - **Nobody left** (every player defeated in one check) ends any game: no human left, no winner.
//!
//! A game built with one team (one player alone, or every player allied) ends at its first check
//! by conquest, as the original's verdict (E10 decision 27, the user against a worker's call that
//! let it play on): no shipped map starts so (survey `E10-teams.md` §1).
//!
//! **The fixtures' switch** (E10 decision 26, the user): a game made [`GameState::endless`] runs
//! every check and keeps every player's days (`LastTownLost`, the count-down, `DaysLeft`) but
//! defeats nobody and gives no verdict, so it never ends. Not the original's: the E08 fixture maps,
//! made before the end, start players without a town or with nothing, and their golden replays,
//! benchmarks and property plans play long games on them (`h3 adventure run --endless`, the replay
//! header's `endless`). A hosted game, the shipped maps' and every game built otherwise end by the
//! rules.

use h3_contracts::PlayerId;

use super::GameState;
use crate::GameRuleset;
use crate::command::{GameCommandError, GameEvent, Sink};
use crate::conditions::{Goal, Loss, LossKind, Victory};
use crate::end::{Defeat, DefeatReason, EndReason, EndTown, Ended, GameResult};

mod defeat;

/// The turns a player's heroes have to take a town once it holds none (GAM-END-002; the
/// original's +0x3D set to 7 at `scenario_condition_met` 0x4F2CE0, survey `E10-teams.md` §2).
// rule: GAM-END-002
pub(crate) const DAYS_WITHOUT_TOWN: u8 = 7;

impl GameState {
    /// `player`'s defeat, if a check found it (GAM-END-003; public, design note §8).
    pub fn defeated(&self, player: PlayerId) -> Option<Defeat> {
        self.players.get(player.index()).and_then(|p| p.defeated)
    }

    /// The turns `player`'s heroes have left to take a town (GAM-END-002), if they are counting
    /// down: its owner's alone in the observation (design note §8).
    pub fn days_without_town(&self, player: PlayerId) -> Option<u8> {
        self.players
            .get(player.index())
            .and_then(|p| p.days_without_town)
    }

    /// The game's result, once a check ended it (GAM-END-007; public).
    pub fn result(&self) -> Option<GameResult> {
        self.result.map(Ended::result)
    }

    /// Whether the game is over (GAM-END-007): every command is refused.
    pub const fn is_over(&self) -> bool {
        self.result.is_some()
    }

    /// The check (GAM-END-006; design note §9): survey §2's eliminations in colour order (§10,
    /// each defeat's steps by §11), then §12's verdict and §13's end. For each player not
    /// defeated, by its heroes (on the map, a town's visitor or garrison hero; a prisoner is
    /// nobody's) and its towns: a town clears its days; no hero and no town defeats it
    /// (`NoHeroNoTown`); heroes without a town set its days to 7 when they were not counting
    /// ([`GameEvent::LastTownLost`]) and defeat it at 0 (`DaysOut`); 1 to 7 change nothing.
    /// Idempotent: a second call changes nothing and tells nothing; none once the game is over
    /// and none while a battle is open (the module's agent's call); since F5 none while a walk is
    /// in progress (GAM-DEC-014: its steps are one move's, checked once after its end as
    /// `MoveHero` is, so the streamed walk leaves the whole move's state).
    // rule: GAM-END-006, GAM-END-001, GAM-END-002, GAM-DEC-014
    pub(crate) fn check_end<S: Sink>(&mut self, rules: &GameRuleset, sink: &mut S) {
        if self.result.is_some() || self.battle_open() || self.walk_open() {
            return;
        }
        for (index, raw) in (0..self.players.len()).zip(0..=u8::MAX) {
            if self.players[index].defeated.is_some() {
                continue;
            }
            let player = PlayerId::new(raw);
            if self.holds_town(player) {
                self.players[index].days_without_town = None;
                continue;
            }
            let days = self.players[index].days_without_town;
            match (self.has_hero(player), days) {
                // E10 decision 26: the fixtures' switch defeats nobody.
                (false, _) | (true, Some(0)) if self.is_endless() => {}
                // rule: GAM-END-001
                (false, _) => self.defeat(rules, player, DefeatReason::NoHeroNoTown, sink),
                // rule: GAM-END-002
                (true, None) => {
                    self.players[index].days_without_town = Some(DAYS_WITHOUT_TOWN);
                    sink.emit(GameEvent::LastTownLost { player });
                }
                (true, Some(0)) => self.defeat(rules, player, DefeatReason::DaysOut, sink),
                (true, Some(_)) => {}
            }
        }
        if self.is_endless() {
            return;
        }
        if let Some(result) = self.verdict() {
            self.end(result);
        }
    }

    /// The fixtures' switch (E10 decision 26; the module's doc): the game runs every check and
    /// keeps the days, but defeats nobody and never ends. Called on a game just built, before its
    /// first command (`h3 adventure run --endless`, the fixtures' replays, benchmarks and plans);
    /// never by a host of a real game. Hashed (game state hash v43).
    #[must_use]
    pub fn endless(mut self) -> Self {
        self.switches |= super::ENDLESS;
        self
    }

    /// Whether the game was made [`Self::endless`] (E10 decision 26).
    pub const fn is_endless(&self) -> bool {
        self.switches & super::ENDLESS != 0
    }

    /// Whether a battle decision is open: no check runs then (the module's agent's call).
    fn battle_open(&self) -> bool {
        self.decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|decision| decision.battle().is_some())
    }

    /// Whether `player` owns a town (GAM-END-001, -002).
    fn holds_town(&self, player: PlayerId) -> bool {
        let adventure = &self.adventure;
        (adventure.map().towns().iter()).any(|&index| adventure.owner(index) == Some(player))
    }

    /// Whether `player` has a hero (GAM-END-001): on the map (a town's visitor too) or a town's
    /// garrison hero. A prisoner is held by its Prison, nobody's; a tavern's heroes are the pool's.
    fn has_hero(&self, player: PlayerId) -> bool {
        let adventure = &self.adventure;
        adventure.heroes().iter().any(|hero| hero.owner == player)
            || (adventure.town_heroes().iter()).any(|(_, hero)| hero.owner == player)
    }

    /// `player`'s defeat at a check (GAM-END-003; design note §11): its defeat set (the day, the
    /// reason), [`GameEvent::PlayerDefeated`] told, its own open decisions and held rests dropped
    /// (the module's agent's call), its steps (`defeat::steps`: its ownables neutral, its heroes
    /// into the pool, its tavern offers freed), then, when its turn is running, its turn ended at
    /// once ([`GameEvent::TurnEnded`]; ADR-0017 point 3's "or left the game"), the group's turn
    /// going on with the others.
    // rule: GAM-END-003
    fn defeat<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        why: DefeatReason,
        sink: &mut S,
    ) {
        let index = player.index();
        self.players[index].defeated = Some(Defeat { day: self.day, why });
        sink.emit(GameEvent::PlayerDefeated { player, why });
        while let Some(at) = self.first(player) {
            self.close(at);
        }
        self.rests.retain(|held| held.owner != player);
        defeat::steps(self, rules, player, sink);
        if self.players[index].acting {
            self.players[index].acting = false;
            sink.emit(GameEvent::TurnEnded { player });
        }
    }

    /// The verdict (GAM-END-004, -005; design note §12; since E10 T10b1 GAM-VIC-015, increment
    /// 2's design note §31), with `left` the players not defeated, reading and clearing the
    /// latches the moments' tests set (`state/goals.rs`):
    ///
    /// 1. **A goal met** by `c`: the game is over, `c`'s team the winner (a computer's too, the
    ///    humans then lose); goal 5 (a hero) only for a team holding a human, else the latch is
    ///    cleared and the verdict goes on (A-62 fixed, `ADV-QUIRK-66`).
    /// 2. **A loss met** by `c`: the time, or a town or hero with a human on `c`'s team, is a
    ///    pending end without a winner; a town's or hero's of a team without a human is cleared.
    /// 3. **The conquest** (GAM-END-004) only when the victory is the standard one or allows it:
    ///    one team left with a human among it, a conquest, that team the winner (a game built
    ///    with one team at its first check, E10 decision 27), overriding a pending loss (the
    ///    original overwrites it in the same check). A game built with no human ends when one
    ///    team is left, by conquest.
    /// 4. The pending loss ends the game.
    /// 5. **No human left** (GAM-END-005): the end, the winner the one team left if one; a game
    ///    built with no human only when nobody is left (the module's agent's calls).
    // rule: GAM-VIC-015, GAM-END-004, GAM-END-005
    fn verdict(&mut self) -> Option<GameResult> {
        let conditions = self.conditions();
        if let Some(player) = conditions.victory_met {
            self.latch(|c| c.victory_met = None);
            if let Victory::Special { goal, .. } = conditions.victory
                && (!matches!(goal, Goal::Hero(_)) || self.team_holds_human(player))
            {
                return Some(GameResult {
                    winner: self.team(player),
                    why: EndReason::Goal {
                        goal: goal.kind(),
                        player,
                    },
                });
            }
        }
        let pending = conditions.loss_met.and_then(|player| {
            self.latch(|c| c.loss_met = None);
            match conditions.loss {
                Loss::Time { .. } => Some(EndReason::TimeOut),
                Loss::Town(_) if self.team_holds_human(player) => Some(EndReason::Lost {
                    loss: LossKind::Town,
                    player,
                }),
                Loss::Hero(_) if self.team_holds_human(player) => Some(EndReason::Lost {
                    loss: LossKind::Hero,
                    player,
                }),
                Loss::Standard | Loss::Town(_) | Loss::Hero(_) => None,
            }
        });
        let left = || self.players.iter().filter(|p| p.defeated.is_none());
        let first = left().next().map(|p| p.team);
        let team = first.filter(|&team| left().all(|p| p.team == team));
        let human = left().any(|p| p.human);
        let standard = match conditions.victory {
            Victory::Standard => true,
            Victory::Special { standard_also, .. } => standard_also,
        };
        if standard
            && let Some(team) = team
            && (human || !self.human_at_build)
        {
            return Some(GameResult {
                winner: Some(team),
                why: EndReason::Conquest,
            });
        }
        if let Some(why) = pending {
            return Some(GameResult { winner: None, why });
        }
        (!human && (self.human_at_build || first.is_none())).then_some(GameResult {
            winner: team,
            why: EndReason::NoHumanLeft,
        })
    }

    /// The end (GAM-END-007; design note §13): the result set, every running turn ended without
    /// `TurnEnded`, every open decision and held rest dropped (a level-up, the capture's town: the
    /// original shows no town screen after a capture's check). [`crate::apply`] tells
    /// [`GameEvent::GameOver`] as the command's last event (E10 decision 31).
    // rule: GAM-END-007
    fn end(&mut self, result: GameResult) {
        self.result = Some(Ended::new(result));
        for player in &mut self.players {
            player.acting = false;
        }
        self.decisions = None;
        self.rests.clear();
    }

    /// The town whose capture or loss ended the game, where the end's box names it to `player` (E24
    /// M8 T10; the original's `scenario_victory_test` 0x4F15E0 and `scenario_loss_test` 0x4F2960,
    /// each on its player's machine, which holds every town): a captured town to every player, a
    /// lost one to the players of the team that lost it, the others shown no box. Told whether the
    /// player ever saw the town or not, and only once the game is over; none for any other end.
    // rule: GAM-END-007
    pub fn end_town(&self, rules: &GameRuleset, player: PlayerId) -> Option<EndTown> {
        let named = match self.result()?.why {
            EndReason::Goal { .. } => match self.victory() {
                Victory::Special {
                    goal: Goal::Capture(town),
                    ..
                } => Some(town),
                _ => None,
            },
            EndReason::Lost { player: met, .. } => match self.loss() {
                Loss::Town(town) if self.team(met) == self.team(player) => Some(town),
                _ => None,
            },
            EndReason::Conquest | EndReason::NoHumanLeft | EndReason::TimeOut => None,
        };
        let town = named.and_then(|town| self.towns().town_static(town));
        town.map(|town| EndTown {
            name: town.name.text(rules.towns()).into(),
            listed: town.name.listed(),
        })
    }

    /// The host's hand-over of `player` (GAM-END-008; design note §14): its `human` flag
    /// cleared, so that every reader of it takes the colour as a computer's from then (a battle
    /// started later, BAT-MOR-004's human side; the verdict, GAM-END-005; its turn start's check,
    /// its timed and town events), and [`GameEvent::PlayerHandedOver`] told to every player.
    /// Its turn, its decisions and its pieces stay; [`crate::apply`] then checks the end, so the
    /// last human handed over ends a game built with humans (`human_at_build` stays as built).
    /// A defeated player is refused before (`system::run`).
    ///
    /// # Errors
    ///
    /// `UnknownPlayer` for a player not in the game, then `NotHuman` for one that is not human;
    /// nothing changed.
    // rule: GAM-END-008
    pub(crate) fn hand_over<S: Sink>(
        &mut self,
        player: PlayerId,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let state = (self.players.get_mut(player.index()))
            .ok_or(GameCommandError::UnknownPlayer(player))?;
        if !state.human {
            return Err(GameCommandError::NotHuman(player));
        }
        state.human = false;
        // E31 T5h: the adventure's seat too (a map event's computer flag, ADV-OBJ-007; the day's
        // movement bonus from its next maximum, ADV-MOV-014, its kind kept).
        self.adventure.set_human(player, false);
        sink.emit(GameEvent::PlayerHandedOver { player });
        // rule: GAM-TEM-005
        self.end_trade(player, sink);
        Ok(())
    }

    /// The host's take-over of `player` (GAM-END-009; E12 T9b, increment 1's design note
    /// `E12-design.md` §12, decision 37), the hand-over's reverse: a computer's colour made human,
    /// its `human` flag set, so that every reader of it takes the colour as a human's from then
    /// (the next day's computer bonuses and quarter resources, a battle started later, the
    /// verdict), and [`GameEvent::PlayerTakenOver`] told to every player. Its turn, its decisions
    /// and its pieces stay; `human_at_build` stays as built (a game built without humans still
    /// never ends for want of one). A defeated player is refused before (`system::run`).
    ///
    /// # Errors
    ///
    /// `UnknownPlayer` for a player not in the game, then `Human` for one that is human; nothing
    /// changed.
    // rule: GAM-END-009
    pub(crate) fn take_over<S: Sink>(
        &mut self,
        player: PlayerId,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let state = (self.players.get_mut(player.index()))
            .ok_or(GameCommandError::UnknownPlayer(player))?;
        if state.human {
            return Err(GameCommandError::Human(player));
        }
        state.human = true;
        // E31 T5h: the adventure's seat too, as the hand-over's.
        self.adventure.set_human(player, true);
        sink.emit(GameEvent::PlayerTakenOver { player });
        Ok(())
    }

    /// The outgoing `player`'s count-down at its turn's end, after the turn end's check
    /// (GAM-END-002; design note §10: every player's, a computer's too): its days lowered by one
    /// when above 0.
    // rule: GAM-END-002
    pub(super) fn count_down(&mut self, player: PlayerId) {
        if let Some(days) = &mut self.players[player.index()].days_without_town {
            *days = days.saturating_sub(1);
        }
    }

    /// Tells `player` its days left at its turn start, after its timed and town events, when they
    /// are counting (GAM-END-002; design note §10, §15: every player's, the box a human's).
    // rule: GAM-END-002
    pub(super) fn tell_days_left<S: Sink>(&self, player: PlayerId, sink: &mut S) {
        if let Some(days) = self.players[player.index()].days_without_town {
            sink.emit(GameEvent::DaysLeft { player, days });
        }
    }

    /// Whether the turn passes on: the game goes on and no player's turn is running (the group's
    /// last player ended its turn or was defeated in it).
    pub(crate) fn turn_passes(&self) -> bool {
        self.result.is_none() && !self.players.iter().any(|p| p.acting)
    }

    /// Passes the turn on while [`Self::turn_passes`] (GAM-TRN-001, -002; GAM-END-003): the next
    /// group's turn starts, after the last group the day advances first; a group with no player
    /// left to act (each defeated, or the turn start's check defeated it) passes on to the next.
    /// Nothing advances once the game is over (GAM-END-007), nor once every player is defeated
    /// (the verdict has ended the game then; a guard).
    // rule: GAM-TRN-002, GAM-END-003, GAM-END-007
    pub(crate) fn pass_turn<S: Sink>(&mut self, rules: &GameRuleset, sink: &mut S) {
        while self.turn_passes() && self.players.iter().any(|p| p.defeated.is_none()) {
            self.group += 1;
            if self.group == self.groups.len() {
                self.group = 0;
                self.advance_day(rules, sink);
            }
            self.start_group(rules, sink, true);
        }
    }
}

#[cfg(test)]
impl GameState {
    /// Sets `player`'s defeat alone, without the check's steps (tests of a defeated player's
    /// steps and loops, E10 T4).
    pub(crate) fn set_defeated(&mut self, player: PlayerId, defeat: Option<Defeat>) {
        self.players[player.index()].defeated = defeat;
    }

    /// Sets `player`'s days without a town (tests of the seven days, E10 T4).
    pub(crate) fn set_days_without_town(&mut self, player: PlayerId, days: Option<u8>) {
        self.players[player.index()].days_without_town = days;
    }
}

#[cfg(test)]
impl GameState {
    /// A defeated `player`'s steps alone, without the check that sets its defeat (tests of E10
    /// T4's steps and loops, `defeat::steps`).
    pub(crate) fn defeat_steps<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        sink: &mut S,
    ) {
        defeat::steps(self, rules, player, sink);
    }
}

#[cfg(test)]
impl GameState {
    /// The game made [`Self::endless`] when every player is on one team (the allies' tests: such
    /// a game ends by conquest at its first check, E10 decision 27), else as it is.
    pub(crate) fn endless_if_one_team(self) -> Self {
        let first = self.players.first().map(|p| p.team);
        if self.players.iter().all(|p| Some(p.team) == first) {
            self.endless()
        } else {
            self
        }
    }
}
