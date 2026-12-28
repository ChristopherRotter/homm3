//! The setup's link against the loopback host (E24 M8 T7b3; the host's setups: [`super`]): the
//! lobby, a setup opened, joined, chosen in and begun into its seats, each request's refusal told
//! with its request, the slots' and the host's leaving, the pace, a lobby's time over, a silent
//! server.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use h3_battle_client::maps;
use h3_contracts::PlayerId;
use h3_protocol::session::ConnId;
use h3_protocol::wire::setup::{SetupBonus, SetupCause, SetupChoice, SetupHeroes, SetupLook};
use h3_protocol::wire::{GoodbyeReason, Refusal, ServerMessage};
use h3_view::shell::scenario::Entry;

use super::super::{RULES, Shared, host, lock, reply, repo, rules, scratch};
use crate::host::Host as _;
use crate::setup::{Event, Link, MapSummary, Request, Stage, heroes, summary};

mod load;
mod seat;

/// The start map: red and blue a human's, tan the computer's alone.
const START: &str = "e10-start-36.h3m";

/// Another map.
const OTHER: &str = "e10-goal-pickup-36.h3m";

/// The longest a test waits for one event.
const SOON: Duration = Duration::from_secs(20);

/// The fixture map `name`: its file and its entry.
pub(super) fn map(name: &str) -> (Vec<u8>, Entry) {
    let file = std::fs::read(repo().join("fixtures/maps").join(name)).unwrap();
    let raw = h3_map::read(&file, &h3_map::Limits::default()).unwrap();
    let entry = maps::entry(name.to_owned(), &raw, &rules());
    (file, entry)
}

/// A client of the setups at a host: its link and the events come and not looked at yet.
struct Client {
    link: Link,
    came: Vec<Event>,
}

impl Client {
    /// Dialed and welcomed, the lobby's list come; its pins in `dir`.
    fn new(address: &str, name: &str, dir: &Path) -> Self {
        let link = Link::dial(address, name, &dir.join(format!("{name}.txt"))).unwrap();
        let mut client = Self {
            link,
            came: Vec::new(),
        };
        client.until("listed", |e| *e == Event::Listed);
        client
    }

    /// The events come up to the first that is `wanted`, that one last.
    fn until(&mut self, what: &str, wanted: impl Fn(&Event) -> bool) -> Vec<Event> {
        let due = crate::remote::Sent::now() + SOON;
        loop {
            if let Some(at) = self.came.iter().position(&wanted) {
                return self.came.drain(..=at).collect();
            }
            assert!(
                crate::remote::Sent::now() < due,
                "{what} never came: {:?}",
                self.came
            );
            self.came.extend(self.link.wait(Duration::from_millis(200)));
        }
    }

    /// The next refusal: its request and its reason.
    fn refused(&mut self) -> (Option<Request>, Refusal) {
        let events = self.until("a refusal", |e| matches!(e, Event::Refused { .. }));
        match events.last() {
            Some(&Event::Refused { request, reason }) => (request, reason),
            other => panic!("{other:?}"),
        }
    }

    /// Reads until the state is as `shown` asks.
    fn shows(&mut self, what: &str, shown: impl Fn(&crate::setup::SetupView) -> bool) {
        let due = crate::remote::Sent::now() + SOON;
        while !self.link.view().is_some_and(&shown) {
            assert!(
                crate::remote::Sent::now() < due,
                "{what} never shown: {:?} {:?}",
                self.link.view(),
                self.came
            );
            self.came.extend(self.link.wait(Duration::from_millis(200)));
        }
    }
}

/// Every request of `clients` sent and answered.
fn settle(clients: &mut [&mut Client]) {
    let due = crate::remote::Sent::now() + SOON;
    while !clients.iter().all(|c| c.link.settled()) {
        for client in &mut *clients {
            let events = client.link.wait(Duration::from_millis(5));
            client.came.extend(events);
        }
        assert!(crate::remote::Sent::now() < due, "never answered");
    }
}

