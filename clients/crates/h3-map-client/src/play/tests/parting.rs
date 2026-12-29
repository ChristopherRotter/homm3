//! Escape over play's map (`crate::window`'s `parting`; `docs/epics/E24-design-last.md` §9.77), in play's
//! own window loop on a window with no display: the original's question, its Cancel, its OK.

use std::collections::VecDeque;

use h3_sdl::{Event, Key, Script, Waited, Window};

use super::{MapFile, deep};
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
    let install = crate::files::default_install();
    if !install.join("Data").exists() {
        return None;
    }
    let file = MapFile::new(
        "parting",
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5], class = 2 }, { at = [30, 30], owner = 1 }]\n\
         view = [0, 0, 0]\n",
    );
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&file.0, Some(&[0]), (0, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let options = window::Options::for_play(&file.0, &Folders::new(install), None, true);
    let press = |&(ms, key): &(u64, Key)| [(ms, Event::Key(key)), (ms + 60, Event::KeyUp(key))];
    let events = keys.iter().flat_map(press).chain([(6_000, Event::Quit)]);
    let hands = Box::new(Hands(events.collect()));
    let mut win = Window::headless(800, 600, 0, hands);
    let host = (&mut win, &mut None, None);
    let (lines, _, end) = played(&game, &rules, &mut hot, host, &options).unwrap();
    Some((lines, end))
}

#[test]
fn escape_on_play_s_map_asks_and_its_ok_alone_ends_play() {
    deep(asks);
}

/// As the test says.
fn asks() {
    let told = |lines: &[String]| -> Vec<String> {
        let own = lines.iter().filter(|l| l.contains("the quit question"));
        own.map(|l| l.trim_start().split_once(": ").unwrap().1.to_owned())
            .collect()
    };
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
