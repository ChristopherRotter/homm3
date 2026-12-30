//! A saved network game loaded over the wire (E24 M8, the second look;
//! `docs/epics/E24-design-m8.md` §8.63): a game in setup opened in the load mode with its host's own
//! saves listed, one selected by its key and told every slot as the server has it, the colours in
//! the order the slots came and moved by the host, and Load, which seats everybody in a game of its
//! own that goes on where the save was made; the old game goes on untouched, a save loads again, a
//! colour nobody took is the computer's and a computer's can be taken; what is refused, the setup
//! going on; a restart; and the old game left out of the list while a lobby goes on from it and
//! nobody is in it (the third look, §8.70).

use std::fs;

use h3_map::writer;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{
    AdventureCommand, Answer, Decision, GameCommand, GameEvent, GameObservation, LevelUp, Pos,
    SkillOffer,
};
use h3_protocol::wire::setup::{MapSummary, SetupCause, SetupChoice, SetupHeroes, SetupView};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};

use super::begin::{choices, description, fixture};
use super::host_map::custom;
use super::saves::{Told, asks, ends_turn, files, mark, saved};
use super::setup_begin::{joins, map, refused, state, told};
use super::whole::{
    duel_map, goodbye_after, map_listed, map_listed_as, next, rejoined, started_with,
};
use super::{config, fast, goodbye, greeted};
use crate::client::Client;
use crate::config::{self, Config, Limits};
use crate::journal::whole as journal;
use crate::{Running, start};

/// The test servers' configuration: the duel map and [`custom`]'s rules with saves, and `ranked`
/// rules without.
fn loading() -> Config {
    Config {
        maps: vec![config::MapOffer {
            saves: true,
            ..duel_map()
        }],
        host_rules: vec![
            config::HostRules {
                saves: true,
                ..custom()
            },
            config::HostRules {
                id: String::from("ranked"),
                ..custom()
            },
        ],
        ..config(Limits {
            games_per_address: 8,
            ..fast()
        })
    }
}

/// `OpenSetup` numbered 1 by `player` under `rules`, in the load mode.
fn opens(rules: &str, player: &str) -> ClientMessage {
    ClientMessage::OpenSetup {
        seq: 1,
        rules: String::from(rules),
        name: String::from("Again"),
        player: String::from(player),
        load: true,
    }
}

/// `host` opened a game in setup as `name` in the load mode, its list `saves`: its id.
pub(super) async fn lobby(host: &mut Client, name: &str, saves: &[&Told]) -> u32 {
    host.send(&opens("custom", name)).await.unwrap();
    let opened = host.recv().await;
    let Some(ServerMessage::SetupOpened { game, .. }) = opened else {
        panic!("not opened: {opened:?}")
    };
    assert!(state(host).await.1.load);
    // One in a message: two do not fit a frame.
    for (from, save) in (0..).zip(saves) {
        let list = vec![save.summary.clone()];
        host.setup_maps(from, list).await.unwrap();
        told(&mut [&mut *host], SetupCause::Changed {}).await;
    }
    game
}

/// `SetupSelectSave` of the entry `entry` with the save's id and key.
fn selects(entry: u32, save: &str, key: &str) -> ClientMessage {
    let (save, key) = (String::from(save), String::from(key));
    ClientMessage::SetupSelectSave { entry, save, key }
}

/// `host` selects the list's first save, `save`: the state everybody hears, with the server's
/// summary of it and its map's heroes before.
pub(super) async fn selected(
    host: &mut Client,
    save: &Told,
    guests: &mut [&mut Client],
) -> SetupView {
    let select = selects(0, &save.save, &save.key);
    host.send(&select).await.unwrap();
    let mut view = None;
    for client in std::iter::once(host).chain(guests.iter_mut().map(|guest| &mut **guest)) {
        let entry = client.recv().await;
        let summary = Box::new(save.summary.clone());
        assert_eq!(entry, Some(ServerMessage::SetupEntry { entry: 0, summary }));
        let heroes = client.recv().await;
        assert!(
            matches!(heroes, Some(ServerMessage::SetupHeroes { first: true, .. })),
            "{heroes:?}"
        );
        let (cause, mut told) = state(client).await;
        assert_eq!(cause, SetupCause::Changed {});
        told.you = 0;
        assert_eq!(*view.get_or_insert(told.clone()), told);
    }
    view.expect("no client")
}

