//! What a screen shows while its player holds an artifact on the mouse's cursor (GAM-HER-004,
//! HER-ART-001, -005; E24 M6 T3c2a, T4b2b and T9, `docs/epics/E24-design-m6.md` §6.12, §6.18,
//! §6.61): the original takes a picked-up artifact off its hero (`hero_remove_artifact` 0x4E2BD0),
//! draws the hero without it, lights the positions that take it (`hero_can_replace_artifact`
//! 0x4E2840), refuses a backpack with a box (`hero_give_backpack_artifact` 0x4E2F90) and gives it
//! back at the close (`hero_give_artifact` 0x4E3070). The engine's moves stay whole, so the held
//! artifact is the client's and this a read of the game as if it were off its hero
//! ([`GameState::artifact_off`]): it changes nothing. Until T9 the map client derived it of the state
//! it held; a server's client holds none.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{
    ArtifactInstance, ArtifactMove, ArtifactPlace, HeroChange, HeroDetails, MoveError, Position,
    apply_change, assemble_changes, check_change, check_move, disassemble_changes, first_position,
    move_changes,
};

use h3_kernel::order::sort_by_unique_key;

use crate::facts::{HeroFacts, hero_facts_of, own_facts};
use crate::{BookSpell, GameRuleset, GameState, Manage};

/// The most commands a held artifact's read plays after its drop ([`held_artifact`]): its window's
/// one drop and the combinations its player builds and takes apart there meanwhile.
pub const MOST_AFTER: usize = 16;

/// An artifact held off a hero of the player's, as dropped on a hero ([`held_artifact`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HeldArtifact {
    /// The details of the hero it is off, without it, and of each other hero the commands after its
    /// drop change, as they would stand, by hero.
    pub details: Vec<(HeroId, HeroDetails)>,
    /// The facts without it (GAM-HER-004) of each hero the player sees them of, its own and its
    /// open meeting's ally's, that are other than now, by hero.
    pub facts: Vec<(HeroId, HeroFacts)>,
    /// The positions of the hero dropped on that take it (HER-ART-001, -005), what one holds going
    /// back to its place, ascending.
    pub takes: Vec<Position>,
    /// The positions of the player's own hero dropped on that take it by two moves alone, ascending.
    pub lifts: Vec<HeldLift>,
    /// Why the backpack of the hero dropped on refuses it, if it does.
    pub refusal: Option<HeldRefusal>,
    /// Where it goes when it is given to the hero dropped on: its first position that takes it,
    /// else its backpack's end.
    pub back: ArtifactPlace,
}

/// A position that takes a held artifact by two moves: what it holds, a combination, does not go
/// back to the held one's place ([`MoveError::CannotReturn`]: the parts of its other positions stay
/// worn there), so it goes to a backpack's end first. The original asks only whether the held one
/// goes on and leaves the other on the cursor (`swap_worn_click` 0x5AF7E3 to 0x5AF951; E24 M6 T9,
/// design note `docs/epics/E24-design-m6.md` §6.57).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldLift {
    /// The position.
    pub at: Position,
    /// Whose backpack takes what it holds, at that backpack's end: the hero's dropped on, else the
    /// one's it is held off. None when both are full: what the position holds has no place then
    /// but on the cursor, and the drop waits for its own (MCL-Q264 (a), §6.66:
    /// [`held_artifact`]'s `after`).
    pub to: Option<(HeroId, usize)>,
}

/// Why a backpack refuses a held artifact (`backpack_refusal_text` 0x4E2ED0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldRefusal {
    /// It carries its most.
    Full,
    /// It carries no such artifact: a war machine.
    Large,
}

