//! `hommage install` (E22 M4): what a player's first start asks ([`crate::first`]), by command and
//! without a question; and the installation a start reads ([`settle`]). Finding, checking and
//! remembering are `h3_battle_client::install`'s, the copy `copy`'s, the update `update`'s there.

use std::cmp::Ordering;
use std::io::{IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::install::{self, How, INSTALL_VAR, Missing};
use h3_battle_client::package::Package;
use h3_battle_client::update::{self, Update};
use h3_battle_client::version::program;
use h3_battle_client::{copy, folder, package};

use crate::first::{self, Next, Person as _, Player, Setup};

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

/// The setup of the package in the folder `here`.
///
/// # Errors
/// There is no folder of the user's, or the package is not whole.
fn setup(here: PathBuf) -> Result<Setup, String> {
    Ok(Setup {
        here,
        own: folder::own()?,
        apart: folder::install()?.is_none(),
        usual: None,
    })
}

/// The installation the window reads: `named`'s; else, in an unpacked package with a person there,
/// what the first start's questions settle ([`crate::first`]); else the one found; else, with a person
/// at the console, the one they name, remembered for the next start. None when there is nothing more
/// to do: the player quit, or the program was started in another folder.
///
/// # Errors
/// The one named is none, or none is found and nobody names one; the package here is not whole.
pub fn settle(named: Option<&Path>) -> Result<Option<PathBuf>, String> {
    let here = package::here()?;
    if let Some(here) = &here {
        update::left(here)?;
    }
    let asks = named.is_none() && install::variable().is_none() && first::somebody();
    if let Some(here) = here.filter(|_| asks) {
        let (setup, player) = (setup(here)?, &mut Player::new(true));
        if setup.settled().is_none() {
            return match setup.ask(player)? {
                Next::Read(dir) => Ok(Some(dir)),
                Next::Start(dir) => start(&dir).map(|()| None),
                Next::Quit => Ok(None),
            };
        }
        if !setup.goes_on(player) {
            return Ok(None);
        }
    }
    let missing = match install::find(named) {
        Ok((dir, how)) => {
            say!("shell: the installation: {} ({how})", dir.display());
            return Ok(Some(dir));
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
    match folder::home().and_then(|home| install::remember(&home, &dir)) {
        Ok(file) => println!("{}: remembered in {}", dir.display(), file.display()),
        Err(e) => say!("shell: not remembered: {e}"),
    }
    Ok(Some(dir))
}

/// Starts the program in the folder `dir` in this one's place, with what this one was started with.
#[expect(
    clippy::disallowed_methods,
    reason = "this very program, in the folder it was just put in"
)]
fn start(dir: &Path) -> Result<(), String> {
    let exe = dir.join(Package::at(dir)?.program);
    let _ = std::io::stdout().flush();
    let mut program = std::process::Command::new(&exe);
    program.args(std::env::args_os().skip(1)).current_dir(dir);
    let failed = |e: std::io::Error| format!("{}: {e}", exe.display());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        Err(failed(program.exec()))
    }
    #[cfg(not(unix))]
    {
        // Not waited for: this folder can then be deleted.
        program.spawn().map(drop).map_err(failed)
    }
}

/// What the command is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Order {
    /// The installation in use told.
    Tell,
    /// This install set up to read that installation, or the one found; with a copy of it.
    New { copy: bool, game: Option<String> },
    /// This package in place of the one in that folder, of any version if forced.
    Update { folder: String, force: bool },
}

