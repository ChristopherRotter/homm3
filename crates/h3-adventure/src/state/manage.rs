//! A player's management of its heroes on the map (ADR-0016 point 3; E08 T50, increment 6's design
//! note §7 in `E08-log.md`): the army commands ([`crate::ArmyCommand`], planned by `crate::army`),
//! the split's range, the formation and the tactics flag. The game routes them and checks the turn
//! and the decision that allows two armies together (a meeting's, an army dialog's, since E08
//! T114a2 a map garrison's exchange; ADR-0017 points 1 and 6, T51b; since E09 T28a a town's two
//! bars, TWN-ROW-001); here each hero named must be the player's on the map or, since E09 T28a, in
//! a town's garrison (since E10 T3b1 a command's target also an ally's on the map, GAM-TEM-003;
//! since E12 T41 its source too in the original computer's meeting, `ADV-QUIRK-90`: [`Beside`]),
//! the group and the exchange's garrison must be given, a town's garrison an own town's without a
//! garrison hero, and each army's bar owner decides what may leave and enter it (the one owner
//! rule, ADV-GAR-003, D-61).

use alloc::vec::Vec;
use core::ops::RangeInclusive;

use h3_content::{CreatureTypeId, Formation};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};

use super::{AdventureState, HeroOnMap};
use crate::army::{self, ArmyCommand, ArmyCommandError, ArmyRef, ArmySlot, Beside};
use crate::ruleset::AdventureRuleset;

/// An army a command names, found: a hero's by its index among the heroes, the group, or since E08
/// T114a2 a map garrison's by its object index, with whether its **bar owner** is the acting
/// player (the one owner rule, ADV-GAR-003; increment 12's design note §13: a stack leaves only
/// an own bar, and enters another's, nobody's included, only into an empty slot). The flag rides
/// in the garrison's variant, so the enum keeps its size (`bench-check`, manage-army-12). Since
/// E09 T28a a town's garrison hero by its place among the towns' ([`Self::TownHero`]) and an own
/// town's garrison by its object index ([`Self::Town`], TWN-ROW-001: its town's owner's bar).
/// Since E10 T3b1 an ally's hero on the map by its index among the heroes ([`Self::Ally`],
/// GAM-TEM-003: its owner's bar, named only as a command's target, so the one owner rule makes
/// every command onto it a gift into an empty slot). Since E24 M7 T4d2 (MCL-Q307, the user,
/// `cross-lane`) an ally's town's upper bar the same way, at its town screen by its visitor: its
/// garrison by the town's object index ([`Self::AllyTown`]) or its garrison hero by its place
/// among the towns' garrison heroes ([`Self::AllyTownHero`]). Since E12 T41 the ally's hero of the
/// original computer's open meeting ([`Beside::Ally`]) by its index among the heroes
/// ([`Self::Taken`], GAM-TEM-003, `ADV-QUIRK-90`: its bar counts as the acting player's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Hero(usize),
    Group,
    MapGarrison { index: usize, own: bool },
    TownHero(usize),
    Town(usize),
    Ally(usize),
    AllyTown(usize),
    AllyTownHero(usize),
    Taken(usize),
}

impl Held {
    /// Whether the army's last stack never leaves it (ADV-ARM-002): a hero's, a garrison hero's
    /// too (TWN-ROW-001: the original's 0x5C7436); the group and a stationary army, a town's
    /// garrison among them, may be emptied (increment 12's design note §13).
    const fn keeps_last(self) -> bool {
        matches!(
            self,
            Self::Hero(_)
                | Self::TownHero(_)
                | Self::Ally(_)
                | Self::AllyTownHero(_)
                | Self::Taken(_)
        )
    }

    /// Whether the army's bar owner is the acting player: a hero's (its owner, the player's) and
    /// the group (its dialog's owner, the player) always; a map garrison's as found; a garrison
    /// hero's (its owner, the player) and an own town's garrison (its town's owner, the player:
    /// another's is not named, [`ArmyCommandError::Garrison`]) always; an ally's hero's never
    /// (E10 T3b1, its owner's), nor since E24 M7 T4d2 an ally's town's upper bar (its owner's);
    /// since E12 T41 an ally's hero's that a computer's meeting takes from always.
    const fn own(self) -> bool {
        match self {
            Self::Hero(_) | Self::Group | Self::TownHero(_) | Self::Town(_) | Self::Taken(_) => {
                true
            }
            Self::MapGarrison { own, .. } => own,
            Self::Ally(_) | Self::AllyTown(_) | Self::AllyTownHero(_) => false,
        }
    }
}