/// The artifact at `place` of `player`'s hero `off` as if it were off it, dropped on hero `onto`:
/// `off` itself, another of the player's, or its open meeting's ally's hero (GAM-TEM-003). None for
/// an `off` that is not the player's or holds nothing there, and for another `onto`.
///
/// With commands `after` it (E24 M6 T9, MCL-Q264 (a), §6.66), which wait for its drop: a drop made
/// onto it while it had no other place ([`HeldLift::to`] none), then what its player built or took
/// apart in the window since. The heroes are shown with them made, it off, as the original's
/// already are; a place takes it when the engine takes the move there and then each of them. The
/// player's own heroes alone, an artifact's move, an assembly or a disassembly each, at most
/// [`MOST_AFTER`]; none for any other, and for one the engine would refuse.
#[must_use]
pub fn held_artifact(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (off, place): (HeroId, ArtifactPlace),
    onto: HeroId,
    after: &[Manage],
) -> Option<HeldArtifact> {
    if !after.is_empty() {
        return held_over(state, rules, player, (off, place), onto, after);
    }
    let source = state.own_details(player, off).ok()?;
    let met = state.meeting_ally_of(player);
    let shown = state.own_details(player, onto).is_ok() || met == Some(onto);
    let target = state.hero(onto).filter(|_| shown)?;
    let copy = state.artifact_off(rules, off, place)?;
    let core = rules.core();
    let other = (off != onto).then_some(target);
    let goes = |to: ArtifactPlace| {
        let moved = ArtifactMove { from: place, to };
        check_move(source, other, core, moved).is_ok()
    };
    let takes = (0..target.worn.len())
        .map(Position)
        .filter(|&at| goes(ArtifactPlace::Worn(at)))
        .collect();
    // rule: HER-ART-005
    let lift = |at: Position| {
        let to = ArtifactPlace::Worn(at);
        let moved = ArtifactMove { from: place, to };
        let refused = check_move(source, other, core, moved).err();
        let mut bags = [(onto, None, target), (off, Some(source), source)].into_iter();
        let bag = |(bag, receiver, details): (_, _, &HeroDetails)| {
            let index = details.backpack.len();
            let first = ArtifactMove {
                from: to,
                to: ArtifactPlace::Backpack(index),
            };
            check_move(target, receiver, core, first)
                .is_ok()
                .then_some((bag, index))
        };
        matches!(refused, Some(MoveError::CannotReturn(_))).then(|| HeldLift {
            at,
            to: bags.find_map(bag),
        })
    };
    // Off the player's own hero alone: an ally's gives nothing (GAM-TEM-003).
    let lifts = (0..target.worn.len())
        .filter(|_| met != Some(onto))
        .filter_map(|at| lift(Position(at)))
        .collect();
    // Back into its own backpack it always goes; else full first, then what no backpack carries.
    let own = off == onto && matches!(place, ArtifactPlace::Backpack(_));
    let refusal = refusal(rules, target, |end| own || goes(end)).filter(|_| !own);
    let held = artifact_at(source, place);
    // Both are in the store: `own_details` and `artifact_off` found them.
    let without = copy.hero(onto).unwrap_or(target);
    let first = held.and_then(|held| first_position(without, core, held.artifact));
    let back = first.map_or(
        ArtifactPlace::Backpack(without.backpack.len()),
        ArtifactPlace::Worn,
    );
    Some(HeldArtifact {
        details: vec![(off, copy.hero(off).unwrap_or(source).clone())],
        facts: changed_facts(state, &copy, rules, player),
        takes,
        lifts,
        refusal,
        back,
    })
}

