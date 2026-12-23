//! The management commands (GAM-MAN-001; E08 T51a, T51b; increment 6's design note §10 in
//! `E08-log.md`): a player's commands on its heroes on the map in its turn, outside a decision one
//! hero at a time (since E24 M6 T9 beside an open meeting, army dialog or exchange too); a command
//! between two armies needs them together, a meeting's two heroes
//! (GAM-DEC-003), a hero and its army dialog's group (GAM-DEC-004) or, since E08 T114a2, a hero
//! and the map garrison of its exchange (GAM-DEC-009), since E09 T28a a town's two bars outside a
//! decision (TWN-ROW-001), since E09 T89a the original computer's own town's two heroes' artifacts
//! outside a decision (TWN-ROW-006), and while one is open only what it holds. The game checks the
//! actor, the turn and the decision, which armies are together, then the context's rules (the
//! adventure's for armies, ADR-0016 point 3; `h3-heroes`' for artifacts, ADR-0013 point 14) before
//! anything changes, then tells the owner alone; since E10 T3b1 a meeting with an ally's hero allows gifts onto it alone (GAM-TEM-003),
//! each told to its owner too, but since E12 T41 the original computer's, which takes as from its
//! own (`ADV-QUIRK-90`, [`GameState::takes_from_allies`]).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{ArmyCommand, ArmyCommandError, ArmyRef, ArmySlot, Beside};
use h3_content::{COMPUTER_TAKES_FROM_ALLIES, Ruleset};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_heroes::{
    ArtifactMove, ArtifactPlace, HeldStep, HeroChange, HeroDetails, Position, assemble_changes,
    disassemble_changes, held_changes, move_changes,
};

use super::{Decision, GameState, Together, Trade};
use crate::command::{Actor, GameCommandError, GameEvent, Sink};
use crate::manage::{MOST_HELD_STEPS, Manage, ManageError};
use crate::{GameRuleset, garrisons};

