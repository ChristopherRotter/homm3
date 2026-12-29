//! `h3-server <config.toml>`: hosts the configured battles for untrusted clients over WebSocket
//! (E16, ADR-0018); the configuration's format is in `h3_server::config`. A release calls the program
//! `hommage-server` (E22), and what it prints of itself goes by its file's name.
//!
//! A start that fails until somebody changes the configuration, or what it names, exits with
//! `h3_server::REFUSED` (78), any other failure with 1 (E22 M1 T6): a service manager starts the
//! server again after the second alone.
//!
//! `h3-server --version`: prints the build's version, commit, protocol and journal formats in one
//! line on standard output (E22 M1 T1, `h3_server::version`); the start's log line names them too.
//! `h3-server --help` (`-h`): prints the usage and the licence there. Both exit with 0; a command line that is none
//! of these prints the usage on standard error and exits with 2.
//!
//! `h3-server rebind <config.toml> <login> <public-key>`: the operator binds an account to a new
//! key while the server is stopped (E16 M3 T2b, `h3_server::rebind`). Provisional: the command.
//!
//! `h3-server card <config.toml>`: prints the running server's card on standard output (E16 M6 T2,
//! `h3_server::card`): the one it gives a client's `Describe`, a line for each thing; with
//! `--signed` before the configuration as it is signed, in JSON, for a web page: it holds for
//! `[discovery] card_ms`. Provisional: the command.
//!
//! `h3-server backup <config.toml> <directory>`: copies the data directory of the running or stopped
//! server into a new directory, with the configuration; `h3-server restore <config.toml>
//! <directory>`: fills the configuration's empty data directory from one (E22 M2,
//! `h3_server::backup`). Provisional: the commands.
//!
//! `h3-server list-key <file>`: prints the public key of the list key in `<file>`, writing a new
//! one there first if there is none (E16 M6 T5, `h3_server::list_key`). `h3-server sign-list --key
//! <file> <list.toml>`: prints the signed list of the TOML list of servers, for a server's
//! `<data>/lists/` (`h3_server::sign_list`). Provisional: the commands.
//!
//! `h3-server record [--packs-dir packs] [--root .] [--out .] [--game 0] <replay.toml>...`: runs
//! each adventure replay through the whole game's session and writes each player's record as
//! `<out>/<stem>.player-<k>.jsonl` (E16 M5 T6, `h3_server::record`). Provisional: the command.
//!
//! `h3-server check <config.toml>`: whether a start on the configuration would work, and which open
//! games would go on and which be void, on standard output, nothing changed and beside a running
//! server (E22 M1 T2, `h3_server::check`). Its exit code: 0; 1, the server would not start; 3, it
//! would, but a game would be void. Provisional: the command.
//!
//! Stopping (E22 M1 T2; until then every first signal drained, E16 M2 T5a). A service manager's or
//! a container's stop (SIGTERM; on Windows Ctrl-Break, the console's closing, and the system's
//! shutdown if Windows tells it, which it may do for services alone) stops the server at once,
//! within the few seconds their patience gives: every connection hears `Goodbye { Shutdown }` and
//! the journals stay, from which the running and the paused games restore at the next start.
//! SIGINT, a console's Ctrl-C, drains it first: no new game, the waiting ones end, the running
//! battles play on (the running whole games are not waited for: they may last days), then it stops;
//! any signal during the drain stops it at once. To drain a service: `systemctl kill -s INT`,
//! `docker kill -s INT`. A signal during the start ends the start, the journals as they are. SIGHUP
//! keeps its meaning, so that `nohup` keeps its own.
//! Provisional: the signals.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use h3_server::{Asked, Config, REFUSED, start};