/// [`held_artifact`] with commands `after` its drop: each place tried on the heroes as they are
/// (its move, then the commands in order), the heroes shown with it off and the commands made.
// rule: HER-ART-005
fn held_over(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (off, place): (HeroId, ArtifactPlace),
    onto: HeroId,
    after: &[Manage],
) -> Option<HeldArtifact> {
    if after.len() > MOST_AFTER {
        return None;
    }
    let core = rules.core();
    let named = after.iter().flat_map(|command| match *command {
        Manage::Artifact { from, to } => [Some(from.0), Some(to.0)],
        Manage::Assemble { hero, .. } | Manage::Disassemble { hero, .. } => [Some(hero), None],
        // Refused below (`Standing::make`).
        _ => [None, None],
    });
    let named: BTreeSet<HeroId> = named.flatten().chain([off, onto]).collect();
    let own = |hero| Some((hero, state.own_details(player, hero).ok()?.clone()));
    let now = Standing(named.into_iter().map(own).collect::<Option<_>>()?);
    let mut shown = now.clone();
    let held = artifact_at(shown.hero(off)?, place)?;
    let left = HeroChange::RemoveArtifact(place);
    check_change(shown.hero(off)?, core, left).ok()?;
    shown.change(core, off, vec![left])?;
    after.iter().try_for_each(|c| shown.make(core, c))?;
    let goes = |to: ArtifactPlace| {
        let (from, to) = ((off, place), (onto, to));
        let mut made = now.clone();
        (core::iter::once(&Manage::Artifact { from, to }).chain(after))
            .try_for_each(|command| made.make(core, command))
            .is_some()
    };
    let target = shown.hero(onto)?;
    let takes: Vec<Position> = (0..target.worn.len())
        .map(Position)
        .filter(|&at| goes(ArtifactPlace::Worn(at)))
        .collect();
    let back = first_position(target, core, held.artifact)
        .filter(|at| takes.contains(at))
        .map_or(
            ArtifactPlace::Backpack(target.backpack.len()),
            ArtifactPlace::Worn,
        );
    let refusal = refusal(rules, target, goes);
    let copy = state.with_heroes(shown.0.iter().cloned());
    let changed = |(hero, details): &(HeroId, HeroDetails)| now.hero(*hero) != Some(details);
    Some(HeldArtifact {
        facts: changed_facts(state, &copy, rules, player),
        takes,
        lifts: Vec::new(),
        refusal,
        back,
        details: shown.0.into_iter().filter(changed).collect(),
    })
}

/// Heroes of a player's as a window's commands would leave them, by hero.
#[derive(Clone)]
struct Standing(Vec<(HeroId, HeroDetails)>);

impl Standing {
    /// The hero `hero`, if it is one of them.
    fn hero(&self, hero: HeroId) -> Option<&HeroDetails> {
        let found = self.0.iter().find(|(id, _)| *id == hero);
        found.map(|(_, details)| details)
    }

    /// `changes`, checked, made of `hero`.
    fn change(&mut self, core: &Ruleset, hero: HeroId, changes: Vec<HeroChange>) -> Option<()> {
        let (_, details) = self.0.iter_mut().find(|(id, _)| *id == hero)?;
        for change in changes {
            apply_change(details, core, change);
        }
        Some(())
    }

    /// `command`, an artifact's move, an assembly or a disassembly, as the game makes it of them;
    /// none for any other and for one it refuses.
    fn make(&mut self, core: &Ruleset, command: &Manage) -> Option<()> {
        match *command {
            Manage::Artifact { from, to } => {
                let receiver = self.hero(to.0)?;
                let other = (from.0 != to.0).then_some(receiver);
                let moved = ArtifactMove {
                    from: from.1,
                    to: to.1,
                };
                let changes = move_changes(self.hero(from.0)?, other, core, moved).ok()?;
                self.change(core, from.0, changes.from)?;
                self.change(core, to.0, changes.to)
            }
            Manage::Assemble { hero, at } => {
                let changes = assemble_changes(self.hero(hero)?, core, at).ok()?;
                self.change(core, hero, changes)
            }
            Manage::Disassemble { hero, at } => {
                let changes = disassemble_changes(self.hero(hero)?, core, at).ok()?;
                self.change(core, hero, changes)
            }
            _ => None,
        }
    }
}

/// The artifact at `place` of `details`, if there is one.
fn artifact_at(details: &HeroDetails, place: ArtifactPlace) -> Option<ArtifactInstance> {
    match place {
        ArtifactPlace::Worn(at) => details.worn.get(at.0).copied().flatten(),
        ArtifactPlace::Backpack(at) => details.backpack.get(at).copied(),
    }
}

/// Why the backpack of `target` refuses an artifact that `goes` to its end or not: full first,
/// then what no backpack carries.
fn refusal(
    rules: &GameRuleset,
    target: &HeroDetails,
    goes: impl Fn(ArtifactPlace) -> bool,
) -> Option<HeldRefusal> {
    let most = (rules.core().hero_params()).map_or(0, |params| usize::from(params.backpack));
    if target.backpack.len() >= most {
        Some(HeldRefusal::Full)
    } else {
        let end = ArtifactPlace::Backpack(target.backpack.len());
        (!goes(end)).then_some(HeldRefusal::Large)
    }
}