/// `client` opened a setup named "Duel night" as Ann with the start map and another listed, the
/// start map selected and slot 0 blue, the advanced options shown (a guest then takes the first
/// colour free): its id.
fn opened(client: &mut Client) -> u32 {
    opened_with(client, &[map(START).1, map(OTHER).1])
}

/// [`opened`] with the `entries` listed.
fn opened_with(client: &mut Client, entries: &[Entry]) -> u32 {
    client.link.open_setup(RULES, "Duel night", "Ann", false);
    client.until("the setup", |e| matches!(e, Event::Opened(_)));
    let game = client.link.view().unwrap().game;
    client.link.show_panel(2);
    client.link.send_list(entries.iter().map(summary).collect());
    client.link.select(Some(0), heroes(&entries[0].heroes));
    client.link.give_colours(colours([Some(1), None, None]));
    client.shows("Ann's blue", |v| slot_colour(v, 0) == Some(1));
    game
}

/// The first slots' colours `first`, the others none.
fn colours(first: [Option<u8>; 3]) -> [Option<u8>; 8] {
    std::array::from_fn(|k| first.get(k).copied().flatten())
}

/// The colour `slot` holds.
fn slot_colour(view: &crate::setup::SetupView, slot: usize) -> Option<u8> {
    view.slots[slot].as_ref().and_then(|s| s.colour)
}

/// A guest named `name` of the setup `game`, its list come.
fn joined(address: &str, (game, name): (u32, &str), dir: &Path) -> Client {
    let mut client = Client::new(address, name, dir);
    client.link.join_setup(game, name);
    client.until("its slot", |e| *e == Event::Joined(game));
    client.until("the list", |e| *e == Event::List(0));
    client
}

/// A host and a scratch folder.
fn hosted(name: &str) -> (String, Arc<Mutex<Shared>>, std::path::PathBuf) {
    let (address, shared) = host();
    (address, shared, scratch(&format!("setup-{name}")))
}

