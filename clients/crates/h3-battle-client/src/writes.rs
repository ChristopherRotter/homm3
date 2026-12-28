//! Every write of the three programs goes through here (E22 M4), and **none into an installation
//! of the original game** (ADR-0009: it is read only, for ever), whether a command line, a
//! variable, the working directory or a symbolic link named the place.
//!
//! [`guard`] is the one check. Where a path to write is settled (`crate::folder::settled`, the
//! windows' `--games`) it refuses the start, before anything is played; and each function below
//! asks it again as it writes. That no write goes around them is clippy's to find
//! (`clients/clippy.toml`, `disallowed-methods`), and in the code of Windows alone, which clippy
//! does not see on Linux, a test's (`nothing_writes_around_the_guard`).
//!
//! An installation is known by the archive it cannot be without, `Data/H3bitmap.lod`, in any case
//! of letters: a path is in one when a folder from it up holds that, or is that `Data` itself. It
//! is looked for along the path as named and along the one the system would write to, every link
//! followed, one that leads nowhere yet too; and the folder the entry lies in counts as well as
//! where the entry leads.
//!
//! **What it cannot know:** a folder from below an installation that the system shows elsewhere
//! without a link (a bind mount, a network share of `Games` alone: no folder up from it holds the
//! archive); an installation whose folders cannot be listed; and a place that another program
//! changes between the look and the write. A second name of an installation's file (a hard link)
//! cannot be told either, but nothing is written into a file that is there: a new one takes its
//! place ([`write`]; not where a symbolic link leads to such a name).

#![expect(
    clippy::disallowed_methods,
    reason = "the one place that writes, each function behind the guard"
)]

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
    refusal(path).map_or(Ok(()), |why| Err(format!("{}: {why}", path.display())))
}

/// Why nothing may be written to `path`; none: it may.
fn refusal(path: &Path) -> Option<&'static str> {
    const CIRCLE: &str = "a link that leads in a circle";
    let Ok(named) = std::path::absolute(path) else {
        return Some("no path to write to");
    };
    let Some(end) = real(&named) else {
        return Some(CIRCLE);
    };
    // The folder the entry itself lies in, where a link leads elsewhere: a rename or a removal
    // changes the entry.
    let Some(folder) = named.parent().map_or(Some(end.clone()), real) else {
        return Some(CIRCLE);
    };
    let plain = plain(&named);
    let inside = within_installation(&plain)
        || (end != plain && within_installation(&end))
        || (!end.starts_with(&folder) && within_installation(&folder));
    inside.then_some("in an installation of Heroes III, where this program never writes")
}

/// `path`, named for something to be written to, where it is settled ([`guard`]).
///
/// # Errors
/// [`guard`]'s.
pub fn settled(path: PathBuf) -> Result<PathBuf, String> {
    guard(&path).map(|()| path)
}

/// Whether `dir` is an installation of the original's, or in one: a folder from it up holds the
/// archive that tells one, in its `Data` or itself. Where letters' case counts, several names of
/// one folder may match: each is looked at.
#[must_use]
pub fn within_installation(dir: &Path) -> bool {
    let holds = |dir: &Path| named(dir, MARK.1).next().is_some();
    dir.ancestors()
        .any(|d| holds(d) || named(d, MARK.0).any(|data| holds(&data)))
}

/// The entries of `dir` named `name`, ignoring ASCII case; none of one that cannot be listed.
fn named(dir: &Path, name: &str) -> impl Iterator<Item = PathBuf> {
    (fs::read_dir(dir).into_iter().flatten().flatten())
        .filter(move |entry| entry.file_name().eq_ignore_ascii_case(name))
        .map(|entry| entry.path())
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

/// [`guard`] at a write to `path`: where it leads and the folder it lies in ([`lies_clear`]). The
/// error is without the path, as the system's own are.
fn clear(path: &Path) -> io::Result<()> {
    if path.is_symlink()
        && let Some(why) = refusal(path)
    {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, why));
    }
    lies_clear(path)
}

