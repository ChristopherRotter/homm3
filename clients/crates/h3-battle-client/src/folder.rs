//! The player's folder (E28 M1 T1, built with E22 M4): where the three programs keep what is the
//! player's own: the settings, the keys, the scores, the accounts' keys, the servers' pinned keys,
//! the saves (`h3_client::saves`) and the installation remembered ([`crate::install`]).
//!
//! - **The folder** ([`own`]) is one per user, the system's choice (`h3_sdl::user_folder`:
//!   `%APPDATA%\homm3` on Windows, `$XDG_DATA_HOME/homm3`, else `~/.local/share/homm3`, on Linux;
//!   made at its first use, for the user alone), or what `$H3_PLAYER_DIR` names (the gates', so
//!   that a test never reads the settings of whoever runs it; a test started without it takes the
//!   build output's `player`). It is outside the program's own folder: an update or a removal of
//!   the program leaves it alone.
//! - **A file in the working directory wins** ([`file`]): when `settings.toml` is there, it is the
//!   one read *and the one written*; when it is not, both are the folder's, and nothing is ever
//!   made in the working directory. Each name is settled on its own, as it is asked for; a
//!   command line's (`--settings <file>`, [`settled`]) comes before both. So the kits, the
//!   captures and the tests, which bring their files, stay as they are.
//! - **Without the folder nothing starts** that keeps a file of the player's: when the system
//!   names none or it cannot be made, that is the error, told with the way out
//!   (`$H3_PLAYER_DIR`). The working directory never stands in: it may be the unpacked package,
//!   which an update deletes.
//! - **Never in the installation** ([`crate::writes`]): with a working directory in one, the
//!   folder's is taken whatever lies there (the original's own `Games` is `games` to Windows), for
//!   reading too; a command line's file, or the folder itself, in one is refused.
//!
//! *Provisional*: the folder's name (`homm3`, the project's until Q2 is decided) and the
//! variable's.

use std::path::{Path, PathBuf};

use crate::writes;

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

/// The variable that names the folder in the system's place.
pub const FOLDER_VAR: &str = "H3_PLAYER_DIR";

/// The program's name in the system's folder of its users' files.
const APP: &str = "homm3";

/// The player's folder, made if it is not there yet.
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
/// else in the player's folder, whether it is there yet or not.
///
/// # Errors
/// [`own`]'s, or the one in the working directory is a link into an installation.
pub fn file(name: &str) -> Result<PathBuf, String> {
    settle(name, Path::new(name).is_file(), in_installation, own)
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

/// Whether the working directory is an installation of the original's, or in one.
#[must_use]
pub fn in_installation() -> bool {
    std::env::current_dir().is_ok_and(|here| writes::within_installation(&here))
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
            Ok(root.join("file/homm3")),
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
        let ask = || Ok(game.join("Roaming/homm3"));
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
        assert!(!in_installation());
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
}
