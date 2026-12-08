//! What the hero screen reads of the engine while an artifact is held on its cursor (E24 M6
//! T3c2a, `docs/epics/E24-design-m6.md` §6.12). The original takes a picked-up artifact off the
//! hero (`hero_remove_artifact` 0x4E2BD0), draws the hero without it (`hero_screen_redraw_stats`
//! 0x4E16D0, `hero_screen_worn` 0x4DAF90), lights the positions that take it
//! (`hero_can_replace_artifact` 0x4E2840), refuses a backpack drop with a box
//! (`hero_give_backpack_artifact` 0x4E2F90, `backpack_refusal_text` 0x4E2ED0) and gives it back at
//! the screen's close (`hero_screen_destroy` 0x4E1550: `hero_give_artifact` 0x4E3070). The
//! engine's moves stay whole (HER-ART-005), so the held artifact stays at its place there and
//! these reads stand in for the original's hero without it: each the engine's own derivation (the
//! user's choice at T3c2's cut, 2026-12-08: a read, no state), in-process; over the wire they are
//! T3c2b2's (the `Host` seam's reads, with their stub).

use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameRuleset, GameState, Viewer};
use h3_heroes::{ArtifactMove, ArtifactPlace as Place, Position, check_move, first_position};
use h3_map_view::hero::{Held, POSITIONS, Refusal};
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{ArtifactAt, ArtifactPlace, GameCommand, GameObservation, Manage};

/// The engine's place of a held artifact's wire place.
fn place(place: ArtifactPlace) -> Place {
    match place {
        ArtifactPlace::Worn { position } => Place::Worn(Position(usize::from(position))),
        ArtifactPlace::Backpack { index } => Place::Backpack(usize::from(index)),
    }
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

/// The worn positions that take the artifact `held` off `hero`, in the screen's order
/// (`positions` the engine's position of each): its own position, and each where the engine's
/// move from its place goes (HER-ART-001, HER-ART-005: `h3_heroes::check_move`, the position's
/// artifact going back to that place, the original's swap through the cursor).
#[must_use]
pub fn lit(
    state: &GameState,
    rules: &GameRuleset,
    hero: u16,
    held: &Held,
    positions: &[u16; POSITIONS],
) -> [bool; POSITIONS] {
    let mut lit = [false; POSITIONS];
    let Some(details) = state.hero(HeroId::new(hero)) else {
        return lit;
    };
    for (p, (on, &position)) in lit.iter_mut().zip(positions).enumerate() {
        let to = Place::Worn(Position(usize::from(position)));
        let move_ = ArtifactMove {
            from: place(held.place),
            to,
        };
        *on = held.at == Some(p) || check_move(details, None, rules.core(), move_).is_ok();
    }
    lit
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

/// The artifact `held` off `hero` given back at the screen's close (`hero_screen_destroy`
/// 0x4E1550: `hero_give_artifact` 0x4E3070): the first worn position that takes it on the hero
/// without it (`h3_heroes::first_position`, the original's `hero_equip_artifact` with −1), else
/// the backpack's end; the engine's move there, none where it is already.
#[must_use]
pub fn give_back(
    state: &GameState,
    rules: &GameRuleset,
    hero: u16,
    held: &Held,
) -> Option<GameCommand> {
    let id = HeroId::new(hero);
    let from = place(held.place);
    let copy = state.artifact_off(rules, id, from)?;
    let details = copy.hero(id)?;
    let artifact = state.hero(id).and_then(|d| match from {
        Place::Worn(p) => d.worn.get(p.0).copied().flatten(),
        Place::Backpack(i) => d.backpack.get(i).copied(),
    })?;
    let to = first_position(details, rules.core(), artifact.artifact).map_or_else(
        || ArtifactPlace::Backpack {
            index: u16::try_from(details.backpack.len()).unwrap_or(u16::MAX),
        },
        |p| ArtifactPlace::Worn {
            position: u16::try_from(p.0).unwrap_or(u16::MAX),
        },
    );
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
