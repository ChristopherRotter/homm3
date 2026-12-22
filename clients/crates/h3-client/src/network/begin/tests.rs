//! A seat on its way into play without a server: what it waits for is made up.

use std::collections::VecDeque;

use super::*;

/// A seat that tells what it waits for, a turn after the other, then lost.
#[derive(Debug, Default)]
struct Told(VecDeque<Waits>);

impl Waiting for Told {
    fn waits(&mut self) -> Result<Waits, String> {
        self.0.pop_front().ok_or_else(|| "gone".to_owned())
    }
}

const fn waits(view: bool, rules: bool) -> Waits {
    Waits { view, rules }
}

/// The seat that tells `turns`.
fn told<const N: usize>(turns: [Waits; N]) -> Told {
    Told(turns.into())
}

#[test]
fn a_guest_s_seat_grows_the_bar_by_its_parts_and_is_ready_once() {
    let turns = [
        waits(true, true),
        waits(true, false),
        waits(false, false),
        waits(false, false),
    ];
    let mut launch = Launch::of(told(turns), false);
    let receiving = |done| Some(Transfer::new(false, done, 1));
    assert_eq!(launch.transfer(), receiving(0));
    assert_eq!(launch.pass(), Went::default());
    let went = launch.pass();
    assert_eq!((went.steps, went.changed, went.ready), (1, false, false));
    assert_eq!(launch.transfer(), receiving(0));
    let went = launch.pass();
    assert_eq!((went.steps, went.changed, went.ready), (1, true, true));
    // Play may start: the corner window gone, nothing more read before it.
    assert_eq!(launch.transfer(), None);
    assert_eq!(launch.pass(), Went::default());
    assert_eq!(launch.seat().unwrap().0.len(), 1);
}

#[test]
fn a_guest_s_view_come_first_shows_its_transfer_whole() {
    let mut launch = Launch::of(told([waits(false, true)]), false);
    let went = launch.pass();
    assert_eq!((went.steps, went.changed, went.ready), (1, true, false));
    assert_eq!(launch.transfer(), Some(Transfer::new(false, 1, 1)));
}

#[test]
fn the_host_s_seat_shows_its_file_sent_until_it_is_ready() {
    let mut launch = Launch::of(told([waits(true, true), waits(false, true)]), true);
    let sent = Some(Transfer::new(true, 1, 1));
    assert_eq!(launch.transfer(), sent);
    launch.pass();
    let went = launch.pass();
    assert_eq!((went.steps, went.changed), (1, false));
    assert_eq!(launch.transfer(), sent);
}

#[test]
fn a_seat_lost_before_its_play_is_told_and_given_to_no_play() {
    let mut launch = Launch::of(told([waits(true, false)]), false);
    launch.pass();
    assert_eq!(launch.pass().lost.as_deref(), Some("gone"));
    assert_eq!(launch.transfer(), None);
    assert_eq!(launch.pass(), Went::default());
    assert!(launch.seat().is_none());
    // Nor one that still waits.
    assert!(Launch::of(told([]), false).seat().is_none());
}

/// Passes of `launch` until something comes, a dial's thread meanwhile.
fn next<S: Waiting>(launch: &mut Launch<S>) -> Went {
    loop {
        let went = launch.pass();
        if went != Went::default() {
            return went;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn a_seat_dialed_beside_the_window_tells_what_happened_and_goes_on_or_is_lost() {
    let dialed = |seat: Result<Told, String>| {
        let dialing = thread::spawn(move || (seat, vec!["dialed".to_owned()]));
        Launch::at(Stage::Dialing(dialing), false)
    };
    let mut launch = dialed(Ok(told([waits(false, false)])));
    assert_eq!(launch.transfer(), Some(Transfer::new(false, 0, 1)));
    let went = next(&mut launch);
    assert_eq!((went.steps, went.ready), (3, true));
    assert_eq!(went.notes, ["dialed"]);
    let mut launch = dialed(Err("refused: NoSuchGame".to_owned()));
    let went = next(&mut launch);
    assert_eq!(went.lost.as_deref(), Some("refused: NoSuchGame"));
    assert_eq!(went.notes, ["dialed"]);
    let mut launch: Launch<Told> = Launch::at(
        Stage::Dialing(thread::spawn(|| panic!("a dial that ends so"))),
        false,
    );
    let went = next(&mut launch);
    assert_eq!(went.lost.as_deref(), Some("the seat's thread ended"));
    // A server that is not there.
    let nobody = online("ws://127.0.0.1:1 --game 1 --player 0 --pins /nowhere/pins.txt").unwrap();
    assert!(next(&mut Launch::dialing(nobody).unwrap()).lost.is_some());
}

#[test]
fn a_line_s_arguments_are_connect_s() {
    let split = |line: &str| arguments(line).unwrap();
    assert_eq!(
        split("  a  --b 'c d' \"e's\"f \"\" "),
        ["a", "--b", "c d", "e'sf", ""]
    );
    assert!(split(" ").is_empty());
    assert!(arguments("a 'b").unwrap_err().contains("does not close"));
    let options = online("ws://here:1 --host 'Our night' --map \"a map.h3m\"").unwrap();
    assert_eq!(options.address, "ws://here:1");
    assert!(online("--game 1 --player 0").is_err());
    assert!(online("ws://here --game 1 --player 0 --window").is_err());
    assert!(online("ws://here --game 1 --player 0 --days 2").is_err());
    assert!(online("ws://here 'x").is_err());
}