/// What the program takes, the operator's commands first; `{program}` stands for its name
/// ([`h3_server::program`]).
const USAGE: &str = "\
usage: {program} <config.toml>                       runs the server
       {program} check <config.toml>                 would it start, and which open games go on?
       {program} card <config.toml>                  does the running server answer, and as what?
       {program} card --signed <config.toml>         its public description as programs read it
       {program} backup <config.toml> <directory>    copies its data, while it runs or not
       {program} restore <config.toml> <directory>   fills an empty data directory from a copy
       {program} rebind <config.toml> <login> <key>  gives an account a new key, while stopped
       {program} list-key <file>                     a list of servers: its key
       {program} sign-list --key <file> <list.toml>  a list of servers: signed
       {program} --version
       {program} --help";

/// A line on standard error, after the program's name: `say!("runtime: {e}")`.
macro_rules! say {
    ($($words:tt)*) => {
        eprintln!("{}: {}", h3_server::program(), format_args!($($words)*))
    };
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match &args[..] {
        [command, rest @ ..] if command == "record" => record(rest),
        [flag] if flag == "--version" => {
            println!("{}", h3_server::version());
            ExitCode::SUCCESS
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        // Another flag is no configuration's name.
        [path] if !path.as_encoded_bytes().starts_with(b"-") => serve(path),
        [command, path, login, key] if command == "rebind" => rebind(path, login, key),
        [command, path] if command == "card" => card(path, false),
        [command, flag, path] if command == "card" && flag == "--signed" => card(path, true),
        [command, path] if command == "check" => check(path),
        [command, path] if command == "list-key" => {
            print_or_fail("list-key", h3_server::list_key(&PathBuf::from(path)))
        }
        [command, flag, key, list] if command == "sign-list" && flag == "--key" => print_or_fail(
            "sign-list",
            h3_server::sign_list(&PathBuf::from(key), &PathBuf::from(list)),
        ),
        [command, path, to] if command == "backup" => {
            told("backup", h3_server::backup(path.as_ref(), to.as_ref()))
        }
        [command, path, from] if command == "restore" => {
            told("restore", h3_server::restore(path.as_ref(), from.as_ref()))
        }
        _ => {
            eprintln!("{}", usage());
            ExitCode::from(2)
        }
    }
}

/// The usage, with the developers' command, which build this is and what it is passed on under.
fn usage() -> String {
    let record = h3_server::record::RECORD_USAGE;
    let program = h3_server::program();
    format!(
        "{}\n       {program} {record}\n{}\n\n{}",
        USAGE.replace("{program}", program),
        h3_server::version(),
        h3_server::LEGAL_NOTICE
    )
}

/// The configuration at `path`, or why not (on standard error).
fn load(path: &OsString) -> Option<Config> {
    Config::load(&PathBuf::from(path))
        .map_err(|e| say!("{e}"))
        .ok()
}

/// The operator's rebind (E16 M3 T2b).
fn rebind(path: &OsString, login: &OsString, key: &OsString) -> ExitCode {
    let Some(config) = load(path) else {
        return ExitCode::FAILURE;
    };
    let (login, key) = (login.to_string_lossy(), key.to_string_lossy());
    match h3_server::rebind(&config, &login, &key) {
        Ok(display) => {
            say!(
                "`{login}` ({display}) is bound to the new key: from the next start only it logs in"
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            say!("rebind: {e}");
            ExitCode::FAILURE
        }
    }
}

/// What the command `command` did, or why it failed, on standard error (E22 M2).
fn told(command: &str, done: Result<Vec<String>, h3_server::Error>) -> ExitCode {
    match done {
        Ok(lines) => {
            for line in lines {
                say!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            say!("{command}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `text` on standard output, or why the command `command` failed on standard error.
fn print_or_fail(command: &str, text: Result<String, h3_server::Error>) -> ExitCode {
    match text {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            say!("{command}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The records of adventure replays (E16 M5 T6): one line per replay on standard output.
fn record(args: &[OsString]) -> ExitCode {
    let recorded = h3_server::record::RecordOptions::parse(args)
        .and_then(|options| h3_server::record::record(&options));
    match recorded {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            say!("record: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The operator's card (E16 M6 T2): the running server's, on standard output, for a person or as it
/// is `signed`.
fn card(path: &OsString, signed: bool) -> ExitCode {
    let Some(config) = load(path) else {
        return ExitCode::FAILURE;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let card = match runtime {
        Ok(runtime) => runtime.block_on(h3_server::card(&config)),
        Err(e) => Err(h3_server::Error(format!("runtime: {e}"))),
    };
    match card {
        Ok((_, text)) if signed => {
            println!("{}", h3_protocol::codec::encode_text(&text));
            ExitCode::SUCCESS
        }
        Ok((card, _)) => {
            println!("{}", h3_server::card_shown(&card));
            ExitCode::SUCCESS
        }
        Err(e) => {
            say!("card: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The operator's check (E22 M1 T2): its report on standard output.
fn check(path: &OsString) -> ExitCode {
    let report = h3_server::check::check(&PathBuf::from(path));
    print!("{}", report.text);
    ExitCode::from(report.code)
}

/// How long the process waits, once the server stopped, for what still blocks a thread (a login
/// that waits on the disk, a map being read): the stop stays within a service manager's patience.
const LINGER: Duration = Duration::from_secs(1);

/// Runs the server until it is stopped.
fn serve(path: &OsString) -> ExitCode {
    let Some(config) = load(path) else {
        return ExitCode::from(REFUSED);
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            say!("runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    let code = runtime.block_on(async {
        // From before the start: a container's first process ignores the signals it does not ask
        // for.
        let mut signals = match Signals::new() {
            Ok(signals) => signals,
            Err(e) => {
                say!("signals: {e}");
                return ExitCode::FAILURE;
            }
        };
        let started = tokio::select! {
            started = start(&config) => started,
            _ = signals.next() => {
                say!("stopped while it started; the journals stay");
                return ExitCode::SUCCESS;
            }
        };
        match started {
            Ok(running) => {
                say!(
                    "{} listening on ws://{}",
                    h3_server::version(),
                    running.address
                );
                running.until_stopped(async || signals.next().await).await;
                ExitCode::SUCCESS
            }
            Err(e) => {
                say!("{e}");
                if e.lasting {
                    ExitCode::from(REFUSED)
                } else {
                    ExitCode::FAILURE
                }
            }
        }
    });
    runtime.shutdown_timeout(LINGER);
    code
}

/// The signals that stop the server (the module's text), listened for from their making on.
#[cfg(unix)]
struct Signals {
    interrupt: tokio::signal::unix::Signal,
    terminate: tokio::signal::unix::Signal,
}

#[cfg(unix)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::unix::{SignalKind, signal};
        Ok(Self {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
        })
    }

    /// What the next signal asks for.
    async fn next(&mut self) -> Asked {
        tokio::select! {
            _ = self.interrupt.recv() => Asked::Drain,
            _ = self.terminate.recv() => Asked::Stop,
        }
    }
}

/// The console's events that stop the server (the module's text), listened for from their making
/// on.
#[cfg(windows)]
struct Signals {
    interrupt: tokio::signal::windows::CtrlC,
    end: tokio::signal::windows::CtrlBreak,
    close: tokio::signal::windows::CtrlClose,
    shutdown: tokio::signal::windows::CtrlShutdown,
}

#[cfg(windows)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close, ctrl_shutdown};
        Ok(Self {
            interrupt: ctrl_c()?,
            end: ctrl_break()?,
            close: ctrl_close()?,
            shutdown: ctrl_shutdown()?,
        })
    }

    /// What the next event asks for.
    async fn next(&mut self) -> Asked {
        tokio::select! {
            _ = self.interrupt.recv() => Asked::Drain,
            _ = self.end.recv() => Asked::Stop,
            _ = self.close.recv() => Asked::Stop,
            _ = self.shutdown.recv() => Asked::Stop,
        }
    }
}
