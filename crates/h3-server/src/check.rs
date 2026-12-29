//! `h3-server check <config.toml>` (E22 M1 T2): whether a start on the configuration would work,
//! and what it would make of every open game, by the start's own code and with nothing changed. The
//! configuration and what it names are opened as `crate::open` opens them for a start, every
//! fault named rather than the first; each open game's journal is then read, compared and re-run as
//! `crate::fate` says a start does, one game at a time on a thread of its own.
//!
//! - **It re-runs the games**, and does not only compare identities: a re-run is the only true
//!   answer, and costs what the start's restore will (`E16-design.md` §15: a game-year under 0.1 s,
//!   the longest game the limits allow about 1 s), before the running server is stopped rather than
//!   after.
//! - **It changes nothing**: no key, directory, log line, season or lock is written or taken, no
//!   journal moves. It works beside a running server (whose games go on: a game that ended
//!   meanwhile is left out) and on a data directory that is not there yet.
//! - **What it cannot see:** whether the address is free, whether the directory can be written, the
//!   peers (it dials nobody), and what a computer plays once its game is back.
//!
//! The report names accounts by their login names, and never a seed, a token or a key.
//!
//! Provisional (E22 M1 T2): the command, the report's text, [`VOID_GAMES`].

use std::fmt::Write as _;
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::Path;
use std::{fs, io, thread};

use h3_protocol::account;

use crate::fate::{self, Fate, Restorer};
use crate::open::{Opened, Opener};
use crate::whole::loading;
use crate::{
    Config, Error, card, cards, id, journal, lists, notes, open, peers, registry, shown, unbound,
};

/// The exit code of a check of a server that starts, but on whose start at least one open game
/// does not go on. Apart from 1 (the server does not start), for the script that upgrades one: the
/// games' loss is the operator's to accept, not a reason a server must stay down.
pub const VOID_GAMES: u8 = 3;

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The report, for a person: a line per finding and per game, a summary last.
    pub text: String,
    /// The command's exit code: 0 (a start works and every game that started goes on), 1 (a start
    /// would stop), [`VOID_GAMES`].
    pub code: u8,
}

/// Checks the configuration at `path` and the data directory it names.
pub fn check(path: &Path) -> Report {
    let mut report = checked(Config::load(path));
    let head = format!(
        "{}, a check of {}: nothing is changed; each open game's journal is re-run as a start \
         re-runs it.\n",
        crate::version::build(),
        path.display()
    );
    report.text.insert_str(0, &head);
    report
}

/// Checks the configuration `config`, or says why it does not load.
pub(crate) fn checked(config: Result<Config, Error>) -> Report {
    let mut text = String::new();
    let by = Opener::check();
    let judged = config
        .map_err(|fault| vec![fault])
        .and_then(|config| judge(&config, &by));
    let (mut faults, notes) = by.told();
    for note in notes {
        line(&mut text, &format!("The start would say: {note}"));
    }
    let (games, saves) = match judged {
        Ok(judged) => judged,
        Err(more) => {
            faults.extend(more);
            (Vec::new(), Vec::new())
        }
    };
    if !faults.is_empty() {
        for fault in &faults {
            line(&mut text, &format!("Fault: {fault}"));
        }
        line(
            &mut text,
            &format!(
                "The server does not start: {} fault{}. No game was looked at.",
                faults.len(),
                if faults.len() == 1 { "" } else { "s" }
            ),
        );
        return Report { text, code: 1 };
    }
    for found in games.iter().map(|game| &game.text).chain(&saves) {
        line(&mut text, found);
    }
    let count = |end: End| games.iter().filter(|game| game.end == end).count();
    let (kept, void, dropped) = (count(End::Kept), count(End::Void), count(End::Dropped));
    line(
        &mut text,
        &format!(
            "The server starts. Open games: {}; kept {kept}, void {void}, never started {dropped}.",
            games.len()
        ),
    );
    Report {
        text,
        code: if void == 0 { 0 } else { VOID_GAMES },
    }
}

