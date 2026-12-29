//! A saved game loaded over the link (E24 M8, design-m8 §8.63): its lobby's mode, the host's save
//! named with its key, the server's own summary, the colours, Load into the seats.

use h3_protocol::wire::WireU64;
use h3_protocol::wire::save::{SavedGame, SavedSeat};
use h3_protocol::wire::setup::SetupRecord;

use super::super::Kept;
use super::*;

/// The start map saved as `name`: tan a computer's, red and blue its humans'.
fn kept(name: &str) -> Kept {
    let (file, entry) = map(START);
    let mut seats: [SavedSeat; 8] = Default::default();
    for (seat, player) in seats.iter_mut().zip(["Ann", "Bob"]) {
        (seat.human, seat.name) = (true, player.to_owned());
        seat.record = SetupRecord {
            bonus: SetupBonus::Gold,
            ..SetupRecord::default()
        };
    }
    let mut summary = summary(&entry);
    summary.save = Some(Box::new(SavedGame {
        name: name.to_owned(),
        game: 9,
        made_ms: WireU64(5_000),
        began: 2,
        difficulty: 3,
        duration: 7,
        seats,
    }));
    Kept {
        id: format!("9-0-{name}"),
        key: format!("key {name}"),
        summary,
        file,
        lines: Vec::new(),
    }
}

/// `host`'s setup of a load, named "Friday night", its list the saves `kept` as its files told them:
/// its id.
fn loading(host: &mut Client, kept: &[Kept]) -> u32 {
    host.link.open_setup(RULES, "Friday night", "Ann", true);
    host.until("the setup", |e| matches!(e, Event::Opened(_)));
    let view = host.link.view().unwrap();
    assert!(view.load && view.selection.is_none());
    let game = view.game;
    let list = kept.iter().map(|kept| kept.summary.clone()).collect();
    host.link.send_list(list);
    game
}

#[test]
fn a_saved_game_is_loaded_by_its_host_with_everyone_at_once() {
    let (address, shared, dir) = hosted("load");
    let mut friday = kept("Friday");
    lock(&shared).setups.saves = vec![friday.clone()];
    // The server's own knows more than the file told.
    lock(&shared).setups.saves[0].summary.description = "The server's".to_owned();
    let mut ann = Client::new(&address, "ann", &dir);
    let game = loading(&mut ann, &[friday.clone(), kept("Gone")]);
    ann.link.select_save(0, &friday.id, &friday.key);
    assert_eq!(
        ann.link.unanswered().collect::<Vec<_>>(),
        [Request::Maps, Request::Select(Some(0))]
    );
    ann.until("the server's summary", |e| *e == Event::Entry(0));
    ann.until("the heroes", |e| *e == Event::Heroes);
    ann.shows("the save", |v| v.selection == Some(0));
    friday.summary.description = "The server's".to_owned();
    assert_eq!(ann.link.selected(), Some(&friday.summary));
    let view = ann.link.view().unwrap();
    assert_eq!((view.difficulty, view.duration), (3, 7));
    assert_eq!(
        (slot_colour(view, 0), view.record(1).bonus),
        (Some(0), SetupBonus::Gold)
    );
    settle(&mut [&mut ann]);
    // Another's key, a save not there: one answer, the selection as it was; nothing else to choose.
    for (save, key) in [(friday.id.as_str(), "no"), ("9-0-Gone", "key Gone")] {
        ann.link.select_save(1, save, key);
        let refused = (Some(Request::Select(Some(1))), Refusal::NoSuchSave);
        assert_eq!(ann.refused(), refused);
    }
    ann.link.set(0, SetupChoice::Bonus(SetupBonus::Artifact));
    assert_eq!(ann.refused().1, Refusal::BadChoice);
    assert_eq!(ann.link.view().unwrap().selection, Some(0));
    // Alone it does not load.
    ann.link.load();
    assert_eq!(
        ann.refused(),
        (Some(Request::Begin), Refusal::TooFewPlayers)
    );
    // Bob joins as any lobby, on the save's blue; the host moves him, and back.
    let mut bob = joined(&address, (game, "Bob"), &dir);
    assert!(bob.link.view().unwrap().load);
    assert_eq!(bob.link.selected(), Some(&friday.summary));
    bob.shows("his blue", |v| slot_colour(v, 1) == Some(1));
    ann.link.give_colours(colours([Some(1), Some(0), None]));
    settle(&mut [&mut ann]);
    bob.shows("his red", |v| slot_colour(v, 1) == Some(0));
    // Load, asked once, seats both; no file goes.
    ann.link.load();
    ann.link.load();
    assert_eq!(ann.link.uploaded(), None);
    for (client, player) in [(&mut ann, 1), (&mut bob, 0)] {
        client.until("the wait", |e| *e == Event::Beginning);
        let seated = client.until("its seat", |e| matches!(e, Event::Seated { .. }));
        assert!(
            matches!(seated.last(), Some(Event::Seated { player: p, .. }) if *p == player),
            "{seated:?}"
        );
        let seat = client.link.take_seat().unwrap();
        assert_eq!(seat.turn_ms(), Some(20 * 60_000));
    }
}

#[test]
fn a_save_the_server_cannot_go_on_with_leaves_the_lobby() {
    let (address, shared, dir) = hosted("unreadable");
    let mut friday = kept("Friday");
    let mut ann = Client::new(&address, "ann", &dir);
    lock(&shared).setups.saves = vec![friday.clone()];
    let game = loading(&mut ann, &[friday.clone()]);
    ann.link.select_save(0, &friday.id, &friday.key);
    ann.shows("the save", |v| v.selection == Some(0));
    let mut bob = joined(&address, (game, "Bob"), &dir);
    ann.shows("Bob's blue", |v| slot_colour(v, 1) == Some(1));
    // Its game's rules or map gone since: Load ends where it began, the host told why.
    friday.file = b"no map".to_vec();
    lock(&shared).setups.saves = vec![friday];
    ann.link.load();
    bob.until("the wait", |e| *e == Event::Beginning);
    assert_eq!(
        ann.refused(),
        (Some(Request::Begin), Refusal::SaveUnreadable)
    );
    bob.shows("the lobby again", |v| !v.beginning);
    assert_eq!(ann.link.stage(), Stage::Setup);
    // Outside a setup there is nothing to load.
    let mut lone = Client::new(&address, "lone", &dir);
    lone.link.load();
    assert!(lone.link.settled());
}