impl AdventureState {
    /// The index of `player`'s hero `id` on the map.
    fn own_hero(&self, player: PlayerId, id: HeroId) -> Result<usize, ArmyCommandError> {
        self.heroes
            .binary_search_by_key(&id, |h| h.id)
            .ok()
            .filter(|&index| self.heroes[index].owner == player)
            .ok_or(ArmyCommandError::NotYourHero(id))
    }

    /// The army `army` of `player`, with whether its bar owner is `player` (ADV-GAR-003,
    /// [`Held::own`]): its hero's (its owner's, the player's), or the group when one is open (its
    /// dialog's owner's, the player's); the exchange's map garrison when one is given (E08 T114a2), its
    /// owner's when removable and nobody's when not (the original passes −1, survey
    /// `E08-garrisons-bonuses.md` §6); since E09 T28a a hero not on the map found among the
    /// towns' garrison heroes ([`Self::town_hero_held`]) and a town's garrison, its town's owner's
    /// bar, when the player owns the town and no garrison hero stands there (TWN-ROW-001: with one
    /// the upper bar is the hero's army; another's town's is not managed).
    // rule: ADV-GAR-003, TWN-ROW-001
    #[inline]
    fn held(
        &self,
        player: PlayerId,
        army: ArmyRef,
        beside: Beside<&[ArmyStack]>,
    ) -> Result<Held, ArmyCommandError> {
        match army {
            ArmyRef::Hero(id) => match self.own_hero(player, id) {
                Ok(index) => Ok(Held::Hero(index)),
                Err(error) => self.town_hero_held(player, id, error),
            },
            ArmyRef::Group => match beside {
                Beside::Group(_) => Ok(Held::Group),
                _ => Err(ArmyCommandError::NoGroup),
            },
            ArmyRef::Garrison(town) => self.town_held(player, town),
            ArmyRef::MapGarrison => self.map_garrison(player, beside),
        }
    }

    /// The army `army` named as a command's target by `player` ([`Self::held`]), or since E10
    /// T3b1 an ally's hero on the map, its owner's bar (GAM-TEM-003: a meeting's gift, the game
    /// holding the meeting; [`Self::ally_held`]), since E12 T41 the player's when it is `taken`.
    // rule: GAM-TEM-003
    #[inline]
    fn held_target(
        &self,
        player: PlayerId,
        army: ArmyRef,
        beside: Beside<&[ArmyStack]>,
    ) -> Result<Held, ArmyCommandError> {
        self.held(player, army, beside)
            .or_else(|error| self.ally_held(player, (army, beside.ally()), error))
    }

    /// The army `army` named as a command's source by `player` when [`Self::held`] refused it with
    /// `error` (E12 T41): the ally's hero `taken` of the original computer's open meeting
    /// ([`Beside::Ally`], GAM-TEM-003, `ADV-QUIRK-90`), its bar the player's; `error` for any
    /// other army. Out of line: only such a meeting meets it.
    // rule: GAM-TEM-003, ADV-GAR-003
    #[cold]
    #[inline(never)]
    fn taken_held(
        &self,
        player: PlayerId,
        (army, taken): (ArmyRef, Option<HeroId>),
        error: ArmyCommandError,
    ) -> Result<Held, ArmyCommandError> {
        self.ally_held(player, (army, taken), error)
            .ok()
            .filter(|held| matches!(held, Held::Taken(_)))
            .ok_or(error)
    }