/// Appends `written` as one line.
fn line(text: &mut String, written: &str) {
    // Writing to a string does not fail.
    let _ = writeln!(text, "{written}");
}

/// What a start does with a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// It goes on, or ended and is archived.
    Kept,
    /// Its journal does not become a game again.
    Void,
    /// It never started: nothing is lost.
    Dropped,
}

/// A game's line in the report.
struct Judged {
    text: String,
    end: End,
}

/// Opens what `config` names and judges the data directory's games; the faults a start would stop
/// at (some of them `by`'s) otherwise.
/// Then what is told of the saves ([`saves`]).
fn judge(config: &Config, by: &Opener) -> Result<(Vec<Judged>, Vec<String>), Vec<Error>> {
    let data = &config.server.data;
    by.take(directory(data, by))?;
    let address = by.take(address(&config.server.bind))?;
    lists::read_saying(&data.join(lists::LISTS_DIR), card::wall_ms(), &|text| {
        by.note(text);
    });
    let opened = open::open(config, peers::os_roots, by);
    for note in address.map_or_else(Vec::new, |address| notes(config, address)) {
        by.note(note);
    }
    let Opened {
        key,
        offers,
        maps,
        hosts,
        content,
        stores,
        ..
    } = opened?;
    if let Some(address) = address {
        let id = id(&config.server, address);
        cards(config, &id, (&key, content), &stores.ladders).map_err(|fault| vec![fault])?;
    }
    let with = Restorer {
        offers: registry::with_pools(&offers, &stores.ladders.pools()),
        maps,
        hosts,
        server: config.server.clone(),
        limits: config.limits,
        stores,
        away: fate::away(data, &config.limits),
    };
    let games = games(&with).map_err(|fault| vec![fault])?;
    Ok((games, saves(&with)))
}

/// The players' saves (E24 M8, the second look) of `with`'s data directory: how many there are, and
/// each game whose saves would not load, which costs no start (a save waits for the build that plays
/// it). By each journal's first line, not re-run as the open games are: a Load does that.
fn saves(with: &Restorer) -> Vec<String> {
    let games = with.stores.saves.games();
    if games.is_empty() {
        return Vec::new();
    }
    let count = |saves: usize| format!("{saves} save{}", if saves == 1 { "" } else { "s" });
    let (mut told, mut lost) = (Vec::new(), 0);
    for (game, saves, path) in &games {
        if let Err(why) = loading::selectable(with, (*game, path)) {
            let why = shown(&why, REASON);
            told.push(format!("Game {game}: {} not to load: {why}", count(*saves)));
            lost += saves;
        }
    }
    let all = games.iter().map(|(_, saves, _)| saves).sum();
    let of = games.len();
    let games = if of == 1 { "game" } else { "games" };
    told.push(format!(
        "{} of {of} {games}, {lost} not to load.",
        count(all)
    ));
    told
}

/// The data directory `data` as a start finds it: one it makes, or a directory.
fn directory(data: &Path, by: &Opener) -> Result<(), Error> {
    let shown = |e: &dyn std::fmt::Display| Error(format!("{}: {e}", data.display()));
    match fs::metadata(data) {
        Ok(found) if found.is_dir() => Ok(()),
        Ok(_) => Err(shown(&"the data directory is no directory")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // A check of a service's configuration with a forgotten `data` ends here.
            let service = if cfg!(target_os = "linux") {
                " (the systemd service can write to \"/var/lib/hommage-server\" alone)"
            } else {
                ""
            };
            by.note(format!("a new data directory {}{service}", data.display()));
            Ok(())
        }
        Err(e) => Err(shown(&e)),
    }
}

/// The address `bind` names, which a start listens on.
fn address(bind: &str) -> Result<SocketAddr, Error> {
    let shown = |e: &dyn std::fmt::Display| unbound(bind, e);
    (bind.to_socket_addrs().map_err(|e| shown(&e))?)
        .next()
        .ok_or_else(|| shown(&"no address"))
}

