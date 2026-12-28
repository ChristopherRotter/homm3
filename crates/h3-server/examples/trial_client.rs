//! The packages' trial (E22 M1 T5, `packaging/try-archive.sh`): a headless client that plays whole
//! battles against a running server over its WebSocket, as two players of the network would. Built
//! from the checkout for the trial, never packed.
//!
//! `trial_client <ip:port> [<offer>...]` plays one battle of each offer named (of every offer the
//! server lists, without one) to its end, each seat the server's bot does not hold played by a
//! connection of its own, and prints a line for each: the outcome, the commands sent and the bytes
//! of the replay it fetched. `trial_client <ip:port> --hold <offer>` starts such a battle, prints
//! `holding` once it runs, and waits for the server's goodbye, which must name its shutdown.
//! Anything else fails: exit code 1, the reason on standard error.

use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use h3_kernel::Rng;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Offer, Outcome, Seat, ServerMessage};
use h3_server::bench::choose;
use h3_server::client::Client;
use tokio::time::{MissedTickBehavior, interval, timeout};

/// A command at most this often: below the default rate of a connection (20 messages a second), so
/// that a configuration is tried as it is shipped. Only one player of a battle acts at a time.
const PACE: Duration = Duration::from_millis(60);

/// A battle not over within this has hung.
const BATTLE: Duration = Duration::from_secs(300);

/// Any other answer, and a goodbye, comes within this.
const ANSWER: Duration = Duration::from_secs(60);

/// The next message, or why there is none.
async fn next(client: &mut Client) -> Result<ServerMessage, String> {
    match timeout(ANSWER, client.recv()).await {
        Ok(Some(message)) => Ok(message),
        Ok(None) => Err(String::from("the connection closed")),
        Err(_) => Err(String::from("no message in time")),
    }
}

/// A connection that was welcomed.
async fn greeted(address: SocketAddr) -> Result<Client, String> {
    let mut client = Client::connect(address).await.map_err(|e| e.to_string())?;
    match client.hello("trial").await.map_err(|e| e.to_string())? {
        Some(ServerMessage::Welcome { .. }) => Ok(client),
        other => Err(format!("no welcome: {other:?}")),
    }
}

/// The offers the server lists.
async fn offers(address: SocketAddr) -> Result<Vec<Offer>, String> {
    let mut client = greeted(address).await?;
    let list = ClientMessage::ListGames { seq: 1 };
    client.send(&list).await.map_err(|e| e.to_string())?;
    let answer = next(&mut client).await?;
    client.close().await;
    match answer {
        ServerMessage::Games { offers, .. } => Ok(offers),
        other => Err(format!("no list: {other:?}")),
    }
}

/// The connections that hold the seats of a new battle of `offer`.
async fn seated(address: SocketAddr, offer: &Offer) -> Result<Vec<Client>, String> {
    let mut seats = [Seat::Attacker, Seat::Defender]
        .into_iter()
        .filter(|seat| !offer.bots.contains(seat));
    let first = seats.next().ok_or("every seat is the bot's")?;
    let mut client = greeted(address).await?;
    let created = client.create(&offer.id, first).await;
    created.map_err(|e| e.to_string())?;
    let game = match next(&mut client).await? {
        ServerMessage::GameCreated { game, .. } => game,
        other => return Err(format!("not created: {other:?}")),
    };
    let mut players = vec![client];
    for seat in seats {
        let mut client = greeted(address).await?;
        let joined = client.join(game, seat, None).await;
        joined.map_err(|e| e.to_string())?;
        players.push(client);
    }
    Ok(players)
}

