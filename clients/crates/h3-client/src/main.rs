//! `h3-client`: the player's program (E27; E24 M5 T2b's agreement), `hommage` in its package
//! (E22): the game shell's command line over this crate's library (`h3_client`). Until the shell's
//! own crate its commands were `h3-view`'s (`h3-view shell`, `h3-view save`); nothing in them
//! changed with the move. An adapter: it reads files, measures time, prints and opens the window
//! (through `h3-sdl`).

use std::io::{IsTerminal as _, Write as _};
use std::process::ExitCode;

use h3_battle_client::version::{LEGAL_NOTICE, line, program};
use h3_client::{install, link, saves, shell};

/// What stands behind the program's name.
const USAGE: &str = "\
[<command> [options]]

Without a command: the game, in its window (`shell --window`). It needs your own installation of
Heroes of Might and Magic III Complete, which it only reads: the one of $H3_INSTALL, else the copy
in the program's folder (`game`), else the one remembered, else one found in the usual places. The
first start from an unpacked package asks: a new install or the update of an older one, where
Heroes III is, and whether to copy the files it needs. It asks nothing without a person at a
console.

The settings, keys, scores and saves of an install lie in its own folder: settings.toml, keys.toml,
scores.toml, saves. What is secret lies in your own folder (Windows: %APPDATA%\\hommage; Linux:
~/.local/share/hommage): accounts.txt, pins.txt, seats.toml, and games with the saves of servers'
games. A build in a checkout keeps all of them there, and a file of theirs in the working directory
is used in place of the folder's. $H3_PLAYER_DIR names one folder for all of them.

