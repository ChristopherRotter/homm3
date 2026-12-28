//! What a player had before their install brought into it (E22 M4 T8): settings, keys, scores and saves
//! made by a build without one, or by a first start that could keep none, lie in the user's own folder,
//! and would be gone from view once the install's folder is the home
//! ([`h3_battle_client::folder`]).
//!
//! - **Copied**, never moved: the user's own folder keeps them, for whatever else reads them there. What
//!   the install has already stays as it is.
//! - **Nothing secret**: no account's key, no server's, no seat's token, and of the saves this machine's
//!   alone (a server's game's file is the key to it, [`crate::saves::Folders`]).
//! - **Once**, when the install becomes the home: a save deleted there does not come back.

use std::fs;
use std::io;
use std::path::Path;

use h3_battle_client::{folder, writes};

use crate::saves;

/// The most files named that could not be copied.
const NAMED: usize = 3;

/// Copies them from the user's folder `own` into the install in `to`; the line that says so, none when
/// there was nothing to copy.
#[must_use]
pub fn bring(own: &Path, to: &Path) -> Option<String> {
    let (mut brought, mut failed) = (Vec::new(), Vec::new());
    let mut copy = |from: &Path, name: &str| -> bool {
        let done = one(from, &to.join(name));
        if let Err(e) = &done {
            failed.push(format!("{} ({e})", from.display()));
        }
        done.is_ok_and(|done| done)
    };
    for name in [folder::SETTINGS, folder::KEYS, folder::SCORES] {
        if own.join(name).is_file() && copy(&own.join(name), name) {
            brought.push(name.to_owned());
        }
    }
    let games = saves::own(&own.join(saves::GAMES));
    let count = (games.iter())
        .filter(|(name, path)| copy(path, &format!("{}/{name}", folder::SAVES)))
        .count();
    match count {
        0 => {}
        1 => brought.push("a saved game".to_owned()),
        many => brought.push(format!("{many} saved games")),
    }
    let mut lines = Vec::new();
    if !brought.is_empty() {
        lines.push(format!(
            "Copied from {} (where they stay as well): {}.",
            own.display(),
            brought.join(", ")
        ));
    }
    if !failed.is_empty() {
        let more = failed.len().saturating_sub(NAMED);
        failed.truncate(NAMED);
        let mut line = format!("NOT copied: {}", failed.join(", "));
        if more > 0 {
            line.push_str(&format!(" and {more} more"));
        }
        lines.push(format!("{line}."));
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Copies the file `from` to the new file `to`; whether it did: not when there is one.
fn one(from: &Path, to: &Path) -> io::Result<bool> {
    if to.symlink_metadata().is_ok() {
        return Ok(false);
    }
    let bytes = fs::read(from)?;
    if let Some(dir) = to.parent() {
        writes::create_dir_all(dir)?;
    }
    writes::write_new(to, &bytes)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_the_player_s_and_not_secret_is_copied_and_nothing_else() {
        let root = std::env::temp_dir().join(format!("h3-brought-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (own, to) = (root.join("own"), root.join("install"));
        fs::create_dir_all(&to).unwrap();
        assert_eq!(bring(&own, &to), None);
        fs::create_dir_all(own.join("games")).unwrap();
        let mine = format!("{}\nmine", crate::save::BEGINS);
        let theirs = format!("{}\ntheirs", h3_map_client::saved::BEGINS);
        for (name, text) in [
            ("settings.toml", "a = 1"),
            ("keys.toml", "old keys"),
            ("accounts.txt", "secret"),
            ("pins.txt", "secret"),
            ("seats.toml", "secret"),
            ("install.txt", "elsewhere"),
            ("installs.txt", "elsewhere"),
            ("games/one.GM1", &mine),
            ("games/two.GM2", &mine),
            ("games/on a server.GM1", &theirs),
            ("games/another program's.GM1", "x"),
            ("games/notes.txt", &mine),
        ] {
            fs::write(own.join(name), text).unwrap();
        }
        // What the install has stays.
        fs::write(to.join("keys.toml"), "new keys").unwrap();
        fs::create_dir(to.join("saves")).unwrap();
        fs::write(to.join("saves/two.GM2"), "newer").unwrap();
        let listed = |dir: &Path| {
            let mut names: Vec<String> = [dir.to_path_buf(), dir.join("saves"), dir.join("games")]
                .iter()
                .flat_map(|dir| fs::read_dir(dir).into_iter().flatten())
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.is_file())
                .map(|path| {
                    let name = path.strip_prefix(dir).unwrap().to_string_lossy();
                    format!("{name}: {}", fs::read_to_string(&path).unwrap())
                })
                .collect();
            names.sort();
            names
        };
        let before = listed(&own);
        let line = bring(&own, &to).unwrap();
        assert!(line.ends_with("settings.toml, a saved game."), "{line}");
        let slash = std::path::MAIN_SEPARATOR;
        assert_eq!(
            listed(&to),
            [
                "keys.toml: new keys".to_owned(),
                format!("saves{slash}one.GM1: {mine}"),
                format!("saves{slash}two.GM2: newer"),
                "settings.toml: a = 1".to_owned(),
            ]
        );
        assert_eq!(listed(&own), before);
        // All there: nothing to say.
        assert_eq!(bring(&own, &to), None);
        // One that does not copy is named: a file has the saves' folder's place.
        let to = root.join("other");
        fs::create_dir(&to).unwrap();
        fs::write(to.join("saves"), "x").unwrap();
        let line = bring(&own, &to).unwrap();
        assert!(line.contains("keys.toml.\nNOT copied: "), "{line}");
        assert!(
            line.contains("one.GM1 (") && line.contains("two.GM2 ("),
            "{line}"
        );
        assert_eq!(listed(&own), before);
        fs::remove_dir_all(&root).unwrap();
    }
}