#[test]
fn a_setup_is_opened_joined_chosen_in_and_begun_into_its_seats() {
    let (address, shared, dir) = hosted("whole");
    let mut ann = Client::new(&address, "ann", &dir);
    assert_eq!(ann.link.stage(), Stage::Lobby);
    let lobby = ann.link.lobby().unwrap();
    assert_eq!((lobby.rules[0].id.as_str(), lobby.setups.len()), (RULES, 0));
    let game = opened(&mut ann);
    assert!(ann.link.is_host());
    assert_eq!((ann.link.slot(), ann.link.colour()), (Some(0), Some(1)));
    // Bob finds it listed, joins and has the host's list and the selected map's heroes.
    let mut bob = Client::new(&address, "bob", &dir);
    let row = bob.link.lobby().unwrap().setups[0].clone();
    assert_eq!(
        (row.game, row.name.as_str(), row.host.as_str(), row.slots),
        (game, "Duel night", "Ann", 1)
    );
    bob.link.join_setup(game, "Bob");
    bob.until("his slot", |e| *e == Event::Joined(game));
    bob.until("the list", |e| *e == Event::List(0));
    let start = map(START).1;
    assert_eq!(bob.link.list(), [summary(&start), summary(&map(OTHER).1)]);
    assert_eq!(bob.link.selected(), Some(&summary(&start)));
    assert!(bob.link.listed() && ann.link.listed());
    bob.until("the heroes", |e| *e == Event::Heroes);
    assert_eq!(bob.link.heroes(), &heroes(&start.heroes));
    // The server gave Bob the colour free.
    assert_eq!(bob.link.colour(), Some(0));
    assert!(!bob.link.is_host());
    let arrived = ann.until("Bob", |e| {
        matches!(
            e,
            Event::State {
                cause: SetupCause::Joined { slot: 1 },
                ..
            }
        )
    });
    let Some(Event::State { name, .. }) = arrived.last() else {
        panic!("{arrived:?}")
    };
    assert_eq!(name.as_deref(), Some("Bob"));
    // The choices: Bob's bonus; the host's options, panel, list's look and the computer's
    // handicap; the two colours exchanged and back, Bob's bonus his own through it.
    let look = SetupLook {
        key: 1,
        descending: true,
        size: 36,
        top: 0,
    };
    ann.link.show_list(look);
    bob.link.set(0, SetupChoice::Bonus(SetupBonus::Gold));
    ann.link.set_options(3, 9);
    ann.link.show_panel(3);
    ann.link.set(2, SetupChoice::Handicap(1));
    settle(&mut [&mut ann, &mut bob]);
    for held in [[Some(0), Some(1), None], [Some(1), Some(0), None]] {
        ann.link.give_colours(colours(held));
        settle(&mut [&mut ann]);
        for client in [&mut ann, &mut bob] {
            client.shows("the exchange", |v| slot_colour(v, 1) == held[1]);
        }
    }
    for client in [&mut ann, &mut bob] {
        client.shows("the choices", |v| {
            v.record(0).bonus == SetupBonus::Gold
                && (v.difficulty, v.duration, v.panel) == (3, 9, 3)
                && (v.record(2).handicap, v.look) == (1, look)
        });
    }
    // The chat: told the others with the sayer's name; the ping back to the sayer.
    bob.link.say("hello").unwrap();
    assert!(bob.link.say("").is_err());
    let said = Event::Said {
        slot: 1,
        name: "Bob".to_owned(),
        text: "hello".to_owned(),
    };
    ann.until("Bob's line", |e| *e == said);
    ann.link.ping();
    ann.until("the ping", |e| matches!(e, Event::Pinged(_)));
    // Begin with another file: refused, the setup as it was; then its own.
    ann.link.begin(map(OTHER).0);
    let share = ann.link.uploaded().unwrap();
    assert_eq!(share, (0, map(OTHER).0.len()));
    assert_eq!(ann.refused(), (Some(Request::Begin), Refusal::OtherMap));
    bob.until("the wait", |e| *e == Event::Beginning);
    assert_eq!(ann.link.uploaded(), None);
    bob.shows("the setup going on", |v| !v.beginning);
    ann.shows("the setup going on", |v| !v.beginning);
    let file = map(START).0;
    ann.link.begin(file.clone());
    let seats = [(&mut ann, 1, 1), (&mut bob, 0, 0)].map(|(client, player, colour)| {
        let events = client.until("its seat", |e| matches!(e, Event::Seated { .. }));
        assert!(events.contains(&Event::Beginning), "{events:?}");
        let seated = Event::Seated {
            game,
            player,
            colour: Some(colour),
        };
        assert_eq!(events.last(), Some(&seated));
        assert_eq!(client.link.stage(), Stage::Seated);
        let remote = client.link.take_seat().unwrap();
        assert!(client.link.take_seat().is_none());
        assert_eq!(
            (remote.game(), remote.player()),
            (game, PlayerId::new(player))
        );
        // The setup's duration is the turn's: `turndur.txt`'s tenth record, thirty minutes.
        assert_eq!(remote.turn_ms(), Some(1_800_000));
        remote
    });
    // Each seat is told its game over the setup's own connection.
    for remote in seats {
        let own = remote.player();
        let mut online = remote.seated();
        let red = own == PlayerId::new(0);
        let day = |online: &crate::remote::Online| {
            let view = online.seat(own).and_then(|s| s.view.as_ref());
            view.map(|view| view.day)
        };
        while day(&online).is_none() || (red && online.turn().is_none()) {
            online.host().wait(SOON).unwrap();
            online.listen().unwrap();
        }
        assert_eq!((day(&online), online.turn()), (Some(1), red.then_some(own)));
    }
    let shared = lock(&shared);
    let (_, setup, _) = &shared.played[&game];
    let humans: Vec<bool> = setup.players.iter().map(|p| p.human).collect();
    assert_eq!((humans, setup.difficulty), (vec![true, true, false], 3));
    assert_eq!(setup.players[0].bonus, Some(h3_game::BonusChoice::Gold));
}

