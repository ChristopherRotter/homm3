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
//! G read `Host::artifact_held`, `MCL-STUB-106`), `h3-map-view hero` of its own engine. Since E24
//! M6 T4b2b (design §6.18) the meeting's too, an artifact held off one hero dropped on either
//! ([`takes_onto`], [`refusal_onto`]) and given to the visitor at the close ([`back_to`],
//! [`give_back_to`]): `h3-map-view meeting` of its own engine.

use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameRuleset, GameState, Viewer};
use h3_heroes::{
    ArtifactMove, ArtifactPlace as Place, MoveError, Position, check_move, first_position,
};
use h3_map_view::hero::{self, Held, POSITIONS, Refusal};
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{ArtifactAt, ArtifactPlace, GameCommand, GameObservation, Manage};

/// What the hero screen reads of the engine while the artifact `held` is on its cursor (T3c2b2,
/// design §6.14: the `Host` seam's G read, `MCL-STUB-106`): the viewer's view as if it were off
/// the hero, the engine's worn positions that take it, the backpack's refusal and the place it
/// goes back to at the screen's close. Since E24 M6 T4b4 (design §6.20) the meeting's too, of the
/// hero it is dropped on ([`read`]'s `onto`): that hero's positions, its backpack's refusal and
/// where it goes when given to that hero (the visitor's at the meeting's close).
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// The viewer's view as if the artifact were off the hero ([`view`]).
    pub view: GameObservation,
    /// The engine's worn positions of the hero dropped on that take it ([`takes_onto`]),
    /// ascending.
    pub takes: Vec<u16>,
    /// The positions more of the hero dropped on that take it by two of the engine's moves, each
    /// with where its artifact goes first ([`lifts_onto`]).
    pub lifts: Vec<(u16, ArtifactAt)>,
    /// Why the backpack of the hero dropped on refuses it ([`refusal_onto`]), none when a drop
    /// there goes.
    pub refusal: Option<Refusal>,
    /// Where it goes when given to the hero dropped on ([`back_to`]): its own hero's place at the
    /// hero screen's close.
    pub back: ArtifactPlace,
}

/// The engine's place of a held artifact's wire place.
fn place(place: ArtifactPlace) -> Place {
    match place {
        ArtifactPlace::Worn { position } => Place::Worn(Position(usize::from(position))),
        ArtifactPlace::Backpack { index } => Place::Backpack(usize::from(index)),
    }
}

