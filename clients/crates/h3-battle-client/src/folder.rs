//! The player's folder (E28 M1 T1, built with E22 M4): where the three programs keep what is the
//! player's own: the settings, the keys, the scores, the accounts' keys, the servers' pinned keys,
//! the saves (`h3_client::saves`) and the installation remembered ([`crate::install`]).
//!
//! - **The folder** ([`own`]) is one per user, the system's choice (`h3_sdl::user_folder`:
//!   `%APPDATA%\homm3` on Windows, `$XDG_DATA_HOME/homm3`, else `~/.local/share/homm3`, on Linux;
//!   made at its first use, for the user alone), or what `$H3_PLAYER_DIR` names (the gates', so
//!   that a test never reads the settings of whoever runs it). It is outside the program's own
//!   folder: an update or a removal of the program leaves it alone.
//! - **A file in the working directory wins** ([`file`]): when `settings.toml` is there, it is the
//!   one read *and the one written*; when it is not, both are the folder's, and nothing is ever
//!   made in the working directory. Each name is settled on its own, as it is asked for; a
//!   command line's (`--settings <file>`) comes before both. So the kits, the captures and the
//!   tests, which bring their files, stay as they are.
//! - **Never in the installation**: with a working directory in one, the folder's is taken
//!   whatever lies there (the original's own `Games` is `games` to Windows), for reading too.
//!
//! *Provisional*: the folder's name (`homm3`, the project's until Q2 is decided) and the
//! variable's.

use std::path::{Path, PathBuf};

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
/// The system names none (no home), or it cannot be made.
pub fn own() -> Result<PathBuf, String> {
    // An adapter's ambient input.
    match std::env::var_os(FOLDER_VAR).filter(|v| !v.is_empty()) {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            Ok(dir)
        }
        None => h3_sdl::user_folder(APP),
    }
}

/// Where the player's file `name` is read and written: in the working directory when it is there,
/// else in the player's folder, whether it is there yet or not.
///
/// # Errors
/// There is no such folder, and the working directory is an installation's.
pub fn file(name: &str) -> Result<PathBuf, String> {
    settle(name, Path::new(name).is_file(), in_installation, own)
}

/// [`file`], when it is there: a file only ever read.
#[must_use]
pub fn existing(name: &str) -> Option<PathBuf> {
    file(name).ok().filter(|path| path.is_file())
}

/// Where the player's `name` goes: the working directory's own when `here` says it counts there,
/// else `own`'s folder's; without that folder the working directory's after all, as before the
/// folder. Never the working directory's when it is an installation's (`foreign`).
///
/// # Errors
/// `own`'s, in an installation.
pub fn settle(
    name: &str,
    here: bool,
    foreign: impl Fn() -> bool,
    own: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    if here && !foreign() {
        return Ok(PathBuf::from(name));
    }
    match own() {
        Ok(dir) => Ok(dir.join(name)),
        Err(_) if !foreign() => Ok(PathBuf::from(name)),
        Err(e) => Err(format!("no folder for {name}: {e}")),
    }
}

/// Whether the working directory is an installation of the original's, or in one.
#[must_use]
pub fn in_installation() -> bool {
    std::env::current_dir().is_ok_and(|here| within_installation(&here))
}

/// Whether `dir` is an installation of the original's, or in one: a folder from it up holds
/// `Data/H3bitmap.lod`.
#[must_use]
pub fn within_installation(dir: &Path) -> bool {
    dir.ancestors().any(|d| {
        crate::gate::find_ci(d, "Data")
            .and_then(|data| crate::gate::find_ci(&data, "H3bitmap.lod"))
            .is_ok()
    })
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
        // No folder: the working directory as before, never an installation.
        assert_eq!(at(false, false, &none), Ok(PathBuf::from("settings.toml")));
        assert_eq!(
            at(true, true, &none).unwrap_err(),
            "no folder for settings.toml: no home"
        );
    }

    #[test]
    fn an_installation_is_known_from_a_folder_in_it() {
        let root = std::env::temp_dir().join(format!("h3-folder-{}", std::process::id()));
        let (install, games) = (root.join("HoMM 3"), root.join("HoMM 3/Games"));
        fs::create_dir_all(install.join("DATA")).unwrap();
        fs::create_dir_all(&games).unwrap();
        assert!(!within_installation(&games));
        fs::write(install.join("DATA/h3bitmap.LOD"), "x").unwrap();
        assert!(within_installation(&games) && within_installation(&install));
        assert!(!within_installation(&root));
        fs::remove_dir_all(&root).unwrap();
        // Nor here: the tests' and the checkout's files count.
        assert!(!in_installation());
    }

    #[test]
    fn the_folder_is_there_once_asked_for() {
        let own = own().unwrap();
        assert!(own.is_dir() && own.is_absolute(), "{}", own.display());
        // No such file in this package: the folder's, there or not.
        assert_eq!(file("no-such.txt"), Ok(own.join("no-such.txt")));
        assert_eq!(existing("no-such.txt"), None);
        // One that is here.
        assert_eq!(file("Cargo.toml"), Ok(PathBuf::from("Cargo.toml")));
        assert_eq!(existing("Cargo.toml"), Some(PathBuf::from("Cargo.toml")));
    }
}