#[test]
fn each_refused_request_is_told_with_its_reason_and_changes_nothing() {
    let (address, shared, dir) = hosted("refused");
    let mut ann = Client::new(&address, "ann", &dir);
    // The lobby's.
    ann.link.open_setup("none", "Duel night", "Ann", false);
    assert_eq!(ann.refused(), (Some(Request::Open), Refusal::NoSuchRules));
    ann.link.open_setup(RULES, "", "Ann", false);
    assert_eq!(ann.refused(), (Some(Request::Open), Refusal::BadName));
    ann.link.join_setup(9, "Ann");
    assert_eq!(ann.refused(), (Some(Request::Join(9)), Refusal::NoSuchGame));
    // A setup without a list: Begin has no map (the host's file is no upload yet).
    ann.link.open_setup(RULES, "Duel night", "Ann", false);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    ann.link.begin(vec![1]);
    assert_eq!(ann.refused(), (Some(Request::Begin), Refusal::NoSelection));
    ann.link.open_setup(RULES, "Another", "Ann", false);
    assert_eq!(ann.refused(), (Some(Request::Open), Refusal::AlreadyJoined));
    let start = map(START);
    let blue = colours([Some(1), None, None]);
    ann.link.give_colours(blue);
    let request = Some(Request::Colours(blue));
    assert_eq!(ann.refused(), (request, Refusal::BadChoice));
    ann.link.send_list(vec![summary(&start.1)]);
    ann.link.select(Some(4), SetupHeroes::default());
    let request = Some(Request::Select(Some(4)));
    assert_eq!(ann.refused(), (request, Refusal::BadChoice));
    ann.link.show_panel(2);
    ann.link.select(Some(0), heroes(&start.1.heroes));
    ann.link.give_colours([None; 8]);
    ann.link.begin(start.0.clone());
    assert_eq!(ann.refused(), (Some(Request::Begin), Refusal::NoColour));
    ann.link.give_colours(blue);
    ann.link.begin(start.0.clone());
    assert_eq!(
        ann.refused(),
        (Some(Request::Begin), Refusal::TooFewPlayers)
    );
    // The computer's tan is no human's.
    let tan = colours([Some(2), None, None]);
    ann.link.give_colours(tan);
    let request = Some(Request::Colours(tan));
    assert_eq!(ann.refused(), (request, Refusal::BadChoice));
    let look = SetupLook {
        size: 50,
        ..SetupLook::default()
    };
    ann.link.show_list(look);
    let request = Some(Request::Look(look));
    assert_eq!(ann.refused(), (request, Refusal::BadChoice));
    ann.link.set_options(9, 0);
    let options = Request::Options {
        difficulty: 9,
        duration: 0,
    };
    assert_eq!(ann.refused(), (Some(options), Refusal::BadChoice));
    ann.link.show_panel(4);
    assert_eq!(ann.refused(), (Some(Request::Panel(4)), Refusal::BadChoice));
    // A guest's: the host's requests, another's record, a hero not offered.
    let mut bob = joined(&address, (1, "Bob"), &dir);
    settle(&mut [&mut ann, &mut bob]);
    bob.shows("Bob's red", |v| slot_colour(v, 1) == Some(0));
    let before = bob.link.view().cloned();
    let host_only = Refusal::NotSetupHost;
    bob.link.send_list(vec![summary(&start.1)]);
    assert_eq!(bob.refused(), (Some(Request::Maps), host_only));
    bob.link.select(Some(0), SetupHeroes::default());
    let request = Some(Request::Select(Some(0)));
    assert_eq!(bob.refused(), (request, host_only));
    bob.link.give_colours([None; 8]);
    let request = Some(Request::Colours([None; 8]));
    assert_eq!(bob.refused(), (request, host_only));
    bob.link.show_list(SetupLook::default());
    let request = Some(Request::Look(SetupLook::default()));
    assert_eq!(bob.refused(), (request, host_only));
    bob.link.set_options(1, 1);
    let options = Request::Options {
        difficulty: 1,
        duration: 1,
    };
    assert_eq!(bob.refused(), (Some(options), host_only));
    bob.link.show_panel(1);
    assert_eq!(bob.refused(), (Some(Request::Panel(1)), host_only));
    bob.link.begin(start.0.clone());
    assert_eq!(bob.refused(), (Some(Request::Begin), host_only));
    let set = |colour, choice| Request::Set { colour, choice };
    let gold = SetupChoice::Bonus(SetupBonus::Gold);
    bob.link.set(1, gold);
    let not_his = Refusal::NotYourRecord;
    assert_eq!(bob.refused(), (Some(set(1, gold)), not_his));
    let hero = SetupChoice::Hero(Some(200));
    bob.link.set(0, hero);
    assert_eq!(bob.refused(), (Some(set(0, hero)), Refusal::BadChoice));
    // Several at once, two refused among them: each told as itself.
    bob.link.say("three requests").unwrap();
    bob.link.set(1, gold);
    bob.link.set(0, SetupChoice::Bonus(SetupBonus::Random));
    bob.link.set(0, hero);
    assert_eq!(bob.refused(), (Some(set(1, gold)), not_his));
    assert_eq!(bob.refused(), (Some(set(0, hero)), Refusal::BadChoice));
    assert_eq!(bob.link.view().cloned(), before);
    // A full setup, one that begins, one begun.
    let guests: Vec<Client> = (2..8)
        .map(|k| joined(&address, (1, &format!("Guest {k}")), &dir))
        .collect();
    let mut late = Client::new(&address, "late", &dir);
    late.link.join_setup(1, "Late");
    assert_eq!(late.refused(), (Some(Request::Join(1)), Refusal::SetupFull));
    drop(guests);
    late.link.list_games();
    late.until("the list", |e| *e == Event::Listed);
    let begins = |shared: &Mutex<Shared>| {
        let mut shared = lock(shared);
        let setup = shared.setups.games.get_mut(&1).unwrap();
        setup.begin(ConnId(1), Ok(()), &mut Vec::new()).unwrap();
    };
    begins(&shared);
    bob.link.set(0, gold);
    assert_eq!(bob.refused(), (Some(set(0, gold)), Refusal::SetupBeginning));
    late.link.join_setup(1, "Late");
    let refused = late.refused();
    assert_eq!(refused.0, Some(Request::Join(1)));
    assert!(
        matches!(refused.1, Refusal::SetupBeginning | Refusal::SetupFull),
        "{refused:?}"
    );
    lock(&shared).setups.most = Some(1);
    late.link.open_setup(RULES, "Another", "Late", false);
    assert_eq!(late.refused(), (Some(Request::Open), Refusal::TooManyGames));
}

