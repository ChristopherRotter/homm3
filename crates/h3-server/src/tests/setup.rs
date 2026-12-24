//! A game in setup over the wire (E24 M8 T7b1; `docs/epics/E24-design-m8.md` §8.42): opened on the
//! server's rules for hosts' maps, listed in the lobby, joined by its id, its state told to every
//! slot and its list relayed to a joiner, a guest's request refused and its own accepted, the chat,
//! a guest's and the host's leaving, and its end with its last slot; the games' limits counting
//! it, `setup_ms` and a drain ending it.

use std::time::Duration;

use h3_protocol::wire::setup::{
    MapSummary, SetupCause, SetupChoice, SetupHeroes, SetupInfo, SetupLook, SetupView, SummarySeat,
};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Refusal, Seat, ServerMessage};

use super::host_map::custom;
use super::{fast, goodbye, greeted};
use crate::client::Client;
use crate::config::{Config, Limits, TURN_MINUTES, turn_record};
use crate::{Running, start};

/// The test servers' configuration (two battle offers) with the rules for hosts' maps `custom`
/// (difficulty 1) and `limits`.
fn with_rules(limits: Limits) -> Config {
    Config {
        host_rules: vec![custom()],
        ..super::config(limits)
    }
}

/// A map of two colours, red and blue, each a human's or the computer's, any town.
fn summary() -> MapSummary {
    let seat = SummarySeat {
        human: true,
        computer: true,
        factions: 0x1FF,
        random_town: true,
        generates: false,
        random_hero: true,
        main_hero: None,
    };
    let mut seats = [SummarySeat::default(); 8];
    seats[..2].fill(seat);
    MapSummary {
        name: "Two Rivers".to_string(),
        description: "Red against blue.".to_string(),
        size: 36,
        levels: 1,
        format: None,
        difficulty: 1,
        victory: None,
        standard: false,
        loss: None,
        seats,
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        save: None,
    }
}

/// [`summary`]'s heroes: red's offer for Castle.
fn heroes() -> SetupHeroes {
    let mut heroes = SetupHeroes::default();
    heroes.offers[0][0] = vec![0, 1];
    heroes
}

/// The games in setup the server lists.
async fn setups(running: &Running) -> Vec<SetupInfo> {
    let mut client = greeted(running).await;
    client
        .send(&ClientMessage::ListGames { seq: 3 })
        .await
        .unwrap();
    let Some(ServerMessage::Games { setups, .. }) = client.recv().await else {
        panic!("no list")
    };
    client.close().await;
    setups
}