/// The facts of `copy` other than `state`'s that `player` sees: its own heroes' and its open
/// meeting's ally's, by hero.
fn changed_facts(
    state: &GameState,
    copy: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Vec<(HeroId, HeroFacts)> {
    let met = state.meeting_ally_of(player);
    let facts = |state: &GameState| {
        let mut facts = own_facts(state, rules, player);
        let of = |hero| hero_facts_of(state, rules, hero).map(|facts| (hero, facts));
        facts.extend(met.and_then(of));
        facts
    };
    let now = facts(state);
    (facts(copy).into_iter())
        .filter(|fact| !now.contains(fact))
        .collect()
}

/// What the other player of a trade is shown of the acting player's hero while an artifact of it is
/// on that player's cursor ([`trade_held`]).
#[derive(Debug, Clone, PartialEq)]
pub struct TradeHeld {
    /// The hero.
    pub hero: HeroId,
    /// Its details without the artifact.
    pub details: HeroDetails,
    /// Its facts without it, as the other player has them of it (GAM-TEM-003).
    pub facts: Option<HeroFacts>,
}

/// The hero of `player`'s open trade (GAM-TEM-005) as if the artifact at `place` were off it, for
/// the trade's other player: the original takes a picked-up artifact off the hero at once and sends
/// the hero's record so after the press (`swap_worn_click` 0x5AF590, `swap_backpack_click` 0x5AF990;
/// `swap_network_sync` 0x5AFBF0). None without a trade, while the other player acts and for a place
/// that holds nothing. A read: the game keeps the artifact where it is.
// rule: GAM-TEM-005
#[must_use]
pub fn trade_held(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    place: ArtifactPlace,
) -> Option<TradeHeld> {
    let trade = state.trade(player).filter(|trade| trade.acts() == player)?;
    let hero = trade.own(player);
    let copy = state.artifact_off(rules, hero, place)?;
    copy.hero(hero).map(|details| TradeHeld {
        hero,
        details: details.clone(),
        facts: hero_facts_of(&copy, rules, hero),
    })
}

/// The spells in the book of `player`'s hero `hero` ([`GameState::book_spells`], GAM-SPL-002) with
/// its artifacts as a window of the player's holds them (GAM-HER-004; E24 M6 T9): each of `moved` off
/// its place there and on the worn position it names, or off the hero. The original's Altar takes
/// an artifact off its hero as it is picked up (`hero_remove_artifact` 0x4E2BD0) and puts it on at its
/// drop, so the hero's book opened over the window (`altar_worn_click` 0x5632A0) lists what it wears
/// then; the engine moves nothing before the Altar is left. None for a hero whose book the player may
/// not open, more places than the hero has artifacts, one that holds none or is named twice, and a
/// position that does not take its artifact. A read: nothing changes.
// rule: GAM-SPL-002, GAM-HER-004
#[must_use]
pub fn book_with(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    hero: HeroId,
    moved: &[(ArtifactPlace, Option<Position>)],
) -> Option<Vec<BookSpell>> {
    if moved.is_empty() {
        return state.book_spells(rules, player, hero);
    }
    let details = state.own_details(player, hero).ok()?;
    let artifact = |place| artifact_at(details, place);
    if moved.len() > details.worn.len() + details.backpack.len() {
        return None;
    }
    // Off, the backpack's last first, so that each place is still the one named.
    let mut off: Vec<ArtifactPlace> = moved.iter().map(|&(from, _)| from).collect();
    let last = |place: &ArtifactPlace| match *place {
        ArtifactPlace::Worn(at) => (false, usize::MAX - at.0),
        ArtifactPlace::Backpack(at) => (true, usize::MAX - at),
    };
    // One named twice: no such arrangement.
    sort_by_unique_key(&mut off, last).ok()?;
    let changes = (off
        .into_iter()
        .map(|place| Some(HeroChange::RemoveArtifact(place))))
    .chain(moved.iter().filter_map(|&(from, to)| {
        to.map(|at| {
            artifact(from).map(|artifact| HeroChange::PlaceArtifact {
                artifact,
                at: ArtifactPlace::Worn(at),
            })
        })
    }))
    .collect::<Option<Vec<_>>>()?;
    state
        .hero_changed(rules, hero, &changes)?
        .book_spells(rules, player, hero)
}