#[test]
fn a_slot_leaves_the_host_passes_on_and_a_slot_without_a_colour_is_dismissed() {
    let (address, _shared, dir) = hosted("leaves");
    let mut ann = Client::new(&address, "ann", &dir);
    let game = opened(&mut ann);
    let mut bob = joined(&address, (game, "Bob"), &dir);
    let mut cy = joined(&address, (game, "Cy"), &dir);
    let mut di = joined(&address, (game, "Di"), &dir);
    // A guest leaves by its own word: the others are told its name, its link lists the lobby again.
    di.link.leave();
    di.until("the lobby", |e| *e == Event::Left);
    di.until("the list", |e| *e == Event::Listed);
    assert_eq!((di.link.stage(), di.link.view()), (Stage::Lobby, None));
    assert_eq!(di.link.lobby().unwrap().setups[0].slots, 3);
    let left = |slot, name: &str| Event::State {
        cause: SetupCause::Left { slot },
        name: Some(name.to_owned()),
    };
    ann.until("Di's leaving", |e| *e == left(3, "Di"));
    // The host's connection drops: Bob hosts, the list gone until his own.
    drop(ann);
    let host_left = Event::State {
        cause: SetupCause::HostLeft { slot: 0 },
        name: Some("Ann".to_owned()),
    };
    for client in [&mut bob, &mut cy] {
        client.until("the host's leaving", |e| *e == host_left);
        assert!(client.link.list().is_empty());
        assert_eq!(client.link.selected(), None);
    }
    assert!(bob.link.is_host() && !cy.link.is_host());
    let (file, entry) = map(START);
    bob.link.send_list(vec![summary(&entry)]);
    bob.link.show_panel(2);
    bob.link.select(Some(0), heroes(&entry.heroes));
    settle(&mut [&mut bob]);
    cy.until("Bob's list", |e| *e == Event::List(0));
    assert_eq!(cy.link.list(), [summary(&entry)]);
    // Di back, by the same link; the two colours are Bob's and Cy's: Bob begins, Di's slot
    // without one.
    di.link.join_setup(game, "Di");
    di.until("its slot", |e| *e == Event::Joined(game));
    assert_eq!(di.link.slot(), Some(0));
    settle(&mut [&mut bob]);
    bob.shows("the colours", |v| {
        [1, 2, 0].map(|k| slot_colour(v, k)) == [Some(0), Some(1), None]
    });
    bob.link.begin(file);
    bob.until("its seat", |e| matches!(e, Event::Seated { .. }));
    di.until("the goodbye", |e| {
        *e == Event::Goodbye(GoodbyeReason::NoColour)
    });
    assert_eq!(di.link.stage(), Stage::Over);
    cy.until("its seat", |e| matches!(e, Event::Seated { .. }));
    // Over, the link dials again when asked.
    di.link.again().unwrap();
    di.until("the list", |e| *e == Event::Listed);
    let lobby = di.link.lobby().unwrap();
    assert_eq!((lobby.setups.len(), lobby.games[0].game), (0, game));
    // The begun game keeps its row.
    let row = lobby.games[0].setup.as_ref().unwrap();
    assert_eq!(
        (row.name.as_str(), row.host.as_str()),
        ("Duel night", "Bob")
    );
}