impl GameState {
    /// `Manage`: a management command of `player` (GAM-MAN-001; E08 T51a, T51b): in its turn, on
    /// its heroes on the map, one hero at a time; with a meeting open also between its two heroes;
    /// with an army dialog open also between its hero and the group; with an exchange open also
    /// between its hero and a map garrison (E08 T114a2, the one owner rule the adventure's)
    /// ([`Self::check_managing`], [`Together::admits`]). Since E24 M6 T9 any one hero of the
    /// player's while one of these three is open too, as without a decision: the hero screen over
    /// them lists the whole kingdom, and the original takes every move of each hero there
    /// (`hero_screen_proc` 0x4DE358). The army commands
    /// change the adventure's armies and the group, each slot named told (`StackChanged`); the
    /// formation and the flag the hero on the map (`FormationSet`, `TacticsSet`); the artifact
    /// commands the heroes' details through `h3-heroes`' changes, each told (`HeroChanged`). Seen
    /// by the owner alone (ADR-0016 point 6). Since E09 T38b2 a dismissal (GAM-MAN-003), only
    /// outside a decision (else `DecisionOpen`): the town lane's leave (`town::leave::dismiss`),
    /// its `HeroRemoved` seen by its owner and the players that see its tile. Since E12 T46 a
    /// specialist's upgrade away from a town (GAM-MAN-004, [`Self::upgrade_by_specialty`]), the one
    /// command here that costs.
    ///
    /// # Errors
    ///
    /// [`Self::check_managing`]'s, `DecisionOpen` for a command between two armies or two heroes
    /// the open decision does not hold both of, then [`ManageError`], since E12 T46 also [`GameCommandError::CannotPay`]; nothing changed.
    // rule: GAM-MAN-001
    pub(crate) fn manage<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        command: Manage,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let (together, trade) = self.managed(player)?;
        // rule: GAM-TEM-005
        if let Some(trade) = trade {
            return self.manage_in_trade(rules, (player, together, trade), command, sink);
        }
        self.manage_together(rules, (player, together), command, sink)
    }

    /// [`Self::manage`] with what `player`'s open decision holds `together` for it found.
    pub(super) fn manage_together<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, together): (PlayerId, Together),
        command: Manage,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        // rule: GAM-TEM-003
        if let Some(ally) = self.meeting_ally(player, together) {
            let taken = self.takes_from_allies(rules, player);
            self.check_gift(player, (ally, taken), &command)?;
        }
        match command {
            // E09 T38b2 (GAM-MAN-003): a dismissal only outside a decision.
            Manage::Dismiss { .. } if together != Together::Alone => {
                return Err(GameCommandError::DecisionOpen);
            }
            Manage::Dismiss { .. } => {}
            Manage::Army(army) => self.admits_army(player, together, army.armies())?,
            Manage::Artifact { from, to } => together.admits_heroes(from.0, to.0)?,
            // One hero's own: any of the player's, whatever the open decision holds (E24 M6 T9).
            Manage::Formation { .. }
            | Manage::Tactics { .. }
            | Manage::Assemble { .. }
            | Manage::Disassemble { .. }
            | Manage::Upgrade { .. }
            | Manage::Pass => {}
            // Its heroes are checked as its steps are (`manage_checked`).
            Manage::Held { .. } => {}
        }
        self.manage_checked(rules, player, together, command, sink)
    }

    /// What `player`'s management commands may name together now ([`Self::check_managing`]), with
    /// the trade it acts in, if one is open (GAM-TEM-005; E24 M6 T9): the visited hero's owner's
    /// commands go by the visitor's owner's meeting, outside its own turn.
    ///
    /// # Errors
    ///
    /// [`Self::check_managing`]'s; [`ManageError::NotActing`] while the trade's other player acts.
    // rule: GAM-TEM-005
    pub(crate) fn managed(
        &self,
        player: PlayerId,
    ) -> Result<(Together, Option<Trade>), GameCommandError> {
        if self.is_networked()
            && let Some(trade) = self.trade(player)
        {
            return self.trading(player, trade);
        }
        self.check_managing(player).map(|together| (together, None))
    }

    /// The ally's hero of `player`'s open meeting `together`, if it holds one (GAM-TEM-003; E10
    /// T3b1): its visited hero when that is not the player's; since E24 M6 T9 the visitor for the
    /// visited hero's owner in a trade (GAM-TEM-005).
    pub(crate) fn meeting_ally(&self, player: PlayerId, together: Together) -> Option<HeroId> {
        let Together::Meeting([visitor, visited]) = together else {
            return None;
        };
        let others = |hero: HeroId| {
            let on = self.adventure.hero(hero);
            on.filter(|on| on.owner != player).map(|_| hero)
        };
        others(visited).or_else(|| self.is_networked().then(|| others(visitor)).flatten())
    }

    /// Whether `player`'s open meeting with an ally's hero takes from it as from its own
    /// (GAM-TEM-003, `ADV-QUIRK-90`; E12 T41, increment 4's design note §62): the original's
    /// computer exchanges so (`visit_hero` 0x4A2800 asks the team alone, `ai_meeting` 0x525DC0
    /// whoever owns the other hero), for a `player` whose seat is no human's ([`Self::human`],
    /// never a payload) with `quirk.adventure.computer_takes_from_allies` on (`faithful`). Read at
    /// every command and listing, so a take-over ends it at once. Out of line: only a meeting with
    /// an ally's hero asks it.
    // rule: GAM-TEM-003
    #[cold]
    #[inline(never)]
    pub(crate) fn takes_from_allies(&self, rules: &GameRuleset, player: PlayerId) -> bool {
        self.human(player) == Some(false)
            && rules.core().quirks().is_enabled(COMPUTER_TAKES_FROM_ALLIES)
    }

    /// What `player`'s open decision, `together`, puts beside its own armies for the adventure's
    /// army commands (E12 T41, [`Beside`]): an army dialog's group, the ally's hero of a
    /// meeting that takes from it ([`Self::takes_from_allies`]), or since T44 the map garrison of
    /// an exchange by its object index, which nothing but the decision names.
    pub(crate) fn beside(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        together: Together,
    ) -> Beside<&[ArmyStack]> {
        match together {
            Together::Dialog(_) => self
                .army_dialog(player)
                .map_or(Beside::Nothing, |(_, group)| Beside::Group(group)),
            Together::Meeting(_) => self
                .meeting_ally(player, together)
                .filter(|_| self.takes_from_allies(rules, player))
                .map_or(Beside::Nothing, Beside::Ally),
            Together::Exchange { garrison, .. } => Beside::Garrison(super::object_index(garrison)),
            Together::Alone => Beside::Nothing,
        }
    }

    /// Checks that `command`, given in a meeting with the ally's hero `ally`, is a gift to it or
    /// names it not at all, before the meeting's other checks (GAM-TEM-003; E10 T3b1, increment
    /// 1's design note §5, D-82): a stack
    /// moved or split into an empty slot of its army, since E24 M6 T4b3b also moved onto a stack
    /// of its own creature there, a merge (`swap_army_move` 0x5B0DA0: the merge before the owner
    /// test, no swap; the adventure's one owner rule backs it, ADV-GAR-003), an artifact moved
    /// into an empty worn position or into its backpack (`swap_worn_click` 0x5AF590,
    /// `swap_backpack_click` 0x5AF990). Nothing is taken from it and none of its settings changes.
    /// Since E12 T41, with `taken` ([`Self::takes_from_allies`]: the original computer's meeting,
    /// `ADV-QUIRK-90`), it counts as the player's own for the army commands but a dismissal and for
    /// the artifacts' moves, either way and within it; its settings stay its owner's, which the
    /// original's exchange does not touch. The listing asks this check
    /// ([`crate::legal_management`]). Out of line: only a meeting with an ally's hero meets it.
    ///
    /// # Errors
    ///
    /// [`GameCommandError::AllyHero`]: its formation, flag, assembly, disassembly, dismissal, a
    /// stack of it dismissed or upgraded by its specialty (E12 T46); unless `taken`, a stack or an artifact taken from it, a stack onto an
    /// occupied slot but a merge, an artifact onto an occupied position.
    // rule: GAM-TEM-003
    #[cold]
    #[inline(never)]
    pub(crate) fn check_gift(
        &self,
        player: PlayerId,
        (ally, taken): (HeroId, bool),
        command: &Manage,
    ) -> Result<(), GameCommandError> {
        let refused = match *command {
            Manage::Army(ArmyCommand::Dismiss { at }) => at.army == ArmyRef::Hero(ally),
            Manage::Army(_) | Manage::Artifact { .. } if taken => false,
            Manage::Army(army) => {
                let (from, to) = army.slots();
                // A move onto a stack of the moved stack's creature merges (E24 M6 T4b3b): of a
                // hero of the player's alone, since the decision's own check of what the command
                // names comes after this one (`admits_army`), and another's stack must not tell
                // its creature by which of the two refuses (E12 T41).
                let own = matches!(from.army, ArmyRef::Hero(hero)
                    if self.adventure.hero(hero).is_some_and(|on| on.owner == player));
                let merges = |onto: ArmyStack| {
                    own && matches!(army, ArmyCommand::Move { .. })
                        && self
                            .stack_at(player, from)
                            .is_some_and(|s| s.creature == onto.creature)
                };
                from.army == ArmyRef::Hero(ally)
                    || to.is_some_and(|to| {
                        to.army == ArmyRef::Hero(ally)
                            && self.stack_at(player, to).is_some_and(|onto| !merges(onto))
                    })
            }
            Manage::Artifact { from, to } => from.0 == ally || (to.0 == ally && self.lies_at(to)),
            // Of the steps one drop onto it at most is a gift, the last drop (nothing is in hand after
            // it), so what it wears now is what it wears then. Not even the original's computer,
            // which gives no such command, takes from it so.
            Manage::Held { from, ref steps } => {
                from.0 == ally
                    || (steps.iter()).any(|step| match *step {
                        HeldStep::Drop { hero, at } => hero == ally && self.lies_at((hero, at)),
                        HeldStep::Assemble { hero, .. } | HeldStep::Disassemble { hero, .. } => {
                            hero == ally
                        }
                    })
            }
            Manage::Formation { hero, .. }
            | Manage::Tactics { hero, .. }
            | Manage::Assemble { hero, .. }
            | Manage::Disassemble { hero, .. }
            | Manage::Dismiss { hero }
            | Manage::Upgrade { hero, .. } => hero == ally,
            Manage::Pass => false,
        };
        if refused {
            Err(GameCommandError::AllyHero(ally))
        } else {
            Ok(())
        }
    }

    /// Whether the hero wears an artifact at the position named (a drop there takes it): never so
    /// for a backpack, which makes room.
    fn lies_at(&self, (hero, at): (HeroId, ArtifactPlace)) -> bool {
        let details = self.hero(hero);
        details.is_some_and(|details| match at {
            ArtifactPlace::Worn(Position(at)) => details.worn.get(at).is_some_and(Option::is_some),
            ArtifactPlace::Backpack(_) => false,
        })
    }

    /// Checks that `player` may give a management command now and returns what its commands may
    /// name together (GAM-MAN-001; E08 T51b): its turn is running, its first open decision, if
    /// any, is a meeting, an army dialog or, since E08 T114a2, an exchange (GAM-DEC-009; another
    /// is `DecisionOpen`), and the game waits for no other player's level-up.
    pub(crate) fn check_managing(&self, player: PlayerId) -> Result<Together, GameCommandError> {
        self.check_acting(player)?;
        let together = self
            .together(player)
            .ok_or(GameCommandError::DecisionOpen)?;
        self.check_held(Actor::Player(player))?;
        Ok(together)
    }

    /// Checks that an army command's armies may meet ([`Together::admits`]), since E09 T28a a
    /// town's two bars too (TWN-ROW-001, design §52): outside a decision, an own town's upper bar
    /// alone (its garrison, the adventure checking the town's owner and that no garrison hero
    /// stands there; a garrison hero's army is a hero's) or with that town's visitor, either way
    /// ([`Self::town_bars`]).
    // rule: GAM-MAN-001, TWN-ROW-001
    pub(crate) fn admits_army(
        &self,
        player: PlayerId,
        together: Together,
        armies: (ArmyRef, Option<ArmyRef>),
    ) -> Result<(), GameCommandError> {
        if together == Together::Alone && self.town_bars(player, armies) {
            return Ok(());
        }
        together.admits(armies)
    }

    /// Whether `armies` are a town's two bars, or its upper bar alone (TWN-ROW-001): a town's
    /// garrison alone, or the upper bar of a town (its garrison, or its garrison hero's army) with
    /// the army of `player`'s hero on its entrance, either way. Out of line: only a town's bars
    /// meet it.
    #[cold]
    #[inline(never)]
    fn town_bars(&self, player: PlayerId, armies: (ArmyRef, Option<ArmyRef>)) -> bool {
        let adventure = &self.adventure;
        // The town whose upper bar `army` is, if it is one.
        let upper = |army: ArmyRef| match army {
            ArmyRef::Garrison(town) => Some(town),
            ArmyRef::Hero(hero) => adventure.garrisoned(hero).map(|(town, _)| town),
            ArmyRef::Group | ArmyRef::MapGarrison => None,
        };
        let visits = |army: ArmyRef, town| {
            let visitor = adventure.town_visitor(town);
            let own = visitor
                .and_then(|hero| adventure.hero(hero))
                .map(|h| h.owner);
            matches!(army, ArmyRef::Hero(hero) if visitor == Some(hero) && own == Some(player))
        };
        match armies {
            (ArmyRef::Garrison(_), None) => true,
            (from, Some(to)) => {
                upper(from).is_some_and(|town| visits(to, town))
                    || upper(to).is_some_and(|town| visits(from, town))
            }
            (_, None) => false,
        }
    }

    /// [`Self::manage`] after the turn's, the decision's and the armies' checks.
    // rule: TWN-ROW-006
    fn manage_checked<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        together: Together,
        command: Manage,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let core = rules.core();
        match command {
            Manage::Army(command) => {
                let ally = self.meeting_ally(player, together);
                self.manage_army(rules, (player, ally), &command, sink)?;
            }
            Manage::Formation { hero, formation } => {
                self.adventure
                    .set_formation(player, hero, formation)
                    .map_err(ManageError::of_army)?;
                sink.emit(GameEvent::FormationSet {
                    player,
                    hero,
                    formation,
                });
            }
            Manage::Tactics { hero, on } => {
                self.adventure
                    .set_tactics(player, hero, on)
                    .map_err(ManageError::of_army)?;
                sink.emit(GameEvent::TacticsSet { player, hero, on });
            }
            Manage::Artifact { from, to } => {
                // E10 T3b1 (GAM-TEM-003): a meeting's ally's hero receives, since E12 T41 also
                // gives in the original computer's (`check_gift`).
                let ally = self.meeting_ally(player, together);
                let met = |hero| match ally.filter(|&ally| ally == hero) {
                    Some(ally) => self.hero(ally).ok_or(ManageError::NotYourHero(ally)),
                    None => self.own_details(player, hero),
                };
                let (details, other) = (met(from.0)?, met(to.0)?);
                // Between two heroes only in a meeting (GAM-DEC-003), since E09 T89a also outside
                // a decision between the original computer's own town's two heroes (TWN-ROW-006,
                // `TWN-QUIRK-40`): the moving hero's changes, then the receiving hero's
                // (HER-ART-005).
                let other = (to.0 != from.0).then_some(other);
                if other.is_some()
                    && !matches!(together, Together::Meeting(_))
                    && !(together == Together::Alone
                        && crate::town::exchange::admits(self, rules, player, (from.0, to.0)))
                {
                    return Err(ManageError::NotTogether.into());
                }
                let moved = ArtifactMove {
                    from: from.1,
                    to: to.1,
                };
                let changes =
                    move_changes(details, other, core, moved).map_err(ManageError::Artifact)?;
                for (hero, changes) in [(from.0, changes.from), (to.0, changes.to)] {
                    // rule: GAM-TEM-003
                    if ally == Some(hero) {
                        self.change_ally(core, (player, hero), changes, sink);
                    } else {
                        self.change_all(core, player, hero, changes, sink);
                    }
                }
            }
            // rule: HER-ART-009
            Manage::Held { from, steps } => {
                if steps.len() > MOST_HELD_STEPS {
                    return Err(ManageError::TooManySteps.into());
                }
                let mut heroes = vec![(from.0, self.own_details(player, from.0)?.clone())];
                // The met hero with it (GAM-DEC-003), an ally's for a gift (`check_gift`).
                let ally = self.meeting_ally(player, together);
                if let Together::Meeting(met) = together
                    && met.contains(&from.0)
                {
                    let others = met.into_iter().filter(|&hero| hero != from.0);
                    heroes.extend(others.filter_map(|hero| {
                        let details = self.hero(hero)?;
                        Some((hero, details.clone()))
                    }));
                }
                let held =
                    held_changes(heroes, core, from, &steps).map_err(ManageError::of_held)?;
                if held.hand.is_some() {
                    return Err(ManageError::InHand.into());
                }
                for (hero, change) in held.changes {
                    // rule: GAM-TEM-003
                    if ally == Some(hero) {
                        self.change_ally(core, (player, hero), vec![change], sink);
                    } else {
                        self.change_all(core, player, hero, vec![change], sink);
                    }
                }
            }
            Manage::Assemble { hero, at } => {
                let changes = assemble_changes(self.own_details(player, hero)?, core, at)
                    .map_err(ManageError::Combine)?;
                self.change_all(core, player, hero, changes, sink);
            }
            Manage::Disassemble { hero, at } => {
                let changes = disassemble_changes(self.own_details(player, hero)?, core, at)
                    .map_err(ManageError::Combine)?;
                self.change_all(core, player, hero, changes, sink);
            }
            // rule: GAM-MAN-003
            Manage::Dismiss { hero } => {
                crate::town::leave::dismiss(self, rules, (player, hero), sink)?;
            }
            // rule: GAM-MAN-004
            Manage::Upgrade { hero, slot, target } => {
                self.upgrade_by_specialty(rules, player, (hero, slot, target), sink)?;
            }
            // The trade's own (`manage_in_trade`): there is none.
            // rule: GAM-TEM-005
            Manage::Pass => return Err(ManageError::NoTrade.into()),
        }
        Ok(())
    }

    /// An army command of `player` whose armies are together: the adventure applies it with the
    /// open army dialog's group, if any (written back only when it applies), or the open
    /// exchange's map garrison (as [`Self::beside`]), then each slot it names is told with what it
    /// holds after it; since E10 T3b1 a slot of the meeting's ally's hero `ally` to its owner too
    /// (GAM-TEM-003).
    fn manage_army<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, ally): (PlayerId, Option<HeroId>),
        command: &ArmyCommand,
        sink: &mut S,
    ) -> Result<(), ManageError> {
        // The open army dialog, its player's first decision (`check_managing`): its index and
        // hero, and a copy of its group the adventure changes.
        let dialog = self.first(player).zip(self.army_dialog_holder(player));
        let held = dialog.map(|(at, (hero, _, holder))| (at, hero, holder));
        let mut group = dialog.map(|(_, (_, group, _))| group.to_vec());
        // E12 T41 (`ADV-QUIRK-90`): the ally's hero as the player's own in a computer's meeting.
        let taken = ally.filter(|_| self.takes_from_allies(rules, player));
        // E12 T44: the open exchange's map garrison, by the object index its decision keeps.
        let garrison = self
            .exchange(player)
            .map(|open| super::object_index(open.garrison));
        let beside = match (group.as_mut(), taken, garrison) {
            (Some(group), ..) => Beside::Group(group),
            (None, Some(ally), _) => Beside::Ally(ally),
            (None, None, Some(garrison)) => Beside::Garrison(garrison),
            (None, None, None) => Beside::Nothing,
        };
        // E08 T114b: an exchange's command tells the garrison's changed views (ADV-GAR-006).
        let told = garrison_told::<S>(self, rules, (command, garrison));
        // E09 T28a: a command on a town's garrison tells the town's changed views (TWN-ROW-001).
        let town_told = town_told::<S>(self, rules, command);
        self.adventure
            .manage_army(rules.adventure(), player, command, beside)
            .map_err(ManageError::of_army)?;
        if let Some(((at, hero, holder), group)) = held.zip(group) {
            let owner = player;
            let dialog = Decision::ArmyDialog {
                owner,
                hero,
                group,
                holder,
            };
            self.replace(at, dialog);
        }
        let (from, to) = command.slots();
        for at in core::iter::once(from).chain(to) {
            let stack = self.stack_at(player, at);
            sink.emit(GameEvent::StackChanged { player, at, stack });
            // rule: GAM-TEM-003
            // E10 T3b1: a gift's slot in the meeting's ally's hero's army is told to its owner
            // too, as its own.
            if let Some(owner) = ally.filter(|&ally| at.army == ArmyRef::Hero(ally)) {
                self.tell_ally_stack(owner, at, stack, sink);
            }
            // E24 M7 T4d2 (MCL-Q307): a gift's slot in an ally's garrison hero's army (its town's
            // upper bar, at its visit) told to its owner too, as its own.
            if ally.is_none() && self.adventure.has_allies() {
                self.tell_town_ally_stack(player, at, stack, sink);
            }
        }
        // rule: ADV-GAR-006
        told.tell(self, rules, sink);
        // rule: TWN-ROW-001
        town_told.tell(self, rules, sink);
        Ok(())
    }

    /// Tells the owner of the meeting's ally's hero `ally` its slot `at`, holding `stack` after a
    /// gift (GAM-TEM-003; E10 T3b1). Out of line.
    #[cold]
    #[inline(never)]
    fn tell_ally_stack<S: Sink>(
        &self,
        ally: HeroId,
        at: ArmySlot,
        stack: Option<ArmyStack>,
        sink: &mut S,
    ) {
        self.adventure.hero(ally).into_iter().for_each(|on| {
            sink.emit(GameEvent::StackChanged {
                player: on.owner,
                at,
                stack,
            });
        });
    }

    /// The stack `stack` now at `at` told to the owner of the garrison hero whose army `at` names
    /// when that is another player than `player` (E24 M7 T4d2, MCL-Q307: a gift into an ally's
    /// town's upper bar at its visit, as a meeting's ally's, GAM-TEM-003); nothing else. Out of
    /// line: only a game with allies asks it.
    // rule: TWN-ROW-001
    #[cold]
    #[inline(never)]
    fn tell_town_ally_stack<S: Sink>(
        &self,
        player: PlayerId,
        at: ArmySlot,
        stack: Option<ArmyStack>,
        sink: &mut S,
    ) {
        let ArmyRef::Hero(hero) = at.army else {
            return;
        };
        let owner = self.adventure.garrisoned(hero).map(|(_, on)| on.owner);
        if let Some(owner) = owner.filter(|&owner| owner != player) {
            sink.emit(GameEvent::StackChanged {
                player: owner,
                at,
                stack,
            });
        }
    }

    /// The stack at `at`: in its hero's army on the map (since E09 T28a, or in a town's garrison),
    /// in `player`'s open army dialog's group,
    /// since E09 T8b2b in a town's garrison (the slots of the garrison's merge, TWN-SIE-002), or
    /// since E08 T114a2 in the map garrison's army of `player`'s open exchange (its commands).
    pub(crate) fn stack_at(&self, player: PlayerId, at: ArmySlot) -> Option<ArmyStack> {
        let army = match at.army {
            ArmyRef::Hero(hero) => self
                .adventure
                .hero(hero)
                .or_else(|| self.adventure.garrisoned(hero).map(|(_, h)| h))
                .map(|h| &h.army[..]),
            ArmyRef::Group => self.army_dialog(player).map(|(_, group)| group),
            ArmyRef::Garrison(town) => self
                .adventure
                .map()
                .town_object(town)
                .and_then(|index| self.adventure.town_garrison(index)),
            ArmyRef::MapGarrison => self.exchange(player).map(|open| {
                self.adventure
                    .garrison_army(super::object_index(open.garrison))
            }),
        };
        army.and_then(|army| army.iter().find(|s| s.slot == at.slot))
            .copied()
    }

    /// The details of `player`'s hero `hero` on the map, since E09 T28a or in a town's garrison
    /// (its own management, TWN-ROW-001).
    pub(crate) fn own_details(
        &self,
        player: PlayerId,
        hero: HeroId,
    ) -> Result<&HeroDetails, ManageError> {
        // Every hero on the map or in a garrison has its details in the store (GAM-HER-001).
        self.adventure
            .hero(hero)
            .or_else(|| self.adventure.garrisoned(hero).map(|(_, h)| h))
            .filter(|h| h.owner == player)
            .and(self.hero(hero))
            .ok_or(ManageError::NotYourHero(hero))
    }

    /// Applies `changes` to the meeting's ally's hero `ally`, checked in order by `h3-heroes`,
    /// each told to its owner as its own and to `player`, the visitor's owner, whose meeting shows
    /// it (GAM-TEM-003; E10 T3b1). Out of line.
    #[cold]
    #[inline(never)]
    fn change_ally<S: Sink>(
        &mut self,
        core: &Ruleset,
        (player, ally): (PlayerId, HeroId),
        changes: Vec<HeroChange>,
        sink: &mut S,
    ) {
        let owner = self.adventure.hero(ally).map(|on| on.owner);
        for change in changes {
            self.change_hero_untested(core, ally, owner, change, sink);
            sink.emit(GameEvent::HeroChanged {
                player,
                hero: ally,
                change,
            });
        }
    }

    /// Applies `changes` to `hero`, checked in order by `h3-heroes`, each told to `player`: the
    /// hero screen's and a meeting's, which test no goal (E10 T10b1b: `hero_give_artifact`'s
    /// third argument clear).
    fn change_all<S: Sink>(
        &mut self,
        core: &Ruleset,
        player: PlayerId,
        hero: HeroId,
        changes: Vec<HeroChange>,
        sink: &mut S,
    ) {
        for change in changes {
            self.change_hero_untested(core, hero, Some(player), change, sink);
        }
    }
}

