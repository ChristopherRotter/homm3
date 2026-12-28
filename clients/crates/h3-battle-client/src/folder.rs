//! The player's files (E28 M1 T1, built with E22 M4): where the three programs keep what is the
//! player's own: the settings, the keys, the scores, the saves (`h3_client::saves`), the installation
//! remembered ([`crate::install`]), the accounts' keys and the servers' pinned keys.
//!
//! - **In an install** ([`home`]; the user, 2026-12-28: "Settings and saves should also live in the
//!   install dir"), the folder of an unpacked package that is set up ([`crate::package`]), they lie
//!   beside the program, in plain sight, and go where the folder goes. An update leaves them alone
//!   ([`PLAYERS`]). When it cannot be written any more, this is told and the user's own folder stands
//!   in; what lies in the install stays there.
//! - **What is secret never lies there** ([`SECRETS`]; the seats' tokens and the keys of servers'
//!   saves beside them): an install on another drive is readable by every user of the computer, and
//!   gets packed and passed on. It lies in the user's own folder.
//! - **The user's own folder** ([`own`]) is one per user, the system's choice (`h3_sdl::user_folder`:
//!   `%APPDATA%\hommage` on Windows, `$XDG_DATA_HOME/hommage`, else `~/.local/share/hommage`, on
//!   Linux; made at its first use, for the user alone), or what `$H3_PLAYER_DIR` names (the gates', so
//!   that a test never reads the settings of whoever runs it; a test started without it takes the
//!   build output's `player`). That variable moves all of the player's files, an install's too; and
//!   without an install (a checkout's build, a package not set up) all of them lie here.
//! - **A file in the working directory wins** ([`file`]): when `settings.toml` is there, it is the
//!   one read *and the one written*; when it is not, both are the folder's, and nothing is ever
//!   made in the working directory. Each name is settled on its own, as it is asked for; a
//!   command line's (`--settings <file>`, [`settled`]) comes before both. So the kits, the
//!   captures and the tests, which bring their files, stay as they are. In the program's own install
//!   the working directory does not count: what lies where is settled there.
//! - **Without the folder nothing starts** that keeps a file of the player's: when the system
//!   names none or it cannot be made, that is the error, told with the way out
//!   (`$H3_PLAYER_DIR`). The working directory never stands in.
//! - **Never in the installation** ([`crate::writes`]): with a working directory in one, the
//!   folder's is taken whatever lies there (the original's own `Games` is `games` to Windows), for
//!   reading too; a command line's file, or the folder itself, in one is refused.
//!
//! The folder's name is the project's (Q2, CLT-Q190). *Provisional*: the variable's; the names in an
//! install.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::{install, package, writes};

/// The settings (`[battle]`, `[system]`, `[graphics]`).
pub const SETTINGS: &str = "settings.toml";
/// The keys (`[battle]`, `[map]`, `[shell]`).
pub const KEYS: &str = "keys.toml";
/// High Scores' tables.
pub const SCORES: &str = "scores.toml";
/// The accounts' keys: secret, readable by the user alone at every write
/// ([`crate::connect::write_private`]).
pub const ACCOUNTS: &str = "accounts.txt";
/// The servers' keys as first seen.
pub const PINS: &str = "pins.txt";
/// The saves' folder in an install.
pub const SAVES: &str = "saves";

/// What never lies in an install: the accounts' keys, and the servers' beside which the seats'
/// tokens lie.
const SECRETS: [&str; 2] = [ACCOUNTS, PINS];

/// The files in an install's folder that are the player's, the saves and the copy of the game (each a
/// folder of its own) apart; and those of the user's own folder, which nobody shall take for the
/// program's either. No package may have one of these names ([`crate::package`]).
pub const PLAYERS: [&str; 9] = [
    SETTINGS,
    KEYS,
    SCORES,
    install::REMEMBERED,
    ACCOUNTS,
    PINS,
    "seats.toml",
    package::INSTALLS,
    package::CLOSED,
];