#[test]
fn what_comes_before_the_server_is_ready_does_not_stop_the_file() {
    // The review's R7-2: a state and a line under way when Begin is asked are no answer to it.
    let (address, shared, dir) = hosted("ready");
    let mut ann = Client::new(&address, "ann", &dir);
    let game = opened(&mut ann);
    let mut bob = joined(&address, (game, "Bob"), &dir);
    ann.shows("Bob's red", |v| slot_colour(v, 1) == Some(0));
    let mut state = ann.link.view().unwrap().clone();
    state.computers[2].bonus = SetupBonus::Gold;
    lock(&shared).setups.before_ready = vec![
        ServerMessage::SetupState {
            cause: SetupCause::Changed {},
            state: Box::new(state),
        },
        ServerMessage::Said {
            from: 1,
            whisper: false,
            text: "wait".to_owned(),
        },
    ];
    let file = map(START).0;
    // First an upload the server ends itself: the setup goes on and may begin again.
    lock(&shared).setups.expires = true;
    ann.link.begin(file.clone());
    let refused = ann.refused();
    assert_eq!(refused, (Some(Request::Begin), Refusal::UploadExpired));
    ann.shows("the setup going on", |v| !v.beginning);
    assert_eq!(ann.link.uploaded(), None);
    ann.link.begin(file);
    for client in [&mut ann, &mut bob] {
        client.until("its seat", |e| matches!(e, Event::Seated { .. }));
    }
}

