//! The lobby (E16 M2 T1): offers, game ids, the limits in total and per origin, the list and the
//! games' updates; the map offers and the whole games (E16 M5 T9a); the rules for hosts' maps
//! (E24 M8 T2c2b).

use std::string::ToString;
use std::vec;
use std::vec::Vec;

use super::full;
use crate::lobby::{Limits, Lobby};
use crate::map;
use crate::map::game::offer_clock;
use crate::session::game::Clock;
use crate::wire::game::{
    Computer, HostRules, MapGameInfo, MapIdentity, MapOffer, OfferClock, SeatKind, SeatedPlayer,
};
use crate::wire::setup::{BegunSetup, SetupInfo};
use crate::wire::{GameInfo, Offer, Phase, Refusal, Seat, Seated, ServerMessage, WireU64};

fn offers() -> Vec<Offer> {
    let (ruleset, _) = full();
    vec![
        map::offer("pvp", "full", &ruleset, vec![]),
        map::offer("bot", "full", &ruleset, vec![Seat::Defender]),
    ]
}

/// A map offer of two players (by hand: the lobby reads only its id and its players' kinds).
fn maps() -> Vec<MapOffer> {
    vec![MapOffer {
        id: "duel".to_string(),
        name: "Duel".to_string(),
        size: 36,
        levels: 2,
        players: vec![0, 1],
        kinds: vec![SeatKind::Any; 2],
        difficulty: 1,
        packs: vec![],
        profile: "base:faithful".to_string(),
        options: vec![],
        ruleset_hash: WireU64(7),
        map: MapIdentity {
            content_hash: WireU64(9),
            import_version: 1,
        },
        computer: Computer::Fair,
        clock: offer_clock(&Clock::UNLIMITED),
        saves: true,
    }]
}

/// The rules for hosts' maps (E24 M8 T2c2b).
fn host_rules() -> Vec<HostRules> {
    vec![HostRules {
        id: "custom".to_string(),
        difficulty: 2,
        packs: vec![],
        profile: "base:faithful".to_string(),
        options: vec![],
        ruleset_hash: WireU64(7),
        computer: Computer::AllSeeing,
        clock: OfferClock {
            turn_ms: Some(TURN_MS),
            ..offer_clock(&Clock::UNLIMITED)
        },
        saves: true,
    }]
}

/// A turn's time under [`host_rules`].
const TURN_MS: u32 = 240_000;

fn lobby(games: usize, games_per_origin: usize) -> Lobby<u8> {
    Lobby::new(
        (offers(), maps(), host_rules()),
        Limits {
            games,
            games_per_origin,
        },
    )
}

/// The lobby's list: its battles and its whole games, the offers checked (the rules for hosts'
/// maps too, E24 M8 T2c2b: listed as given, whatever the games).
fn listed(lobby: &Lobby<u8>) -> (Vec<GameInfo>, Vec<MapGameInfo>) {
    let ServerMessage::Games {
        seq: 4,
        offers: listed,
        games,
        maps: listed_maps,
        host_rules: listed_rules,
        map_games,
        setups: _,
    } = lobby.list(4)
    else {
        panic!("not a list")
    };
    assert_eq!((listed, listed_maps), (offers(), maps()));
    assert_eq!(listed_rules, host_rules());
    (games, map_games)
}

fn games(lobby: &Lobby<u8>) -> Vec<GameInfo> {
    listed(lobby).0
}

fn map_games(lobby: &Lobby<u8>) -> Vec<MapGameInfo> {
    listed(lobby).1
}