/// Every open game of `with`'s data directory, in the order a start restores them.
fn games(with: &Restorer) -> Result<Vec<Judged>, Error> {
    let data = &with.server.data;
    let mut judged = Vec::new();
    for path in fate::journals(&journal::dir(data))? {
        let fate = || {
            let read = journal::read(&path)?;
            Ok(with.battle(&path, read, None)?.fate(&with.limits))
        };
        judged.extend(game(&path, "battle", fate)?);
    }
    for path in fate::journals(&journal::whole::dir(data))? {
        let fate = || {
            let read = journal::whole::read(&path)?;
            Ok(with.map(&path, read, None)?.fate())
        };
        judged.extend(game(&path, "whole game", fate)?);
    }
    Ok(judged)
}

/// The line of the game of the journal at `path`, a `kind`, whose fate `fate` finds on a thread of
/// its own, as a start's games run on theirs: a fault in the engine is the one game's (its journal
/// stays, `game::Panicked`). None for a game that ended meanwhile, under a running server.
fn game(
    path: &Path,
    kind: &str,
    fate: impl FnOnce() -> Result<Fate, String> + Send,
) -> Result<Option<Judged>, Error> {
    let name = fate::stem(path);
    let fate = thread::scope(|scope| {
        thread::Builder::new()
            .name(format!("check-{name}"))
            .spawn_scoped(scope, || fate().unwrap_or_else(Fate::Void))
            .map(|thread| thread.join().ok())
    })
    .map_err(|e| Error(format!("a thread: {e}")))?;
    let going = matches!(fate, Some(Fate::Running | Fate::Paused | Fate::Stopped));
    let seen = fs::read_to_string(path).map(|text| Seen::of(&text)).ok();
    if !going && !path.exists() {
        return Ok(None);
    }
    let state = match &fate {
        Some(Fate::Over) => Some("over"),
        Some(Fate::Paused) => Some("paused"),
        Some(Fate::Running) => Some("running"),
        Some(Fate::Stopped) => Some("nobody in it"),
        Some(Fate::Unstarted) => Some("waiting"),
        Some(Fate::Void(_)) | None => None,
    };
    let (end, then) = match fate {
        Some(Fate::Running | Fate::Paused) => (End::Kept, String::from("kept")),
        Some(Fate::Over) => (
            End::Kept,
            String::from("kept: it ended, the start archives it"),
        ),
        Some(Fate::Stopped) => (
            End::Kept,
            String::from("kept: it stops at the start, for its saves, or is over without them"),
        ),
        Some(Fate::Unstarted) => (End::Dropped, String::from("not kept: it never started")),
        Some(Fate::Void(why)) => (End::Void, format!("void: {}", shown(&why, REASON))),
        None => (
            End::Void,
            String::from(
                "not hosted: its re-run stopped at a fault in the engine; its journal stays",
            ),
        ),
    };
    let about = seen.map_or_else(String::new, |seen| {
        format!(
            " `{}`; seats {}; {}, {} commands",
            shown(&seen.offer, NAME),
            seen.seats.join(", "),
            state.unwrap_or(seen.state),
            seen.commands
        )
    });
    let text = format!("Game {}: {kind}{about}; {then}", shown(&name, NAME));
    Ok(Some(Judged { text, end }))
}

/// How much of a name a file gives is shown.
const NAME: usize = 64;

/// How much of a reason, which may name what a file does.
const REASON: usize = 512;

/// What a journal shows of its game without being re-run, for a line of the report: read apart
/// from the game's own reading, and leniently, as a journal that is void because it does not read
/// here still names its players.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    offer: String,
    /// A seat's account, or what it is.
    seats: Vec<String>,
    state: &'static str,
    commands: usize,
}