/// The reads ([`Read`]) of `viewer`'s own hero `off` with the artifact `held` off it, dropped on
/// hero `onto` (the hero screen's: `off` itself; since E24 M6 T4b4, design §6.20, the meeting's:
/// either hero of it); none for an `off` not its own (its facts the owner's alone, GAM-HER-004),
/// one that holds nothing there, or an `onto` whose facts the viewer's view does not show (another
/// player's hero, but an ally's met at the viewer's open meeting: GAM-TEM-003, E24 M6 T4b3a).
#[must_use]
pub fn read(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    (off, onto): (u16, u16),
    held: &Held,
) -> Option<Read> {
    let view = view(state, rules, viewer, off, held)?;
    let shown = |hero: u16| {
        view.heroes
            .iter()
            .any(|h| h.id == hero && h.facts.is_some())
    };
    // The viewer's on the map, or in a town's garrison (E24 M6 T8, R2-3: the view's
    // `garrison_heroes` are the viewer's alone; the town screen opens their hero screens).
    let seen = &view.adventure;
    let own = (seen.heroes.iter()).any(|h| h.id == off && h.owner == seen.viewer)
        || seen.garrison_heroes.iter().any(|h| h.id == off);
    if !own || !shown(off) || !shown(onto) {
        return None;
    }
    Some(Read {
        takes: takes_onto(state, rules, (off, onto), held),
        lifts: lifts_onto(state, rules, (off, onto), held),
        refusal: refusal_onto(state, rules, (off, onto), held),
        back: back_to(state, rules, (off, onto), held)?,
        view,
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
    takes_onto(state, rules, (hero, hero), held)
}

/// The engine's worn positions of hero `onto` that take the artifact `held` off hero `off`,
/// ascending (the meeting's, T4b2b: `hero_can_replace_artifact` 0x4E2840 on the hero dropped on,
/// `swap_worn_refresh` 0x5AEF00): each where the engine's move between the two heroes goes
/// (`h3_heroes::check_move` with the receiving hero), the same hero's as [`takes`].
#[must_use]
pub fn takes_onto(
    state: &GameState,
    rules: &GameRuleset,
    (off, onto): (u16, u16),
    held: &Held,
) -> Vec<u16> {
    let (Some(from), Some(details)) = (state.hero(HeroId::new(off)), state.hero(HeroId::new(onto)))
    else {
        return Vec::new();
    };
    let to = (off != onto).then_some(details);
    (0..details.worn.len())
        .filter(|&p| {
            let move_ = ArtifactMove {
                from: place(held.place),
                to: Place::Worn(Position(p)),
            };
            check_move(from, to, rules.core(), move_).is_ok()
        })
        .filter_map(|p| u16::try_from(p).ok())
        .collect()
}

/// The engine's worn positions of hero `onto` that take the artifact `held` worn by another hero
/// `off` by two of its moves alone, ascending, each with the place its artifact goes to first
/// (E24 M6 T9, design §6.57). The original's swap (`swap_worn_click` 0x5AF7E3 to 0x5AF951) asks
/// only whether the held artifact goes on (`hero_can_replace_artifact` 0x4E2840) and leaves the
/// position's on the cursor; the engine's one move sends that one back to the held one's
/// position, whose hero may not take it there ([`MoveError::CannotReturn`]: a combination whose
/// other positions are worn). So it goes to a backpack's end first, `onto`'s, else `off`'s when
/// that one is full (none, and the position stays dark, when both are), then the held one onto its
/// position.
#[must_use]
pub fn lifts_onto(
    state: &GameState,
    rules: &GameRuleset,
    (off, onto): (u16, u16),
    held: &Held,
) -> Vec<(u16, ArtifactAt)> {
    let positions = state.hero(HeroId::new(onto)).map_or(0, |d| d.worn.len());
    (0..positions)
        .filter_map(|p| u16::try_from(p).ok())
        .filter_map(|p| lift_onto(state, rules, (off, onto), (held, p)).map(|at| (p, at)))
        .collect()
}

/// [`lifts_onto`]'s place of the artifact worn at `position` of `onto`; none for a position the
/// engine's one move takes, or that takes the artifact by neither.
// stub: MCL-STUB-142 (both backpacks full: no place for the combination on its way to the cursor)
fn lift_onto(
    state: &GameState,
    rules: &GameRuleset,
    (off, onto): (u16, u16),
    (held, position): (&Held, u16),
) -> Option<ArtifactAt> {
    let hero = |id: u16| state.hero(HeroId::new(id));
    let worn = Place::Worn(Position(usize::from(position)));
    let drop_ = ArtifactMove {
        from: place(held.place),
        to: worn,
    };
    let (source, target) = (hero(off)?, hero(onto).filter(|_| off != onto)?);
    let refused = check_move(source, Some(target), rules.core(), drop_).err()?;
    if !matches!(refused, MoveError::CannotReturn(_)) {
        return None;
    }
    [onto, off].into_iter().find_map(|bag| {
        let end = hero(bag)?.backpack.len();
        let lift = ArtifactMove {
            from: worn,
            to: Place::Backpack(end),
        };
        let other = hero(bag).filter(|_| bag != onto);
        check_move(target, other, rules.core(), lift).ok()?;
        Some(ArtifactAt {
            hero: bag,
            place: ArtifactPlace::Backpack {
                index: u16::try_from(end).ok()?,
            },
        })
    })
}

/// The positions of `lifts` ([`Read::lifts`]) lit on `screen` too, each with where its artifact
/// goes first ([`hero::Screen::lifts`]).
pub fn lift(screen: &mut hero::Screen, lifts: &[(u16, ArtifactAt)]) {
    for p in 0..POSITIONS {
        let found = lifts.iter().find(|(q, _)| *q == screen.positions[p]);
        screen.lifts[p] = found.map(|&(_, at)| at);
        screen.lit[p] |= found.is_some();
    }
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
    refusal_onto(state, rules, (hero, hero), held)
}

/// Why hero `onto`'s backpack refuses the artifact `held` off hero `off` (the meeting's, T4b2b:
/// `swap_backpack_click` 0x5AFAFA, `hero_give_backpack_artifact` on the hero dropped on): its
/// backpack full, then a war machine; the same hero's as [`refusal`] (one held off its own
/// backpack always goes back).
#[must_use]
pub fn refusal_onto(
    state: &GameState,
    rules: &GameRuleset,
    (off, onto): (u16, u16),
    held: &Held,
) -> Option<Refusal> {
    let source = state.hero(HeroId::new(off))?;
    let details = state.hero(HeroId::new(onto))?;
    let from = place(held.place);
    if off == onto && matches!(from, Place::Backpack(_)) {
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
    check_move(
        source,
        (off != onto).then_some(details),
        rules.core(),
        move_,
    )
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
    back_to(state, rules, (hero, hero), held)
}

/// Where the artifact `held` off hero `off` goes when given to hero `to` (the meeting's close,
/// T4b2b: `swap_manager_close` 0x5AED20, `hero_give_artifact` 0x4E3070 on the visitor, whichever
/// hero it is off): the first worn position of `to` that takes it (the hero without it when it is
/// `off`, [`back`]), else that backpack's end; none when `off` holds nothing there.
#[must_use]
pub fn back_to(
    state: &GameState,
    rules: &GameRuleset,
    (off, to): (u16, u16),
    held: &Held,
) -> Option<ArtifactPlace> {
    let id = HeroId::new(off);
    let from = place(held.place);
    let copy = state.artifact_off(rules, id, from)?;
    let artifact = state.hero(id).and_then(|d| match from {
        Place::Worn(p) => d.worn.get(p.0).copied().flatten(),
        Place::Backpack(i) => d.backpack.get(i).copied(),
    })?;
    let details = copy.hero(HeroId::new(to))?;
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

/// Whether `command` is an artifact's move: refused, no artifact is held any more (the hero
/// screen's and the meeting's `move_refused`; E24 M6 T8, R2-8).
pub(crate) const fn moves(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Manage {
            manage: Manage::Artifact { .. }
        }
    )
}

/// The engine's move of the artifact `held` off `hero` back to `to` at the screen's close
/// ([`back`]'s place): none where it is already.
#[must_use]
pub fn give_back(hero: u16, held: &Held, to: ArtifactPlace) -> Option<GameCommand> {
    give_back_to((hero, hero), held, to)
}

/// The engine's move of the artifact `held` off hero `off` to place `to` of hero `onto` (the
/// meeting's close, [`back_to`]'s place): none where it is already.
#[must_use]
pub fn give_back_to(
    (off, onto): (u16, u16),
    held: &Held,
    to: ArtifactPlace,
) -> Option<GameCommand> {
    (off != onto || to != held.place).then_some(GameCommand::Manage {
        manage: Manage::Artifact {
            from: ArtifactAt {
                hero: off,
                place: held.place,
            },
            to: ArtifactAt {
                hero: onto,
                place: to,
            },
        },
    })
}