/// Each slot's colour in `view`, up to the last that is held.
fn colours(view: &SetupView) -> Vec<Option<u8>> {
    let slots = view.slots.iter().flatten();
    slots.map(|slot| slot.colour).collect()
}

/// The host gives the slots their colours, every client hearing it.
async fn coloured(clients: &mut [&mut Client], slots: &[Option<u8>]) {
    let mut colours = [None; 8];
    colours[..slots.len()].copy_from_slice(slots);
    clients[0].setup_colours(colours).await.unwrap();
    told(clients, SetupCause::Changed {}).await;
}

/// Load by the first of `clients`: every one hears that it begins.
pub(super) async fn loads(clients: &mut [&mut Client]) {
    clients[0].send(&ClientMessage::SetupLoad {}).await.unwrap();
    assert!(told(clients, SetupCause::Beginning {}).await);
}

/// A guest named `name` in the game in setup `game` before its host selected a save: no heroes yet.
async fn joins_early(client: &mut Client, (game, name): (u32, &str), host: &mut Client) {
    client.join_setup(game, name).await.unwrap();
    let (cause, _) = state(client).await;
    let list = client.recv().await;
    assert!(
        matches!(list, Some(ServerMessage::SetupList { .. })),
        "{list:?}"
    );
    told(&mut [host], cause).await;
}

/// `client` is seated in the loaded game `game` as `player`, the names its colours' `names`: its
/// token and what it sees.
pub(super) async fn seated(
    client: &mut Client,
    (game, player): (u32, u8),
    names: &[&str],
) -> (String, GameObservation) {
    let joined = client.recv().await;
    let Some(ServerMessage::GameJoined {
        game: g,
        player: p,
        token: Some(token),
        last: None,
        names: n,
        saves: true,
        ..
    }) = joined
    else {
        panic!("{joined:?}")
    };
    assert_eq!((g, p), (game, player));
    assert_eq!(n, names);
    let snapshot = client.recv().await;
    let Some(ServerMessage::GameSnapshot { observation, .. }) = snapshot else {
        panic!("{snapshot:?}")
    };
    (token, observation)
}