impl Seen {
    /// What the journal `text` shows: of the first line the offer and which seats are a bot's; of
    /// the others who took which seat, and how many commands there are.
    fn of(text: &str) -> Self {
        let complete = text.rfind('\n').map_or("", |end| &text[..end]);
        let mut lines = complete.lines();
        let json = |line: &str| serde_json::from_str::<serde_json::Value>(line).unwrap_or_default();
        let first = json(lines.next().unwrap_or_default());
        let tokens = first["tokens"].as_array().map_or(&[][..], Vec::as_slice);
        let mut seats: Vec<Option<String>> = (tokens.iter())
            .map(|token| token.is_null().then(|| String::from("bot")))
            .collect();
        let (mut state, mut commands) = ("waiting", 0);
        for line in lines {
            // A line is an object of one member, which names it.
            let name = line.strip_prefix("{\"").and_then(|l| l.split('"').next());
            match name.unwrap_or_default() {
                "Command" | "Numbered" => commands += 1,
                "Started" | "Resumed" => state = "running",
                "Paused" | "PauseAgreed" => state = "paused",
                "Taken" => {
                    let taken = &json(line)["Taken"];
                    let seat = match taken["side"].as_str() {
                        Some("Attacker") => Some(0),
                        Some("Defender") => Some(1),
                        _ => (taken["player"].as_u64()).and_then(|p| usize::try_from(p).ok()),
                    };
                    let by = match taken["account"].as_str() {
                        Some(login) if account::is_login_name(login) => login,
                        Some(_) => "?",
                        None => "anonymous",
                    };
                    if let Some(seat) = seat.and_then(|seat| seats.get_mut(seat)) {
                        *seat = Some(by.to_owned());
                    }
                }
                _ => {}
            }
        }
        // A started game's seat nobody took is the computer's (a whole game's: it starts once its
        // players' are taken).
        let nobody = if state == "waiting" {
            "free"
        } else {
            "computer"
        };
        Self {
            offer: first["offer"].as_str().unwrap_or("?").to_owned(),
            seats: (seats.into_iter())
                .map(|seat| seat.unwrap_or_else(|| nobody.to_owned()))
                .collect(),
            state,
            commands,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journal_shows_its_players_whatever_wrote_it() {
        // A later build's lines and members among those known here, and a last line cut short.
        let first = r#"{"format":12,"game":7,"offer":"duel\u001b","tokens":["ab",null],"new":1}"#;
        let taken = r#"{"Taken":{"side":"Attacker","account":"alice","since":4}}"#;
        let text = format!(
            "{first}\n{taken}\n{{\"Started\":{{}}}}\n{{\"Unheard\":[]}}\n\
             {{\"Command\":{{}}}}\n{{\"Numbered\":{{}}}}\n{{\"Paused\":{{}}}}\n{{\"Resum"
        );
        let seen = Seen::of(&text);
        assert_eq!(seen.seats, ["alice", "bot"]);
        assert_eq!((seen.state, seen.commands), ("paused", 2));
        assert_eq!(shown(&seen.offer, NAME), "duel\\u{1b}");
        // A whole game's: a seat by its player, the untaken a computer's once it started; a name
        // that is none is not shown.
        let whole = concat!(
            r#"{"format":2,"offer":"map","tokens":["ab","cd","ef"]}"#,
            "\n",
            r#"{"Taken":{"player":2}}"#,
            "\n",
            r#"{"Taken":{"player":0,"account":"\u0007"}}"#,
            "\n",
        );
        assert_eq!(Seen::of(whole).seats, ["?", "free", "anonymous"]);
        let started = format!("{whole}{{\"Started\":{{}}}}\n");
        assert_eq!(Seen::of(&started).seats, ["?", "computer", "anonymous"]);
        // None at all.
        let nothing = Seen {
            offer: String::from("?"),
            seats: Vec::new(),
            state: "waiting",
            commands: 0,
        };
        for text in ["", "\n", "{\"offer\":\"cut short", "no journal\n"] {
            assert_eq!(Seen::of(text), nothing, "{text}");
        }
    }
}
