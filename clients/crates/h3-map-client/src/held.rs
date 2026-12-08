//! What the hero screen reads of the engine while an artifact is held on its cursor (E24 M6
//! T3c2a, `docs/epics/E24-design-m6.md` §6.12). The original takes a picked-up artifact off the
//! hero (`hero_remove_artifact` 0x4E2BD0), draws the hero without it (`hero_screen_redraw_stats`
//! 0x4E16D0, `hero_screen_worn` 0x4DAF90), lights the positions that take it
//! (`hero_can_replace_artifact` 0x4E2840), refuses a backpack drop with a box
//! (`hero_give_backpack_artifact` 0x4E2F90, `backpack_refusal_text` 0x4E2ED0) and gives it back at
//! the screen's close (`hero_screen_destroy` 0x4E1550: `hero_give_artifact` 0x4E3070). The
//! engine's moves stay whole (HER-ART-005), so the held artifact stays at its place there and
//! these reads stand in for the original's hero without it: each the engine's own derivation (the
//! user's choice at T3c2's cut, 2026-12-08: a read, no state), in-process. Since E24 M6 T3c2b2
//! (design §6.14) play asks them of the game's host whole ([`read`], [`Read`]: the `Host` seam's
//! G read `Host::artifact_held`, `MCL-STUB-106`), `h3-map-view hero` of its own engine.

use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameRuleset, GameState, Viewer};
use h3_heroes::{ArtifactMove, ArtifactPlace as Place, Position, check_move, first_position};
use h3_map_view::hero::{Held, POSITIONS, Refusal};
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{ArtifactAt, ArtifactPlace, GameCommand, GameObservation, Manage};

/// What the hero screen reads of the engine while the artifact `held` is on its cursor (T3c2b2,
/// design §6.14: the `Host` seam's G read, `MCL-STUB-106`): the viewer's view as if it were off
/// the hero, the engine's worn positions that take it, the backpack's refusal and the place it
/// goes back to at the screen's close.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// The viewer's view as if the artifact were off the hero ([`view`]).
    pub view: GameObservation,
    /// The engine's worn positions that take it ([`takes`]), ascending.
    pub takes: Vec<u16>,
    /// Why the backpack refuses it ([`refusal`]), none when a drop there goes.
    pub refusal: Option<Refusal>,
    /// Where it goes back at the close ([`back`]).
    pub back: ArtifactPlace,
}

/// The engine's place of a held artifact's wire place.
fn place(place: ArtifactPlace) -> Place {
    match place {
        ArtifactPlace::Worn { position } => Place::Worn(Position(usize::from(position))),
        ArtifactPlace::Backpack { index } => Place::Backpack(usize::from(index)),
    }
}

/// The hero screen's reads ([`Read`]) of `viewer`'s own hero `hero` with the artifact `held` off
/// it; none for a hero not its own (its facts the owner's alone, GAM-HER-004) or one that holds
/// nothing there.
#[must_use]
pub fn read(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    hero: u16,
    held: &Held,
) -> Option<Read> {
    let view = view(state, rules, viewer, hero, held)?;
    if !view
        .heroes
        .iter()
        .any(|h| h.id == hero && h.facts.is_some())
    {
        return None;
    }
    Some(Read {
        view,
        takes: takes(state, rules, hero, held),
        refusal: refusal(state, rules, hero, held),
        back: back(state, rules, hero, held)?,
    })
}

/// `viewer`'s view as if the artifact `held` were off `hero`: the hero screen's while it is held
/// (the engine's copy, `GameState::artifact_off`: the hero's details and facts without it); none
/// when the hero holds nothing there.
#[must_use]
pub fn view(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    hero: u16,
    held: &Held,
) -> Option<GameObservation> {
    let copy = state.artifact_off(rules, HeroId::new(hero), place(held.place))?;
    Some(observe(&copy, rules, Viewer::Player(viewer)))
}