/// `client` hears that it is its turn.
async fn turn(client: &mut Client) {
    next(client, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
}

/// `client` leaves its game for good.
async fn resigns(client: &mut Client) {
    let resign = ClientMessage::Resign { seq: 9 };
    client.send(&resign).await.unwrap();
    assert_eq!(goodbye_after(client).await, GoodbyeReason::HandedOver);
}

/// The bytes of the running game `game`'s journal.
fn journaled(config: &Config, game: u32) -> Vec<u8> {
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    fs::read(path).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_save_is_loaded_in_a_lobby_and_goes_on_as_a_game_of_its_own() {
    let config = loading();
    let running = start(&config).await.unwrap();
    // The game saved: blue in its turn, a move of red's before; then the game goes on.
    let (mut a, mut b, old, [_, t1]) = started_with(&running, "duel-map", None).await;
    ends_turn(&mut a, 0).await;
    turn(&mut b).await;
    asks(&mut b, 1, "Friday").await;
    let save = loop {
        let told = saved(&mut b).await;
        if told.seq.is_some() {
            break told;
        }
    };
    b.close().await;
    let mut b = greeted(&running).await;
    let (_, there) = rejoined(&mut b, old, (1, &t1)).await;
    ends_turn(&mut b, 1).await;
    turn(&mut a).await;
    let before = journaled(&config, old);
    // The lobby: Ann has the save's key, nobody asks who held which colour.
    let [mut ann, mut bob] = [greeted(&running).await, greeted(&running).await];
    let game = lobby(&mut ann, "Ann", &[&save]).await;
    joins_early(&mut bob, (game, "Bob"), &mut ann).await;
    let view = selected(&mut ann, &save, &mut [&mut bob]).await;
    assert_eq!(colours(&view), [Some(0), Some(1)]);
    assert_eq!((view.difficulty, view.selection), (1, Some(0)));
    // Nothing but the colours: a record is the save's.
    let bonus = SetupChoice::Handicap(1);
    bob.setup_set(1, bonus).await.unwrap();
    refused(&mut bob, Refusal::BadChoice).await;
    coloured(&mut [&mut ann, &mut bob], &[Some(1), Some(0)]).await;
    let line = ClientMessage::Say {
        to: None,
        text: String::from("As before."),
    };
    bob.send(&line).await.unwrap();
    let said = ann.recv().await;
    assert!(
        matches!(said, Some(ServerMessage::Said { from: 1, .. })),
        "{said:?}"
    );
    loads(&mut [&mut ann, &mut bob]).await;
    // Both in the game under the lobby's id, Ann where blue was as it saved, in its turn.
    let names = ["Bob", "Ann"];
    let (red, _) = seated(&mut bob, (game, 0), &names).await;
    let (blue, here) = seated(&mut ann, (game, 1), &names).await;
    assert_eq!(here, there);
    assert!(blue != t1 && blue != save.key);
    turn(&mut ann).await;
    // Each its automatic save of the new game, whose list names who plays.
    for (client, player, token) in [(&mut ann, 1, &blue), (&mut bob, 0, &red)] {
        let told = saved(client).await;
        assert_eq!((told.seq, &told.key), (None, token));
        assert_eq!(told.save, format!("{game}-{player}"));
        let seats = &told.game().seats;
        assert_eq!([0, 1].map(|colour| seats[colour].name.as_str()), names);
    }
    // The lobby lists both games, the old one as it was; it goes on.
    for id in [old, game] {
        map_listed_as(&running, id, Some(Phase::Running)).await;
    }
    let listed = map_listed(&running).await.1;
    let row = |id| listed.iter().find(|g| g.game == id).unwrap();
    assert_eq!(row(game).setup.as_ref().unwrap().slots, 2);
    assert!(row(old).setup.is_none() && row(game).open.is_empty());
    assert_eq!(journaled(&config, old), before);
    ends_turn(&mut a, 2).await;
    turn(&mut b).await;
    // The loaded one too, its journal an ordinary one that says where it came from.
    ends_turn(&mut ann, 1).await;
    turn(&mut bob).await;
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let start_line = journal::read(&path).unwrap().start;
    let from = start_line.loaded.unwrap();
    assert_eq!((from.game, start_line.game), (old, game));
    assert_eq!(start_line.names, names);
    // The save loads again, with others.
    let [mut cy, mut di] = [greeted(&running).await, greeted(&running).await];
    let third = lobby(&mut cy, "Cy", &[&save]).await;
    joins_early(&mut di, (third, "Di"), &mut cy).await;
    selected(&mut cy, &save, &mut [&mut di]).await;
    loads(&mut [&mut cy, &mut di]).await;
    seated(&mut cy, (third, 0), &["Cy", "Di"]).await;
    let (_, again) = seated(&mut di, (third, 1), &["Cy", "Di"]).await;
    assert_eq!(again, there);
    running.shutdown().await;
    // A restart: all three go on, the loaded one's seats by their tokens; one that crashed before
    // its seats were taken is gone.
    let read = journal::read(&path).unwrap();
    let made = |entry: &GameEntry| *entry == GameEntry::Loaded;
    let end = read.entries.iter().position(made).unwrap();
    let crashed = third + 1;
    let first = journal::GameStart {
        game: crashed,
        ..read.start
    };
    journal::create_whole(&config.server.data, &first, &read.entries[..=end]).unwrap();
    let running = start(&config).await.unwrap();
    for (id, phase) in [
        (old, Some(Phase::Running)),
        (game, Some(Phase::Running)),
        (third, Some(Phase::Running)),
        (crashed, None),
    ] {
        map_listed_as(&running, id, phase).await;
    }
    let names = format!("{crashed}.journal");
    assert!(!journal::dir(&config.server.data).join(names).exists());
    let mut bob = greeted(&running).await;
    rejoined(&mut bob, game, (0, &red)).await;
    ends_turn(&mut bob, 1).await;
    let accepted = |m| matches!(m, ServerMessage::GameAccepted { seq: 1, .. }).then_some(());
    next(&mut bob, accepted).await;
    running.shutdown().await;
}

/// Whether the lobby lists the running game `game`, once it says so as `listed` does.
async fn shows(running: &Running, game: u32, listed: bool) {
    map_listed_as(running, game, listed.then_some(Phase::Running)).await;
}

/// The user's third look: Bob, whose machine kept its seat of the game both had left, saw it beside
/// the lobby that loads its save.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_nobody_is_in_is_not_listed_beside_a_lobby_that_loads_it() {
    let running = start(&loading()).await.unwrap();
    let (mut a, b, old, [_, t1]) = started_with(&running, "duel-map", None).await;
    asks(&mut a, 1, "Friday").await;
    let save = loop {
        let told = saved(&mut a).await;
        if told.seq.is_some() {
            break told;
        }
    };
    // A list that names the game but no save of it the server knows says nothing.
    let mut forged = save.clone();
    forged.summary.save.as_mut().unwrap().made_ms.0 += 1;
    let mut eve = greeted(&running).await;
    let theirs = lobby(&mut eve, "Eve", &[&forged]).await;
    let mut ann = greeted(&running).await;
    lobby(&mut ann, "Ann", &[&save]).await;
    // Somebody is in it: listed beside the lobby, whoever left.
    a.close().await;
    let mut cy = greeted(&running).await;
    for _ in 0..5 {
        shows(&running, old, true).await;
    }
    // Nobody any more: the lobby alone, no save selected yet; somebody back, both.
    b.close().await;
    shows(&running, old, false).await;
    rejoined(&mut cy, old, (1, &t1)).await;
    shows(&running, old, true).await;
    cy.close().await;
    shows(&running, old, false).await;
    // The lobby given up: the game lives still, whatever Eve's list says.
    ann.close().await;
    shows(&running, old, true).await;
    // A save opened with its key counts though the list's entry is not the server's; so does the
    // game that came of it.
    let select = selects(0, &save.save, &save.key);
    eve.send(&select).await.unwrap();
    shows(&running, old, false).await;
    let mut di = greeted(&running).await;
    di.join_setup(theirs, "Di").await.unwrap();
    next(&mut eve, |m| match m {
        ServerMessage::SetupState { state, .. } => {
            (state.slots.iter().flatten().count() == 2).then_some(())
        }
        _ => None,
    })
    .await;
    eve.send(&ClientMessage::SetupLoad {}).await.unwrap();
    shows(&running, theirs, true).await;
    shows(&running, old, false).await;
    running.shutdown().await;
}

/// The start map's file with a human's flag for tan too, so that three play, and its summary.
fn three() -> (Vec<u8>, MapSummary) {
    let limits = h3_map::Limits::default();
    let mut map = h3_map::gunzip(&fixture("e10-start-36.h3m"), limits.max_map_bytes).unwrap();
    let humans = |map: &[u8]| {
        let raw = h3_map::read(&writer::gzip(map), &limits).ok()?;
        Some(raw.players.map(|player| player.human))
    };
    let mut all = humans(&map).unwrap();
    all[2] = true;
    let flag = |at: &usize| {
        let mut changed = map.clone();
        changed[*at] ^= 1;
        humans(&changed) == Some(all)
    };
    let at = (0..512).find(flag).expect("tan's flag");
    map[at] ^= 1;
    let bytes = writer::gzip(&map);
    let summary = choices(&bytes, ("Start", &description(&bytes)), &[]).summary;
    (bytes, summary)
}

/// A map of three humans, each with a hero, red's beside a Learning Stone (a level at once), and its
/// summary.
fn beside_a_stone() -> (Vec<u8>, MapSummary) {
    let hero = |(owner, tile): (u8, (u8, u8))| {
        writer::MapObject::Hero(writer::Hero {
            tile,
            owner,
            hero_type: owner,
            class: 0,
            name: None,
            experience: None,
            skills: None,
            army: None,
            tight_formation: false,
            artifacts: None,
            spells: None,
            primary: None,
        })
    };
    let stone = "AVSgzbo0.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 011111111 100 0 0 0";
    let stone = writer::MapObject::Plain(writer::Plain {
        tile: (8, 10),
        template: writer::ObjectTemplate::from_objects_txt(stone).unwrap(),
    });
    let heroes = [(0, (7, 10)), (1, (30, 10)), (2, (30, 30))].map(hero);
    let human = Some(writer::Player {
        human: true,
        computer: true,
        towns: 1,
    });
    let map = writer::Map {
        name: String::from("Start"),
        description: String::from("A Learning Stone"),
        size: 36,
        terrain: writer::Terrain::Grass,
        patches: vec![],
        roads: vec![],
        players: std::array::from_fn(|colour| human.clone().filter(|_| colour < 3)),
        objects: heroes.into_iter().chain([stone]).collect(),
        underground: None,
        level_limit: 0,
        banned_skills: vec![],
        banned_artifacts: vec![],
        banned_spells: vec![],
        events: vec![],
        teams: None,
    };
    let bytes = writer::gzip(&writer::write(&map).unwrap());
    let summary = choices(&bytes, ("Start", "A Learning Stone"), &[]).summary;
    (bytes, summary)
}

/// Ann, Bob and Cy play `map` as red, blue and tan, begun in a setup: each with its first automatic
/// save.
async fn three_play(running: &Running, map: (Vec<u8>, MapSummary)) -> [(Client, Told); 3] {
    let (bytes, summary) = map;
    let [mut ann, mut bob, mut cy] = [
        greeted(running).await,
        greeted(running).await,
        greeted(running).await,
    ];
    ann.open_setup(1, ("custom", "Duel night", "Ann"))
        .await
        .unwrap();
    let Some(ServerMessage::SetupOpened { game, .. }) = ann.recv().await else {
        panic!("not opened")
    };
    state(&mut ann).await;
    ann.setup_maps(0, vec![summary]).await.unwrap();
    let heroes = SetupHeroes::default();
    ann.setup_select(Some(0), heroes).await.unwrap();
    for _ in 0..2 {
        told(&mut [&mut ann], SetupCause::Changed {}).await;
    }
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    joins(&mut cy, (game, "Cy"), &mut [&mut ann, &mut bob]).await;
    let (_, answer) = ann.begin_setup(2, &bytes).await.unwrap();
    assert_eq!(answer, Ok(()));
    let mut saves = Vec::new();
    for (client, player) in [(&mut ann, 0), (&mut bob, 1), (&mut cy, 2)] {
        told(&mut [&mut *client], SetupCause::Beginning {}).await;
        seated(client, (game, player), &["Ann", "Bob", "Cy"]).await;
        saves.push(saved(client).await);
    }
    let mut saves = saves.into_iter();
    [ann, bob, cy].map(|client| (client, saves.next().unwrap()))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_colour_nobody_took_is_the_computers_and_a_computers_can_be_taken() {
    let config = loading();
    let running = start(&config).await.unwrap();
    let [(_ann, _), (_bob, _), (_cy, save)] = three_play(&running, three()).await;
    let seats = &save.game().seats;
    assert_eq!([0, 1, 2].map(|c| seats[c].human), [true; 3]);
    assert_eq!(
        [0, 1, 2].map(|c| seats[c].name.as_str()),
        ["Ann", "Bob", "Cy"]
    );
    // Cy, once tan, opens it with its own automatic save's key: red as the first to come, Ann blue;
    // tan is the computer's then, without a word.
    let [mut cy, mut ann] = [greeted(&running).await, greeted(&running).await];
    let game = lobby(&mut cy, "Cy", &[&save]).await;
    let view = selected(&mut cy, &save, &mut []).await;
    assert_eq!(colours(&view), [Some(0)]);
    joins(&mut ann, (game, "Ann"), &mut [&mut cy]).await;
    loads(&mut [&mut cy, &mut ann]).await;
    let names = ["Cy", "Ann", ""];
    seated(&mut cy, (game, 0), &names).await;
    seated(&mut ann, (game, 1), &names).await;
    let listed = map_listed(&running).await.1;
    let row = listed.iter().find(|g| g.game == game).unwrap();
    assert!(row.open.is_empty(), "{row:?}");
    let first = saved(&mut cy).await;
    let seats = &first.game().seats;
    assert_eq!([0, 1, 2].map(|c| seats[c].human), [true, true, false]);
    // It plays its turns: both humans' over, red's comes again.
    ends_turn(&mut cy, 0).await;
    turn(&mut ann).await;
    ends_turn(&mut ann, 0).await;
    let second = saved(&mut cy).await;
    turn(&mut cy).await;
    assert_eq!(second.seq, None);
    // That one loaded in turn: tan the computer's until its host takes it, blue left to it.
    let [mut bob, mut cy] = [greeted(&running).await, greeted(&running).await];
    let game = lobby(&mut bob, "Bob", &[&second]).await;
    joins_early(&mut cy, (game, "Cy"), &mut bob).await;
    let view = selected(&mut bob, &second, &mut [&mut cy]).await;
    assert_eq!(colours(&view), [Some(0), Some(1)]);
    coloured(&mut [&mut bob, &mut cy], &[Some(0), Some(2)]).await;
    loads(&mut [&mut bob, &mut cy]).await;
    let names = ["Bob", "", "Cy"];
    seated(&mut bob, (game, 0), &names).await;
    seated(&mut cy, (game, 2), &names).await;
    let entries = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let entries = journal::read(&entries).unwrap().entries;
    let system = |entry: &GameEntry| match entry {
        GameEntry::Command(
            h3_game::Actor::System,
            h3_game::GameCommand::System(
                command @ (h3_game::SystemCommand::TakeOver { .. }
                | h3_game::SystemCommand::HandOver { .. }),
            ),
        ) => Some(*command),
        _ => None,
    };
    let [blue, tan] = [1, 2].map(h3_contracts::PlayerId::new);
    let made: Vec<_> = entries.iter().filter_map(system).collect();
    assert_eq!(
        made,
        [
            h3_game::SystemCommand::HandOver { player: tan },
            h3_game::SystemCommand::TakeOver { player: tan },
            h3_game::SystemCommand::HandOver { player: blue },
        ]
    );
    ends_turn(&mut bob, 0).await;
    turn(&mut cy).await;
    running.shutdown().await;
}

/// The level-up `seen` shows as its player's open decision: the hero and the two skills.
fn level_up(seen: &GameObservation) -> Option<(u16, [u16; 2])> {
    match seen.decision {
        Some(Decision::LevelUp {
            level_up: LevelUp { hero, offers, .. },
        }) => Some((hero, offers)),
        _ => None,
    }
}

/// `client` answers its level-up with the second skill, numbered `seq`: the skill its hero has then.
async fn takes_the_second(client: &mut Client, seq: u32) -> Option<u16> {
    let offer = SkillOffer::Second;
    let answer = Answer::LevelUp { offer };
    let command = GameCommand::Answer { answer };
    let answer = ClientMessage::GameCommand { seq, command };
    client.send(&answer).await.unwrap();
    next(client, |m| match m {
        ServerMessage::GameRejected { code, .. } => panic!("{code:?}"),
        ServerMessage::GameEvents { events, .. } => events.iter().find_map(|event| match event {
            GameEvent::LevelGained { skill, .. } => Some(*skill),
            _ => None,
        }),
        _ => None,
    })
    .await
}

// The user's rule (2026-12-23, 2026-12-29): a player always gets the choice that is its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_level_up_waits_for_its_player_when_another_leaves_or_a_save_is_loaded_without_him() {
    let config = loading();
    let running = start(&config).await.unwrap();
    let [(mut ann, _), (mut bob, _), (mut cy, _)] = three_play(&running, beside_a_stone()).await;
    // Ann's hero learns at the stone: she is asked, and the game waits for her. Bob saves it so.
    let (x, y, level) = (8, 10, 0);
    let visit = AdventureCommand::MoveHero {
        hero: 0,
        path: vec![Pos { x, y, level }],
    };
    let command = GameCommand::Adventure { command: visit };
    let visit = ClientMessage::GameCommand { seq: 0, command };
    ann.send(&visit).await.unwrap();
    let opened = |m| match m {
        ServerMessage::GameEvents { events, .. } => events.iter().find_map(|event| match event {
            GameEvent::LevelUpOpened { hero, offers, .. } => Some((*hero, *offers)),
            _ => None,
        }),
        _ => None,
    };
    let asked = Some(next(&mut ann, opened).await);
    asks(&mut bob, 1, "Friday").await;
    let save = loop {
        let told = saved(&mut bob).await;
        if told.seq.is_some() {
            break told;
        }
    };
    // Cy leaves for good meanwhile, at once; she still chooses.
    resigns(&mut cy).await;
    let left = |m: ServerMessage| {
        matches!(m, ServerMessage::GameEvents { events, .. }
            if events.contains(&GameEvent::PlayerHandedOver { player: 2 }))
        .then_some(())
    };
    next(&mut ann, left).await;
    let second = asked.map(|(_, [_, second])| second);
    assert_eq!(takes_the_second(&mut ann, 1).await, second);
    // Bob hosts the save, and Ann comes without Cy: tan is the computer's, and she is asked.
    let [mut bob, mut ann] = [greeted(&running).await, greeted(&running).await];
    let game = lobby(&mut bob, "Bob", &[&save]).await;
    joins_early(&mut ann, (game, "Ann"), &mut bob).await;
    selected(&mut bob, &save, &mut [&mut ann]).await;
    coloured(&mut [&mut bob, &mut ann], &[Some(1), Some(0)]).await;
    loads(&mut [&mut bob, &mut ann]).await;
    let names = ["Ann", "Bob", ""];
    let (token, seen) = seated(&mut ann, (game, 0), &names).await;
    assert_eq!(level_up(&seen), asked);
    let (blue, seen) = seated(&mut bob, (game, 1), &names).await;
    assert_eq!(level_up(&seen), None);
    let humans: Vec<bool> = seen.players.iter().map(|p| p.human).collect();
    assert_eq!(humans, [true, true, false]);
    // A restart of the server asks her still.
    running.shutdown().await;
    let running = start(&config).await.unwrap();
    let [mut ann, mut bob] = [greeted(&running).await, greeted(&running).await];
    let (_, seen) = rejoined(&mut ann, game, (0, &token)).await;
    assert_eq!(level_up(&seen), asked);
    rejoined(&mut bob, game, (1, &blue)).await;
    assert_eq!(takes_the_second(&mut ann, 0).await, second);
    ends_turn(&mut ann, 1).await;
    turn(&mut bob).await;
    running.shutdown().await;
    // Nothing was answered for her.
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let entries = journal::read(&path).unwrap().entries;
    let system: Vec<_> = (entries.iter())
        .filter_map(|entry| match entry {
            GameEntry::Command(h3_game::Actor::System, command) => Some(command.clone()),
            _ => None,
        })
        .collect();
    let player = h3_contracts::PlayerId::new(2);
    let hand_over = h3_game::SystemCommand::HandOver { player };
    assert_eq!(system, [h3_game::GameCommand::System(hand_over)]);
}

/// `client` hears that the Load ended without a game, its host why.
async fn goes_on(clients: &mut [&mut Client], why: Refusal) {
    refused(clients[0], why).await;
    assert!(!told(clients, SetupCause::Changed {}).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_load_is_refused_with_the_lobby_going_on() {
    let config = loading();
    let running = start(&config).await.unwrap();
    let (mut a, mut b, old, _) = started_with(&running, "duel-map", None).await;
    let [first, other] = [saved(&mut a).await, saved(&mut b).await];
    // Rules that keep no saves load none; a new game's setup selects none.
    let mut ann = greeted(&running).await;
    ann.send(&opens("ranked", "Ann")).await.unwrap();
    refused(&mut ann, Refusal::SavesOff).await;
    let mut plain = greeted(&running).await;
    super::setup_begin::opened(&mut plain).await;
    let select = selects(0, &first.save, &first.key);
    plain.send(&select).await.unwrap();
    refused(&mut plain, Refusal::BadChoice).await;
    plain.send(&ClientMessage::SetupLoad {}).await.unwrap();
    refused(&mut plain, Refusal::BadChoice).await;
    plain.send(&ClientMessage::Leave {}).await.unwrap();
    goodbye(&mut plain).await;
    // In the load mode: no selection yet; one alone; a guest's word; an entry not listed; a map's.
    let game = lobby(&mut ann, "Ann", &[&first, &other]).await;
    ann.send(&ClientMessage::SetupLoad {}).await.unwrap();
    refused(&mut ann, Refusal::NoSelection).await;
    ann.send(&selects(2, &first.save, &first.key))
        .await
        .unwrap();
    refused(&mut ann, Refusal::BadChoice).await;
    // A wrong key, a wrong id and no id at all are answered alike, whatever they are.
    let long = "9".repeat(64);
    for (save, key) in [
        (first.save.as_str(), other.key.as_str()),
        (first.save.as_str(), ""),
        ("99-0", first.key.as_str()),
        ("../whole/1", first.key.as_str()),
        ("", ""),
        (long.as_str(), long.as_str()),
    ] {
        ann.send(&selects(0, save, key)).await.unwrap();
        refused(&mut ann, Refusal::NoSuchSave).await;
    }
    selected(&mut ann, &first, &mut []).await;
    ann.send(&ClientMessage::SetupLoad {}).await.unwrap();
    refused(&mut ann, Refusal::TooFewPlayers).await;
    let mut bob = greeted(&running).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    for message in [
        selects(0, &first.save, &first.key),
        ClientMessage::SetupLoad {},
    ] {
        bob.send(&message).await.unwrap();
        refused(&mut bob, Refusal::NotSetupHost).await;
    }
    ann.setup_maps(0, vec![map().1]).await.unwrap();
    refused(&mut ann, Refusal::BadChoice).await;
    // The save dropped meanwhile.
    let drop = ClientMessage::DropSave {
        seq: 1,
        save: first.save.clone(),
        key: first.key.clone(),
    };
    a.send(&drop).await.unwrap();
    next(&mut a, |m| {
        matches!(m, ServerMessage::SaveDropped { .. }).then_some(())
    })
    .await;
    loads(&mut [&mut ann, &mut bob]).await;
    goes_on(&mut [&mut ann, &mut bob], Refusal::NoSuchSave).await;
    // Its game's players gone, the other save keeps the journal; a mark that is not what the
    // journal re-runs to.
    resigns(&mut b).await;
    asks(&mut a, 2, "Alone").await;
    let alone = saved(&mut a).await;
    resigns(&mut a).await;
    map_listed_as(&running, old, None).await;
    running.shutdown().await;
    let broken = mark(&config, &alone.save);
    let text = fs::read_to_string(&broken).unwrap();
    let wrong = |line: &str| match line.split_once(" = ") {
        Some(("hash", _)) => String::from("hash = \"0x0000000000000001\"\n"),
        _ => format!("{line}\n"),
    };
    fs::write(&broken, text.lines().map(wrong).collect::<String>()).unwrap();
    let running = start(&config).await.unwrap();
    let [mut ann, mut bob] = [greeted(&running).await, greeted(&running).await];
    let game = lobby(&mut ann, "Ann", &[&alone]).await;
    joins_early(&mut bob, (game, "Bob"), &mut ann).await;
    selected(&mut ann, &alone, &mut [&mut bob]).await;
    loads(&mut [&mut ann, &mut bob]).await;
    goes_on(&mut [&mut ann, &mut bob], Refusal::SaveUnreadable).await;
    assert!(files(&config, "whole").is_empty());
    assert!(map_listed(&running).await.1.is_empty());
    // The lobby goes on: the other save in its place.
    let list = vec![other.summary.clone()];
    ann.setup_maps(0, list).await.unwrap();
    told(&mut [&mut ann], SetupCause::Changed {}).await;
    next(&mut bob, |m| {
        matches!(m, ServerMessage::SetupState { .. }).then_some(())
    })
    .await;
    selected(&mut ann, &other, &mut [&mut bob]).await;
    loads(&mut [&mut ann, &mut bob]).await;
    seated(&mut ann, (game, 0), &["Ann", "Bob"]).await;
    seated(&mut bob, (game, 1), &["Ann", "Bob"]).await;
    running.shutdown().await;
    // The map no longer offered: told at the selection.
    let running = start(&Config {
        maps: Vec::new(),
        ..config
    })
    .await
    .unwrap();
    let mut ann = greeted(&running).await;
    lobby(&mut ann, "Ann", &[&other]).await;
    ann.send(&selects(0, &other.save, &other.key))
        .await
        .unwrap();
    refused(&mut ann, Refusal::SaveUnreadable).await;
    ann.send(&ClientMessage::Leave {}).await.unwrap();
    goodbye(&mut ann).await;
    running.shutdown().await;
}