    /// [`Self::held_target`]'s ally's hero (E10 T3b1): a hero on the map of `player`'s team but
    /// not its own; since E24 M7 T4d2 (MCL-Q307: the original's `town_garrison_hover` 0x5C7400
    /// offers a move or split into an empty slot of another owner's bar, testing no owner on that
    /// path) an ally's town's upper bar, its garrison hero's army or, with none, its garrison (the
    /// game admits it only with the town's visitor, the player's: TWN-ROW-001's bars); since E12
    /// T41 the ally's hero `taken` as the player's own ([`Held::Taken`]); `error`
    /// for any other army; out of line, so a hero's lookup stays as small as before.
    // rule: GAM-TEM-003, ADV-GAR-003, TWN-ROW-001
    #[cold]
    #[inline(never)]
    fn ally_held(
        &self,
        player: PlayerId,
        (army, taken): (ArmyRef, Option<HeroId>),
        error: ArmyCommandError,
    ) -> Result<Held, ArmyCommandError> {
        let held = if matches!(army, ArmyRef::Hero(id) if taken == Some(id)) {
            Held::Taken
        } else {
            Held::Ally
        };
        let ally = |owner: PlayerId| owner != player && self.allied(owner, player);
        match army {
            ArmyRef::Hero(id) => self
                .heroes
                .binary_search_by_key(&id, |h| h.id)
                .ok()
                .filter(|&index| ally(self.heroes[index].owner))
                .map(held)
                .or_else(|| {
                    self.town_heroes()
                        .iter()
                        .position(|(_, on)| on.id == id && ally(on.owner))
                        .map(Held::AllyTownHero)
                })
                .ok_or(error),
            ArmyRef::Garrison(town) => self
                .map()
                .town_object(town)
                .filter(|&index| {
                    self.owner(index).is_some_and(ally) && self.town_hero(town).is_none()
                })
                .map(Held::AllyTown)
                .ok_or(error),
            ArmyRef::Group | ArmyRef::MapGarrison => Err(error),
        }
    }

    /// [`Self::held`]'s garrison hero `id` of `player`, `error` when it is none (E09 T28a): out of
    /// line, so a hero's lookup on the map stays as small as before.
    #[cold]
    #[inline(never)]
    fn town_hero_held(
        &self,
        player: PlayerId,
        id: HeroId,
        error: ArmyCommandError,
    ) -> Result<Held, ArmyCommandError> {
        self.own_town_hero(player, id)
            .map(Held::TownHero)
            .ok_or(error)
    }

    /// [`Self::held`]'s garrison of `town` (TWN-ROW-001; E09 T28a): its object index when
    /// `player` owns the town and no garrison hero stands there; out of line.
    #[cold]
    #[inline(never)]
    fn town_held(&self, player: PlayerId, town: TownId) -> Result<Held, ArmyCommandError> {
        self.map()
            .town_object(town)
            .filter(|&index| self.owner(index) == Some(player) && self.town_hero(town).is_none())
            .map(Held::Town)
            .ok_or(ArmyCommandError::Garrison(town))
    }

    /// [`Self::held`]'s map garrison of the open exchange, the one given (E08 T114a2; E12 T44):
    /// out of line, so a hero's lookup stays as small as before (`bench-check`, manage-army-12:
    /// +3.7 % inlined).
    #[cold]
    #[inline(never)]
    fn map_garrison(
        &self,
        player: PlayerId,
        beside: Beside<&[ArmyStack]>,
    ) -> Result<Held, ArmyCommandError> {
        let found = match beside {
            Beside::Garrison(index) => self.garrison_removable(index).map(|r| (index, r)),
            _ => None,
        };
        let (index, removable) = found.ok_or(ArmyCommandError::NoGarrison)?;
        let own = removable && self.owner(index) == Some(player);
        Ok(Held::MapGarrison { index, own })
    }

    /// The stacks of the army `held`, `group` being the open army dialog's: always inlined, a
    /// map garrison's read out of line (`bench-check`, manage-army-12: a hero's and the group's
    /// reads stay as before E08 T114a2).
    #[inline(always)]
    fn stacks<'a>(&'a self, held: Held, group: Option<&'a [ArmyStack]>) -> &'a [ArmyStack] {
        match held {
            Held::Hero(index) | Held::Ally(index) | Held::Taken(index) => &self.heroes[index].army,
            Held::Group => group.unwrap_or_default(),
            Held::MapGarrison { index, .. } => self.garrison_stacks(index),
            Held::TownHero(at) | Held::AllyTownHero(at) => self.town_hero_stacks(at),
            Held::Town(index) | Held::AllyTown(index) => self.town_stacks(index),
        }
    }

    /// The army of the garrison hero at `at` among the towns', for [`Self::stacks`]; out of line.
    #[cold]
    #[inline(never)]
    fn town_hero_stacks(&self, at: usize) -> &[ArmyStack] {
        self.town_heroes()
            .get(at)
            .map_or(&[], |(_, hero)| &hero.army[..])
    }

    /// The garrison of the town at object index `index`, for [`Self::stacks`]; out of line.
    #[cold]
    #[inline(never)]
    fn town_stacks(&self, index: usize) -> &[ArmyStack] {
        self.town_garrison(index).unwrap_or_default()
    }