/// The variable that names the folder in the system's place.
pub const FOLDER_VAR: &str = "H3_PLAYER_DIR";

/// The project's name in the system's folder of its users' files.
const APP: &str = "hommage";

/// This program's own install, where the player's files lie once it is set up: none for a build in a
/// checkout, nor when `$H3_PLAYER_DIR` names another place for them.
///
/// # Errors
/// [`package::here`]'s: the player's files are there, but it is not whole.
pub fn install() -> Result<Option<PathBuf>, String> {
    if is_named() {
        Ok(None)
    } else {
        package::here()
    }
}

/// Whether `$H3_PLAYER_DIR` names the folder of the player's files.
fn is_named() -> bool {
    // An adapter's ambient input.
    std::env::var_os(FOLDER_VAR).is_some_and(|v| !v.is_empty())
}

/// The folder of the player's files that are not secret: the install's, else the user's own
/// ([`own`]).
///
/// # Errors
/// [`own`]'s, where that is the one; [`install`]'s.
pub fn home() -> Result<PathBuf, String> {
    /// Whether the install could be written at the first look: one start keeps to one folder.
    static WRITABLE: OnceLock<Result<(), String>> = OnceLock::new();
    let writable = |here: &Path| {
        WRITABLE
            .get_or_init(|| {
                package::writable(here).inspect_err(|why| {
                    let own = own().map_or_else(|e| e, |own| own.display().to_string());
                    eprintln!("{}", stands_in(why, &own));
                })
            })
            .clone()
    };
    home_of(install()?, writable, own)
}

/// What is told when the install cannot be written, `why`: `own` stands in.
#[must_use]
pub fn stands_in(why: &str, own: &str) -> String {
    format!(
        "{why}\nSo your settings, scores and saves are read from and kept in\n{own}\nuntil it can be \
         written again. Those that lie in it stay there as they are."
    )
}

fn home_of(
    install: Option<PathBuf>,
    writable: impl FnOnce(&Path) -> Result<(), String>,
    own: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    match install.filter(|here| package::is_set_up(here) && writable(here).is_ok()) {
        Some(here) => Ok(here),
        None => own(),
    }
}

/// Whether the player's files lie in this program's install now ([`home`]), and which that is.
///
/// # Errors
/// [`install`]'s.
pub fn in_install() -> Result<Option<PathBuf>, String> {
    Ok(install()?.filter(|here| home().as_ref() == Ok(here)))
}

/// The user's own folder, made if it is not there yet.
///
/// # Errors
/// The system names none (no home), it cannot be made, or it is in an installation of the
/// original's: the way out told.
pub fn own() -> Result<PathBuf, String> {
    // An adapter's ambient input.
    let named = std::env::var_os(FOLDER_VAR)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(of_the_tests);
    make(match named {
        Some(dir) => std::path::absolute(&dir).map_err(|e| format!("{}: {e}", dir.display())),
        None => {
            // An adapter's ambient input.
            let roaming = std::env::var_os("APPDATA").filter(|_| cfg!(windows));
            the_system_s(roaming.as_deref().map(Path::new), || {
                h3_sdl::user_folder(APP)
            })
        }
    })
}

/// The folder the system names (`ask`). On Windows that makes it too, in the user's `roaming` one:
/// asked first whether that is in an installation of the original's.
fn the_system_s(
    roaming: Option<&Path>,
    ask: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    roaming.map_or(Ok(()), writes::guard)?;
    ask()
}

/// The folder `dir` made, where the program keeps the player's files.
fn make(dir: Result<PathBuf, String>) -> Result<PathBuf, String> {
    dir.and_then(|dir| {
        // Asked first: its refusal names the folder itself.
        writes::guard(&dir)?;
        writes::create_private_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(dir)
    })
    .map_err(|e| {
        format!(
            "no folder for your own files (settings, saves, accounts): {e}\nname one of yours in \
             the variable {FOLDER_VAR}"
        )
    })
}