/// Plays `client`'s seat to the battle's end, a strike where there is one: the outcome, the
/// commands sent and the bytes of the replay.
async fn play(client: &mut Client, seed: u64) -> Result<(Outcome, u32, usize), String> {
    let mut rng = Rng::from_seed(seed);
    let mut pace = interval(PACE);
    pace.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut seq = 0;
    let outcome = loop {
        match client.recv().await.ok_or("the connection closed")? {
            ServerMessage::YourTurn { legal, .. } => {
                let command = choose(&legal, &mut rng).ok_or("no command to choose")?;
                seq += 1;
                pace.tick().await;
                let command = ClientMessage::Command { seq, command };
                client.send(&command).await.map_err(|e| e.to_string())?;
            }
            ServerMessage::GameEnded { result, .. } => break result,
            ServerMessage::Goodbye { reason } => return Err(format!("goodbye: {reason:?}")),
            _ => {}
        }
    };
    let fetch = ClientMessage::FetchReplay { seq: seq + 1 };
    client.send(&fetch).await.map_err(|e| e.to_string())?;
    match next(client).await? {
        ServerMessage::Replay { replay, .. } => Ok((outcome, seq, replay.len())),
        other => Err(format!("no replay: {other:?}")),
    }
}

/// One whole battle of `offer`: its line.
async fn battle(address: SocketAddr, offer: &Offer) -> Result<String, String> {
    let mut players = seated(address, offer).await?;
    let mut ends = Vec::new();
    // Both seats at once: each hears of the other's commands only by its own connection.
    if let [one, two] = &mut players[..] {
        let (one, two) = tokio::join!(play(one, 1), play(two, 2));
        ends.extend([one?, two?]);
    } else if let [one] = &mut players[..] {
        ends.push(play(one, 1).await?);
    }
    let (outcome, _, replay) = *ends.first().ok_or("nobody played")?;
    if ends.iter().any(|(o, _, r)| (*o, *r) != (outcome, replay)) {
        return Err(format!("the players saw different ends: {ends:?}"));
    }
    let commands: u32 = ends.iter().map(|(_, commands, _)| commands).sum();
    for client in players {
        client.close().await;
    }
    Ok(format!(
        "{}: {outcome:?} after {commands} commands of {} player(s), the replay {replay} bytes",
        offer.id,
        ends.len()
    ))
}

/// A battle of `offer` held open until the server stops.
async fn hold(address: SocketAddr, offer: &Offer) -> Result<(), String> {
    let mut players = seated(address, offer).await?;
    let client = players.first_mut().ok_or("nobody plays")?;
    while !matches!(next(client).await?, ServerMessage::Snapshot { .. }) {}
    println!("holding");
    for client in &mut players {
        loop {
            match next(client).await? {
                ServerMessage::Goodbye {
                    reason: GoodbyeReason::Shutdown,
                } => break,
                ServerMessage::Goodbye { reason } => return Err(format!("goodbye: {reason:?}")),
                _ => {}
            }
        }
    }
    println!("goodbye: the server shut down");
    Ok(())
}

/// The command line's work.
async fn run(args: &[String]) -> Result<(), String> {
    let (address, rest) = args
        .split_first()
        .ok_or("usage: trial_client <ip:port> [--hold <offer> | <offer>...]")?;
    let address: SocketAddr = address.parse().map_err(|e| format!("{address}: {e}"))?;
    let listed = offers(address).await?;
    let named = |id: &String| {
        let found = listed.iter().find(|offer| offer.id == *id);
        found.ok_or_else(|| format!("no offer `{id}`"))
    };
    if let [flag, id] = rest
        && flag == "--hold"
    {
        return hold(address, named(id)?).await;
    }
    let chosen = if rest.is_empty() {
        listed.iter().collect()
    } else {
        rest.iter().map(named).collect::<Result<Vec<_>, _>>()?
    };
    if chosen.is_empty() {
        return Err(String::from("the server offers no battle"));
    }
    for offer in chosen {
        let line = timeout(BATTLE, battle(address, offer))
            .await
            .map_err(|_| String::from("the battle did not end in time"))
            .flatten();
        println!("{}", line.map_err(|e| format!("{}: {e}", offer.id))?);
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("trial_client: {e}");
            ExitCode::FAILURE
        }
    }
}
