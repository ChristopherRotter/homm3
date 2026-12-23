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
use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{
    ArtifactInstance, ArtifactMove, ArtifactPlace, HeldStep, HeroChange, HeroDetails, MoveError,
    Position, check_drop, check_move, first_position, held_changes,
};

use h3_kernel::order::sort_by_unique_key;

use crate::facts::{HeroFacts, hero_facts_of, own_facts};
use crate::{BookSpell, GameRuleset, GameState, MOST_HELD_STEPS};

/// An artifact held off a hero of the player's, as dropped on a hero ([`held_artifact`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HeldArtifact {
    /// The details of each hero that are other than now, by hero: the one it is off, without it,
    /// and after steps every one they change.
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
    /// one's it is held off. None where both are full: it stays in hand then, as in the original,
    /// and nothing is sent before it has a place ([`crate::Manage::Held`], HER-ART-009).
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
/// With `steps` (E24 M6 T9, MCL-Q264; HER-ART-009) what is in hand after them, the heroes as they
/// stand then: what a window shows whose player goes on holding artifacts, of the player's own
/// heroes; its meeting's ally's takes it as a gift alone. Where it goes is where the original lets it ([`check_drop`]): what lies there is
/// in hand next, so nothing asks for a second move. None for steps the command would refuse
/// ([`crate::Manage::Held`]) and for those that leave nothing in hand.
#[must_use]
pub fn held_artifact(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (off, place): (HeroId, ArtifactPlace),
    onto: HeroId,
    steps: &[HeldStep],
) -> Option<HeldArtifact> {
    if !steps.is_empty() {
        return held_after(state, rules, player, (off, place), onto, steps);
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
            (check_move(target, receiver, core, first).is_ok()).then_some((bag, index))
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
    // Both are in the store: `own_details` and `artifact_off` found them.
    let without = copy.hero(onto).unwrap_or(target);
    let held = artifact_at(source, place)?;
    Some(HeldArtifact {
        details: vec![(off, copy.hero(off).unwrap_or(source).clone())],
        facts: changed_facts(state, &copy, rules, player),
        takes: worn_where(target, goes),
        lifts,
        refusal: refusal(rules, target, goes).filter(|_| !own),
        back: back(without, rules, held),
    })
}

/// [`held_artifact`] after `steps`.
fn held_after(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    from: (HeroId, ArtifactPlace),
    onto: HeroId,
    steps: &[HeldStep],
) -> Option<HeldArtifact> {
    let (held, hand) = in_hand(state, rules, player, from, onto, steps)?;
    let (_, target) = held.iter().find(|(hero, _)| *hero == onto)?;
    let goes = |to| check_drop(target, rules.core(), hand, to).is_ok();
    let copy = state.with_heroes(held.iter().cloned());
    Some(HeldArtifact {
        facts: changed_facts(state, &copy, rules, player),
        takes: worn_where(target, goes),
        lifts: Vec::new(),
        refusal: refusal(rules, target, goes),
        back: back(target, rules, hand),
        details: (held.into_iter())
            .filter(|(hero, details)| state.hero(*hero) != Some(details))
            .collect(),
    })
}

/// The heroes the artifact taken up at `from` and its `steps` name, and `onto`, as they stand after
/// the steps, and what is in `player`'s hand then: none where nothing is, for steps the command
/// would refuse and more than it takes ([`MOST_HELD_STEPS`]), and for an `onto` neither the player's
/// nor its open meeting's ally's.
// rule: HER-ART-009
fn in_hand(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    from: (HeroId, ArtifactPlace),
    onto: HeroId,
    steps: &[HeldStep],
) -> Option<(Vec<(HeroId, HeroDetails)>, ArtifactInstance)> {
    if steps.len() > MOST_HELD_STEPS {
        return None;
    }
    let own = |hero| Some((hero, state.own_details(player, hero).ok()?.clone()));
    let named: BTreeSet<HeroId> = (steps.iter().map(HeldStep::hero)).chain([from.0]).collect();
    let mut now = named.into_iter().map(own).collect::<Option<Vec<_>>>()?;
    if now.iter().all(|(hero, _)| *hero != onto) {
        // The ally's too, no step's: one onto it leaves nothing in hand, or takes from it.
        let met = (state.meeting_ally_of(player)).filter(|ally| *ally == onto);
        let ally = || Some((onto, state.hero(met?)?.clone()));
        now.push(own(onto).or_else(ally)?);
    }
    let held = held_changes(now, rules.core(), from, steps).ok()?;
    Some((held.heroes, held.hand?))
}

/// The artifact at `place` of `details`, if there is one.
fn artifact_at(details: &HeroDetails, place: ArtifactPlace) -> Option<ArtifactInstance> {
    match place {
        ArtifactPlace::Worn(at) => details.worn.get(at.0).copied().flatten(),
        ArtifactPlace::Backpack(at) => details.backpack.get(at).copied(),
    }
}

/// The worn positions of `target` that a held artifact `goes` to, ascending.
fn worn_where(target: &HeroDetails, goes: impl Fn(ArtifactPlace) -> bool) -> Vec<Position> {
    (0..target.worn.len())
        .map(Position)
        .filter(|&at| goes(ArtifactPlace::Worn(at)))
        .collect()
}

/// Why the backpack of `target` refuses a held artifact that `goes` to its end or not: full first,
/// then what no backpack carries.
fn refusal(
    rules: &GameRuleset,
    target: &HeroDetails,
    goes: impl Fn(ArtifactPlace) -> bool,
) -> Option<HeldRefusal> {
    let most = (rules.core().hero_params()).map_or(0, |params| usize::from(params.backpack));
    if target.backpack.len() >= most {
        return Some(HeldRefusal::Full);
    }
    let end = ArtifactPlace::Backpack(target.backpack.len());
    (!goes(end)).then_some(HeldRefusal::Large)
}

/// Where `held` goes when it is given to `target`: its first position that takes it, else its
/// backpack's end.
fn back(target: &HeroDetails, rules: &GameRuleset, held: ArtifactInstance) -> ArtifactPlace {
    first_position(target, rules.core(), held.artifact).map_or(
        ArtifactPlace::Backpack(target.backpack.len()),
        ArtifactPlace::Worn,
    )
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
/// `swap_network_sync` 0x5AFBF0). After `steps` as it stands then, what is in hand off it
/// (HER-ART-009). None without a trade, while the other player acts, for a place that holds nothing
/// and for steps [`held_artifact`] has no answer to. A read: the game keeps the artifact where it is.
// rule: GAM-TEM-005
#[must_use]
pub fn trade_held(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    place: ArtifactPlace,
    steps: &[HeldStep],
) -> Option<TradeHeld> {
    let trade = state.trade(player).filter(|trade| trade.acts() == player)?;
    let hero = trade.own(player);
    let copy = if steps.is_empty() {
        state.artifact_off(rules, hero, place)?
    } else {
        let (heroes, _) = in_hand(state, rules, player, (hero, place), hero, steps)?;
        state.with_heroes(heroes)
    };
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