#[test]
fn lines_typed_quickly_all_arrive_in_order_the_last_from_the_begun_game() {
    // E24 M8, the second look: Bob says fourteen lines at once, more than a server passes on so;
    // the host begins behind them. Ann hears the first in the setup, the others once each is seated.
    let (address, _shared, dir) = hosted("lines");
    let mut ann = Client::new(&address, "ann", &dir);
    let game = opened(&mut ann);
    let mut bob = joined(&address, (game, "Bob"), &dir);
    ann.shows("Bob's red", |v| slot_colour(v, 1) == Some(0));
    let typed: Vec<String> = (1..=14).map(|k| k.to_string()).collect();
    for line in &typed {
        bob.link.say(line).unwrap();
    }
    assert!(!bob.link.settled());
    // The setup's requests do not wait behind them.
    bob.link.set(0, SetupChoice::Bonus(SetupBonus::Gold));
    for client in [&mut bob, &mut ann] {
        client.shows("Bob's bonus", |v| v.record(0).bonus == SetupBonus::Gold);
    }
    ann.link.begin(map(START).0);
    let mut heard = Vec::new();
    for client in [&mut ann, &mut bob] {
        for event in client.until("its seat", |e| matches!(e, Event::Seated { .. })) {
            if let Event::Said { text, .. } = event {
                heard.push(text);
            }
        }
    }
    assert!((8..14).contains(&heard.len()), "{heard:?}");
    let mut red = bob.link.take_seat().unwrap();
    let mut blue = ann.link.take_seat().unwrap();
    let due = crate::remote::Sent::now() + SOON;
    let mut told = Vec::new();
    while heard.len() < typed.len() && crate::remote::Sent::now() < due {
        for seat in [&mut red, &mut blue] {
            let _ = seat.wait(Duration::from_millis(20));
            seat.settle(&mut told).unwrap();
        }
        heard.extend(blue.heard().into_iter().map(|h| h.text));
    }
    assert_eq!(heard, typed);
}

#[test]
fn a_long_list_goes_at_the_server_s_pace_and_a_selection_waits_for_its_map() {
    let (address, shared, dir) = hosted("pace");
    lock(&shared).setups.rate = Some(20);
    let mut ann = Client::new(&address, "ann", &dir);
    ann.link.open_setup(RULES, "Duel night", "Ann", false);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    let entry = map(START).1;
    let list: Vec<MapSummary> = (0..36)
        .map(|k| MapSummary {
            name: format!("Map {k}"),
            description: "a".repeat(1000),
            ..summary(&entry)
        })
        .collect();
    let mut bob = joined(&address, (1, "Bob"), &dir);
    ann.link.send_list(list.clone());
    assert_eq!(ann.link.list().len(), 36);
    ann.link.select(Some(20), heroes(&entry.heroes));
    // The options overtake the list.
    ann.link.set_options(4, 0);
    ann.shows("the selection", |v| v.selection == Some(20));
    ann.shows("the options", |v| (v.difficulty, v.duration) == (4, 0));
    bob.shows("the options", |v| (v.difficulty, v.duration) == (4, 0));
    assert!((21..36).contains(&bob.link.list().len()));
    settle(&mut [&mut ann, &mut bob]);
    while bob.link.list().len() < 36 {
        bob.until("the list", |e| matches!(e, Event::List(_)));
    }
    assert_eq!(bob.link.list(), list);
    assert!(bob.link.listed());
    assert_eq!(ann.link.stage(), Stage::Setup);
}