/// The folder of the tests of the three programs run without `$H3_PLAYER_DIR` (`cargo test` by
/// hand; `clients/scripts/check.sh` sets it): `player` in the build output, for a program cargo
/// keeps among the tests' (`target/debug/deps/`). A release is never one.
fn of_the_tests() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let deps = exe.parent().filter(|dir| dir.ends_with("deps"))?;
    Some(deps.ancestors().nth(2)?.join("player"))
}

/// Where the player's file `name` is read and written: in the working directory when it is there,
/// else in the player's folder ([`home`], a secret one's [`own`]), whether it is there yet or not.
///
/// # Errors
/// [`own`]'s, or the one in the working directory is a link into an installation.
pub fn file(name: &str) -> Result<PathBuf, String> {
    let folder = if SECRETS.contains(&name) { own } else { home };
    settle(name, Path::new(name).is_file(), foreign, folder)
}

/// The file a command line named (`given`), else the player's `name` ([`file`]): where a path of
/// the player's to write is settled.
///
/// # Errors
/// The one named is in an installation, or [`file`]'s.
pub fn settled(given: Option<PathBuf>, name: &str) -> Result<PathBuf, String> {
    match given {
        Some(path) => writes::settled(path),
        None => file(name),
    }
}

/// [`file`], when it is there: a file only ever read.
///
/// # Errors
/// [`file`]'s.
pub fn existing(name: &str) -> Result<Option<PathBuf>, String> {
    Ok(Some(file(name)?).filter(|path| path.is_file()))
}

/// The file a command line named to be read (`given`), else the player's `name` when it is there
/// ([`existing`]): the player's folder is asked for only when none is named.
///
/// # Errors
/// [`existing`]'s.
pub fn to_read(given: Option<&Path>, name: &str) -> Result<Option<PathBuf>, String> {
    given.map_or_else(|| existing(name), |path| Ok(Some(path.to_path_buf())))
}

/// Where the player's `name` goes: the working directory's own when `here` says it counts there
/// and that is no installation (`foreign`), else `own`'s folder's. Never the working directory's
/// for want of the folder.
///
/// # Errors
/// `own`'s, or the working directory's is a link into an installation.
pub fn settle(
    name: &str,
    here: bool,
    foreign: impl FnOnce() -> bool,
    own: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    if here && !foreign() {
        return writes::settled(PathBuf::from(name));
    }
    Ok(own()?.join(name))
}

/// Whether the working directory does not count for the player's files: it is, or is in, an
/// installation of the original's or this program's own install.
#[must_use]
pub fn foreign() -> bool {
    // Asked of the program itself: with the variable set its folder counts as little, or some of the
    // player's files would be the install's and the others the named folder's. One that is not whole
    // stops the start ([`home`]), and no file of another folder's hides that.
    let Ok(here) = package::here() else {
        return true;
    };
    std::env::current_dir().is_ok_and(|dir| is_foreign(&dir, here.as_deref()))
}