/// [`guard`] for the folder the entry `path` lies in, wherever the entry itself leads. The folder
/// last found clear is remembered, as named and as the system resolves it now, so that one swapped
/// for a link is looked at again: a viewer writes thousands of frames into one.
fn lies_clear(path: &Path) -> io::Result<()> {
    static CLEAR: Mutex<Option<(PathBuf, PathBuf)>> = Mutex::new(None);
    let named = std::path::absolute(path)?;
    let folder = named.parent().unwrap_or(&named);
    let now = (folder.canonicalize().ok()).map(|there| (folder.to_path_buf(), there));
    let mut last = CLEAR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if now.is_some() && *last == now {
        return Ok(());
    }
    if let Some(why) = refusal(folder) {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, why));
    }
    *last = now;
    Ok(())
}

/// `std::fs::write`, never into an installation. A file that is there is replaced by a new one
/// ([`put`]), not written into: it may be a second name of an installation's (a hard link). What
/// is no file (a device, a pipe) and what a symbolic link leads to is written into.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    if path.symlink_metadata().is_ok_and(|there| there.is_file()) {
        return put(path, bytes.as_ref(), How::default());
    }
    clear(path)?;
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
    lies_clear(path.as_ref())?;
    fs::remove_file(path)
}

/// Writes `text` to `path` whole or not at all (E17 M5 review R1-4), its folder made first: to a
/// new file beside it, synced, then renamed over it ([`put`]: a crash leaves the file before, never
/// an empty one); with `private`, the new file is made with mode 0600 on Unix, so each write sets
/// it.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn replace(path: &Path, text: &str, private: bool) -> io::Result<()> {
    clear(path)?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let how = How {
        private,
        synced: true,
    };
    put(path, text.as_bytes(), how)
}

/// Writes `text` to `path` whole or not at all (E17 M6 T7b, R4-5): into a new file beside it
/// first, renamed over `path` ([`put`]), so that a kill or a full disk in between leaves the old
/// file.
///
/// # Errors
/// [`guard`]'s, or the file's.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    put(path, text.as_bytes(), How::default())
}

/// How [`put`] makes the new file.
#[derive(Clone, Copy, Default)]
struct How {
    /// For the user alone (mode 0600 on Unix).
    private: bool,
    /// On the disk before it takes the old one's name.
    synced: bool,
}