impl Together {
    /// Whether the open meeting, army dialog or exchange holds `hero` (E08 T51b); any outside a
    /// decision.
    pub(crate) fn holds(self, hero: HeroId) -> bool {
        match self {
            Self::Alone => true,
            Self::Meeting(held) => held.contains(&hero),
            Self::Dialog(held) | Self::Exchange { hero: held, .. } => held == hero,
        }
    }

    /// Checks that a command may name the heroes `from` and `to` (E08 T51b), each one's owner
    /// checked after: one hero always (since E24 M6 T9 also beside an open decision that does not
    /// hold it, the hero screen's own), two any outside a decision, else only two the open
    /// decision holds.
    ///
    /// # Errors
    ///
    /// `DecisionOpen` for two of which it does not hold one.
    pub(crate) fn admits_heroes(self, from: HeroId, to: HeroId) -> Result<(), GameCommandError> {
        if from == to || (self.holds(from) && self.holds(to)) {
            Ok(())
        } else {
            Err(GameCommandError::DecisionOpen)
        }
    }

    /// Checks that an army command's armies (`ArmyCommand::armies`) may meet (ADR-0017 point 6;
    /// E08 T51a, T51b): outside a decision one hero's army (the group alone is `NoGroup`, two
    /// armies `NotTogether`, since E08 T114a2 a map garrison alone `NotTogether` too); in a
    /// meeting its two heroes' (the group is `NoGroup`); in an army dialog its hero's and the
    /// group; in an exchange (GAM-DEC-009, E08 T114a2) its hero's and its stationary army (the
    /// group is `NoGroup`); a map garrison in another open decision is `DecisionOpen`; then, of a
    /// command between two armies, that the open decision holds each hero named ([`Self::holds`]):
    /// one hero's army alone is any of the player's (E24 M6 T9).
    ///
    /// # Errors
    ///
    /// `Manage(Army(NoGroup))`, `Manage(NotTogether)` or `DecisionOpen`.
    // rule: GAM-MAN-001, GAM-DEC-009
    pub(crate) fn admits(
        self,
        (from, to): (ArmyRef, Option<ArmyRef>),
    ) -> Result<(), GameCommandError> {
        let manage = GameCommandError::Manage;
        let no_group = manage(ManageError::Army(ArmyCommandError::NoGroup));
        let error = match (self, (from, to)) {
            // E09 T8b2b: a town's garrison is not managed before the town screen.
            (_, (ArmyRef::Garrison(town), _) | (_, Some(ArmyRef::Garrison(town)))) => {
                Some(manage(ManageError::Army(ArmyCommandError::Garrison(town))))
            }
            // E08 T114a2: a map garrison only in its own exchange.
            (_, (ArmyRef::MapGarrison, _) | (_, Some(ArmyRef::MapGarrison))) => {
                self.stationary((from, to))
            }
            (Self::Alone, (ArmyRef::Hero(_), None)) | (Self::Dialog(_), _) => None,
            (Self::Alone, (_, Some(_))) => Some(manage(ManageError::NotTogether)),
            (
                Self::Alone | Self::Meeting(_) | Self::Exchange { .. },
                (ArmyRef::Group, _) | (_, Some(ArmyRef::Group)),
            ) => Some(no_group),
            (Self::Meeting(_) | Self::Exchange { .. }, _) => None,
        };
        error.map_or(Ok(()), Err)?;
        // What the decision does not hold: a hero, the others refused or held above.
        let apart = |army| matches!(army, ArmyRef::Hero(hero) if !self.holds(hero));
        if to.is_some_and(|to| apart(from) || apart(to)) {
            return Err(GameCommandError::DecisionOpen);
        }
        Ok(())
    }

