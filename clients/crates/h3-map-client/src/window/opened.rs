//! A decision the game holds open for the viewer as its view opens (E24 M8 T10, MCL-Q172 (b);
//! `docs/epics/E24-design-m8.md` §8.57, *provisional*; `MCL-STUB-58` lifted): a server's seat
//! re-taken by a client that kept nothing, a view opened again after a server's restart, a cut
//! record or a battle fought before it. Its box shows at the view's start and the player answers it
//! as the visit's that asked it: the record's start gives it a visit of its own
//! ([`h3_map_view::engine::OPENED`]), laid out as a walk's, opened over the map
//! ([`h3_map_view::replay::Replay::open_find`]).
//!
//! What no box can ask ([`h3_map_view::notice::visitor`]: a town's own window, whose town screen is
//! not open) is closed before the view as before ([`super::before::close_open`]:
//! `MCL-STUB-93`).
//!
//! Since E24 M7's review (item 3) the same at any time of the view ([`over`]): whatever the game
//! holds open that no box asked is asked once the map stands idle, so no choice of a player's is
//! ever made for him.

use h3_map::model::Pos;
use h3_map_view::engine::{self, Creatures, Leveled, OPENED};
use h3_map_view::finds::{Gain, Lists};

use h3_map_view::notice;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Found, LevelBox, Question, Start};
use h3_protocol::wire::game::{Decision, GameEvent};

use super::{Session, hosted};
use crate::paint::{self, Painter};
use crate::town_play::levels::levels_of;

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

/// Whether the game holds open what a box over the map may ask (`waits`: in another player's turn,
/// [`asked`]): a decision of the viewer's, or another human's level-up in the viewer's turn.
pub(crate) fn holds(s: &dyn Session, waits: bool) -> bool {
    s.decision().is_some_and(|d| asked(&d, waits)) || s.held_level().is_some()
}

/// What the game holds open that no box of the view asked, laid out by `painter` and opened over
/// the map of `ids` from `t` on, once nothing holds the map (E24 M7's review, item 3, the user
/// 2026-12-23: a player's choice is always his; `docs/epics/E24-design-m7.md` §7.106;
/// `MCL-STUB-20` and `-21` lifted): a level-up after a battle no find tells or one a town screen
/// could not show, a won garrison's exchange, an event's reward's army dialog, a question whose
/// answer was refused; another human's level-up that holds the game in the viewer's turn, in his
/// colours. Nothing of it is answered here. What it opened, a line for play's report, and its hero
/// (the viewer's); none with nothing open.
///
/// # Errors
/// Its box does not lay out: play ends with it told, the decision as it stands, never answered for
/// the player.
pub(crate) fn over(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    (start, replay, ids): (&mut Start, &mut Replay, &[(u16, usize)]),
    opened: &mut Vec<(usize, Decision)>,
    (t, waits): (u32, bool),
) -> Result<Option<(String, Option<u16>)>, String> {
    let open = s.decision().filter(|d| asked(d, waits));
    let visits = open.as_ref().and_then(notice::visitor);
    let map_hero = ids
        .iter()
        .find(|(id, _)| Some(*id) == visits)
        .map(|&(_, i)| i);
    let told = |what: &str, why: String| format!("{t} ms: {what} the game holds open: {why}");
    let (found, hero, what) = match open {
        Some(Decision::LevelUp { level_up }) => {
            let what = format!("the level-up to level {}", level_up.level);
            let view = s.view().ok_or_else(|| told(&what, "no view".into()))?;
            let leveled = engine::leveled(&view, s.rules(), &level_up)
                .ok_or_else(|| told(&what, "its hero's details not known".into()))?;
            let hero = map_hero.unwrap_or_else(|| off_map(&leveled));
            // One asked before whose answer was refused: a key of its own, or its first answer's
            // would close it.
            let host = start.host.as_ref();
            let given = host.map_or(&[][..], |h| &h.levels);
            let again = given.iter().any(|(key, _)| *key == (hero, level_up.level));
            let hero = match host.filter(|_| again) {
                Some(host) => AGAIN - host.opens.len(),
                None => hero,
            };
            let level =
                (painter.defender_level(&leveled, s.colour())).map_err(|e| told(&what, e))?;
            opened.push((OPENED, Decision::LevelUp { level_up }));
            (found_of(None, vec![level]), hero, what)
        }
        Some(decision) => {
            let what = "a visit's question".to_owned();
            let nth = next_of(opened);
            let at = visits.and_then(|id| standing(s, id)).unwrap_or_default();
            let view = s.view().ok_or_else(|| told(&what, "no view".into()))?;
            let open = (&decision, &view, &Creatures::new(s.rules()));
            let question = match start.hover.as_deref() {
                Some(hover) => paint::live_question(painter, open, (hover, at), nth)
                    .map_err(|e| told(&what, e))?,
                None => None,
            };
            let question =
                question.ok_or_else(|| told(&what, format!("no box asks {decision:?}")))?;
            opened.push((OPENED, decision));
            let mut found = found_of(Some(question), Vec::new());
            found.at = at;
            (found, map_hero.unwrap_or(usize::MAX), what)
        }
        None => {
            let Some((leveled, colour)) = s.held_level() else {
                return Ok(None);
            };
            let what = format!("colour {colour}'s level-up to level {}", leveled.up.level);
            let level = (painter.defender_level(&leveled, colour)).map_err(|e| told(&what, e))?;
            let hero = off_map(&leveled);
            (found_of(None, vec![level]), hero, what)
        }
    };
    start.finds.push(found.clone());
    let opens = (t, start.finds.len() - 1, hero);
    hosted(start).opens.push(opens);
    replay.open_find(t, &found, hero);
    let line = format!("{t} ms: {what} the game holds open: its box over the map");
    Ok(Some((line, visits)))
}