#[test]
fn games_are_created_from_offers_and_listed() {
    let mut lobby = lobby(8, 8);
    assert!(games(&lobby).is_empty());
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((1, 0)));
    assert_eq!(lobby.create(2, "bot", Seat::Attacker, false), Ok((2, 1)));
    assert_eq!(
        games(&lobby),
        [
            GameInfo {
                game: 1,
                offer: "pvp".to_string(),
                phase: Phase::Waiting,
                open: vec![Seat::Attacker, Seat::Defender],
                spectators: true,
                seated: vec![],
                ladder: None,
            },
            GameInfo {
                game: 2,
                offer: "bot".to_string(),
                phase: Phase::Waiting,
                open: vec![Seat::Attacker],
                spectators: false,
                seated: vec![],
                ladder: None,
            },
        ]
    );
    assert!(lobby.contains(1) && lobby.contains(2) && !lobby.contains(3));
    // The games report where they are.
    lobby.update(1, (Phase::Running, vec![], false));
    lobby.update(9, (Phase::Over, vec![], true));
    assert_eq!(
        (games(&lobby)[0].phase, games(&lobby)[0].spectators),
        (Phase::Running, false),
        "a game reports whether it takes spectators too"
    );
    assert_eq!(
        games(&lobby).len(),
        2,
        "an unknown game is not listed by an update"
    );
    // E16 M3 T3: the host names the seats that belong to accounts.
    let alice = vec![Seated {
        seat: Seat::Attacker,
        display: "Alice".to_string(),
        bot: false,
    }];
    lobby.seat(1, alice.clone());
    lobby.seat(9, alice.clone());
    assert_eq!(
        (games(&lobby)[0].seated.clone(), games(&lobby).len()),
        (alice, 2)
    );
    // A removed game leaves the list; ids are never reused.
    lobby.remove(1);
    assert!(!lobby.contains(1));
    assert_eq!(lobby.create(1, "pvp", Seat::Defender, true), Ok((3, 0)));
}

#[test]
fn creations_are_refused_with_their_reason() {
    let mut lobby = lobby(3, 2);
    assert_eq!(
        lobby.create(1, "pvp", Seat::Spectator, true),
        Err(Refusal::NoSpectators)
    );
    assert_eq!(
        lobby.create(1, "nothing", Seat::Attacker, true),
        Err(Refusal::NoSuchOffer)
    );
    assert_eq!(
        lobby.create(1, "bot", Seat::Defender, true),
        Err(Refusal::SeatTaken),
        "the bot's seat"
    );
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((1, 0)));
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((2, 0)));
    // The origin's limit.
    assert_eq!(
        lobby.create(1, "pvp", Seat::Attacker, true),
        Err(Refusal::TooManyGames)
    );
    // The total's.
    assert_eq!(lobby.create(2, "bot", Seat::Attacker, true), Ok((3, 1)));
    assert_eq!(
        lobby.create(3, "bot", Seat::Attacker, true),
        Err(Refusal::TooManyGames)
    );
    // A game that is over counts no more; one that is removed neither.
    lobby.update(1, (Phase::Over, vec![], true));
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((4, 0)));
    lobby.remove(2);
    assert_eq!(lobby.create(3, "bot", Seat::Attacker, true), Ok((5, 1)));
    assert!(
        lobby.contains(1),
        "an over game stays listed until it is removed"
    );
}

#[test]
fn restored_games_are_listed_again_and_counted() {
    let mut lobby = lobby(3, 1);
    let restored = |game| GameInfo {
        game,
        offer: "pvp".to_string(),
        phase: Phase::Running,
        open: vec![],
        spectators: true,
        seated: vec![],
        ladder: None,
    };
    // Beyond the origin's limit, which the games were within when they were created.
    lobby.reopen(1, restored(7));
    lobby.reopen(1, restored(3));
    lobby.reopen(2, restored(5));
    assert_eq!(games(&lobby), [restored(3), restored(5), restored(7)]);
    assert_eq!(
        lobby.create(3, "pvp", Seat::Attacker, true),
        Err(Refusal::TooManyGames),
        "they count in total"
    );
    lobby.remove(7);
    assert_eq!(
        lobby.create(1, "pvp", Seat::Attacker, true),
        Err(Refusal::TooManyGames),
        "and for their origin"
    );
    // Ids continue after the highest restored one.
    assert_eq!(lobby.create(3, "pvp", Seat::Attacker, true), Ok((8, 0)));
}