fn is_foreign(dir: &Path, install: Option<&Path>) -> bool {
    writes::within_installation(dir)
        || install
            .is_some_and(|install| dir.ancestors().any(|folder| package::same(folder, install)))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_file_in_the_working_directory_wins_for_reading_and_writing() {
        let own = || Ok(PathBuf::from("own"));
        let none = || Err("no home".to_owned());
        let at = |here, foreign, own: &dyn Fn() -> Result<PathBuf, String>| {
            settle(SETTINGS, here, || foreign, own)
        };
        assert_eq!(at(true, false, &own), Ok(PathBuf::from("settings.toml")));
        assert_eq!(at(false, false, &own), Ok(Path::new("own").join(SETTINGS)));
        // In an installation the player's folder, whatever lies there.
        assert_eq!(at(true, true, &own), Ok(Path::new("own").join(SETTINGS)));
        // No folder: a file that is here stays the player's; one that is not is never made here.
        assert_eq!(at(true, false, &none), Ok(PathBuf::from("settings.toml")));
        assert_eq!(at(false, false, &none), Err("no home".to_owned()));
        assert_eq!(at(true, true, &none), Err("no home".to_owned()));
    }

    /// A scratch folder of the test's own.
    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("h3-folder-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_told_with_the_way_out() {
        let root = scratch("make");
        assert_eq!(make(Ok(root.join("a/b"))), Ok(root.join("a/b")));
        assert!(root.join("a/b").is_dir());
        // A file in its place, none named, and one in an installation.
        fs::write(root.join("file"), "x").unwrap();
        let game = root.join("HoMM 3");
        fs::create_dir_all(game.join("Data")).unwrap();
        fs::write(game.join("Data/H3bitmap.lod"), "x").unwrap();
        for dir in [
            Ok(root.join("file/hommage")),
            Err("no home".to_owned()),
            Ok(game.join("me")),
        ] {
            let why = make(dir.clone()).unwrap_err();
            assert!(why.contains(FOLDER_VAR), "{why}");
            assert!(
                why.starts_with("no folder for your own files"),
                "{dir:?}: {why}"
            );
        }
        assert!(!game.join("me").exists());
        // The system makes its own as it names it: where that will lie is asked before.
        let ask = || Ok(game.join("Roaming/hommage"));
        assert_eq!(the_system_s(Some(&root), ask), ask());
        assert_eq!(the_system_s(None, ask), ask());
        let never = || -> Result<PathBuf, String> { panic!("asked") };
        assert!(the_system_s(Some(&game.join("Roaming")), never).is_err());
        // A command line's file there is refused too, elsewhere taken as it is.
        for name in [SETTINGS, "Games/scores.toml", "new/accounts.txt"] {
            assert!(settled(Some(game.join(name)), PINS).is_err(), "{name}");
        }
        let elsewhere = root.join("pins.txt");
        assert_eq!(settled(Some(elsewhere.clone()), PINS), Ok(elsewhere));
        fs::remove_dir_all(&root).unwrap();
        // Nor is the working directory one: the tests' and the checkout's files count.
        assert!(!foreign());
    }

    #[test]
    fn an_install_holds_the_player_s_files_once_it_is_set_up() {
        let root = scratch("home");
        let (here, own) = (root.join("hommage"), root.join("own"));
        fs::create_dir_all(&here).unwrap();
        let at = |install: Option<&PathBuf>, writable: Result<(), String>| {
            home_of(install.cloned(), |_| writable, || Ok(own.clone()))
        };
        // Not set up, and no install.
        assert_eq!(at(Some(&here), Ok(())), Ok(own.clone()));
        assert_eq!(at(None, Ok(())), Ok(own.clone()));
        fs::write(here.join(install::REMEMBERED), "").unwrap();
        assert_eq!(at(Some(&here), Ok(())), Ok(here.clone()));
        // It cannot be written any more: told, and the user's own folder.
        assert_eq!(at(Some(&here), Err("read-only".to_owned())), Ok(own));
        let told = stands_in("read-only", "/own");
        assert!(
            told.contains("read-only") && told.contains("/own"),
            "{told}"
        );
        // The working directory in it does not count, one beside it does.
        fs::create_dir_all(here.join("data")).unwrap();
        assert!(is_foreign(&here, Some(&here)));
        assert!(is_foreign(&here.join("data"), Some(&here)));
        assert!(is_foreign(&root.join("hommage/../hommage"), Some(&here)));
        assert!(!is_foreign(&root, Some(&here)) && !is_foreign(&here, None));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_folder_is_there_once_asked_for_and_never_the_users_in_a_test() {
        let own = own().unwrap();
        assert!(own.is_dir() && own.is_absolute(), "{}", own.display());
        if std::env::var_os(FOLDER_VAR).is_none() {
            assert_eq!(Some(own.clone()), of_the_tests());
        }
        // No such file in this package: the folder's, there or not.
        assert_eq!(file("no-such.txt"), Ok(own.join("no-such.txt")));
        assert_eq!(settled(None, "no-such.txt"), Ok(own.join("no-such.txt")));
        assert_eq!(existing("no-such.txt"), Ok(None));
        // One that is here.
        assert_eq!(file("Cargo.toml"), Ok(PathBuf::from("Cargo.toml")));
        assert_eq!(
            existing("Cargo.toml"),
            Ok(Some(PathBuf::from("Cargo.toml")))
        );
    }

    /// Set for this test's own program when [`said_in`] starts it.
    const ASKED: &str = "H3_FOLDER_TEST";

    /// Where a program in a package of its own finds the player's files: this test's own program, put
    /// into one and started there ([`said_in`]).
    #[test]
    fn a_start_says_where_the_player_s_files_are() {
        // An adapter's ambient input.
        if std::env::var_os(ASKED).is_none() {
            return;
        }
        for (name, place) in [
            ("settings", file(SETTINGS)),
            ("keys", file(KEYS)),
            ("scores", file(SCORES)),
            ("home", home()),
            ("in install", in_install().map(Option::unwrap_or_default)),
        ] {
            let place = place.map_or_else(|e| format!("error: {e}"), |p| p.display().to_string());
            println!("said {name}: {}", place.replace('\n', " "));
        }
    }

    /// What this test's program, copied to `exe` and started in its folder with `own` as the folder the
    /// variable names, says: the places in [`a_start_says_where_the_player_s_files_are`]'s order.
    #[expect(
        clippy::disallowed_methods,
        reason = "this test's own program, in the scratch folder"
    )]
    fn said_in(exe: &Path, own: Option<&Path>) -> Vec<String> {
        let here = exe.parent().unwrap();
        let mut program = std::process::Command::new(exe);
        program
            .args(["--exact", "--nocapture"])
            .arg("folder::tests::a_start_says_where_the_player_s_files_are")
            .current_dir(here)
            .env(ASKED, "1");
        match own {
            Some(own) => program.env(FOLDER_VAR, own),
            None => program.env_remove(FOLDER_VAR),
        };
        let said = program.output().unwrap();
        assert!(said.status.success(), "{said:?}");
        let said = String::from_utf8(said.stdout).unwrap();
        (said.lines())
            .filter_map(|line| line.split_once("said ")?.1.split_once(": "))
            .map(|(_, place)| place.to_owned())
            .collect()
    }

    /// E22 M4 T8, the review's 6 and 7, by a real start.
    #[test]
    fn a_program_started_in_its_own_install_keeps_to_one_folder() {
        let mut root = scratch("start");
        if cfg!(unix) {
            // As the program knows its own path there.
            root = root.canonicalize().unwrap();
        }
        let (here, own) = (root.join("install"), root.join("own"));
        let exe = here.join(if cfg!(windows) { "game.exe" } else { "game" });
        package::tests::package(&here, "0.1.0", "hommage", &[]);
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        install::begin(&here).unwrap();
        for name in [SETTINGS, KEYS, SCORES] {
            fs::write(here.join(name), "").unwrap();
        }
        let files = [SETTINGS, KEYS, SCORES];
        // Its own files, though the list names the program otherwise.
        let said = said_in(&exe, None);
        let mine = files.map(|name| here.join(name).display().to_string());
        assert_eq!(said[..3], mine);
        assert_eq!(
            said[3..],
            [here.display().to_string(), here.display().to_string()]
        );
        // The variable moves all of them, wherever it is started.
        let said = said_in(&exe, Some(&own));
        let named = files.map(|name| own.join(name).display().to_string());
        assert_eq!(said[..3], named);
        assert_eq!(said[3..], [own.display().to_string(), String::new()]);
        // Not whole: no other folder in its place.
        fs::rename(here.join(package::FILES), here.join("list")).unwrap();
        let said = said_in(&exe, None);
        assert_eq!(said.len(), 5);
        for place in said {
            assert!(
                place.starts_with("error: ") && place.contains(package::FILES),
                "{place}"
            );
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
