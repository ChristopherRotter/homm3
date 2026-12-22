//! Every write of the three programs goes through here (E22 M4), and **none into an installation
//! of the original game** (ADR-0009: it is read only, for ever), whatever named the place: a
//! command line, `$H3_PLAYER_DIR`, the working directory, a symbolic link.
//!
//! [`guard`] is the one check. Where a path to write is settled (`crate::folder::settled`, the
//! windows' `--games`) it refuses the start, before anything is played; and each function below
//! asks it again as it writes, so no path is missed: a test reads the programs' sources and finds
//! no other write (`nothing_writes_around_the_guard`).
//!
//! An installation is known by the archive it cannot be without, `Data/H3bitmap.lod`, in any case
//! of letters: a path is in one when a folder from it up holds that, or is that `Data` itself. It
//! is looked for along the path as named and along the one the system would write to, every link
//! followed, one that leads nowhere yet too.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// The archive that tells an installation, and its folder.
const MARK: (&str, &str) = ("Data", "H3bitmap.lod");

/// The links followed at most from one that leads nowhere (the system's own limit is 40).
const LINKS: usize = 40;

/// Refuses `path`, a file or a folder there or not, when it is in an installation.
///
/// # Errors
/// It is, or where it leads cannot be told.
pub fn guard(path: &Path) -> Result<(), String> {
    let refused = |why: &str| Err(format!("{}: {why}", path.display()));
    let Ok(named) = std::path::absolute(path) else {
        return refused("no path to write to");
    };
    let Some(real) = real(&named) else {
        return refused("a link that leads in a circle");
    };
    if within_installation(&plain(&named)) || within_installation(&real) {
        return refused("in an installation of Heroes III, where this program never writes");
    }
    Ok(())
}

/// `path`, named for something to be written to, where it is settled ([`guard`]).
///
/// # Errors
/// [`guard`]'s.
pub fn settled(path: PathBuf) -> Result<PathBuf, String> {
    guard(&path).map(|()| path)
}

/// Whether `dir` is an installation of the original's, or in one: a folder from it up holds the
/// archive that tells one, in its `Data` or itself.
#[must_use]
pub fn within_installation(dir: &Path) -> bool {
    let holds = |dir: &Path| crate::gate::find_ci(dir, MARK.1).is_ok();
    dir.ancestors()
        .any(|d| holds(d) || crate::gate::find_ci(d, MARK.0).is_ok_and(|data| holds(&data)))
}

/// `path` with its `.` and `..` taken out by the letter.
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

/// Where the system would write for the absolute `path`: what is there of it whole and without
/// links, the rest behind it. None for links in a circle.
fn real(path: &Path) -> Option<PathBuf> {
    let mut path = path.to_path_buf();
    'links: for _ in 0..LINKS {
        for at in path.ancestors() {
            let rest = path.strip_prefix(at).unwrap_or(Path::new(""));
            if let Ok(there) = at.canonicalize() {
                return Some(plain(&there.join(rest)));
            }
            // A link whose end is not there: the system would make it there.
            if let Ok(end) = at.read_link() {
                let end = at.parent().unwrap_or(at).join(end);
                // Nothing joined behind it: a slash at a link's end would follow it, not read it.
                path = if rest.as_os_str().is_empty() {
                    end
                } else {
                    end.join(rest)
                };
                continue 'links;
            }
        }
        return Some(plain(&path));
    }
    None
}

/// [`guard`] at a write. The folder last found clear is remembered: a viewer writes thousands of
/// frames into one.
fn clear(path: &Path) -> io::Result<()> {
    static CLEAR: Mutex<Option<PathBuf>> = Mutex::new(None);
    let parent = path.parent().filter(|_| !path.is_symlink());
    let mut last = CLEAR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if parent.is_some_and(|dir| dir.is_absolute() && last.as_deref() == Some(dir)) {
        return Ok(());
    }
    guard(path).map_err(|why| io::Error::new(io::ErrorKind::PermissionDenied, why))?;
    *last = parent.map(Path::to_path_buf);
    Ok(())
}

/// `std::fs::write`, never into an installation.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    clear(path.as_ref())?;
    fs::write(path, bytes)
}

