//! Escape over play's map (`crate::window`'s `parting`; `docs/epics/E24-design-last.md` §9.77), in play's
//! own window loop on a window with no display: the original's question, its Cancel, its OK.

use std::collections::VecDeque;

use h3_sdl::{Event, Key, Script, Waited, Window};

use super::{CASTLE, MapFile, deep};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{End, Folders, begin, played};
use crate::window;

/// A player's keys at their milliseconds; the window closed a while after the last.
struct Hands(VecDeque<(u64, Event)>);

impl Script for Hands {
    fn wait(&mut self, now: u64, timeout_ms: u32, _: &[u32], _: bool) -> Waited {
        let end = now + u64::from(timeout_ms) * 1_000_000;
        let due = self.0.front().map(|(ms, _)| ms * 1_000_000);
        let mut waited = Waited {
            now: end,
            ..Waited::default()
        };
        if let Some(due) = due.filter(|&due| due <= end) {
            waited.now = due.max(now);
            waited
                .events
                .extend(self.0.pop_front().map(|(_, event)| event));
        }
        waited
    }
}

/// Play on a small map with `keys` pressed at their milliseconds, the window closed at 6 s: the
/// report and how it ended; none without the installation.
fn ended(keys: &[(u64, Key)]) -> Option<(Vec<String>, End)> {
    timed(pressed(keys), UNLIMITED, 6_000, "")
}

/// `keys` pressed at their milliseconds, each for a moment.
fn pressed(keys: &[(u64, Key)]) -> Vec<(u64, Event)> {
    let press = |&(ms, key): &(u64, Key)| [(ms, Event::Key(key)), (ms + 60, Event::KeyUp(key))];
    keys.iter().flat_map(press).collect()
}

/// [`ended`] with the player's `inputs` and turns of `duration` (`h3_game::turn_duration_minutes`'
/// index), the window closed at `until`, the map given `more` (a town: none of the boxes of a player
/// without one).
fn timed(
    mut inputs: Vec<(u64, Event)>,
    duration: u8,
    until: u64,
    more: &str,
) -> Option<(Vec<String>, End)> {
    let install = crate::files::default_install();
    if !install.join("Data").exists() {
        return None;
    }
    let file = MapFile::with(
        // (The tests run beside one another.)
        &format!("parting-{}-{until}", inputs.len()),
        &format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2 }}, {{ at = [30, 30], owner = 1 }}]\n\
             view = [0, 0, 0]\n{more}"
        ),
        &[CASTLE],
    );
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&file.0, Some(&[0]), (0, duration), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let options = window::Options::for_play(&file.0, &Folders::new(install), None, true);
    inputs.push((until, Event::Quit));
    let hands = Box::new(Hands(inputs.into()));
    let mut win = Window::headless(800, 600, 0, hands);
    let host = (&mut win, &mut None, None);
    let (lines, _, end) = played(&game, &rules, &mut hot, host, &options).unwrap();
    Some((lines, end))
}

/// What the report `lines` tell of the question.
fn told(lines: &[String]) -> Vec<String> {
    let own = lines.iter().filter(|l| l.contains("the quit question"));
    own.map(|l| l.trim_start().split_once(": ").unwrap().1.to_owned())
        .collect()
}

#[test]
fn escape_asks_again_after_the_turn_s_time_took_its_question() {
    deep(outlasts);
}

/// As the test says (R-join-5): a minute's turn out under the question, the expiry's box closed, then
/// Escape in the viewer's next turn (a computer's between).
fn outlasts() {
    let keys = [
        (58_000, Key::Escape),
        (62_000, Key::Return),
        // (Without a town: told as the turn ends and as the next begins.)
        (64_000, Key::Return),
        (66_000, Key::Return),
        (70_000, Key::Escape),
        (71_000, Key::Return),
    ];
    let Some((lines, end)) = timed(pressed(&keys), 0, 80_000, "") else {
        return;
    };
    let asked = "Escape: the quit question";
    let answered = |how: &str| format!("the quit question answered: {how}");
    let all = [asked, &answered("Stays"), asked, &answered("Parts")];
    assert_eq!(told(&lines), all, "{lines:#?}");
    assert_eq!(end, End::MainMenu);
}

#[test]
fn a_lone_human_s_turns_run_out_one_after_another_with_nobody_there() {
    deep(nobody_there);
}

/// As the test says (E24's soak): a minute's turns, the expiry's box closed by its own 15 s each time. In
/// the second one the hero's screen is asked for while he walks and opens as he stands, before the reach
/// and the way under the mouse asked of the host there came: once the time run out closed it they came
/// and ran the loop again from 0, where the first turn's timer was met once more and told as one begun:
/// that turn's expiry put at 0, the days before played again.
fn nobody_there() {
    let town = "towns = [{ at = [25, 20], faction = 0, owner = 0, buildings = \"fort\" }]\n";
    let mut inputs = vec![(79_000, Event::Pointer(Some((424, 312))))];
    inputs.extend(pressed(&[(80_000, Key::Down)]));
    inputs.extend(pressed(&[(80_100, Key::Return)]));
    let Some((lines, end)) = timed(inputs, 0, 330_000, town) else {
        return;
    };
    let closed = |l: &String| l.contains("the hero screen closed: the turn is over");
    assert!(lines.iter().any(closed), "{lines:#?}");
    let told = |what: &str| {
        let told = lines
            .iter()
            .filter_map(|l| l.trim_start().split_once(" ms: "));
        let told = told.filter(|(_, line)| line.starts_with(what));
        told.map(|(ms, _)| ms.parse::<u32>().unwrap())
            .collect::<Vec<_>>()
    };
    let (out, next) = (told("the turn's time ran out"), told("End Turn, its time"));
    assert_eq!((out.len(), next.len()), (4, 4), "{lines:#?}");
    // Each box its 15 s, each turn its whole minute from its start on the screen.
    for (out, next) in out.iter().zip(&next) {
        assert!((15_000..15_100).contains(&(next - out)), "{lines:#?}");
    }
    for (next, out) in next.iter().zip(&out[1..]) {
        assert!((60_000..64_000).contains(&(out - next)), "{lines:#?}");
    }
    assert_eq!(end, End::Quit);
}

#[test]
fn escape_on_play_s_map_asks_and_its_ok_alone_ends_play() {
    deep(asks);
}

/// As the test says.
fn asks() {
    let asked = "Escape: the quit question";
    let Some((lines, end)) = ended(&[(1_000, Key::Escape), (1_600, Key::Escape)]) else {
        return;
    };
    // Its Cancel (Escape): play goes on until the window is closed, which ends the program.
    assert_eq!(told(&lines), [asked, "the quit question answered: Stays"]);
    assert_eq!(end, End::Quit);
    let keys = [
        (1_000, Key::Escape),
        (1_600, Key::Escape),
        (2_200, Key::Escape),
        (2_800, Key::Return),
    ];
    let (lines, end) = ended(&keys).unwrap();
    assert_eq!(
        told(&lines).last().unwrap(),
        "the quit question answered: Parts"
    );
    assert_eq!((told(&lines).len(), end), (4, End::MainMenu));
}