#[test]
fn ids_handed_out_in_earlier_lives_are_skipped() {
    // E16 M4 T3b: the server's `next-game` says ids up to 41 were handed out; a lower mark
    // changes nothing.
    let mut lobby = lobby(3, 3);
    lobby.skip(41);
    lobby.skip(2);
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((42, 0)));
    lobby.skip(u32::MAX);
    assert_eq!(
        lobby.create(1, "pvp", Seat::Attacker, true),
        Err(Refusal::TooManyGames),
        "no id is handed out twice"
    );
}

#[test]
fn a_draining_lobby_refuses_every_creation_and_counts_the_games_in_play() {
    let mut lobby = lobby(8, 8);
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((1, 0)));
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((2, 0)));
    assert_eq!(lobby.create(2, "bot", Seat::Attacker, true), Ok((3, 1)));
    lobby.update(2, (Phase::Running, vec![], true));
    lobby.update(3, (Phase::Paused, vec![], false));
    assert_eq!(
        lobby.in_play(),
        2,
        "a waiting and a running game; not a paused one"
    );
    lobby.drain();
    assert_eq!(
        lobby.create(3, "pvp", Seat::Attacker, true),
        Err(Refusal::Draining)
    );
    assert_eq!(
        lobby.create(3, "pvp", Seat::Spectator, true),
        Err(Refusal::NoSpectators)
    );
    lobby.update(2, (Phase::Over, vec![], true));
    lobby.remove(1);
    assert_eq!(lobby.in_play(), 0, "over and gone");
    assert_eq!(games(&lobby).len(), 2);
}

#[test]
fn a_matchs_game_counts_against_the_servers_limit_only() {
    let mut lobby = lobby(3, 1);
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((1, 0)));
    // The origin's limit is no match's concern; the server's is.
    assert_eq!(lobby.create_ranked(0, ("arena.1", "arena"), true), Ok(2));
    assert_eq!(lobby.create_ranked(0, ("arena.2", "arena"), false), Ok(3));
    assert_eq!(
        lobby.create_ranked(0, ("arena.1", "arena"), true),
        Err(Refusal::TooManyGames)
    );
    let ranked = GameInfo {
        game: 2,
        offer: "arena.1".to_string(),
        phase: Phase::Waiting,
        open: vec![],
        spectators: true,
        seated: vec![],
        ladder: Some("arena".to_string()),
    };
    assert_eq!(games(&lobby)[1], ranked);
    // A game over makes room.
    lobby.update(2, (Phase::Over, vec![], true));
    assert_eq!(lobby.create_ranked(0, ("arena.1", "arena"), true), Ok(4));
    lobby.drain();
    assert_eq!(
        lobby.create_ranked(0, ("arena.1", "arena"), true),
        Err(Refusal::Draining)
    );
}

