//! `h3-client install`, and the question at a start that finds no installation (E22 M4). Finding,
//! checking and remembering are `h3_battle_client::install`'s. The question is the console's
//! (*provisional*: a screen of the shell's own is a later wish; the shell cannot draw one without
//! the original's frames and fonts).

use std::io::IsTerminal as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::install::{self, Missing};

/// What to do without an installation.
const HOW: &str = "say once where it is: h3-client install <its folder>";

/// The installation the window reads: `named`'s, else the one found; else, with a person at the
/// console, the one they name, remembered for the next start.
///
/// # Errors
/// The one named is none, or none is found and nobody names one.
pub fn settle(named: Option<&Path>) -> Result<PathBuf, String> {
    let missing = match install::find(named) {
        Ok((dir, how)) => {
            eprintln!("h3-client: the installation: {} ({how})", dir.display());
            return Ok(dir);
        }
        Err(missing) => missing,
    };
    if matches!(missing, Missing::Wrong(_)) || !std::io::stdin().is_terminal() {
        return Err(format!("{missing}\n{HOW}"));
    }
    println!("{missing}.");
    println!("The program only reads it and never changes it; the answer is remembered.");
    let dir = install::ask(&mut std::io::stdin().lock(), &mut std::io::stdout())
        .map_err(|e| format!("the console: {e}"))?
        .ok_or_else(|| format!("no installation named\n{HOW}"))?;
    match install::remember(&dir) {
        Ok(file) => println!("{}: remembered in {}", dir.display(), file.display()),
        Err(e) => eprintln!("h3-client: not remembered: {e}"),
    }
    Ok(dir)
}

/// The command `install [<folder>]`: the installation named kept, or the one in use told.
#[must_use]
pub fn run(args: &[String]) -> ExitCode {
    let done = match args {
        [] => install::find(None)
            .map(|(dir, how)| format!("{} ({how})", dir.display()))
            .map_err(|missing| format!("{missing}\n{HOW}")),
        [words] => install::typed(words).and_then(|dir| {
            let file = install::remember(&dir)?;
            let shown = (dir.display(), file.display());
            Ok(format!("{}: remembered in {}", shown.0, shown.1))
        }),
        _ => Err("one folder (in quotes when its name has spaces)".to_owned()),
    };
    match done {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("h3-client install: {e}");
            ExitCode::FAILURE
        }
    }
}
