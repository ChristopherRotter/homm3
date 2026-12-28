//! What the hero screen and the meeting show while an artifact is held on the cursor (E24 M6
//! T3c2a, `docs/epics/E24-design-m6.md` §6.12). The original takes a picked-up artifact off the
//! hero (`hero_remove_artifact` 0x4E2BD0), draws the hero without it (`hero_screen_redraw_stats`
//! 0x4E16D0, `hero_screen_worn` 0x4DAF90), lights the positions that take it
//! (`hero_can_replace_artifact` 0x4E2840), refuses a backpack drop with a box
//! (`hero_give_backpack_artifact` 0x4E2F90, `backpack_refusal_text` 0x4E2ED0) and gives it back at
//! the screen's close (`hero_screen_destroy` 0x4E1550: `hero_give_artifact` 0x4E3070). The
//! engine's moves stay whole (HER-ART-005), so the held artifact stays at its place there and
//! the hero without it is a read (`h3_game::held_artifact`; the user's choice at T3c2's cut,
//! 2026-12-08: a read, no state). Since E24 M6 T9 (design §6.61, protocol v161, `MCL-STUB-106`
//! lifted) it is a query of the wire, `GameQuery::Held`, asked of the game's host in-process or
//! over a server alike, its answer laid over the seat's own view ([`Read`]); the comparisons'
//! sources ask the same of their own engine ([`read`]). An artifact held off one hero of a meeting
//! is dropped on either (T4b2b, T4b4; design §6.18, §6.20): `onto`, the hero itself on its screen.
//! One a drop left without a place but the hand is held on, with what was done since the first was
//! picked up (`steps`: HER-ART-009, MCL-Q264, `MCL-STUB-142` lifted; design §6.68), of which the
//! engine learns whole, once nothing is in hand.

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map_view::hero::{self, Held, Lift, POSITIONS, Refusal};
use h3_protocol::map::game::{answer, observe};
use h3_protocol::wire::game::{
    ArtifactAt, ArtifactPlace, GameAnswer, GameCommand, GameObservation, GameQuery, HeldRefusal,
    HeldStep, Manage,
};

/// What a screen reads while the artifact `held` is on its cursor (T3c2b2, design §6.14; T4b4,
/// §6.20), of the hero it is dropped on.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// The viewer's view as if the artifact were off its hero, after the steps: the heroes' details
    /// and facts that change by it.
    pub view: GameObservation,
    /// The engine's worn positions of the hero dropped on that take it, ascending: each where the
    /// engine's move goes (HER-ART-001, -005), what one holds going back to its place, the
    /// original's swap through the cursor.
    pub takes: Vec<u16>,
    /// The positions more of the viewer's own hero dropped on that take it, each with what becomes of
    /// its artifact (E24 M6 T9, design §6.57, §6.68).
    pub lifts: Vec<(u16, Lift)>,
    /// Why the backpack of the hero dropped on refuses it, none when a drop there goes (one held
    /// off that backpack always goes back).
    pub refusal: Option<Refusal>,
    /// Where it goes when given to the hero dropped on: its first worn position that takes it, else
    /// its backpack's end (the original's `hero_give_artifact` 0x4E3070 at the close).
    pub back: ArtifactPlace,
}

/// The question of the artifact `held` off hero `off`, dropped on hero `onto`, after `steps`.
#[must_use]
pub fn question((off, onto): (u16, u16), held: &Held, steps: &[HeldStep]) -> GameQuery {
    GameQuery::Held {
        hero: off,
        place: held.place,
        onto,
        steps: steps.to_vec(),
    }
}

impl Read {
    /// The reads of `answer`, [`question`]'s, over the viewer's `view`; none when it holds none (a
    /// hero not the viewer's own or holding nothing there, or an `onto` neither its own nor its
    /// open meeting's ally's).
    #[must_use]
    pub fn of(mut view: GameObservation, answer: GameAnswer) -> Option<Self> {
        let GameAnswer::Held {
            held: Some(held), ..
        } = answer
        else {
            return None;
        };
        for info in &mut view.heroes {
            if let Some(told) = held.details.iter().find(|told| told.hero == info.id) {
                info.details = Some(told.details.clone());
            }
            if let Some(told) = held.facts.iter().find(|told| told.hero == info.id) {
                info.facts.clone_from(&told.facts);
            }
        }
        Some(Self {
            view,
            takes: held.takes,
            lifts: (held.lifts.iter())
                .map(|lift| (lift.position, lift.to.map_or(Lift::InHand, Lift::To)))
                .collect(),
            refusal: held.refusal.map(|refusal| match refusal {
                HeldRefusal::Full => Refusal::Full,
                HeldRefusal::Large => Refusal::Large,
            }),
            back: held.back,
        })
    }
}

/// [`Read::of`] of an engine at hand for `viewer`: the comparisons' sources
/// (`h3-map-view hero`, `meeting`).
#[must_use]
pub fn read(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    heroes: (u16, u16),
    (held, steps): (&Held, &[HeldStep]),
) -> Option<Read> {
    let view = observe(state, rules, Viewer::Player(viewer));
    let asked = question(heroes, held, steps);
    Read::of(view, answer(state, rules, viewer, asked))
}

/// The worn positions lit while the artifact `held` is on the cursor, in the screen's order
/// (`positions` the engine's position of each, `hero_screen_worn` 0x4DAF90): its own position,
/// and each of the engine's that take it (`takes`, [`Read::takes`]).
#[must_use]
pub fn lit(takes: &[u16], held: &Held, positions: &[u16; POSITIONS]) -> [bool; POSITIONS] {
    core::array::from_fn(|p| held.at == Some(p) || takes.contains(&positions[p]))
}

/// The positions of `lifts` ([`Read::lifts`]) lit on `screen` too, each with what becomes of its
/// artifact ([`hero::Screen::lifts`]).
pub fn lift(screen: &mut hero::Screen, lifts: &[(u16, Lift)]) {
    for p in 0..POSITIONS {
        let found = lifts.iter().find(|(q, _)| *q == screen.positions[p]);
        screen.lifts[p] = found.map(|&(_, lift)| lift);
        screen.lit[p] |= found.is_some();
    }
}

/// Whether `command` is an artifact's move, or a held one's steps: refused, no artifact is held any
/// more (the hero screen's and the meeting's `move_refused`; E24 M6 T8, R2-8).
pub(crate) const fn moves(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Manage {
            manage: Manage::Artifact { .. } | Manage::Held { .. }
        }
    )
}

/// The engine's move of the artifact `held` off `hero` back to `to` at the screen's close
/// ([`Read::back`]): none where it is already.
#[must_use]
pub fn give_back(hero: u16, held: &Held, to: ArtifactPlace) -> Option<GameCommand> {
    give_back_to((hero, hero), (held, &[]), to)
}

/// The engine's move of the artifact `held` off hero `off` to place `to` of hero `onto` (the
/// meeting's close, [`Read::back`]): none where it is already; after `steps` they and the drop
/// there, one command.
#[must_use]
pub fn give_back_to(
    (off, onto): (u16, u16),
    (held, steps): (&Held, &[HeldStep]),
    to: ArtifactPlace,
) -> Option<GameCommand> {
    let place = held.place;
    let from = ArtifactAt { hero: off, place };
    let to = ArtifactAt {
        hero: onto,
        place: to,
    };
    let manage = if !steps.is_empty() {
        let last = HeldStep::Drop { to };
        let steps = steps.iter().copied().chain([last]).collect();
        Manage::Held { from, steps }
    } else if from == to {
        return None;
    } else {
        Manage::Artifact { from, to }
    };
    Some(GameCommand::Manage { manage })
}