    /// [`Self::admits`]' refusal of a command naming the open exchange's map garrison (E08
    /// T114a2; GAM-DEC-009): without an exchange `NotTogether` outside a decision and
    /// `DecisionOpen` in any other; in the exchange, which holds it, the group is `NoGroup`. Out
    /// of line: no other command meets it.
    #[cold]
    #[inline(never)]
    fn stationary(self, (from, to): (ArmyRef, Option<ArmyRef>)) -> Option<GameCommandError> {
        match self {
            Self::Alone => Some(GameCommandError::Manage(ManageError::NotTogether)),
            Self::Exchange { .. } => (from == ArmyRef::Group || to == Some(ArmyRef::Group))
                .then_some(GameCommandError::Manage(ManageError::Army(
                    ArmyCommandError::NoGroup,
                ))),
            Self::Meeting(_) | Self::Dialog(_) => Some(GameCommandError::DecisionOpen),
        }
    }
}

/// The views of the town whose garrison `command` names, if any, by every player that sees it
/// before the command (TWN-ROW-001; E09 T28a, design §52: the upper bar's change told to the
/// town's viewers at their level, [`crate::town::Told::tell`] after it); since E09 T28b2 also of
/// the town whose garrison hero's army it names, the upper bar the town's views show
/// (TWN-VEW-002). Nothing for a command naming none or a sink that keeps nothing.
fn town_told<S: Sink>(
    state: &GameState,
    rules: &GameRuleset,
    command: &ArmyCommand,
) -> crate::town::Told {
    if !S::RECORDS {
        return crate::town::Told::default();
    }
    let (from, to) = command.armies();
    let adventure = state.adventure();
    let named = [Some(from), to]
        .into_iter()
        .flatten()
        .find_map(|army| match army {
            ArmyRef::Garrison(town) => Some(town),
            ArmyRef::Hero(hero) => adventure.garrisoned(hero).map(|(town, _)| town),
            _ => None,
        });
    crate::town::Told::before::<S>(state, rules, named.as_slice(), &[])
}

/// The views of `garrison`, the open exchange's map garrison by its object index, when `command`
/// names it, by every player before the command (ADV-GAR-006; E08 T114b): an exchange's command
/// changes the garrison's army, which its viewers see by their levels ([`garrisons::Told::tell`]
/// after it). Nothing for a command naming none or a sink that keeps nothing.
fn garrison_told<S: Sink>(
    state: &GameState,
    rules: &GameRuleset,
    (command, garrison): (&ArmyCommand, Option<usize>),
) -> garrisons::Told {
    let (from, to) = command.armies();
    let named =
        garrison.filter(|_| from == ArmyRef::MapGarrison || to == Some(ArmyRef::MapGarrison));
    garrisons::Told::before::<S>(state, rules, named.as_slice(), &[])
}