/// The number of the next question asked over the map among `opened`'s: a view that lives through a
/// whole game (a server's) forgets its oldest answered one before the number is spent, but for the
/// one the view opened with (the record's own visit goes by it).
fn next_of(opened: &mut Vec<(usize, Decision)>) -> u8 {
    let places = |opened: &[(usize, Decision)]| -> Vec<usize> {
        let of = opened.iter().enumerate();
        of.filter(|(_, (walk, _))| *walk == OPENED)
            .map(|(i, _)| i)
            .collect()
    };
    // (The level-ups asked are among them, unnumbered.)
    let mut asked = places(opened);
    while asked.len() >= usize::from(u8::MAX) {
        opened.remove(asked[1]);
        asked = places(opened);
    }
    u8::try_from(asked.len()).unwrap_or(u8::MAX)
}

/// The keys of the level-ups asked again are below it: no hero's place nor [`off_map`]'s.
const AGAIN: usize = usize::MAX - 0x1_0000;

/// The key of a level-up's hero that stands nowhere on the view's map (a town's garrison hero's, an
/// unseen one of another human's), one a hero (by its type): none of the map's heroes' places.
fn off_map(leveled: &Leveled) -> usize {
    usize::MAX - usize::from(leveled.up.hero)
}

/// The tile the viewer's hero `id` stands on in the session's view.
fn standing(s: &dyn Session, id: u16) -> Option<Pos> {
    let view = s.view()?;
    let at = view.adventure.heroes.iter().find(|h| h.id == id)?.pos;
    let (x, y) = (u8::try_from(at.x).ok()?, u8::try_from(at.y).ok()?);
    Some(Pos { x, y, z: at.level })
}

/// A find of the game's open decision alone: its question or its level-ups, on no walk.
pub(super) fn found_of(ask: Option<Question>, levels: Vec<LevelBox>) -> Found {
    Found {
        at: Pos::default(),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask,
        flag: None,
        marked: None,
        fight: None,
        walk: Some(OPENED),
        levels,
        town: None,
        thieves: None,
        puzzle: false,
    }
}