/// Waits until the server's games in setup are as `until` says.
pub(super) async fn setups_until(running: &Running, until: impl Fn(&[SetupInfo]) -> bool) {
    for _ in 0..250 {
        if until(&setups(running).await) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("never listed so: {:?}", setups(running).await);
}

/// The next message of `client`, a state: its cause and the state.
async fn state(client: &mut Client) -> (SetupCause, SetupView) {
    match client.setup_state().await.unwrap() {
        Ok(told) => told,
        Err(other) => panic!("no state: {other:?}"),
    }
}

/// The next message of `client`: a refusal for `reason`.
async fn refused(client: &mut Client, reason: Refusal) {
    assert_eq!(client.recv().await, Some(ServerMessage::Refused { reason }));
}

/// A client that opened a game in setup named `name` as Ann: the game, its opening's state read.
async fn opened(running: &Running, name: &str) -> (Client, u32) {
    let mut host = greeted(running).await;
    host.open_setup(5, ("custom", name, "Ann")).await.unwrap();
    let Some(ServerMessage::SetupOpened { seq: 5, game }) = host.recv().await else {
        panic!("not opened")
    };
    let (cause, view) = state(&mut host).await;
    assert_eq!(cause, SetupCause::Opened {});
    assert_eq!((view.game, view.host, view.you), (game, 0, 0));
    (host, game)
}

/// E24 M8 T9 (R7-10): the rules' turn as a record of `turndur.txt`.
#[test]
fn a_rules_turn_is_a_record_of_the_durations() {
    let record = |minutes: Option<u32>| turn_record(minutes.map(|m| m * 60_000));
    for (index, minutes) in (0u8..).zip(TURN_MINUTES) {
        assert_eq!(record(Some(minutes.into())), index);
    }
    assert_eq!(record(None), 10, "unlimited");
    // No duration of the original's (a test's clock): the longest within it.
    assert_eq!((record(Some(5)), record(Some(0))), (2, 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_in_setup_is_opened_listed_joined_and_judged_over_the_wire() {
    let mut config = with_rules(fast());
    config.host_rules[0].turn_minutes = Some(6);
    let running = start(&config).await.unwrap();
    // Refused before an id is handed out: rules the server lacks, a name that is none.
    let mut host = greeted(&running).await;
    host.open_setup(1, ("other", "Duel night", "Ann"))
        .await
        .unwrap();
    refused(&mut host, Refusal::NoSuchRules).await;
    host.open_setup(2, ("custom", "", "Ann")).await.unwrap();
    refused(&mut host, Refusal::BadName).await;
    host.open_setup(3, ("custom", "Duel night", "Ann\n"))
        .await
        .unwrap();
    refused(&mut host, Refusal::BadName).await;
    // A game's name holds 19 characters, a player's 20 (E24 M8 T10).
    let twenty = "Twenty characters!!!";
    host.open_setup(4, ("custom", twenty, "Ann")).await.unwrap();
    refused(&mut host, Refusal::BadName).await;
    let longer = format!("{twenty}!");
    host.open_setup(5, ("custom", "Duel night", &longer))
        .await
        .unwrap();
    refused(&mut host, Refusal::BadName).await;
    host.close().await;
    // Opened: its id, then its state; listed with its host's slot, at the rules' difficulty.
    let (mut host, game) = opened(&running, "Duel night").await;
    let listed = SetupInfo {
        game,
        name: "Duel night".to_string(),
        rules: "custom".to_string(),
        host: "Ann".to_string(),
        slots: 1,
        full: false,
    };
    assert_eq!(setups(&running).await, [listed]);
    // A connection in a setup opens or joins none other.
    host.open_setup(6, ("custom", "Again", "Ann"))
        .await
        .unwrap();
    refused(&mut host, Refusal::AlreadyJoined).await;
    host.join_setup(game, "Ann").await.unwrap();
    refused(&mut host, Refusal::AlreadyJoined).await;
    // A connection in none: no setup's request; no setup of a game that is none, or a battle.
    let mut bob = greeted(&running).await;
    bob.setup_panel(1).await.unwrap();
    refused(&mut bob, Refusal::NoSuchGame).await;
    bob.join_setup(game + 100, "Bob").await.unwrap();
    refused(&mut bob, Refusal::NoSuchGame).await;
    let (battle, id, _) = super::created(&running, "pvp", Seat::Attacker).await;
    bob.join_setup(id, "Bob").await.unwrap();
    refused(&mut bob, Refusal::NoSuchGame).await;
    battle.close().await;
    // Bob joins by its id: the state to both, then the (empty) list to Bob.
    bob.join_setup(game, "Bob").await.unwrap();
    let (cause, view) = state(&mut bob).await;
    assert_eq!(
        (cause, view.you, view.host),
        (SetupCause::Joined { slot: 1 }, 1, 0)
    );
    let first = (view.difficulty, view.duration);
    assert_eq!(first, (1, 3), "the rules' difficulty and turn of 6 minutes");
    let list = |entries, last| ServerMessage::SetupList {
        from: 0,
        entries,
        last,
    };
    assert_eq!(bob.recv().await, Some(list(vec![], false)));
    let (cause, view) = state(&mut host).await;
    assert_eq!((cause, view.you), (SetupCause::Joined { slot: 1 }, 0));
    setups_until(&running, |s| s.first().is_some_and(|s| s.slots == 2)).await;
    // The host's list: relayed to Bob, the state, the same, to the host; its look to both.
    host.setup_maps(0, vec![summary()]).await.unwrap();
    assert_eq!(bob.recv().await, Some(list(vec![summary()], true)));
    assert_eq!(state(&mut host).await.0, SetupCause::Changed {});
    let look = SetupLook {
        descending: true,
        ..SetupLook::default()
    };
    host.setup_look(look).await.unwrap();
    for client in [&mut host, &mut bob] {
        assert_eq!(state(client).await.1.look, look);
    }
    // A joiner gets it whole; its leaving is told.
    let mut cy = greeted(&running).await;
    cy.join_setup(game, "Cy").await.unwrap();
    assert_eq!(state(&mut cy).await.0, SetupCause::Joined { slot: 2 });
    assert_eq!(cy.recv().await, Some(list(vec![summary()], true)));
    for client in [&mut host, &mut bob] {
        assert_eq!(state(client).await.0, SetupCause::Joined { slot: 2 });
    }
    cy.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye(&mut cy).await, GoodbyeReason::Left);
    for client in [&mut host, &mut bob] {
        assert_eq!(state(client).await.0, SetupCause::Left { slot: 2 });
    }
    // A guest's request of the host's: refused, nobody else told (the host's next message is its
    // own selection's state).
    bob.setup_panel(2).await.unwrap();
    refused(&mut bob, Refusal::NotSetupHost).await;
    host.setup_select(Some(0), heroes()).await.unwrap();
    // Its heroes to Bob, then the state to both: the server's colours, in the slots' order.
    let told = ServerMessage::SetupHeroes {
        first: true,
        heroes: Box::new(heroes()),
    };
    assert_eq!(bob.recv().await, Some(told));
    let colour = |view: &SetupView, slot: usize| view.slots[slot].as_ref().unwrap().colour;
    for client in [&mut host, &mut bob] {
        let (cause, view) = state(client).await;
        assert_eq!((cause, view.selection), (SetupCause::Changed {}, Some(0)));
        assert_eq!((colour(&view, 0), colour(&view, 1)), (Some(0), Some(1)));
    }
    // Bob given red, the host blue; its own record's town and hero accepted, another's refused.
    let mut given = [None; 8];
    given[..2].copy_from_slice(&[Some(1), Some(0)]);
    host.setup_colours(given).await.unwrap();
    for client in [&mut host, &mut bob] {
        let view = state(client).await.1;
        assert_eq!((colour(&view, 0), colour(&view, 1)), (Some(1), Some(0)));
    }
    bob.setup_set(1, SetupChoice::Town(None)).await.unwrap();
    refused(&mut bob, Refusal::NotYourRecord).await;
    bob.setup_set(0, SetupChoice::Town(Some(0))).await.unwrap();
    bob.setup_set(0, SetupChoice::Hero(Some(1))).await.unwrap();
    for client in [&mut host, &mut bob] {
        assert_eq!(state(client).await.1.record(0).town, Some(0));
        assert_eq!(state(client).await.1.record(0).hero, Some(1));
    }
    host.setup_options(4, 0).await.unwrap();
    for client in [&mut host, &mut bob] {
        let view = state(client).await.1;
        assert_eq!((view.difficulty, view.duration), (4, 0));
    }
    // The chat: to the others alone, never back; a whisper refused.
    let say = |to, text: &str| ClientMessage::Say {
        to,
        text: text.to_string(),
    };
    bob.send(&say(None, "Ready.")).await.unwrap();
    let said = ServerMessage::Said {
        from: 1,
        whisper: false,
        text: "Ready.".to_string(),
    };
    assert_eq!(host.recv().await, Some(said));
    bob.send(&say(Some(0), "Psst")).await.unwrap();
    refused(&mut bob, Refusal::BadLine).await;
    // The host leaves: Bob the host, the list and the selection gone, the records reset.
    host.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye(&mut host).await, GoodbyeReason::Left);
    let (cause, view) = state(&mut bob).await;
    assert_eq!(cause, SetupCause::HostLeft { slot: 0 });
    assert_eq!((view.host, view.you, view.selection), (1, 1, None));
    let bob_s = view.slots[1].as_ref().unwrap();
    assert_eq!((bob_s.colour, bob_s.record.hero), (None, None));
    setups_until(&running, |s| s.first().is_some_and(|s| s.host == "Bob")).await;
    bob.setup_panel(1).await.unwrap();
    assert_eq!(state(&mut bob).await.1.panel, 1);
    // Its last slot leaves: it leaves the lobby.
    bob.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye(&mut bob).await, GoodbyeReason::Left);
    setups_until(&running, <[SetupInfo]>::is_empty).await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_in_setup_counts_in_the_limits_and_ends_at_its_time_or_a_drain() {
    let limits = Limits {
        games: 2,
        games_per_address: 1,
        setup_ms: 3000,
        ..fast()
    };
    let running = start(&with_rules(limits)).await.unwrap();
    // The address's one game: another setup, or a battle, refused.
    let (mut host, game) = opened(&running, "Short").await;
    let mut other = greeted(&running).await;
    other.open_setup(1, ("custom", "Two", "Bob")).await.unwrap();
    refused(&mut other, Refusal::TooManyGames).await;
    other.create("pvp", Seat::Attacker).await.unwrap();
    refused(&mut other, Refusal::TooManyGames).await;
    // A guest hears its end too.
    let mut bob = greeted(&running).await;
    bob.join_setup(game, "Bob").await.unwrap();
    assert_eq!(state(&mut bob).await.0, SetupCause::Joined { slot: 1 });
    // `setup_ms` without Begin: abandoned, its slots told, gone from the lobby.
    for client in [&mut host, &mut bob] {
        let told = loop {
            match client.recv().await {
                Some(ServerMessage::Goodbye { reason }) => break reason,
                Some(_) => {}
                None => panic!("closed without a goodbye"),
            }
        };
        assert_eq!(told, GoodbyeReason::Abandoned);
    }
    setups_until(&running, <[SetupInfo]>::is_empty).await;
    // Its place freed: another opens; a drain ends it and refuses the next.
    let (mut host, _) = opened(&running, "Drained").await;
    running.drain();
    assert_eq!(goodbye(&mut host).await, GoodbyeReason::Shutdown);
    let mut late = greeted(&running).await;
    late.open_setup(2, ("custom", "Late", "Cy")).await.unwrap();
    refused(&mut late, Refusal::Draining).await;
    tokio::time::timeout(Duration::from_secs(10), running.drained())
        .await
        .unwrap();
    running.shutdown().await;
}

/// E24 M8, the second look: what a person types in quick succession is passed on whole and in
/// order (the user's nine numbers, each a line, of which the guest never had two).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nine_lines_in_quick_succession_all_arrive_in_order() {
    let running = start(&with_rules(fast())).await.unwrap();
    let (mut ann, game) = opened(&running, "Nine").await;
    let mut bob = greeted(&running).await;
    bob.join_setup(game, "Bob").await.unwrap();
    assert_eq!(state(&mut bob).await.0, SetupCause::Joined { slot: 1 });
    bob.recv().await.unwrap();
    for k in 1..=9 {
        let text = k.to_string();
        ann.send(&ClientMessage::Say { to: None, text })
            .await
            .unwrap();
    }
    let mut heard = Vec::new();
    while heard.last().is_none_or(|last| last != "9") {
        match bob.recv().await {
            Some(ServerMessage::Said { text, .. }) => heard.push(text),
            other => panic!("{other:?} after {heard:?}"),
        }
    }
    assert_eq!(heard, ["1", "2", "3", "4", "5", "6", "7", "8", "9"]);
    running.shutdown().await;
}

/// E24 M8 T9 (R5-5): a connection's chat is bounded, in setup as in a game: a line past its bound
/// goes nowhere, its sender told, and the connection stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connections_lines_are_bounded() {
    let limits = Limits {
        lines_per_second: 2,
        lines_burst: 4,
        ..fast()
    };
    let running = start(&with_rules(limits)).await.unwrap();
    let (mut host, game) = opened(&running, "Loud").await;
    let mut bob = greeted(&running).await;
    bob.join_setup(game, "Bob").await.unwrap();
    assert_eq!(state(&mut bob).await.0, SetupCause::Joined { slot: 1 });
    bob.recv().await.unwrap();
    assert_eq!(state(&mut host).await.0, SetupCause::Joined { slot: 1 });
    let line = |text: String| ClientMessage::Say { to: None, text };
    let burst = 30;
    for k in 0..burst {
        bob.send(&line(format!("Line {k}"))).await.unwrap();
    }
    // Answered in order: every refusal before the ping's answer.
    bob.send(&ClientMessage::Ping { nonce: 9 }).await.unwrap();
    let mut refused = 0;
    loop {
        match bob.recv().await {
            Some(ServerMessage::Refused {
                reason: Refusal::TooManyLines,
            }) => refused += 1,
            Some(ServerMessage::Pong { nonce: 9 }) => break,
            other => panic!("{other:?}"),
        }
    }
    // Four at once, two more in each second they lasted.
    assert!((burst - 12..=burst - 4).contains(&refused), "{refused}");
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    bob.send(&line(String::from("Quiet now."))).await.unwrap();
    let mut heard = 0;
    while let Some(ServerMessage::Said { text, .. }) = host.recv().await {
        if text == "Quiet now." {
            break;
        }
        heard += 1;
    }
    assert_eq!(heard, burst - refused, "each other line once");
    running.shutdown().await;
}