    /// [`Self::garrison_army`] out of line, for [`Self::stacks`].
    #[cold]
    #[inline(never)]
    fn garrison_stacks(&self, index: usize) -> &[ArmyStack] {
        self.garrison_army(index)
    }

    /// The one owner rule's refusal of `command` on its armies `source` and `target` (ADV-GAR-003;
    /// E08 T114a2): a stack taken from a bar not the player's (`NotOwn`), or put onto a stack in
    /// such a bar (`OnlyEmpty`; a slot past the army's left to the plan's `NoSlot`), but for a
    /// merge onto an ally's hero's stack of the same creature (since E24 M6 T4b3b, GAM-TEM-003:
    /// the original's `swap_army_move` 0x5B0DA0 merges before its owner test; a map garrison's
    /// and an ally's town's bars take none, D-61). Asked only when a bar is not the player's (a
    /// map garrison's), out of line.
    #[cold]
    #[inline(never)]
    fn check_bar_owners(
        &self,
        command: &ArmyCommand,
        (source, target): (Held, Option<Held>),
        group: Option<&[ArmyStack]>,
    ) -> Result<(), ArmyCommandError> {
        if !source.own() {
            return Err(ArmyCommandError::NotOwn);
        }
        // A move onto an ally's hero's stack of the moved creature merges (E24 M6 T4b3b).
        let merges = |from: u8, onto: &ArmyStack| {
            matches!(target, Some(Held::Ally(_)))
                && matches!(command, ArmyCommand::Move { .. })
                && self
                    .stacks(source, group)
                    .iter()
                    .any(|s| s.slot == from && s.creature == onto.creature)
        };
        match (target, command.slots()) {
            (Some(held), (from, Some(to)))
                if !held.own()
                    && self
                        .stacks(held, group)
                        .iter()
                        .find(|s| s.slot == to.slot)
                        .is_some_and(|onto| !merges(from.slot, onto)) =>
            {
                Err(ArmyCommandError::OnlyEmpty)
            }
            _ => Ok(()),
        }
    }

    /// Applies `player`'s army command (ADV-ARM-001 to -005, -007; E08 T50): each hero it names
    /// must be the player's on the map (since E10 T3b1 its target may be an ally's, a bar not the
    /// player's: GAM-TEM-003), and the group or the map garrison, if named, is `beside`'s, the
    /// open army dialog's or exchange's (the game holds it, GAM-DEC-004, GAM-DEC-009; E08 T114a2,
    /// E12 T44); since E12 T41 the ally's hero `beside` names (the
    /// original computer's meeting's, which the game holds: GAM-TEM-003, `ADV-QUIRK-90`) counts as
    /// the player's own but for a dismissal ([`ArmyCommandError::NotOwn`]); the one owner rule
    /// holds (ADV-GAR-003: [`ArmyCommandError::NotOwn`],
    /// [`ArmyCommandError::OnlyEmpty`]); the plan ([`crate::army`]) is checked whole, then the
    /// armies change, a map garrison's written as its army ([`Self::garrison_army`]). The game
    /// checks that the armies may meet (one hero's, a meeting's two, a hero's and its army
    /// dialog's group: T51b; a hero's and its exchange's garrison: T114a2) and tells the owner
    /// (T51a). Emits nothing.
    ///
    /// # Errors
    ///
    /// An [`ArmyCommandError`]; nothing changed.
    // rule: ADV-ARM-001, ADV-ARM-002, ADV-ARM-003, ADV-ARM-004, ADV-ARM-005, ADV-ARM-007
    // rule: ADV-GAR-003
    pub fn manage_army(
        &mut self,
        part: &AdventureRuleset,
        player: PlayerId,
        command: &ArmyCommand,
        beside: Beside<&mut Vec<ArmyStack>>,
    ) -> Result<(), ArmyCommandError> {
        let ((source, target), (source_army, target_army)) =
            self.plan_army(part, player, command, beside.as_stacks())?;
        let mut none = Vec::new();
        let group = beside.group().unwrap_or(&mut none);
        for (held, stacks) in core::iter::once((source, source_army)).chain(target.zip(target_army))
        {
            match held {
                Held::Hero(index) | Held::Ally(index) | Held::Taken(index) => {
                    self.heroes[index].army = stacks;
                }
                Held::Group => *group = stacks,
                Held::MapGarrison { index, .. } | Held::Town(index) | Held::AllyTown(index) => {
                    self.set_army_left(index, stacks);
                }
                Held::TownHero(at) | Held::AllyTownHero(at) => {
                    let hero = self.town_hero_at_mut(at);
                    hero.into_iter()
                        .for_each(|hero| hero.army.clone_from(&stacks));
                }
            }
        }
        Ok(())
    }