/// `std::fs::create_dir_all`, never in an installation.
///
/// # Errors
/// [`guard`]'s, or the folder's.
pub fn create_dir_all(dir: impl AsRef<Path>) -> io::Result<()> {
    clear(dir.as_ref())?;
    fs::create_dir_all(dir)
}

/// [`create_dir_all`] for the user alone, where the system has such modes: each folder made here
/// has mode 0700.
///
/// # Errors
/// [`create_dir_all`]'s.
pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    clear(dir)?;
    let mut make = fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(dir)
}

/// `std::fs::remove_file`, never in an installation. A link is removed itself: only the folder it
/// lies in counts.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    clear(path.parent().unwrap_or(path))?;
    fs::remove_file(path)
}

/// Writes `text` to `path` whole or not at all (E17 M5 review R1-4), its folder made first: to a
/// new file beside it, synced, then renamed over it (a crash leaves the file before, never an
/// empty one); with `private`, the new file is made with mode 0600 on Unix, so each write sets it.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn replace(path: &Path, text: &str, private: bool) -> io::Result<()> {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicU32, Ordering};
    // The writes of this process so far: two threads writing one file use two names.
    static WRITES: AtomicU32 = AtomicU32::new(0);
    clear(path)?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let mut temporary = std::ffi::OsString::from(".");
    temporary.push(name);
    temporary.push(format!(".{}-{n}.tmp", std::process::id()));
    let temporary = path.with_file_name(temporary);
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, if private { 0o600 } else { 0o666 });
    #[cfg(not(unix))]
    let _ = private;
    let written = open.open(&temporary).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    });
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Writes `text` to `path` whole or not at all (E17 M6 T7b, R4-5): into a sibling file first
/// (its name and `.tmp`), renamed over `path`, so that a kill, a crash or a full disk in between
/// leaves the old file; the sibling removed again when either step fails.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    clear(path)?;
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let sibling = path.with_file_name(name);
    fs::write(&sibling, text)
        .and_then(|()| fs::rename(&sibling, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&sibling);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder with an installation `HoMM 3` and an empty folder `own` in it, canonical.
    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("h3-writes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let install = root.join("HoMM 3");
        fs::create_dir_all(install.join("DATA")).unwrap();
        fs::create_dir_all(install.join("Games")).unwrap();
        fs::create_dir_all(root.join("own")).unwrap();
        fs::write(install.join("DATA/h3bitmap.LOD"), "x").unwrap();
        let root = root.canonicalize().unwrap();
        (root.clone(), root.join("HoMM 3"))
    }

    /// Every name under `dir`.
    fn names(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                out.extend(names(&path));
            }
            out.push(path);
        }
        out.sort();
        out
    }

    #[test]
    fn an_installation_is_known_from_any_path_into_it() {
        let (root, game) = scratch("known");
        let own = root.join("own");
        for inside in [
            game.clone(),
            game.join("Games"),
            game.join("Games/a.GM1"),
            game.join("DATA/x"),
            // Not there yet.
            game.join("new/deep/games"),
            own.join("../HoMM 3/Games"),
            own.join("./none/../../HoMM 3/x"),
        ] {
            let why = guard(&inside).unwrap_err();
            assert!(why.contains("never writes"), "{}: {why}", inside.display());
        }
        for outside in [
            own.clone(),
            own.join("a/b/c"),
            game.join("../own/x"),
            game.join("Games/../../own/x"),
            root.join("HoMM 3x/Games"),
            PathBuf::from("no/such/file"),
        ] {
            assert_eq!(guard(&outside), Ok(()), "{}", outside.display());
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_into_an_installation_is_followed() {
        use std::os::unix::fs::symlink;
        let (root, game) = scratch("links");
        let own = root.join("own");
        let link = |to: &Path, name: &str| {
            symlink(to, own.join(name)).unwrap();
            own.join(name)
        };
        let inside = [
            link(&game, "folder"),
            link(&game.join("Games"), "folder/../games"),
            link(&game.join("DATA/h3bitmap.LOD"), "file"),
            // Its end is not there: a write would make it.
            link(&game.join("Games/new.GM1"), "dangling"),
            link(Path::new("../HoMM 3/new"), "relative"),
        ];
        let through = own.join("dangling-2");
        symlink(own.join("dangling"), &through).unwrap();
        for path in inside.iter().chain([&through]) {
            assert!(guard(path).is_err(), "{}", path.display());
            assert!(guard(&path.join("x")).is_err(), "{}", path.display());
        }
        let circle = link(&own.join("circle"), "circle");
        assert!(guard(&circle).unwrap_err().contains("circle"));
        // A folder of the installation that lies elsewhere is its own still, named through it; its
        // `Data` elsewhere is known by what it holds.
        fs::rename(game.join("DATA"), root.join("elsewhere")).unwrap();
        symlink(root.join("elsewhere"), game.join("DATA")).unwrap();
        symlink(&own, game.join("Saves")).unwrap();
        for path in [game.join("Saves/x"), root.join("elsewhere/x")] {
            assert!(guard(&path).is_err(), "{}", path.display());
        }
        // Out of one by a link's `..`.
        let out = link(&root.join("own"), "back");
        assert_eq!(guard(&out.join("../own/x")), Ok(()));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn nothing_is_written_into_an_installation() {
        let (root, game) = scratch("write");
        let before = names(&game);
        let file = game.join("Games/x");
        let refused = |done: io::Result<()>| {
            let e = done.unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{e}");
        };
        refused(write(&file, "x"));
        refused(create_dir_all(game.join("a/b")));
        refused(create_private_dir(&game.join("a/b")));
        refused(replace(&file, "x", true));
        refused(write_whole(&file, "x"));
        refused(remove_file(game.join("DATA/h3bitmap.LOD")));
        assert_eq!(names(&game), before);
        // Elsewhere each does what it says; the folder found clear is not the next one's word.
        let own = root.join("own");
        for name in ["a", "b"] {
            write(own.join(name), name).unwrap();
        }
        refused(write(&file, "x"));
        write_whole(&own.join("a"), "2").unwrap();
        replace(&own.join("c/d"), "3", false).unwrap();
        create_dir_all(own.join("e/f")).unwrap();
        create_private_dir(&own.join("g/h")).unwrap();
        remove_file(own.join("b")).unwrap();
        assert_eq!(fs::read_to_string(own.join("a")).unwrap(), "2");
        assert_eq!(fs::read_to_string(own.join("c/d")).unwrap(), "3");
        let made = ["a", "c", "c/d", "e", "e/f", "g", "g/h"].map(|n| own.join(n));
        assert_eq!(names(&own), made);
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt as _, symlink};
            let mode = fs::metadata(own.join("g")).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
            // A file that is a link into it, in a folder found clear just before; the link itself
            // may go.
            symlink(game.join("DATA/h3bitmap.LOD"), own.join("link")).unwrap();
            write(own.join("a"), "4").unwrap();
            refused(write(own.join("link"), "x"));
            remove_file(own.join("link")).unwrap();
            assert_eq!(names(&game), before);
        }
        fs::remove_dir_all(&root).unwrap();
    }

    /// The programs' sources hold no write but this file's (the tests' own aside).
    #[test]
    fn nothing_writes_around_the_guard() {
        const WRITES: [&str; 14] = [
            "fs::write",
            "fs::create_dir",
            "fs::rename",
            "fs::remove_",
            "fs::copy",
            "fs::hard_link",
            "fs::set_permissions",
            "fs::DirBuilder",
            "fs::OpenOptions",
            "fs::File::create",
            "File::create",
            "File::options",
            "OpenOptions::",
            "symlink(",
        ];
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (mut read, mut found) = (0, Vec::new());
        for name in [
            "h3-battle-client",
            "h3-map-client",
            "h3-map-view",
            "h3-client",
            "h3-sdl",
        ] {
            for file in names(&crates.join(name).join("src")) {
                let shown = file.to_string_lossy().replace('\\', "/");
                let tests = shown.ends_with("/tests.rs") || shown.contains("/tests/");
                if !shown.ends_with(".rs") || tests || shown.ends_with("client/src/writes.rs") {
                    continue;
                }
                read += 1;
                let text = fs::read_to_string(&file).unwrap();
                let code = text.lines().take_while(|line| {
                    !(line.starts_with("mod tests {") || line.starts_with("pub(crate) mod tests {"))
                });
                for (n, line) in code.enumerate() {
                    if WRITES.iter().any(|w| line.contains(w)) {
                        found.push(format!("{shown}:{}: {}", n + 1, line.trim()));
                    }
                }
            }
        }
        assert!(read > 50, "{read} files");
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}