#[test]
fn whole_games_are_created_from_map_offers_and_listed() {
    let mut lobby = lobby(8, 8);
    assert!(map_games(&lobby).is_empty());
    assert_eq!(lobby.create_map(1, ("duel", 0, &[]), false), Ok((1, 0)));
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((2, 0)));
    // Taking spectators if its creator said so (E16 M5 T22a).
    assert_eq!(
        lobby.create_map(2, ("duel", 1, &[]), true),
        Ok((3, 0)),
        "one id space"
    );
    // Each with its offer's clock at its creation (E16 M5 T19).
    let waiting = |game| MapGameInfo {
        game,
        offer: "duel".to_string(),
        clock: offer_clock(&Clock::UNLIMITED),
        phase: Phase::Waiting,
        open: vec![0, 1],
        seated: vec![],
        spectators: game == 3,
        setup: None,
    };
    assert_eq!(map_games(&lobby), [waiting(1), waiting(3)]);
    assert_eq!(games(&lobby).len(), 1, "the battle beside them");
    assert_eq!(lobby.in_play(), 3);
    // A whole game reports where it is, who holds its seats and whether it takes spectators (E16
    // M5 T22b: its host opened it); a battle's reports leave it be, and its own leave a battle be.
    lobby.update_map(1, (Phase::Running, vec![1], true));
    let ann = vec![SeatedPlayer {
        player: 0,
        display: "Ann".to_string(),
    }];
    lobby.seat_map(1, ann.clone());
    lobby.update(1, (Phase::Over, vec![], true));
    lobby.seat(1, vec![]);
    lobby.update_map(2, (Phase::Paused, vec![], false));
    lobby.seat_map(2, ann.clone());
    lobby.update_map(9, (Phase::Paused, vec![], false));
    lobby.seat_map(9, ann.clone());
    let running = MapGameInfo {
        phase: Phase::Running,
        open: vec![1],
        seated: ann,
        spectators: true,
        ..waiting(1)
    };
    assert_eq!(map_games(&lobby), [running, waiting(3)]);
    let battle = &games(&lobby)[0];
    assert_eq!((battle.phase, battle.seated.len()), (Phase::Waiting, 0));
    // A drain waits for the battles and the waiting whole games, not a running one (E16 M5 T9b).
    assert_eq!((lobby.in_play(), lobby.to_end()), (3, 2));
    // A paused whole game is not in play; a removed one leaves the list.
    lobby.update_map(3, (Phase::Paused, vec![], false));
    assert_eq!((lobby.in_play(), lobby.to_end()), (2, 1));
    // A running battle is waited for as a waiting one is; an ended one is neither in play nor
    // waited for.
    let battle = games(&lobby)[0].game;
    lobby.update(battle, (Phase::Running, vec![], false));
    assert_eq!((lobby.in_play(), lobby.to_end()), (2, 1));
    lobby.update(battle, (Phase::Over, vec![], false));
    assert_eq!((lobby.in_play(), lobby.to_end()), (1, 0));
    lobby.remove(1);
    assert_eq!(map_games(&lobby).len(), 1);
    // A restored whole game is listed again, the ids handed out after it higher (E16 M5 T9b),
    // with its own clock, whatever the offer's is now (T19).
    let restored = MapGameInfo {
        clock: offer_clock(&Clock {
            turn_ms: Some(60_000),
            begin_ms: None,
            screen_ms: None,
            ..Clock::UNLIMITED
        }),
        phase: Phase::Running,
        open: vec![],
        ..waiting(7)
    };
    assert_ne!(restored.clock, waiting(7).clock);
    lobby.reopen_map(2, restored.clone());
    assert_eq!(map_games(&lobby)[1..], [restored]);
    assert_eq!(lobby.create_map(2, ("duel", 0, &[]), false), Ok((8, 0)));
}

#[test]
fn map_creations_are_refused_with_their_reason() {
    let mut lobby = lobby(3, 2);
    for (offer, player, refusal) in [
        ("nothing", 0, Refusal::NoSuchOffer),
        ("pvp", 0, Refusal::NoSuchOffer),
        ("duel", 2, Refusal::NoSuchSeat),
    ] {
        assert_eq!(
            lobby.create_map(1, (offer, player, &[]), false),
            Err(refusal),
            "{offer}"
        );
    }
    assert_eq!(
        lobby.create(1, "duel", Seat::Attacker, true),
        Err(Refusal::NoSuchOffer),
        "a map offer is no battle's"
    );
    // The limits count battles and whole games alike: the origin's, then the total's.
    assert_eq!(lobby.create(1, "pvp", Seat::Attacker, true), Ok((1, 0)));
    assert_eq!(lobby.create_map(1, ("duel", 0, &[]), false), Ok((2, 0)));
    assert_eq!(
        lobby.create_map(1, ("duel", 0, &[]), false),
        Err(Refusal::TooManyGames)
    );
    assert_eq!(lobby.create_map(2, ("duel", 1, &[]), false), Ok((3, 0)));
    assert_eq!(
        lobby.create_map(3, ("duel", 0, &[]), false),
        Err(Refusal::TooManyGames)
    );
    lobby.drain();
    assert_eq!(
        lobby.create_map(3, ("duel", 0, &[]), false),
        Err(Refusal::Draining)
    );
}

