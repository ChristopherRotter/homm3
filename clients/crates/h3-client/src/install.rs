//! `h3-client install`, and the question at a start that finds no installation (E22 M4). Finding,
//! checking and remembering are `h3_battle_client::install`'s. The question is the console's
//! (*provisional*: a screen of the shell's own is a later wish; the shell cannot draw one without
//! the original's frames and fonts).

use std::io::IsTerminal as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::install::{self, How, INSTALL_VAR, Missing};

/// What to do without an installation: as a console takes it in the program's folder, which is not
/// among those it looks for programs in.
const HOW: &str = if cfg!(windows) {
    "say once where it is, in a console in this program's folder: .\\h3-client install \"<its folder>\""
} else {
    "say once where it is, in this program's folder: ./h3-client install \"<its folder>\""
};

/// What to do about `missing`: the variable's place is the variable's to say, before any other.
fn how(missing: &Missing) -> String {
    match missing {
        Missing::Wrong(How::Variable, _) => format!(
            "change the variable {INSTALL_VAR} or remove it: it comes before the installation \
             remembered"
        ),
        _ => HOW.to_owned(),
    }
}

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
    if matches!(missing, Missing::Wrong(..)) || !std::io::stdin().is_terminal() {
        return Err(format!("{missing}\n{}", how(&missing)));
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
            .map_err(|missing| format!("{missing}\n{}", how(&missing))),
        [words] => install::typed(words).and_then(|dir| {
            let file = install::remember(&dir)?;
            let kept = format!("{}: remembered in {}", dir.display(), file.display());
            Ok(match install::variable() {
                Some(first) if first != dir => format!(
                    "{kept}\nbut the variable {INSTALL_VAR} names {}, which comes first: remove it \
                     to use the one remembered",
                    first.display()
                ),
                _ => kept,
            })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_variable_is_not_answered_with_the_command_it_comes_before() {
        let stale = Missing::Wrong(How::Variable, "/gone: none".to_owned());
        assert!(how(&stale).contains("H3_INSTALL"), "{}", how(&stale));
        assert!(!how(&stale).contains("h3-client install"));
        for other in [
            Missing::Unknown(None),
            Missing::Wrong(How::Given, String::new()),
        ] {
            // As it can be typed: a console takes no program of its own folder by name alone.
            assert!(how(&other).contains(if cfg!(windows) {
                ".\\h3-client install"
            } else {
                "./h3-client install"
            }));
        }
    }
}
