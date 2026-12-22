//! What a screen shows while its player holds an artifact on the mouse's cursor (GAM-HER-004,
//! HER-ART-001, -005; E24 M6 T3c2a, T4b2b and T9, `docs/epics/E24-design-m6.md` §6.12, §6.18,
//! §6.61): the original takes a picked-up artifact off its hero (`hero_remove_artifact` 0x4E2BD0),
//! draws the hero without it, lights the positions that take it (`hero_can_replace_artifact`
//! 0x4E2840), refuses a backpack with a box (`hero_give_backpack_artifact` 0x4E2F90) and gives it
//! back at the close (`hero_give_artifact` 0x4E3070). The engine's moves stay whole, so the held
//! artifact is the client's and this a read of the game as if it were off its hero
//! ([`GameState::artifact_off`]): it changes nothing. Until T9 the map client derived it of the state
//! it held; a server's client holds none.

use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactMove, ArtifactPlace, HeroDetails, Position, check_move, first_position};

use crate::facts::{HeroFacts, hero_facts_of, own_facts};
use crate::{GameRuleset, GameState};

/// An artifact held off a hero of the player's, as dropped on a hero ([`held_artifact`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HeldArtifact {
    /// The details of the hero it is off, without it.
    pub details: HeroDetails,
    /// The facts without it (GAM-HER-004) of each hero the player sees them of, its own and its
    /// open meeting's ally's, that are other than now, by hero.
    pub facts: Vec<(HeroId, HeroFacts)>,
    /// The positions of the hero dropped on that take it (HER-ART-001, -005), what one holds going
    /// back to its place, ascending.
    pub takes: Vec<Position>,
    /// Why the backpack of the hero dropped on refuses it, if it does.
    pub refusal: Option<HeldRefusal>,
    /// Where it goes when it is given to the hero dropped on: its first position that takes it,
    /// else its backpack's end.
    pub back: ArtifactPlace,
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
#[must_use]
pub fn held_artifact(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (off, place): (HeroId, ArtifactPlace),
    onto: HeroId,
) -> Option<HeldArtifact> {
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
    // Back into its own backpack it always goes; else full first, then what no backpack carries.
    let own = off == onto && matches!(place, ArtifactPlace::Backpack(_));
    let most = core
        .hero_params()
        .map_or(0, |params| usize::from(params.backpack));
    let end = ArtifactPlace::Backpack(target.backpack.len());
    let refusal = if own {
        None
    } else if target.backpack.len() >= most {
        Some(HeldRefusal::Full)
    } else {
        (!goes(end)).then_some(HeldRefusal::Large)
    };
    let held = match place {
        ArtifactPlace::Worn(at) => source.worn.get(at.0).copied().flatten(),
        ArtifactPlace::Backpack(at) => source.backpack.get(at).copied(),
    };
    // Both are in the store: `own_details` and `artifact_off` found them.
    let without = copy.hero(onto).unwrap_or(target);
    let first = held.and_then(|held| first_position(without, core, held.artifact));
    let back = first.map_or(
        ArtifactPlace::Backpack(without.backpack.len()),
        ArtifactPlace::Worn,
    );
    let facts = |state: &GameState| {
        let mut facts = own_facts(state, rules, player);
        let of = |hero| hero_facts_of(state, rules, hero).map(|facts| (hero, facts));
        facts.extend(met.and_then(of));
        facts
    };
    let now = facts(state);
    Some(HeldArtifact {
        details: copy.hero(off).unwrap_or(source).clone(),
        facts: (facts(&copy).into_iter())
            .filter(|fact| !now.contains(fact))
            .collect(),
        takes,
        refusal,
        back,
    })
}
