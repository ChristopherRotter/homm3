//! A begun game's seats handed to play (E24 M8 T7e, `crate::connect::play_seat`'s way up to the
//! window) against the loopback host.

use super::super::super::{Loopback, uploaded_pair};
use super::super::Kept;
use super::*;
use crate::connect::{self, Taken, Waits};
use crate::hot_seat::tests::{hero, walk};
use crate::leaving::Seats;
use crate::play::End;
use crate::play::tests::start::{Begun, questions};
use crate::play::tests::{CASTLE, MapFile, PEASANTS};
use crate::start_gain;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, Pos, StartBonus};
use h3_protocol::wire::save::SavedGame;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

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
    assert!(!hers.shown().loaded && !his.shown().loaded);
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
fn each_player_of_a_begun_game_is_asked_of_its_bonus_s_combination_in_its_own_first_turn() {
    // E24 M6 (design-m6 §6.69, §6.70): both players' bonus is the Ring of Vitality, the third part of
    // the Elixir of Life (131) their heroes wear two of; Ann began the game, as blue.
    let (address, _shared, dir) = hosted("start-gain");
    let start = include_str!("../../../../../../../map/start/start.toml");
    let file = MapFile::with("online-start-gain", start, &[CASTLE, PEASANTS]);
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
    ready(&mut hers);
    ready(&mut his);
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
    // His view (red's) opens in his turn, the question over its map; hers waits, the question
    // before her turn's start's redraw once that turn is told.
    let blue = PlayerId::new(1);
    let mut red_s = Begun::of(his.online(), &compiled);
    let mut blue_s = Begun::of(hers.online(), &compiled);
    let whole = 131;
    assert_eq!(red_s.asks(his.online(), &compiled), Some((told[1], whole)));
    assert_eq!(
        blue_s.asks(hers.online(), &compiled),
        Some((told[0], whole))
    );
    red_s.boxes(his.online(), &compiled, |start| {
        assert_eq!(questions(&start.opening), [true]);
    });
    blue_s.boxes(hers.online(), &compiled, |start| {
        assert!(start.opening.is_empty());
        assert!(start.turns.iter().all(|next| next.before.is_none()));
    });
    let done = vec!["the combination 131 assembled".to_owned()];
    assert_eq!(red_s.yes(his.online(), &compiled), done);
    assert_eq!(red_s.asks(his.online(), &compiled), None);
    // Told of her turn while her view waits: the question the first thing of it.
    blue_s.grafts(hers.online(), &compiled, |online| {
        let ends = GameCommand::EndTurn {};
        let refused = his.online().play(PlayerId::new(0), ends).unwrap();
        assert_eq!(refused, None);
        let due = crate::remote::Sent::now() + SOON;
        while online.turn() != Some(blue) {
            assert!(crate::remote::Sent::now() < due, "never blue's turn");
            online.listen().unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    // Nor is it lost to a view that opens later in it.
    blue_s.boxes(hers.online(), &compiled, |start| {
        assert!(start.opening.is_empty());
        let last = start.turns.last().unwrap();
        assert_eq!(questions(&last.before.as_ref().unwrap().events), [true]);
    });
    assert_eq!(blue_s.yes(hers.online(), &compiled), done);
    let view = hers.online().seat(blue).unwrap().view.clone().unwrap();
    let details = h3_map_view::gained::details(&view, told[0]).unwrap();
    let worn: Vec<_> = details.worn.iter().flatten().map(|a| a.artifact).collect();
    // (Its Catapult too.)
    assert!(worn.contains(&131) && [94, 95, 96].iter().all(|part| !worn.contains(part)));
    // A seat taken again, past its game's opening, asks nothing.
    let mut again = Begun::of(hers.online(), &compiled);
    assert_eq!(again.asks(hers.online(), &compiled), None);
}

#[test]
fn a_loaded_game_s_players_are_asked_nothing_at_its_start() {
    // E24 M8, design-m8 §8.63: the same map and bonus as above, out of a save.
    let (address, shared, dir) = hosted("load-start-gain");
    let start = include_str!("../../../../../../../map/start/start.toml");
    let file = MapFile::with("load-start-gain", start, &[CASTLE]);
    let bytes = std::fs::read(&file.0).unwrap();
    let mut kept = friday(bytes, Vec::new());
    let save = kept.summary.save.as_mut().unwrap();
    for seat in &mut save.seats[..2] {
        seat.record.bonus = SetupBonus::Artifact;
    }
    let (mut ann, mut bob) = loaded(&address, (&shared, kept), &dir);
    let packs = repo().join("packs");
    let seats = Seats::beside(&dir.join("pins.txt"));
    let home = |name| (packs.as_path(), seats.clone(), name);
    let compiled = maps::rules().unwrap();
    for (link, name) in [(&mut ann.link, "Ann"), (&mut bob.link, "Bob")] {
        let mut taken = Taken::begun(link, &[], home(name)).unwrap();
        ready(&mut taken);
        let loaded = taken.shown().loaded;
        let online = taken.online();
        let told = online.first_told(online.host().player()).unwrap();
        assert!(told.bonus_artifact.is_some());
        // (A new game's player would be asked here.)
        assert_eq!(start_gain::of_seat(online, &compiled, false).len(), 1);
        assert!(loaded && start_gain::of_seat(online, &compiled, loaded).is_empty());
    }
}

/// A save of a game of two humans on the map's `file`, its journal's lines so far `lines`.
fn friday(file: Vec<u8>, lines: Vec<GameEntry>) -> Kept {
    let raw = h3_map::read(&file, &h3_map::Limits::default()).unwrap();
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
    }
    Kept {
        id: "9-0-1".to_owned(),
        key: "key".to_owned(),
        summary: MapSummary {
            save: Some(Box::new(save)),
            ..summary(&maps::entry("start.h3m".to_owned(), &raw, &rules()))
        },
        file,
        lines,
    }
}

/// `kept` loaded in a setup of the host `shared` at `address`, each of its two seated: red's client
/// and blue's.
fn loaded(address: &str, (shared, kept): (&Mutex<Shared>, Kept), dir: &Path) -> (Client, Client) {
    lock(shared).setups.saves = vec![kept.clone()];
    let mut ann = Client::new(address, "ann", dir);
    ann.link.open_setup(RULES, "Again", "Ann", true);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    let game = ann.link.view().unwrap().game;
    ann.link.send_list(vec![kept.summary]);
    ann.link.select_save(0, &kept.id, &kept.key);
    ann.shows("the save", |v| v.selection == Some(0));
    let mut bob = joined(address, (game, "Bob"), dir);
    settle(&mut [&mut ann, &mut bob]);
    ann.link.load();
    for client in [&mut ann, &mut bob] {
        client.until("its seat", |e| matches!(e, Event::Seated { .. }));
    }
    (ann, bob)
}

#[test]
fn a_save_loaded_in_the_setup_gives_its_seats_the_round_before_it() {
    // E24 L8b, the review's R-l8b-2: the server tells a loaded game's last round into the records
    // before its seats are taken, so a client that comes from the setup fetches it, as one that joins
    // does; blue's Replay Opponent Turn shows red's turn before the save.
    let near = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5] }, { at = [8, 7], owner = 1 }]\nview = [0, 0, 0]\n";
    let file = MapFile::new("load-told", near);
    let (mut red, blue, Loopback(shared)) = uploaded_pair("load-told-before", &file.0, None);
    let (ours, at) = hero(&red, RED);
    let east = Pos { x: at.x + 1, ..at };
    assert_eq!(red.play(RED, walk(ours, vec![east])).unwrap(), None);
    assert_eq!(red.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    let journal = lock(&shared).played[&1].2.clone();
    let kept = friday(std::fs::read(&file.0).unwrap(), journal);
    drop((red, blue));
    let dir = scratch("load-told");
    let address = lock(&shared).address.clone();
    let (mut ann, mut bob) = loaded(&address, (&shared, kept), &dir);
    let packs = repo().join("packs");
    let seats = Seats::beside(&dir.join("pins.txt"));
    let home = |name| (packs.as_path(), seats.clone(), name);
    for (link, name) in [(&mut ann.link, "Ann"), (&mut bob.link, "Bob")] {
        let mut taken = Taken::begun(link, &[], home(name)).unwrap();
        ready(&mut taken);
        assert!(taken.shown().loaded);
        let online = taken.online();
        let player = online.host().player();
        assert_eq!(online.turn(), (player == BLUE).then_some(BLUE));
        // The record from its first message, the server's.
        assert!(online.first_told(player).is_some());
        let mut lines = Vec::new();
        connect::checked(online, &mut lines).unwrap();
        assert!(lines[0].contains("messages 1 to "), "{lines:?}");
        let walked = online.others(player, online.leave(player).as_ref());
        assert_eq!(walked.is_some(), player == BLUE);
        let told = walked.into_iter().flat_map(|(record, _)| record.messages);
        let steps = told.filter(|m| match m {
            ServerMessage::GameEvents { events, .. } => {
                let moved = |e: &GameEvent| {
                    matches!(
                        e,
                        GameEvent::Adventure {
                            event: AdventureEvent::HeroStepped { .. }
                        }
                    )
                };
                events.iter().any(moved)
            }
            _ => false,
        });
        assert_eq!(steps.count() > 0, player == BLUE);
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
