//! Whose turn began in a server's view (E24 M8, design-m8 §8.53, MCL-Q186 (b)): what the window's
//! button in the task bar flashes for, and the own turn's tone, before its boxes.

use super::*;

use h3_ui::message::Style;

use super::computers::computing;
use super::turns::laid;
use super::waiting::waiting_start;
use crate::replay::Replay;
use crate::sound::Cue;
use crate::sound::tests::{sound, tiles};

/// `ai-walk` with the sounds of a map of one terrain, in a server's view where `online`, a box
/// before Red's next start where `boxed`, played to its end: the turns begun as told, in order, and
/// the tone's milliseconds.
fn played(online: bool, boxed: bool) -> (Vec<(u32, bool)>, Vec<u32>) {
    let (mut start, actions, end, _) = computing("ai-walk");
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    start.host = Some(Hosted {
        others: online,
        ..Hosted::default()
    });
    if boxed {
        let last = start.turns.len() - 1;
        start.turns[last].before = Some(Before {
            events: vec![(laid("Gold.", Style::Ok), [0; 7])],
            ..Before::default()
        });
    }
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let mut turned: Vec<_> = l.turned().into_iter().collect();
    for t in 1..=end + 3 {
        let mut given = actions.get(&t).cloned().unwrap_or_default();
        given.extend(match t.checked_sub(end) {
            Some(2) if boxed => Some(Action::BoxKey(Key::Ok)),
            Some(3) if boxed => Some(Action::BoxKeyUp(Key::Ok)),
            _ => None,
        });
        l.run(t, &given).unwrap();
        turned.extend(l.turned().filter(|now| turned.last() != Some(now)));
    }
    assert!(l.ai.is_none() && l.starting.is_none());
    let tone = Cue::Effect("sysmsg.wav".into());
    let tones = (l.take_cues().into_iter())
        .filter(|(_, cue)| *cue == tone)
        .map(|(t, _)| t);
    (turned, tones.collect())
}

#[test]
fn a_server_s_view_tells_whose_turn_began_the_viewer_s_with_its_tone() {
    // Red's own at the view's start (no tone: `turn_start_screen` comes with a turn received), the
    // computer's, Red's next.
    let (turned, tones) = played(true, false);
    let [first, others, own] = turned[..] else {
        panic!("{turned:?}")
    };
    assert_eq!((first, others), ((0, true), (160, false)));
    assert!(own.1 && own.0 > 160);
    assert_eq!(tones, [own.0]);
    // Its boxes first (a map's or a town's event): told and heard as they open, once.
    let (boxed, tones) = played(true, true);
    assert_eq!(boxed, [first, others, own]);
    assert_eq!(tones, [own.0]);
}

#[test]
fn no_other_view_tells_a_turn_begun() {
    assert_eq!(played(false, false), (Vec::new(), Vec::new()));
    assert_eq!(played(false, true), (Vec::new(), Vec::new()));
}

#[test]
fn a_view_that_opens_in_another_s_turn_tells_that_one() {
    let mut start = waiting_start();
    let shown = |start: &Start| {
        let replay = Replay::new(rules(Bugs::Fixed), start, BTreeMap::new()).unwrap();
        replay.turned()
    };
    assert_eq!(shown(&start), Some((0, true)));
    start.turns[0].first = true;
    assert_eq!(shown(&start), Some((0, false)));
}