#[test]
fn the_computers_colours_are_other_players_of_the_map_each_once_and_no_seat() {
    // E24 M8 T4b (v131): a host's map of three players, the creator's own the first.
    let hosted = MapOffer {
        id: "custom".to_string(),
        players: vec![0, 1, 2],
        kinds: vec![SeatKind::Any; 3],
        ..maps()[0].clone()
    };
    let mut lobby = lobby(9, 9);
    for computers in [&[3][..], &[0], &[2, 2], &[1, 2, 1]] {
        assert_eq!(
            lobby.create_hosted(1, (&hosted, 0, computers), false),
            Err(Refusal::BadComputers),
            "{computers:?}"
        );
    }
    // The creator's player is checked first; an offer's computers as a host's map's.
    assert_eq!(
        lobby.create_hosted(1, (&hosted, 3, &[0]), false),
        Err(Refusal::NoSuchSeat)
    );
    assert_eq!(
        lobby.create_map(1, ("duel", 1, &[1]), false),
        Err(Refusal::BadComputers)
    );
    assert!(map_games(&lobby).is_empty(), "nothing created");
    // The computers' seats are not open: the creator's and the other human's are.
    assert_eq!(lobby.create_hosted(1, (&hosted, 1, &[2]), false), Ok(1));
    assert_eq!(lobby.create_map(1, ("duel", 1, &[0]), false), Ok((2, 0)));
    let open: Vec<_> = (map_games(&lobby).iter()).map(|g| g.open.clone()).collect();
    assert_eq!(open, [vec![0, 1], vec![1]]);
}

#[test]
fn a_colour_no_human_may_play_is_no_seat_and_one_only_a_human_may_no_computers() {
    // E24 M8 T10 (v163, MCL-Q100): the map's kinds, red anyone's, blue a human's alone, tan the
    // computer's alone.
    let hosted = MapOffer {
        id: "custom".to_string(),
        players: vec![0, 1, 2],
        kinds: vec![SeatKind::Any, SeatKind::Human, SeatKind::Computer],
        ..maps()[0].clone()
    };
    let mut lobby = lobby(9, 9);
    let refused = |lobby: &mut Lobby<u8>, player, computers: &[u8]| {
        (lobby.create_hosted(1, (&hosted, player, computers), false)).unwrap_err()
    };
    assert_eq!(refused(&mut lobby, 2, &[]), Refusal::NoSuchSeat);
    assert_eq!(refused(&mut lobby, 0, &[1]), Refusal::BadComputers);
    // Named the computer's or not, tan's seat is none.
    for computers in [&[][..], &[2]] {
        let created = lobby.create_hosted(1, (&hosted, 0, computers), false);
        assert!(created.is_ok(), "{computers:?}");
    }
    assert!(lobby.create_hosted(1, (&hosted, 1, &[0]), false).is_ok());
    let open: Vec<_> = (map_games(&lobby).iter()).map(|g| g.open.clone()).collect();
    assert_eq!(open, [vec![0, 1], vec![0, 1], vec![1]]);
}

#[test]
fn whole_games_of_hosts_maps_are_listed_beside_the_offers_games() {
    // A host's map (E24 M8 T2c1): its rules' id, three players, no lobby offer of its own.
    let hosted = MapOffer {
        id: "custom".to_string(),
        players: vec![0, 1, 2],
        kinds: vec![SeatKind::Any; 3],
        clock: offer_clock(&Clock {
            turn_ms: Some(120_000),
            begin_ms: None,
            screen_ms: None,
            ..Clock::UNLIMITED
        }),
        ..maps()[0].clone()
    };
    let mut lobby = lobby(3, 2);
    assert_eq!(
        lobby.create_hosted(1, (&hosted, 3, &[]), false),
        Err(Refusal::NoSuchSeat)
    );
    assert_eq!(lobby.create_map(1, ("duel", 0, &[]), false), Ok((1, 0)));
    assert_eq!(lobby.create_hosted(2, (&hosted, 2, &[]), true), Ok(2));
    let listed = MapGameInfo {
        game: 2,
        offer: "custom".to_string(),
        clock: hosted.clock,
        phase: Phase::Waiting,
        open: vec![0, 1, 2],
        seated: vec![],
        spectators: true,
        setup: None,
    };
    assert_eq!(map_games(&lobby)[1..], [listed]);
    // The limits count them as any game: the origin's, then the total's; a drain refuses them.
    assert_eq!(
        lobby.create_hosted(1, (&hosted, 0, &[]), false),
        Ok(3),
        "the origin's second"
    );
    assert_eq!(
        lobby.create_hosted(2, (&hosted, 0, &[]), false),
        Err(Refusal::TooManyGames)
    );
    lobby.remove(3);
    lobby.drain();
    assert_eq!(
        lobby.create_hosted(2, (&hosted, 0, &[]), false),
        Err(Refusal::Draining)
    );
}