/// Puts a new file with `bytes` in the place of `path`, whatever has that name (a link itself, not
/// its end): made beside it under a name of its own that nothing has yet, so no link is followed
/// and no file that is there is written into; then renamed over `path`. Removed again when a step
/// fails.
///
/// # Errors
/// [`guard`]'s, or the file's.
fn put(path: &Path, bytes: &[u8], how: How) -> io::Result<()> {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicU32, Ordering};
    // The writes of this process so far: two threads writing one file use two names.
    static WRITES: AtomicU32 = AtomicU32::new(0);
    clear(path)?;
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
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, if how.private { 0o600 } else { 0o666 });
    #[cfg(not(unix))]
    let _ = how.private;
    // Not there before this: what is removed below is this function's.
    let mut file = open.open(&temporary)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| if how.synced { file.sync_all() } else { Ok(()) });
    drop(file);
    written
        .and_then(|()| fs::rename(&temporary, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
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
            // The callers name the path, as with the system's errors.
            assert!(e.to_string().starts_with("in an installation"), "{e}");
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
        // The folder is the caller's to make, but for `replace`.
        assert!(write_whole(&own.join("none/a"), "2").is_err());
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

    #[cfg(unix)]
    #[test]
    fn every_folder_of_the_archive_s_name_is_looked_at() {
        // The review of E22 M4's fixes: the first of two such names hid the other.
        let (root, game) = scratch("names");
        for name in ["data", "Data", "dATA", "daTA", "DAta"] {
            fs::create_dir(game.join(name)).unwrap();
        }
        assert!(guard(&game.join("Games/x")).is_err());
        fs::rename(game.join("DATA"), game.join("DaTa")).unwrap();
        assert!(guard(&game.join("Games/x")).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    /// Each way to write a file, by its name.
    type Way = fn(&Path) -> io::Result<()>;
    const WAYS: [(&str, Way); 4] = [
        ("write", |path| write(path, "new")),
        ("write_whole", |path| write_whole(path, "new")),
        ("replace", |path| replace(path, "new", false)),
        ("replace, private", |path| replace(path, "new", true)),
    ];

    #[test]
    fn no_file_that_is_there_is_written_into() {
        // A second name of the installation's archive (a hard link) is a file as any other to the
        // eye: a new one takes its place.
        let (root, game) = scratch("hard");
        let archive = game.join("DATA/h3bitmap.LOD");
        let path = root.join("own/a.toml");
        for (way, put) in WAYS {
            let _ = fs::remove_file(&path);
            fs::hard_link(&archive, &path).unwrap();
            put(&path).unwrap();
            assert_eq!(fs::read_to_string(&archive).unwrap(), "x", "{way}");
            assert_eq!(fs::read_to_string(&path).unwrap(), "new", "{way}");
        }
        assert_eq!(names(&root.join("own")), [path]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_planted_as_the_new_file_s_name_is_not_followed() {
        // The new file was `<name>.tmp`, and a link of that name was written through.
        let (root, game) = scratch("planted");
        let archive = game.join("DATA/h3bitmap.LOD");
        let path = root.join("own/b.GM1");
        let planted = root.join("own/b.GM1.tmp");
        std::os::unix::fs::symlink(&archive, &planted).unwrap();
        for (way, put) in WAYS {
            put(&path).unwrap();
            assert_eq!(fs::read_to_string(&archive).unwrap(), "x", "{way}");
            assert_eq!(fs::read_to_string(&path).unwrap(), "new", "{way}");
        }
        assert_eq!(names(&root.join("own")), [path, planted]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_found_clear_is_looked_at_again_when_it_is_another() {
        use std::os::unix::fs::symlink;
        let (root, game) = scratch("swapped");
        let before = names(&game);
        let saves = root.join("own/saves");
        for (way, put) in WAYS {
            fs::create_dir(&saves).unwrap();
            put(&saves.join("a")).unwrap();
            fs::rename(&saves, root.join("own/old")).unwrap();
            symlink(game.join("Games"), &saves).unwrap();
            for name in ["a", "b"] {
                let e = put(&saves.join(name)).unwrap_err();
                assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{way}: {e}");
            }
            assert!(create_dir_all(saves.join("c")).is_err());
            assert!(create_private_dir(&saves.join("c")).is_err());
            assert_eq!(names(&game), before, "{way}");
            fs::remove_file(&saves).unwrap();
            fs::remove_dir_all(root.join("own/old")).unwrap();
        }
        // The folder an installation lies in is clear, and what lies in the installation is not.
        fs::write(game.join("Heroes3.exe"), "x").unwrap();
        write(root.join("f"), "x").unwrap();
        assert!(remove_file(game.join("Heroes3.exe")).is_err());
        assert!(game.join("Heroes3.exe").exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_entry_of_an_installation_that_leads_out_of_it_stays() {
        use std::os::unix::fs::symlink;
        let (root, game) = scratch("entry");
        let out = root.join("own/out.GM1");
        fs::write(&out, "mine").unwrap();
        symlink(&out, game.join("Games/out.GM1")).unwrap();
        // The folder reached by a link, so that neither the name nor its end is in it.
        symlink(game.join("Games"), root.join("own/ld")).unwrap();
        let path = root.join("own/ld/out.GM1");
        assert!(guard(&path).is_err());
        for (way, put) in WAYS {
            assert!(put(&path).is_err(), "{way}");
        }
        assert!(remove_file(&path).is_err());
        assert!(game.join("Games/out.GM1").is_symlink());
        assert_eq!(fs::read_to_string(&out).unwrap(), "mine");
        fs::remove_dir_all(&root).unwrap();
    }

    /// Whether the attribute `line` keeps what follows from clippy on Linux.
    fn unseen(line: &str) -> bool {
        let has = |part| line.contains(part);
        (line.starts_with("#[cfg(") || line.starts_with("#![cfg("))
            && (has("windows") && !has("not(windows)") || has("not(unix)") || has("target_os"))
    }

    /// The lines of `code` (as rustfmt leaves it) that clippy does not see on Linux and that name
    /// what writes a file or starts a program, trimmed: each a place to look at.
    fn unseen_writes(code: &str) -> Vec<&str> {
        const NAMES: [&str; 6] = [
            "fs",
            "File",
            "OpenOptions",
            "DirBuilder",
            "Command",
            "process",
        ];
        const SDL: [&str; 7] = [
            "File",
            "Path",
            "Save",
            "Storage",
            "Process",
            "Directory",
            "URL",
        ];
        let mut found = Vec::new();
        let mut lines = code.lines();
        while let Some(attribute) = lines.next() {
            if !unseen(attribute.trim_start()) {
                continue;
            }
            // The item to its end: a line at the attribute's own depth that closes it.
            let depth = attribute.len() - attribute.trim_start().len();
            let inner = attribute.trim_start().starts_with("#![");
            for line in lines.by_ref() {
                let words: Vec<&str> = line
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .collect();
                let reads = line.contains("fs::read");
                let writes = |w: &&str| {
                    (NAMES.contains(w) && !(reads && *w == "fs"))
                        || (w.starts_with("SDL_") && SDL.iter().any(|part| w.contains(part)))
                };
                let at_depth = line.len() - line.trim_start().len() == depth;
                let text = line.trim();
                // A module in a file of its own is not read as an item here.
                let elsewhere = at_depth && words.contains(&"mod") && text.ends_with(';');
                if !text.starts_with("//") && (words.iter().any(writes) || elsewhere) {
                    found.push(text);
                }
                let closes = text.ends_with('}') || text.ends_with(';') || text.ends_with("},");
                if !inner && at_depth && closes && !text.starts_with('#') {
                    break;
                }
            }
        }
        found
    }

    #[test]
    fn what_windows_alone_compiles_is_read_for_writes() {
        let code = "#[cfg(windows)]\nfn a() {\n    use std::fs::write as put;\n    \
                    let _ = std::fs::read(x);\n}\nfn seen() {\n    std::fs::write(a, b);\n}\n\
                    #[cfg(not(unix))]\n#[expect(\n    x,\n    reason = \"y\"\n)]\npub fn b() {\n    \
                    SDL_IOFromFile(x, c\"wb\");\n    #[cfg(windows)]\n    use std::process as p;\n\
                    }\n#[cfg(all(windows, test))]\nmod far;\nmod near {\n    \
                    #[cfg(target_os = \"windows\")]\n    use std::fs as disk;\n    fn c() {}\n}\n\
                    #[cfg(not(windows))]\nfn d() {\n    File::create(x);\n}\n";
        assert_eq!(
            unseen_writes(code),
            [
                "use std::fs::write as put;",
                "SDL_IOFromFile(x, c\"wb\");",
                "use std::process as p;",
                "mod far;",
                "use std::fs as disk;",
            ]
        );
    }

    /// Clippy finds every write that goes around this file but in the code of Windows alone, which
    /// it does not see on Linux: that names what writes in the places below, each looked at
    /// (its place asked before, `#[expect(clippy::disallowed_methods, …)]` on it), and nowhere else.
    #[test]
    fn nothing_writes_around_the_guard() {
        const KNOWN: [(&str, &str); 7] = [
            // `reg export` to a file whose place is asked first.
            (
                "h3-battle-client/src/install.rs",
                "let done = std::process::Command::new(root.join(\"System32\").join(\"reg.exe\"))",
            ),
            (
                "h3-battle-client/src/install.rs",
                ".stdin(std::process::Stdio::null())",
            ),
            // `reg.exe` on the registry.
            (
                "h3-client/src/link.rs",
                "use std::process::{Command, Stdio};",
            ),
            ("h3-client/src/link.rs", "let out = Command::new(&program)"),
            // The player's folder, its place asked first (`crate::folder::own`).
            (
                "h3-sdl/src/lib.rs",
                "let path = SDL_GetPrefPath(null(), app.as_ptr());",
            ),
            (
                "h3-sdl/src/lib.rs",
                "return Err(failed(\"SDL_GetPrefPath\"));",
            ),
            (
                "h3-sdl/src/lib.rs",
                ".map_err(|_| \"SDL_GetPrefPath: not UTF-8\".to_owned())",
            ),
        ];
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (mut read, mut found) = (0, Vec::new());
        for file in names(crates) {
            let shown = file.strip_prefix(crates).unwrap().to_string_lossy();
            let shown = shown.replace('\\', "/");
            // This file's own tests quote such code; what it holds else is behind the guard.
            if !shown.ends_with(".rs") || shown == "h3-battle-client/src/writes.rs" {
                continue;
            }
            read += 1;
            let text = fs::read_to_string(&file).unwrap();
            for line in unseen_writes(&text) {
                found.push((shown.clone(), line.to_owned()));
            }
        }
        assert!(read > 100, "{read} files");
        let known = KNOWN.map(|(file, line)| (file.to_owned(), line.to_owned()));
        assert_eq!(found, known);
    }
}