    /// The armies `command` names, found, the one owner rule checked (ADV-GAR-003; E08 T114a2:
    /// a stack taken only from an own bar, `NotOwn`; into another bar only onto an empty slot,
    /// `OnlyEmpty`, a slot beyond the army's left to the plan's `NoSlot`), and its plan
    /// ([`crate::army`]), checked whole; nothing changes.
    // rule: ADV-GAR-003
    fn plan_army(
        &self,
        part: &AdventureRuleset,
        player: PlayerId,
        command: &ArmyCommand,
        beside: Beside<&[ArmyStack]>,
    ) -> Result<((Held, Option<Held>), army::Plan), ArmyCommandError> {
        let group = beside.group();
        let (from, to) = command.armies();
        let source = match self.held(player, from, beside) {
            Ok(source) => source,
            Err(error) => {
                let source = self.taken_held(player, (from, beside.ally()), error)?;
                // An ally's stack is taken, never dismissed (E12 T41).
                if matches!(command, ArmyCommand::Dismiss { .. }) {
                    return Err(ArmyCommandError::NotOwn);
                }
                source
            }
        };
        let target = to
            .map(|to| self.held_target(player, to, beside))
            .transpose()?;
        if !source.own() || target.is_some_and(|held| !held.own()) {
            self.check_bar_owners(command, (source, target), group)?;
        }
        let rules = (part.params().army_slots(), part.params().max_stack_count());
        let plan = army::plan(
            command,
            (self.stacks(source, group), source.keeps_last()),
            target.map(|held| self.stacks(held, group)),
            rules,
        )?;
        Ok(((source, target), plan))
    }

    /// The army commands `player` may give on its army `from` but the splits (GAM-MAN-002; E08
    /// T51a, ADR-0017 point 6: listed per army, as a hero's moves are): each stack's moves, in
    /// slot order, onto every other slot of `from`, then, with `to`, onto every slot of `to` (a
    /// meeting's other hero, an army dialog's group: the game names them), then the dismissals,
    /// each as [`Self::manage_army`] would accept it with `beside` (the
    /// one owner rule included, ADV-GAR-003: none from a bar not the player's). None when `from`
    /// is not the player's (nor `beside`'s ally's hero) or is the group or the garrison and not
    /// given. A split's counts are [`Self::split_range`]'s.
    // rule: ADV-ARM-001, ADV-ARM-002, ADV-ARM-004, ADV-GAR-003
    pub fn army_commands(
        &self,
        part: &AdventureRuleset,
        player: PlayerId,
        (from, to): (ArmyRef, Option<ArmyRef>),
        beside: Beside<&[ArmyStack]>,
    ) -> Vec<ArmyCommand> {
        let slots = part.params().army_slots();
        let slot = |army, slot| ArmySlot { army, slot };
        let targets = core::iter::once(from).chain(to);
        let moves = (0..slots).flat_map(|source| {
            targets.clone().flat_map(move |army| {
                (0..slots).map(move |target| ArmyCommand::Move {
                    from: slot(from, source),
                    to: slot(army, target),
                })
            })
        });
        let dismissals = (0..slots).map(|at| ArmyCommand::Dismiss { at: slot(from, at) });
        moves
            .chain(dismissals)
            .filter(|command| self.plan_army(part, player, command, beside).is_ok())
            .collect()
    }

