//! A decision the game holds open for the viewer as its view opens (E24 M8 T10, MCL-Q172 (b);
//! `docs/epics/E24-design-m8.md` §8.57, *provisional*; `MCL-STUB-58` lifted): a server's seat
//! re-taken by a client that kept nothing, a view opened again after a server's restart, a cut
//! record or a battle fought before it. Its box shows at the view's start and the player answers it
//! as the visit's that asked it: the record's start gives it a visit of its own
//! ([`h3_map_view::engine::OPENED`]), laid out as a walk's, opened over the map
//! ([`h3_map_view::replay::Replay::open_find`]).
//!
//! Another human's level-up open in the viewer's turn as its view opens (E24 L11: a town event's
//! Academy at a hot seat's turn start levelled an ally's visitor up, GAM-DEC-002: until it is
//! answered the game takes no command of the viewer's) opens over the map the same, in its owner's
//! colours ([`held`]).
//!
//! What no box can ask ([`h3_map_view::notice::visitor`]: a town's own window, whose town screen is
//! not open) is closed before the view as before ([`super::before::close_open`]:
//! `MCL-STUB-93`).

use h3_map_view::engine::OPENED;
use h3_map_view::finds::{Gain, Lists};
use h3_map_view::notice;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Found, LevelBox, Start};
use h3_protocol::wire::game::Decision;

use super::{Session, asks, hosted};
use crate::paint::{self, Painter};

/// The millisecond the box opens at: the view's first.
const AT: u32 = 1;

/// Whether the view opens a box for `decision` at its start: asked by a hero's visit on the map,
/// in the viewer's own turn; in another's (`waits`) a level-up alone, a battle's the viewer
/// defended.
pub(crate) fn asked(decision: &Decision, waits: bool) -> bool {
    notice::visitor(decision).is_some() && (!waits || matches!(decision, Decision::LevelUp { .. }))
}

/// The decision open as the view of `s` opens laid out by `painter` into `start` as a find of its
/// own, its question's facts in `opened` (the map's heroes `ids`, by their record ids): its hero;
/// none without one, or where the record lays out no box for it.
///
/// # Errors
/// As [`paint::live_walks`]'.
pub(crate) fn lay(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    (start, ids): (&mut Start, &[(u16, usize)]),
    opened: &mut Vec<(usize, Decision)>,
) -> Result<Option<u16>, String> {
    let open = s.decision().filter(|d| asked(d, s.waits()));
    let Some((decision, hero)) = open.and_then(|d| notice::visitor(&d).map(|hero| (d, hero)))
    else {
        held(s, painter, (start, ids))?;
        return Ok(None);
    };
    let Some(&(_, index)) = ids.iter().find(|(id, _)| *id == hero) else {
        return Ok(None);
    };
    opened.push((OPENED, decision));
    let label = format!("play: colour {}'s view", s.colour());
    let (record, live) = s.record()?;
    let hover = start.hover.as_deref();
    let (_, finds) = paint::live_walks(painter, (record, s.rules(), live), (hover, opened), label)?;
    let Some(found) = finds.into_iter().find(|f| f.walk == Some(OPENED)) else {
        opened.pop();
        return Ok(None);
    };
    // (The start's own reading lays a level-up's find of it too, told by no walk.)
    start.finds.retain(|f| f.walk != Some(OPENED));
    start.finds.push(found);
    let opens = (AT, start.finds.len() - 1, index);
    hosted(start).opens.push(opens);
    Ok(Some(hero))
}

/// Another human's level-up that holds the game in the viewer's turn as its view opens
/// ([`Session::held_level`]) opened over the map at its start, its box in its owner's colours, for
/// its hero among the map's (`ids`); nothing without one. Its answer goes through its seat, the
/// next level's box after it (the host's answer to a level-up asked, as after a two humans' battle).
///
/// # Errors
/// The painter's.
fn held(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    (start, ids): (&mut Start, &[(u16, usize)]),
) -> Result<(), String> {
    let levels = super::held_boxes(painter, s)?;
    let kind = s
        .held_level()
        .map(|(leveled, _)| u16::from(leveled.up.hero));
    let hero = kind.zip(s.view()).and_then(|(kind, view)| {
        let mut looks = view.heroes.iter();
        looks.find(|h| h.hero_type == kind).map(|h| h.id)
    });
    let index = hero.and_then(|hero| ids.iter().find(|(id, _)| *id == hero));
    let Some((&(_, index), hero)) = index.zip(index.and_then(|(_, i)| start.heroes.get(*i))) else {
        return Ok(());
    };
    let found = Found {
        at: hero.at,
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        marked: None,
        fight: None,
        walk: Some(OPENED),
        levels,
        town: None,
        thieves: None,
        puzzle: false,
    };
    start.finds.push(found);
    let opens = (AT, start.finds.len() - 1, index);
    hosted(start).opens.push(opens);
    Ok(())
}

/// The levels of the map's hero `hero` that a find holding `levels` opens: its own, then those the
/// host gave after each (`given`, in their order: [`h3_map_view::reach::Hosted::levels`]).
fn ups_of(levels: &[LevelBox], given: &[((usize, u8), Vec<LevelBox>)], hero: usize) -> Vec<u8> {
    let mut ups: Vec<u8> = levels.iter().map(|l| l.level).collect();
    for ((_, after), next) in given.iter().filter(|((h, _), _)| *h == hero) {
        if ups.contains(after) {
            ups.extend(next.iter().map(|l| l.level));
        }
    }
    ups
}

/// What the game holds open once the level-up to `level` of a decision's find opened at the view's
/// start was answered (a guards' battle's reward after its winner's level-ups: a dwelling's hire, an
/// army dialog), its box opened over the map at `t` the same: whether there was one. The levels the
/// engine opened after it come first (the host's, given before: no box then).
///
/// # Errors
/// As [`paint::live_question`]'.
pub(crate) fn after_level(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    (start, replay): (&mut Start, &mut Replay),
    opened: &mut Vec<(usize, Decision)>,
    (t, hero, level): (u32, usize, u8),
) -> Result<bool, String> {
    let given = start.host.as_ref().map_or(&[][..], |h| &h.levels);
    let of = |f: &&Found| f.walk == Some(OPENED) && ups_of(&f.levels, given, hero).contains(&level);
    let Some(found) = start.finds.iter().find(of).cloned() else {
        return Ok(false);
    };
    let Some(decision) = s.decision() else {
        return Ok(false);
    };
    let nth = opened.iter().filter(|(walk, _)| *walk == OPENED).count();
    opened.push((OPENED, decision.clone()));
    let question = match (start.hover.as_deref(), u8::try_from(nth)) {
        (Some(hover), Ok(nth)) if asks(&decision) => {
            paint::live_question(painter, &decision, (hover, found.at), nth)?
        }
        _ => None,
    };
    let Some(question) = question else {
        return Ok(false);
    };
    let found = Found {
        ask: Some(question),
        levels: Vec::new(),
        ..found
    };
    start.finds.push(found.clone());
    let opens = (t, start.finds.len() - 1, hero);
    hosted(start).opens.push(opens);
    replay.open_find(t, &found, hero);
    Ok(true)
}