impl Order {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut new, mut copy, mut update, mut force) = (false, false, false, false);
        let mut folder = None;
        for arg in args {
            match arg.as_str() {
                "--new" => new = true,
                "--copy" => copy = true,
                "--update" => update = true,
                "--force" => force = true,
                other if other.starts_with("--") => {
                    return Err(format!("unknown option `{other}`"));
                }
                _ if folder.is_some() => {
                    return Err("one folder (in quotes when its name has spaces)".to_owned());
                }
                words => folder = Some(words.to_owned()),
            }
        }
        match (update, folder) {
            (true, _) if new || copy => Err("--update alone, or --new and --copy".to_owned()),
            (true, Some(folder)) => Ok(Self::Update { folder, force }),
            (true, None) => Err("--update with the older install's folder".to_owned()),
            (false, _) if force => Err("--force goes with --update".to_owned()),
            (false, None) if !new && !copy => Ok(Self::Tell),
            (false, game) => Ok(Self::New { copy, game }),
        }
    }

    fn run(self) -> Result<String, String> {
        const NO_PACKAGE: &str = "this program is in no unpacked package of its own (a build in a \
                                  checkout?)";
        // Asked first: with an install that is not whole nothing else is to be told.
        let here = package::here()?;
        let package = || here.map(setup).transpose();
        let person = &mut Player::new(false);
        match self {
            Self::Tell => install::find(None)
                .map_err(|missing| format!("{missing}\n{}", how(&missing)))
                .and_then(|(dir, how)| told(&dir, how)),
            Self::New { copy, game } => {
                let game = match game {
                    Some(words) => install::typed(&words)?,
                    None => install::find(None)
                        .map(|(dir, _)| dir)
                        .map_err(|missing| format!("{missing}\n{}", how(&missing)))?,
                };
                let Some(setup) = package()? else {
                    if copy {
                        return Err(NO_PACKAGE.to_owned());
                    }
                    let file = install::remember(&folder::home()?, &game)?;
                    let kept = format!("{}: remembered in {}", game.display(), file.display());
                    return Ok(first_of(kept, &game));
                };
                let read = if copy {
                    let (plan, target) = (copy::Plan::of(&game)?, setup.copy());
                    let bytes = copy::size(plan.bytes());
                    person.tell(&format!(
                        "{bytes} from {} to {}",
                        game.display(),
                        target.display()
                    ));
                    copy::make(&plan, &target, &mut |done, all| person.going(done, all))?;
                    target
                } else {
                    // What was broken off there takes room and is in nobody's way.
                    if let Err(left) = copy::clean(&setup.copy()) {
                        person.tell(&left);
                    }
                    game
                };
                setup.keep(person, &read);
                Ok(first_of(format!("set up: {}", setup.here.display()), &read))
            }
            Self::Update { folder, force } => {
                let setup = package()?.ok_or(NO_PACKAGE)?;
                let to = install::path_typed(&folder).ok_or("no folder named")?;
                let update = Update::of(&setup.here, &to)?;
                if update.there() != Ordering::Less && !force {
                    let old = update.old.as_ref().map_or_else(String::new, Package::named);
                    return Err(format!(
                        "{}: version {old} there is not older than this one, {}; with --force it is \
                         replaced all the same",
                        update.folder().display(),
                        update.new.named()
                    ));
                }
                setup.put(person, &update)?;
                Ok(format!(
                    "start it there from now on: {}",
                    update.program().display()
                ))
            }
        }
    }
}

/// The installation in use, how it was found, what a copy was made from, and where the player's files
/// lie.
fn told(dir: &Path, how: How) -> Result<String, String> {
    let mut line = format!("{} ({how})", dir.display());
    if let Some(game) = copy::made_from(dir) {
        line.push_str(&format!("\na copy made from {}", game.display()));
    }
    let (home, own) = (folder::home()?, folder::own()?);
    line.push_str(&format!("\nyour settings and saves: {}", home.display()));
    if home != own {
        line.push_str(&format!("\nyour accounts' keys: {}", own.display()));
    }
    Ok(line)
}

/// `line`, and what comes before the remembered `dir`: the variable, or the copy beside the program.
fn first_of(line: String, dir: &Path) -> String {
    let copy = copy::place().filter(|copy| install::check(copy).is_ok());
    match (install::variable(), copy) {
        (Some(first), _) if first != dir => format!(
            "{line}\nbut the variable {INSTALL_VAR} names {}, which comes first: remove it to use the \
             one remembered",
            first.display()
        ),
        (_, Some(copy)) if copy != dir => format!(
            "{line}\nbut the copy in the program's own folder comes first: delete {} to use the one \
             remembered",
            copy.display()
        ),
        _ => line,
    }
}

/// The command `install`: [`Order`]'s forms.
#[must_use]
pub fn run(args: &[String]) -> ExitCode {
    match Order::parse(args).and_then(Order::run) {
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
    fn the_command_has_a_form_for_each_answer() {
        let parse = |line: &str| {
            let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
            Order::parse(&args)
        };
        let game = || Some("/h3".to_owned());
        let new = |copy, game| Ok(Order::New { copy, game });
        assert_eq!(parse(""), Ok(Order::Tell));
        for line in ["/h3", "--new /h3", "/h3 --new"] {
            assert_eq!(parse(line), new(false, game()), "{line}");
        }
        assert_eq!(parse("--new"), new(false, None));
        assert_eq!(parse("--copy"), new(true, None));
        assert_eq!(parse("--new --copy /h3"), new(true, game()));
        for (line, force) in [("--update /old", false), ("--update --force /old", true)] {
            let folder = "/old".to_owned();
            assert_eq!(parse(line), Ok(Order::Update { folder, force }));
        }
        for wrong in [
            "--update",
            "--update --copy /old",
            "--new --update /old",
            "--force /h3",
            "--copy --force",
            "/a /b",
            "--install /h3",
        ] {
            assert!(parse(wrong).is_err(), "{wrong}");
        }
        // A test's program is no package's: nothing is set up, copied or updated.
        for line in ["--copy", "--update /old"] {
            assert!(parse(line).unwrap().run().is_err(), "{line}");
        }
    }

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
