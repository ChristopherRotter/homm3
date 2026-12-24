//! A begun game's seats handed to play (E24 M8 T7e, `crate::connect::play_seat`'s way up to the
//! window) against the loopback host.

use super::*;
use crate::connect::{self, Taken, Waits};
use crate::leaving::Seats;
use crate::play::End;
use crate::play::tests::{CASTLE, MapFile, assembled};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{GameCommand, StartBonus};
use h3_protocol::wire::save::SavedGame;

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
fn a_begun_game_s_host_alone_is_asked_of_the_combination_its_bonus_completed() {
    // E24 M6 T9 (design-m6 §6.69): both players' bonus is the Ring of Vitality, the third part of
    // the Elixir of Life (131) their heroes wear two of; Ann began the game, as blue.
    let (address, _shared, dir) = hosted("start-gain");
    let start = include_str!("../../../../../../../map/start/start.toml");
    let file = MapFile::with("online-start-gain", start, &[CASTLE]);
    let bytes = std::fs::read(&file.0).unwrap();
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
    let entry = maps::entry("start.h3m".to_owned(), &raw, &rules());
    let mut ann = Client::new(&address, "ann", &dir);
    let game = opened_with(&mut ann, &[entry]);
    let mut bob = joined(&address, (game, "Bob"), &dir);
    let artifact = SetupChoice::Bonus(SetupBonus::Artifact);
    ann.link.set(1, artifact);
    bob.link.set(0, artifact);
    settle(&mut [&mut ann, &mut bob]);
    ann.link.begin(bytes);
    for client in [&mut ann, &mut bob] {
        client.until("its seat", |e| matches!(e, Event::Seated { .. }));
    }
    let packs = repo().join("packs");
    let seats = Seats::beside(&dir.join("pins.txt"));
    let home = |name| (packs.as_path(), seats.clone(), name);
    let mut hers = Taken::begun(&mut ann.link, &[], home("Ann")).unwrap();
    let mut his = Taken::begun(&mut bob.link, &[], home("Bob")).unwrap();
    assert!(!hers.asks());
    ready(&mut hers);
    ready(&mut his);
    assert_eq!([hers.asks(), his.asks()], [true, false]);
    // Each is told its own hero's alone; the other's kind of bonus is public.
    let compiled = maps::rules().unwrap();
    let told = [&mut hers, &mut his].map(|taken| {
        let online = &*taken.online();
        let view = online.first_told(online.host().player()).unwrap();
        let of = |k: usize| view.players[k].bonus;
        assert_eq!([of(0), of(1)], [Some(StartBonus::Artifact); 2]);
        let given = view.bonus_artifact.unwrap();
        assert_eq!(given.artifact, 94);
        assert!(view.hero_list.contains(&given.hero));
        given.hero
    });
    assert_ne!(told[0], told[1]);
    // Her yes waits for her turn, red's before it: then the engine assembles, and a game under way
    // asks nothing again.
    let (yes, blue) = ((told[0], 131), PlayerId::new(1));
    assert_eq!(assembled(hers.online(), &compiled, yes), (vec![], true));
    let ends = GameCommand::EndTurn {};
    let refused = his.online().play(PlayerId::new(0), ends).unwrap();
    assert_eq!(refused, None);
    let due = crate::remote::Sent::now() + SOON;
    while hers.online().turn() != Some(blue) {
        assert!(crate::remote::Sent::now() < due, "never blue's turn");
        hers.online().listen().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    let done = vec!["the combination 131 assembled".to_owned()];
    assert_eq!(assembled(hers.online(), &compiled, yes), (done, false));
    let view = hers.online().seat(blue).unwrap().view.clone().unwrap();
    let details = h3_map_view::gained::details(&view, told[0]).unwrap();
    let worn: Vec<_> = details.worn.iter().flatten().map(|a| a.artifact).collect();
    // (Its Catapult too.)
    assert!(worn.contains(&131) && [94, 95, 96].iter().all(|part| !worn.contains(part)));
    assert!(!hers.asks());
}

#[test]
fn a_loaded_game_s_host_is_asked_nothing_at_its_start() {
    // E24 M8, design-m8 §8.63: the same map and bonus as above, out of a save.
    let (address, shared, dir) = hosted("load-start-gain");
    let start = include_str!("../../../../../../../map/start/start.toml");
    let file = MapFile::with("load-start-gain", start, &[CASTLE]);
    let bytes = std::fs::read(&file.0).unwrap();
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
    let mut save = SavedGame {
        name: "Friday".to_owned(),
        game: 9,
        made_ms: WireU64(1),
        began: 2,
        difficulty: 1,
        duration: 10,
        seats: Default::default(),
    };
    for seat in &mut save.seats[..2] {
        seat.human = true;
        seat.record.bonus = SetupBonus::Artifact;
    }
    let kept = super::super::Kept {
        id: "9-0-1".to_owned(),
        key: "key".to_owned(),
        summary: MapSummary {
            save: Some(Box::new(save)),
            ..summary(&maps::entry("start.h3m".to_owned(), &raw, &rules()))
        },
        file: bytes,
    };
    lock(&shared).setups.saves = vec![kept.clone()];
    let mut ann = Client::new(&address, "ann", &dir);
    ann.link.open_setup(RULES, "Again", "Ann", true);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    let game = ann.link.view().unwrap().game;
    ann.link.send_list(vec![kept.summary]);
    ann.link.select_save(0, &kept.id, &kept.key);
    ann.shows("the save", |v| v.selection == Some(0));
    let mut bob = joined(&address, (game, "Bob"), &dir);
    settle(&mut [&mut ann, &mut bob]);
    ann.link.load();
    for client in [&mut ann, &mut bob] {
        client.until("its seat", |e| matches!(e, Event::Seated { .. }));
    }
    let packs = repo().join("packs");
    let seats = Seats::beside(&dir.join("pins.txt"));
    let mut hers = Taken::begun(&mut ann.link, &[], (packs.as_path(), seats, "Ann")).unwrap();
    ready(&mut hers);
    let player = hers.online().host().player();
    let told = hers.online().first_told(player).unwrap();
    assert!(told.bonus_artifact.is_some());
    // (A new game's host would be asked here.)
    let compiled = maps::rules().unwrap();
    assert!(crate::start_gain::of_seat(hers.online(), &compiled, true).is_some());
    assert!(!hers.shown().host && !hers.asks());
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