/// E24 M8 T7b2b: a game in setup begun is a whole game under its id, for its opener's origin.
#[test]
fn a_game_in_setup_begun_is_listed_as_a_whole_game() {
    let mut lobby = lobby(3, 1);
    let opened = lobby.create_setup(1, ("custom", "Duel night", "Ann"));
    assert_eq!(opened, Ok((1, 2)));
    assert_eq!(lobby.create_map(2, ("duel", 0, &[]), false), Ok((2, 0)));
    let map = MapOffer {
        id: "custom".to_string(),
        ..maps()[0].clone()
    };
    // Not in setup: a whole game, none; nothing changed.
    for game in [2, 3] {
        assert_eq!(
            lobby.begin_setup(game, (&map, &[])),
            Err(Refusal::NoSuchGame)
        );
    }
    assert_eq!((lobby.origin(1), lobby.origin(3)), (Some(&1), None));
    // Its row as a setup stays with it (T9): its name, its host's, the slots seated.
    let row = BegunSetup {
        name: "Duel night".to_string(),
        host: "Ann".to_string(),
        slots: 1,
    };
    assert_eq!(lobby.begin_setup(1, (&map, &[1])), Ok(row.clone()));
    assert!(setups(&lobby).is_empty() && !lobby.in_setup(1));
    let begun = &map_games(&lobby)[0];
    assert_eq!((begun.game, begun.offer.as_str()), (1, "custom"));
    assert_eq!((begun.phase, begun.clock), (Phase::Waiting, map.clock));
    assert_eq!(begun.setup, Some(row));
    let players = u8::try_from(map.players.len()).unwrap();
    let open: Vec<u8> = (0..players).filter(|&p| p != 1).collect();
    assert_eq!(begun.open, open, "the computer's is no seat");
    assert!(!begun.spectators);
    // Its opener's origin holds it still.
    assert_eq!(
        lobby.create_map(1, ("duel", 0, &[]), false),
        Err(Refusal::TooManyGames)
    );
    // A draining server begins none.
    assert_eq!(lobby.create_setup(3, ("custom", "Late", "Cy")), Ok((3, 2)));
    lobby.drain();
    assert_eq!(lobby.begin_setup(3, (&map, &[])), Err(Refusal::Draining));
    assert!(lobby.in_setup(3));
}

/// E24 M8, the third look: which games a lobby in the load mode holds saves of, until it says
/// otherwise or is gone; the game it became keeps what it says.
#[test]
fn a_lobby_loads_saves_of_the_games_it_says() {
    let mut lobby = lobby(3, 2);
    let (setup, _) = lobby
        .create_setup(1, ("custom", "Duel night", "Ann"))
        .unwrap();
    let loads = |lobby: &Lobby<u8>| [4, 5, 6].map(|game| lobby.loads(game));
    assert_eq!(loads(&lobby), [false; 3]);
    lobby.loading(setup, [4, 5].into());
    // Not listed: nothing.
    lobby.loading(9, [6].into());
    assert_eq!(loads(&lobby), [true, true, false]);
    lobby.loading(setup, [5].into());
    let map = maps()[0].clone();
    lobby.begin_setup(setup, (&map, &[])).unwrap();
    assert_eq!(loads(&lobby), [false, true, false]);
    lobby.remove(setup);
    assert_eq!(loads(&lobby), [false; 3]);
}