/// The engine's worn positions that take the artifact `held` off `hero`, ascending: each where the
/// engine's move from its place goes (HER-ART-001, HER-ART-005: `h3_heroes::check_move`, the
/// position's artifact going back to that place, the original's swap through the cursor).
#[must_use]
pub fn takes(state: &GameState, rules: &GameRuleset, hero: u16, held: &Held) -> Vec<u16> {
    let Some(details) = state.hero(HeroId::new(hero)) else {
        return Vec::new();
    };
    (0..details.worn.len())
        .filter(|&p| {
            let move_ = ArtifactMove {
                from: place(held.place),
                to: Place::Worn(Position(p)),
            };
            check_move(details, None, rules.core(), move_).is_ok()
        })
        .filter_map(|p| u16::try_from(p).ok())
        .collect()
}

/// The worn positions lit while the artifact `held` is on the cursor, in the screen's order
/// (`positions` the engine's position of each, `hero_screen_worn` 0x4DAF90): its own position,
/// and each of the engine's that take it (`takes`, [`self::takes`]).
#[must_use]
pub fn lit(takes: &[u16], held: &Held, positions: &[u16; POSITIONS]) -> [bool; POSITIONS] {
    core::array::from_fn(|p| held.at == Some(p) || takes.contains(&positions[p]))
}

/// Why `hero`'s backpack refuses the artifact `held` (`hero_give_backpack_artifact` 0x4E2F90: a
/// full backpack first, then a war machine): none when the engine's move into it goes (one held
/// off the backpack always goes back).
#[must_use]
pub fn refusal(state: &GameState, rules: &GameRuleset, hero: u16, held: &Held) -> Option<Refusal> {
    let details = state.hero(HeroId::new(hero))?;
    let from = place(held.place);
    if matches!(from, Place::Backpack(_)) {
        return None;
    }
    let most = rules
        .core()
        .hero_params()
        .map_or(0, |params| usize::from(params.backpack));
    if details.backpack.len() >= most {
        return Some(Refusal::Full);
    }
    let move_ = ArtifactMove {
        from,
        to: Place::Backpack(details.backpack.len()),
    };
    check_move(details, None, rules.core(), move_)
        .is_err()
        .then_some(Refusal::Large)
}

/// Where the artifact `held` off `hero` goes back at the screen's close (`hero_screen_destroy`
/// 0x4E1550: `hero_give_artifact` 0x4E3070): the first worn position that takes it on the hero
/// without it (`h3_heroes::first_position`, the original's `hero_equip_artifact` with −1), else
/// the backpack's end; none when the hero holds nothing there.
#[must_use]
pub fn back(
    state: &GameState,
    rules: &GameRuleset,
    hero: u16,
    held: &Held,
) -> Option<ArtifactPlace> {
    let id = HeroId::new(hero);
    let from = place(held.place);
    let copy = state.artifact_off(rules, id, from)?;
    let details = copy.hero(id)?;
    let artifact = state.hero(id).and_then(|d| match from {
        Place::Worn(p) => d.worn.get(p.0).copied().flatten(),
        Place::Backpack(i) => d.backpack.get(i).copied(),
    })?;
    Some(
        first_position(details, rules.core(), artifact.artifact).map_or_else(
            || ArtifactPlace::Backpack {
                index: u16::try_from(details.backpack.len()).unwrap_or(u16::MAX),
            },
            |p| ArtifactPlace::Worn {
                position: u16::try_from(p.0).unwrap_or(u16::MAX),
            },
        ),
    )
}

/// The engine's move of the artifact `held` off `hero` back to `to` at the screen's close
/// ([`back`]'s place): none where it is already.
#[must_use]
pub fn give_back(hero: u16, held: &Held, to: ArtifactPlace) -> Option<GameCommand> {
    (to != held.place).then_some(GameCommand::Manage {
        manage: Manage::Artifact {
            from: ArtifactAt {
                hero,
                place: held.place,
            },
            to: ArtifactAt { hero, place: to },
        },
    })
}
