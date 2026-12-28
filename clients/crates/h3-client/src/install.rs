//! `hommage install`, and the question at a start that finds no installation (E22 M4). Finding,
//! checking and remembering are `h3_battle_client::install`'s. The question is the console's
//! (*provisional*: a screen of the shell's own is a later wish; the shell cannot draw one without
//! the original's frames and fonts).

use std::io::IsTerminal as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::install::{self, How, INSTALL_VAR, Missing};
use h3_battle_client::version::program;

/// What to do without an installation: as a console takes it in the program's folder, which is not
/// among those it looks for programs in.
fn once() -> String {
    let (a_console, here) = if cfg!(windows) {
        ("in a console ", ".\\")
    } else {
        ("", "./")
    };
    format!(
        "say once where it is, {a_console}in this program's folder: {here}{} install \"<its folder>\"",
        program()
    )
}

/// What to do about `missing`: the variable's place is the variable's to say, before any other.
fn how(missing: &Missing) -> String {
    match missing {
        Missing::Wrong(How::Variable, _) => format!(
            "change the variable {INSTALL_VAR} or remove it: it comes before the installation \
             remembered"
        ),
        _ => once(),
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
            say!("shell: the installation: {} ({how})", dir.display());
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
        .ok_or_else(|| format!("no installation named\n{}", once()))?;
    match install::remember(&dir) {
        Ok(file) => println!("{}: remembered in {}", dir.display(), file.display()),
        Err(e) => say!("shell: not remembered: {e}"),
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
            say!("install: {e}");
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
        let typed = format!("{} install", program());
        assert!(!how(&stale).contains(&typed));
        for other in [
            Missing::Unknown(None),
            Missing::Wrong(How::Given, String::new()),
        ] {
            // As it can be typed: a console takes no program of its own folder by name alone.
            let here = if cfg!(windows) { ".\\" } else { "./" };
            assert!(how(&other).contains(&format!(" {here}{typed} ")));
        }
    }
}