/// E24 M8 T8b: an ended game may stay for an absent seat while fewer older ended ones are listed
/// than the lobby takes games, in total and of its origin.
#[test]
fn an_ended_game_may_stay_within_the_limits_the_oldest_first() {
    let mut lobby = lobby(3, 2);
    let create = |lobby: &mut Lobby<u8>, origin| {
        let (game, _) = lobby.create_map(origin, ("duel", 0, &[]), false).unwrap();
        lobby.update_map(game, (Phase::Over, vec![], false));
        game
    };
    let ended = [1, 1, 1, 2, 2].map(|origin| create(&mut lobby, origin));
    let stay = |lobby: &Lobby<u8>| ended.map(|game| lobby.may_stay(game));
    // The third of the first origin's is one too many, and so are both beyond the server's three.
    assert_eq!(stay(&lobby), [true, true, false, false, false]);
    // The oldest gone, the next ones may.
    lobby.remove(ended[0]);
    assert_eq!(stay(&lobby), [false, true, true, true, false]);
    // A game that goes on counts for none of it; one the lobby does not list stays nowhere.
    lobby.update_map(ended[1], (Phase::Running, vec![], false));
    assert_eq!(stay(&lobby), [false, true, true, true, true]);
    assert!(!lobby.may_stay(99));
}

/// The lobby's games in setup (E24 M8 T7b1).
fn setups(lobby: &Lobby<u8>) -> Vec<SetupInfo> {
    let ServerMessage::Games { setups, .. } = lobby.list(4) else {
        panic!("not a list")
    };
    setups
}

#[test]
fn games_in_setup_are_opened_within_the_limits_and_listed_until_they_go() {
    let mut lobby = lobby(3, 2);
    // Rules the server has: the game's id and the rules' difficulty, its first.
    assert_eq!(
        lobby.create_setup(1, ("other", "Duel night", "Ann")),
        Err(Refusal::NoSuchRules)
    );
    assert_eq!(
        lobby.create_setup(1, ("custom", "Duel night", "Ann")),
        Ok((1, 2))
    );
    assert_eq!(
        (lobby.turn_ms("custom"), lobby.turn_ms("other")),
        (Some(TURN_MS), None)
    );
    let opened = SetupInfo {
        game: 1,
        name: "Duel night".to_string(),
        rules: "custom".to_string(),
        host: "Ann".to_string(),
        slots: 1,
        full: false,
    };
    assert_eq!(setups(&lobby), std::slice::from_ref(&opened));
    assert!(map_games(&lobby).is_empty() && games(&lobby).is_empty());
    // Counted as a whole game's creation: the origin's second, then the total's; one id space.
    assert_eq!(lobby.create_map(1, ("duel", 0, &[]), false), Ok((2, 0)));
    assert_eq!(
        lobby.create_setup(1, ("custom", "Again", "Ann")),
        Err(Refusal::TooManyGames)
    );
    assert_eq!(lobby.create_setup(2, ("custom", "Two", "Bob")), Ok((3, 2)));
    assert_eq!(
        lobby.create_setup(3, ("custom", "Three", "Cy")),
        Err(Refusal::TooManyGames)
    );
    // In play and waited for by a drain, as a waiting game.
    assert_eq!((lobby.in_play(), lobby.to_end()), (3, 3));
    assert!(lobby.in_setup(1) && lobby.in_setup(3));
    assert!(
        !lobby.in_setup(2) && !lobby.in_setup(4),
        "a whole game, none"
    );
    // Its thread's report; another game's kind is not changed.
    let full = SetupInfo {
        host: "Bob".to_string(),
        slots: 8,
        full: true,
        ..opened
    };
    lobby.update_setup(1, full.clone());
    lobby.update_setup(2, full.clone());
    lobby.update_map(1, (Phase::Running, vec![], true));
    assert_eq!(setups(&lobby)[0], full);
    assert_eq!(map_games(&lobby)[0].phase, Phase::Waiting);
    lobby.remove(1);
    assert!(!lobby.in_setup(1));
    lobby.drain();
    assert_eq!(
        lobby.create_setup(4, ("custom", "Late", "Di")),
        Err(Refusal::Draining)
    );
}