    /// The counts a split of `player`'s stack at `from` with `to` may leave in `to` (ADV-ARM-003,
    /// ADV-ARM-007; [`army::split_range`]), with `beside` as [`Self::manage_army`]'s: none when no
    /// split is possible (a hero not the player's, the group or the garrison not given, a slot
    /// beyond the army's or holding no stack at `from`, the same slot, another creature at `to`, a
    /// single creature; since E08 T114a2 a stack in a bar not the player's, or a stack at `to` in
    /// such a bar: the one owner rule, ADV-GAR-003). The game's query for a client
    /// (`h3_game::split_range`, E08 T51a).
    // rule: ADV-ARM-003, ADV-GAR-003
    pub fn split_range(
        &self,
        part: &AdventureRuleset,
        player: PlayerId,
        (from, to): (ArmySlot, ArmySlot),
        beside: Beside<&[ArmyStack]>,
    ) -> Option<RangeInclusive<u32>> {
        let most = part.params().max_stack_count();
        let group = beside.group();
        let source_army = self
            .held(player, from.army, beside)
            .or_else(|error| self.taken_held(player, (from.army, beside.ally()), error))
            .ok()?;
        let source = self
            .stacks(source_army, group)
            .iter()
            .find(|s| s.slot == from.slot)
            .copied()?;
        // A split onto its own slot, or onto another creature, is none; a slot beyond the
        // army's holds no stack.
        let target_army = self.held_target(player, to.army, beside).ok()?;
        let target = self
            .stacks(target_army, group)
            .iter()
            .find(|s| s.slot == to.slot)
            .copied();
        let same = from == to;
        let other = target.is_some_and(|t| t.creature != source.creature);
        let fits = to.slot < part.params().army_slots();
        // The one owner rule (ADV-GAR-003): from an own bar only, into another's only an empty
        // slot (a hero's and the group's bars are the player's).
        if !source_army.own() || (target.is_some() && !target_army.own()) {
            return None;
        }
        let range = army::split_range(source.count, target.map_or(0, |t| t.count), most);
        (!same && !other && fits && !range.is_empty()).then_some(range)
    }

    /// `player`'s hero `hero`, on the map or since E09 T28a in a town's garrison (TWN-ROW-001: a
    /// garrison hero's own management), to change.
    fn own_record_mut(
        &mut self,
        player: PlayerId,
        hero: HeroId,
    ) -> Result<&mut HeroOnMap, ArmyCommandError> {
        match self.own_hero(player, hero) {
            Ok(index) => Ok(&mut self.heroes[index]),
            Err(error) => {
                let at = self.own_town_hero(player, hero).ok_or(error)?;
                self.town_hero_at_mut(at).ok_or(error)
            }
        }
    }

    /// Sets `player`'s hero `hero`'s formation (ADV-ARM-006; E08 T50): at no cost, any number of
    /// times; since E09 T28a a garrison hero's too.
    ///
    /// # Errors
    ///
    /// [`ArmyCommandError::NotYourHero`]; nothing changed.
    // rule: ADV-ARM-006
    pub fn set_formation(
        &mut self,
        player: PlayerId,
        hero: HeroId,
        formation: Formation,
    ) -> Result<(), ArmyCommandError> {
        self.own_record_mut(player, hero)?.formation = formation;
        Ok(())
    }

    /// Sets `player`'s hero `hero`'s tactics flag (ADV-ARM-006; E08 T50): on, the hero takes the
    /// tactics phase its Tactics gives it; off, it denies the phase in the battles where it would
    /// get it (GAM-BAT-009, the game's, T51a). At no cost; since E09 T28a a garrison hero's too.
    ///
    /// # Errors
    ///
    /// [`ArmyCommandError::NotYourHero`]; nothing changed.
    // rule: ADV-ARM-006
    pub fn set_tactics(
        &mut self,
        player: PlayerId,
        hero: HeroId,
        on: bool,
    ) -> Result<(), ArmyCommandError> {
        self.own_record_mut(player, hero)?.tactics = on;
        Ok(())
    }

    /// Replaces the creature of the stack in `slot` of `hero`'s army, a hero on the map or a
    /// town's garrison hero, by `creature` (GAM-MAN-004, E12 T46: a hero's upgrade specialty away
    /// from a town; TWN-UPG-001, TWN-TRF-001: [`Self::transform_stack`]), the slot's type alone
    /// written as in the original's `creature_dialog` (0x4C6F19): the count kept, nothing merged,
    /// the army's last stack allowed. The game checked the hero, a stack in the slot and the
    /// creature for this state as it stands, and tells the slot returned (`StackChanged`); no
    /// adventure event.
    // rule: GAM-MAN-004
    pub fn turn_stack(&mut self, hero: HeroId, slot: u8, creature: CreatureTypeId) -> ArmySlot {
        // The checked hero and stack: none only defensively, so no branch.
        self.hero_or_held_mut(hero)
            .into_iter()
            .flat_map(|on| on.army.iter_mut())
            .filter(|stack| stack.slot == slot)
            .for_each(|stack| stack.creature = creature);
        ArmySlot {
            army: ArmyRef::Hero(hero),
            slot,
        }
    }
}
