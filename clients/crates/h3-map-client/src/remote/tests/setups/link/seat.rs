//! A begun game's seats handed to play (E24 M8 T7e, `crate::connect::play_seat`'s way up to the
//! window) against the loopback host.

use super::*;
use crate::connect::{self, Taken, Waits};
use crate::leaving::Seats;
use crate::play::End;

/// The players' `names`, red first.
fn names(names: [&str; 2]) -> [Option<String>; 8] {
    std::array::from_fn(|k| names.get(k).map(|&name| name.to_owned()))
}

/// `taken` polled until its view may open.
fn ready(taken: &mut Taken) {
    let due = crate::remote::Sent::now() + 3 * SOON;
    while !taken.waits().unwrap().done() {
        assert!(crate::remote::Sent::now() < due, "never ready");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_begun_game_s_seats_go_to_play_with_the_setup_s_names_and_the_wait_s_lines() {
    let (address, _shared, dir) = hosted("to-play");
    let mut ann = Client::new(&address, "ann", &dir);
    let game = opened(&mut ann);
    let mut bob = joined(&address, (game, "Bob"), &dir);
    ann.link.set_options(3, 10);
    settle(&mut [&mut ann, &mut bob]);
    let packs = repo().join("packs");
    let seats = Seats::beside(&dir.join("pins.txt"));
    let home = |name| (packs.as_path(), seats.clone(), name);
    assert!(Taken::begun(&mut ann.link, &[], home("Ann")).is_none());
    let (file, start) = map(START);
    ann.link.begin(file);
    for client in [&mut ann, &mut bob] {
        client.until("its seat", |e| matches!(e, Event::Seated { .. }));
    }
    // Bob's line of the wait; one of a slot nobody holds is no player's.
    let said = [(1, "good luck".to_owned()), (5, "boo".to_owned())];
    let mut hers = Taken::begun(&mut ann.link, &said, home("Ann")).unwrap();
    let mut his = Taken::begun(&mut bob.link, &[], home("Bob")).unwrap();
    assert!(Taken::begun(&mut bob.link, &[], home("Bob")).is_none());
    assert_eq!(hers.shown().names, names(["Bob", "Ann"]));
    assert_eq!(hers.shown().said, [(0, "good luck".to_owned())]);
    assert_eq!(
        (hers.shown().land.as_str(), hers.shown().difficulty),
        (&*start.name, 3)
    );
    assert_eq!(his.shown().names, hers.shown().names);
    // Red's view opens in its turn, Blue's in another player's.
    for (taken, colour) in [(&mut hers, 1), (&mut his, 0)] {
        ready(taken);
        assert_eq!(taken.colour(), Some(colour));
        let mut lines = Vec::new();
        let record = taken.close(&End::MainMenu, true, &mut lines).unwrap();
        assert!(!record.is_empty() && lines[0].starts_with("the seat's record: the server's"));
        assert_eq!(
            taken.close(&End::MainMenu, false, &mut lines).unwrap(),
            record
        );
        assert_eq!(lines.len(), 1);
    }
}

#[test]
fn a_seat_is_dialed_by_connect_s_arguments_and_lost_without_its_rules() {
    let (address, _shared, dir) = hosted("by-arguments");
    let line = |line: &str| {
        let (dir, packs) = (dir.display(), repo().join("packs"));
        let line = format!(
            "{address} {line} --pins {dir}/seat.txt --packs {}",
            packs.display()
        );
        let args: Vec<String> = line.split(' ').map(str::to_owned).collect();
        connect::Options::parse(&args).unwrap()
    };
    let file = repo().join("fixtures/maps/e08-duel-36.h3m");
    let upload = format!("--upload {} --rules {RULES} --player 0", file.display());
    let mut lines = Vec::new();
    let mut taken = connect::dialed(&line(&upload), &mut lines).unwrap();
    assert_eq!(taken.shown().title, file);
    assert_eq!(taken.shown().names, [const { None }; 8]);
    // Its game waits for the other player: nothing to open a view on, whatever the rules do.
    let Waits { view, .. } = taken.waits().unwrap();
    assert!(view);
    let record = dir.join("blue.jsonl");
    let blue = format!("--game 1 --player 1 --record {}", record.display());
    let mut blue = connect::dialed(&line(&blue), &mut lines).unwrap();
    assert_eq!(
        blue.shown().title,
        Path::new(&format!("game 1 on {address}"))
    );
    ready(&mut taken);
    ready(&mut blue);
    let text = blue.close(&End::Quit, true, &mut lines).unwrap();
    assert_eq!(std::fs::read_to_string(record).unwrap(), text);
    // Other packs than the game's: no rules to play it under.
    let mut other = line("--game 1 --player 1 --token token-1-1");
    other.packs = dir.join("no-packs");
    let mut lost = connect::dialed(&other, &mut lines).unwrap();
    let due = crate::remote::Sent::now() + SOON;
    while lost.waits().is_ok() {
        assert!(crate::remote::Sent::now() < due, "no failure");
        std::thread::sleep(Duration::from_millis(5));
    }
}