/// Whether the level-up to `level` of the map's hero `hero` is one a find opened over the map asks
/// ([`lay`], [`over`]): its own, or one the host gave after it (`start`'s
/// [`h3_map_view::reach::Hosted::levels`]).
pub(crate) fn levels(start: &Start, (hero, level): (usize, u8)) -> bool {
    let Some(host) = &start.host else {
        return false;
    };
    let finds = host.opens.iter().filter(|&&(_, _, of)| of == hero);
    finds
        .filter_map(|&(_, i, _)| start.finds.get(i))
        .any(|f| ups_of(&f.levels, &host.levels, hero).contains(&level))
}

/// The id of the hero whose level-up's dialog has the key `key`: the map's at that place (`ids`), else
/// the one whose level-up was asked last over the map (`opened`; a hero on no tile, or one asked
/// again: [`over`]); none of a dialog no find opened over the map asks.
pub(crate) fn leveler(
    start: &Start,
    ids: &[(u16, usize)],
    opened: &[(usize, Decision)],
    key: usize,
) -> Option<u16> {
    let map = ids.iter().find(|&&(_, i)| i == key).map(|&(id, _)| id);
    let over = || {
        let host = start.host.as_ref()?;
        host.opens.iter().find(|&&(_, _, of)| of == key)?;
        opened.iter().rev().find_map(|(_, asked)| match asked {
            Decision::LevelUp { level_up } => Some(level_up.hero),
            _ => None,
        })
    };
    map.or_else(over)
}

/// The levels of the hero `of` (none: not known) after the one to `level` just answered over the map,
/// laid out by `painter`: what the answer's own events tell (the engine draws a level after the one
/// before is answered), else its level-up the game holds open now (a server's default took the
/// answer); none after the last, nor another hero's ([`over`] asks it).
///
/// # Errors
/// A level that does not lay out.
pub(crate) fn levels_after(
    s: &dyn Session,
    painter: &mut Painter<'_>,
    (of, level): (Option<u16>, u8),
) -> Result<Vec<LevelBox>, String> {
    let Some(view) = s.view() else {
        return Ok(Vec::new());
    };
    let events = s.last_events();
    let gained = events.iter().find_map(|e| match *e {
        GameEvent::LevelGained { hero, level: l, .. }
            if l == level && of.is_none_or(|of| of == hero) =>
        {
            Some(hero)
        }
        _ => None,
    });
    let next: Vec<Leveled> = match (gained, s.decision()) {
        (Some(hero), _) => levels_of(&events, hero, (&view, s.rules()), true)
            .into_iter()
            .map(|l| l.leveled)
            .collect(),
        (None, Some(Decision::LevelUp { level_up })) if of.is_none_or(|of| of == level_up.hero) => {
            (engine::leveled(&view, s.rules(), &level_up).into_iter()).collect()
        }
        (None, _) => Vec::new(),
    };
    next.iter()
        .map(|leveled| painter.defender_level(leveled, s.colour()))
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_view_s_questions_keep_their_numbers() {
        // The first kept (the record's own visit's), the oldest after it forgotten; a walk's not
        // counted.
        let of = |hero| Decision::ArmyDialog {
            hero,
            group: Vec::new(),
            mine: None,
        };
        let mut opened = vec![(0, of(1_000))];
        for hero in 0..600_u16 {
            let nth = next_of(&mut opened);
            assert_eq!(usize::from(nth), usize::from(hero).min(254));
            opened.push((OPENED, of(hero)));
            let mut asked = opened.iter().filter(|(walk, _)| *walk == OPENED);
            assert_eq!(asked.nth(usize::from(nth)), Some(&(OPENED, of(hero))));
        }
        assert_eq!(opened[..2], [(0, of(1_000)), (OPENED, of(0))]);
        // Many level-ups asked since the last question.
        opened.extend((0..90).map(|_| (OPENED, of(7))));
        assert_eq!(next_of(&mut opened), 254);
    }
}