commands:
  install
          prints the installation in use, and where your files lie.
  install [--new] [--copy] [<folder>]
          what the first start asks, without a question: a new install in the program's folder that
          reads the installation in <folder> (else the one found); --copy copies the files it needs
          into the program's folder first and reads those.
  install --update <folder> [--force]
          puts this package's program in place of the older install's in <folder>; its settings,
          saves and copy of the game stay. --force also over the same or a newer version.
  check   reads the program's own files (its tables, layouts, texts and packs) and says whether
          they are whole; it needs no installation.
  register-link
          has your system start this program for hommage:// links (for you alone, no
          administrator's rights); again after moving the program.
  unregister-link
          takes that back.
  open <link>
          opens a hommage:// link: not yet, a later version's.
  save --map <file> --difficulty <0-4> [--day <n>] [--player <p>]... [--duration <0-10>]
       --name <name> --out <file> [--install <dir>]
          a saved game of the shell (E27 M4 T4b1: the harness's made saves): a single game
          begun on the installation's map <file> at the difficulty (0 easy to 4 impossible),
          the single player's colour the map's, each player's turn ended until day <n>
          (default 1) begins; written to <file> as the load mode lists it. Each --player
          <colour>:<name>:<town>:<hero>:<bonus> a hot seat's human instead (E27 M4 T5b1: the
          town's faction and the hero's type by index or `random`; the bonus artifact, gold,
          resource or random), every other colour the computer's; --duration the turn's
          (turndur.txt's record, default 10: unlimited).
  shell [--script <file> | --steps <file> --frames <dir> [--pointer <x>,<y>] [--input-step <ms>]
        | --window [--scale <n>] [--keys <file>] [--scores <file>] [--server <address>]
                   [--wait-for-sounds on|off]
                   [--online <connect's arguments>] [--check <s>]]
        [--games <dir>] [--no-intro] [--install <dir>]
          the game shell's frame (E27 M2 T3a, T4). Headless by words: prints the screen on (the
          start's clips, or with --no-intro the main menu), the task that builds it and the
          words it takes; each word read (a line of standard input, or of <file>, echoed) ends
          the screen and prints the next, until the end (Quit). A word the screen does not take
          is refused; in a script it ends the run with exit code 1. --steps: a capture recipe's
          steps (clients/capture/shell/, a step a line) played on the shell's own clock from
          the pointer at <x>,<y> (default 400,300), each input followed by <ms> (default 100):
          each shot written as <dir>/<shot>.565, each clip's changed frame as
          <dir>/<clip>/t<ms>.565 (5-6-5, little-endian), listed in <dir>/replay.txt with the
          step the viewer cannot take (h3shell.py drawn compares them with the original's).
          --window: the built screens drawn in a window (the others black), the words still
          read from standard input; High Scores' tables from the scores file (default
          your scores.toml; E27 M4 T1b), written as Reset resets them. The load mode lists
          the saves of --games (default your games; a replay's games here; E27 M4 T4b1).
          Multiplayer's TCP/IP lists, hosts and joins the games in setup of the server at
          <address> (a name or an address, its port 7878 unless given, or ws://…, wss://…;
          default your settings.toml's [network] server, else the one Search names; E24 M8 T7c).
          --online plays a seat of a server's game at once, by the arguments of `h3-map-view
          connect` in one word (its address, the game and the seat; a part in quotes kept whole;
          not its window's; E24 M8 T7e). --check: a server's game's view with each frame read
          back and checked, and its record compared with the server's, for at most <s> seconds
          (the runners'). The assets from <dir> (default $H3_INSTALL; else a window's as above, a
          replay's a checkout's original-data/install).
  version show the program's version, its commit and its protocol, and its licence
  help    show this message
";

fn main() -> ExitCode {
    // What is no text comes from a link or a mistyped path: refused where it is read, no panic.
    let args: Vec<String> = (std::env::args_os().skip(1))
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    match args.split_first() {
        None => start(),
        Some((command, rest)) => match command.as_str() {
            "help" | "--help" | "-h" => help(),
            "version" | "--version" | "-V" => {
                println!("{}", version());
                ExitCode::SUCCESS
            }
            "install" => install::run(rest),
            "check" => ended("check", shell::check().map(|line| println!("{line}"))),
            "register-link" => link::run(true, rest),
            "unregister-link" => link::run(false, rest),
            "open" => ended("open", link::open(rest)),
            "save" => match saves::Options::parse(rest) {
                Ok(options) => saves::run(&options),
                Err(message) => usage_error(&message),
            },
            "shell" => match shell::Options::parse(rest) {
                Ok(options) => shell::run(&options),
                Err(message) => usage_error(&message),
            },
            other => usage_error(&format!("unknown command `{other}`")),
        },
    }
}

/// The version's line, which scripts read, and the licence below it.
fn version() -> String {
    format!("{}\n{LEGAL_NOTICE}", line())
}

/// The usage, and the licence below it.
fn usage() -> String {
    format!("usage: {} {USAGE}\n{LEGAL_NOTICE}\n", program())
}

/// The player's start: the game in its window, the version and the licence on the console.
fn start() -> ExitCode {
    // Nobody may be listening (a desktop's start): no reason not to start.
    let _ = writeln!(std::io::stdout(), "{}", version());
    ended("start", shell::start())
}

/// The exit code of a command the system itself may have started (a double click, a link), its
/// error told: on Windows the console opened for it closes with the program, so the error waits
/// there for Enter.
fn ended(command: &str, done: Result<(), String>) -> ExitCode {
    let Err(e) = done else {
        return ExitCode::SUCCESS;
    };
    eprintln!("{} {command}: {e}", program());
    if cfg!(windows) && std::io::stdin().is_terminal() {
        eprintln!("Press Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    ExitCode::FAILURE
}

fn help() -> ExitCode {
    print!("{}", usage());
    ExitCode::SUCCESS
}

fn usage_error(message: &str) -> ExitCode {
    eprint!("{}: {message}\n\n{}", program(), usage());
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::{LEGAL_NOTICE, line, program, usage, version};

    #[test]
    fn the_usage_and_the_version_end_with_the_licence() {
        let usage = usage();
        assert!(usage.starts_with(&format!("usage: {} [", program())));
        assert!(usage.ends_with(&format!("\n\n{LEGAL_NOTICE}\n")));
        // Scripts read the version's first line.
        let version = version();
        assert_eq!(
            version.split_once('\n'),
            Some((line().as_str(), LEGAL_NOTICE))
        );
    }
}