#[test]
fn a_list_or_a_selection_refused_in_its_middle_is_told_once() {
    let (address, _shared, dir) = hosted("middle");
    let mut ann = Client::new(&address, "ann", &dir);
    ann.link.open_setup(RULES, "Duel night", "Ann", false);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    let entry = map(START).1;
    let mut list: Vec<MapSummary> = (0..8)
        .map(|k| MapSummary {
            name: format!("Map {k}"),
            description: "a".repeat(1000),
            ..summary(&entry)
        })
        .collect();
    // The server takes no map of that side: the pieces after its own do not fit either.
    list[3].size = 300;
    ann.link.send_list(list);
    ann.link.set_options(3, 3);
    let refusals = |events: &[Event]| {
        let refused = |e: &&Event| matches!(e, Event::Refused { .. });
        events.iter().filter(refused).cloned().collect::<Vec<_>>()
    };
    settle(&mut [&mut ann]);
    let told = [Event::Refused {
        request: Some(Request::Maps),
        reason: Refusal::BadChoice,
    }];
    assert_eq!(refusals(&ann.came), told);
    ann.came.clear();
    let listed = ann.link.list().len();
    assert!((1..=3).contains(&listed) && !ann.link.listed(), "{listed}");
    let view = ann.link.view().unwrap();
    assert_eq!((view.difficulty, view.duration), (3, 3));
    // A list anew, a selection of several pieces past it.
    ann.link.send_list(vec![summary(&entry)]);
    let mut many = heroes(&entry.heroes);
    many.offers = std::array::from_fn(|_| std::array::from_fn(|_| (140..156).collect()));
    ann.link.select(Some(7), many);
    ann.link.show_panel(9);
    settle(&mut [&mut ann]);
    let refused = |request| Event::Refused {
        request: Some(request),
        reason: Refusal::BadChoice,
    };
    let told = [Request::Select(Some(7)), Request::Panel(9)].map(refused);
    assert_eq!(refusals(&ann.came), told);
    assert!(ann.link.listed());
}

#[test]
fn a_lobby_s_time_over_dials_again_and_a_silent_server_is_lost() {
    let (address, shared, dir) = hosted("lobby");
    let mut ann = Client::new(&address, "ann", &dir);
    let reason = GoodbyeReason::IdleTimeout;
    let idle = |n: u64| {
        let (_, frame, _) = reply(n, &ServerMessage::Goodbye { reason });
        lock(&shared).gates[&n].1.send((frame, true)).unwrap();
    };
    idle(1);
    let events = ann.until("the list again", |e| *e == Event::Listed);
    assert_eq!(events, [Event::Listed]);
    assert_eq!(ann.link.stage(), Stage::Lobby);
    // In a setup it is the link's end.
    ann.link.open_setup(RULES, "Duel night", "Ann", false);
    ann.until("the setup", |e| matches!(e, Event::Opened(_)));
    // Quiet in it, the link sends its keep-alive.
    ann.link
        .patient(Duration::from_millis(30), Duration::from_secs(60));
    let due = crate::remote::Sent::now() + SOON;
    while lock(&shared).pings.get(&2).copied().unwrap_or(0) < 2 {
        assert!(crate::remote::Sent::now() < due);
        ann.link.wait(Duration::from_millis(20));
    }
    idle(2);
    ann.until("the goodbye", |e| *e == Event::Goodbye(reason));
    assert_eq!(ann.link.stage(), Stage::Over);
    assert!(ann.link.wait(Duration::from_secs(5)).is_empty());
    // No server at the address; one that never answers.
    ann.link = Link::dial("ws://127.0.0.1:1", "ann", &dir.join("none.txt")).unwrap();
    ann.until("the failed dial", |e| matches!(e, Event::Lost(_)));
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}", silent.local_addr().unwrap());
    ann.link = Link::dial(&address, "ann", &dir.join("none.txt")).unwrap();
    ann.link
        .patient(Duration::from_secs(60), Duration::from_millis(100));
    ann.until("the silence", |e| matches!(e, Event::Lost(_)));
    assert_eq!(ann.link.stage(), Stage::Over);
}
