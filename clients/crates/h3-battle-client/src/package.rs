//! An unpacked package of the player's program (E22 M4 T8): the folder the program lies in, told by
//! what only this project's packages carry, and the player's list of those that are set up.
//!
//! - **A package's list of its files** ([`FILES`], `packaging/client/archive-client.sh` writes it)
//!   begins with [`FORM`] and names the version, the system it is built for, which of its files is
//!   the program, and each file. Neither the project's name nor the program's is looked for: both
//!   may be others in the next version (Q2), and an update must still know the older one.
//! - **A list is data, not trusted**: a file it names lies in the package's folder itself or under
//!   `data` there, by a name of letters, digits and `.`, `_`, `-` that no system reads as anything
//!   else ([`fits`]). One name that does not fit, and the whole list is refused.
//! - **No list names a file of the player's** that lies in the install's folder
//!   ([`crate::folder::PLAYERS`]): one that does is refused whole, so an update can neither replace nor
//!   remove one.
//! - **The packages before the list** (0.1.0's trials) are told for what they are and refused.
//! - **This program's own folder** ([`here`]) is one whatever its file is called now. One that lacks
//!   its list, but has the player's files or a broken-off update in it, stops the start: another
//!   folder's settings and saves in their place would look like theirs lost.
//! - **Set up** ([`is_set_up`]) is an install with an `install.txt` in its folder
//!   ([`crate::install::REMEMBERED`]): it goes where the folder goes.
//! - **The folders set up** ([`INSTALLS`] in the user's own folder, the last one first): so that a new
//!   version knows which older install to propose.
//!
//! *Provisional*: the files' names and the list's form.

use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::work::{is_dir, is_file};
use crate::{connect, folder, install, update, writes};

/// The package's list of its own files, one of them.
pub const FILES: &str = "FILES.txt";

/// Its first line, the same whatever the project is called. A later version reads the lists of the
/// earlier ones, by this line alone: never change it, but give another form another line beside it.
const FORM: &str = "The files of a package of an unofficial rules engine for Heroes III, form 1";

/// The words before the version, the system, the program and each file, in this order.
const WORDS: [&str; 4] = ["version", "target", "program", "file"];

/// The folder of the program's own files, the only one of a package.
const DATA: &str = "data";

/// The file of the user's own folder that lists the folders this program is set up in.
pub const INSTALLS: &str = "installs.txt";

/// Its first line.
const HEADER: &str = "# The folders this program is set up in, the last one first.";

/// The file of the user's own folder that lists the installs which cannot be written and with which
/// the player goes on all the same.
pub const CLOSED: &str = "installs-not-written.txt";

const CLOSED_HEADER: &str =
    "# Installs that cannot be written: your settings and saves lie in this folder instead.";

/// The most folders kept in either.
const KEPT: usize = 16;

/// The most bytes read of a list, the most files in one, the longest name.
const MOST: u64 = 256 << 10;
const NAMES: usize = 4096;
const LONG: usize = 200;

/// What a folder's own list says of the package in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The version's three numbers.
    pub version: [u32; 3],
    /// The system it is built for.
    pub target: String,
    /// The program's file, one of [`Package::files`].
    pub program: String,
    /// Its files.
    pub files: Vec<String>,
}

impl Package {
    /// The package unpacked in `dir`, by its list: a file of it may be missing, the program too (a
    /// virus scanner took it, or the player gave it another name).
    ///
    /// # Errors
    /// There is none of this project's, or its list is not one to go by: the reason.
    pub fn at(dir: &Path) -> Result<Self, String> {
        let shown = dir.display();
        if dir.join(FILES).symlink_metadata().is_ok() {
            return Self::read(&dir.join(FILES));
        }
        Err(
            if is_file(&dir.join(crate::assets::PACKAGED).join("assets/base.toml")) {
                // No word on that folder's removal: without a list nobody knows what else is in it.
                format!(
                    "{shown}: an install of the first version, which has no list of its files ({FILES}) \
                     and cannot be updated. Make a new install"
                )
            } else {
                format!("{shown}: no install of this program (no {FILES} in it)")
            },
        )
    }

    /// The package that its list of files at `path` tells.
    ///
    /// # Errors
    /// It is not one to go by.
    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        text(path, MOST)
            .ok_or_else(|| "it does not read".to_owned())
            .and_then(|text| Self::listed(&text))
            .map_err(|why| format!("{}: {why}", path.display()))
    }

    /// The packages whose lists stand in `text` one after the other, each from its first line to an
    /// empty one: whatever other words are before and between them.
    pub(crate) fn listed_among(text: &str) -> Result<Vec<Self>, String> {
        let mut lists: Vec<String> = Vec::new();
        let mut within = false;
        for line in text.lines() {
            if line == FORM {
                within = true;
                lists.push(String::new());
            }
            within = within && !line.is_empty();
            if let Some(list) = lists.last_mut().filter(|_| within) {
                list.push_str(line);
                list.push('\n');
            }
        }
        lists.iter().map(|list| Self::listed(list)).collect()
    }

    /// The package that `text`, a list of its files, tells.
    pub(crate) fn listed(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(FORM) {
            return Err("no list of a package of this program's".to_owned());
        }
        let mut next = |word: &str| {
            let line = lines.next()?;
            line.strip_prefix(word)?
                .strip_prefix(' ')
                .map(str::to_owned)
        };
        let [version, target, program, file] = WORDS;
        let version = next(version).and_then(|text| numbers(&text));
        let target = next(target).filter(|name| fits(name) && !name.contains('/'));
        let program = next(program).filter(|name| fits(name) && !name.contains('/'));
        let (Some(version), Some(target), Some(program)) = (version, target, program) else {
            return Err("it lacks the version, the system or the program".to_owned());
        };
        let mut files: Vec<String> = Vec::new();
        for line in lines {
            let name = line.strip_prefix(file).and_then(|l| l.strip_prefix(' '));
            let Some(name) = name.filter(|name| fits(name) && !is_a_player_s(name)) else {
                let line = connect::printable(line);
                return Err(format!("`{line}` names no file of a package"));
            };
            files.push(name.to_owned());
        }
        if files.len() > NAMES {
            return Err(format!("more than {NAMES} files"));
        }
        let mut names: Vec<String> = files.iter().map(|f| f.to_ascii_lowercase()).collect();
        names.sort();
        // Windows takes two names that differ in their letters' case for one, and no system has a
        // file and a folder of one name.
        for pair in names.windows(2) {
            if pair[0] == pair[1] {
                return Err(format!("`{}` twice", pair[0]));
            }
        }
        if names
            .iter()
            .any(|name| DATA == name || within(&names, name))
        {
            return Err("a file and a folder of one name".to_owned());
        }
        for own in [program.as_str(), FILES] {
            if !files.iter().any(|name| name == own) {
                return Err(format!("it does not name {own}"));
            }
        }
        Ok(Self {
            version,
            target,
            program,
            files,
        })
    }

    /// Whether `name` is one of its files. Windows takes names that differ in their letters' case
    /// for one.
    #[must_use]
    pub fn names(&self, name: &str) -> bool {
        self.files.iter().any(|file| {
            if cfg!(windows) {
                file.eq_ignore_ascii_case(name)
            } else {
                file == name
            }
        })
    }

    /// Whether nothing but its files, and the folders they lie in, is in the folder `dir`, which is
    /// in no installation of the original's: only then may a player be told that it can go.
    #[must_use]
    pub fn is_alone_in(&self, dir: &Path) -> bool {
        let mut folders = vec![(dir.to_path_buf(), String::new())];
        while let Some((folder, before)) = folders.pop() {
            let Ok(entries) = folder.read_dir() else {
                return false;
            };
            for entry in entries {
                let Ok(entry) = entry else { return false };
                let (path, name) = (entry.path(), entry.file_name());
                let Some(name) = name.to_str().map(|name| format!("{before}{name}")) else {
                    return false;
                };
                let inside = format!("{name}/");
                if is_dir(&path) && self.files.iter().any(|file| file.starts_with(&inside)) {
                    folders.push((path, inside));
                } else if !is_file(&path) || !self.names(&name) {
                    return false;
                }
            }
        }
        writes::guard(dir).is_ok()
    }

    /// The version as it is read.
    #[must_use]
    pub fn named(&self) -> String {
        self.version.map(|part| part.to_string()).join(".")
    }
}

/// The three numbers of the version `text`.
fn numbers(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.').map(|part| {
        let digits = (1..=9).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| part.parse().ok())?
    });
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

/// Whether one of `names`, sorted, lies in the folder `name`.
fn within(names: &[String], name: &str) -> bool {
    let folder = format!("{name}/");
    let at = names.partition_point(|other| *other < folder);
    names.get(at).is_some_and(|next| next.starts_with(&folder))
}

/// Whether `name` is a file of the player's in an install.
fn is_a_player_s(name: &str) -> bool {
    folder::PLAYERS
        .iter()
        .any(|players| players.eq_ignore_ascii_case(name))
}

/// Whether `name` can be a package's file: in its folder itself or under [`DATA`], each part of
/// characters that mean nothing to a system, neither beginning nor ending with a dot (so no `..`),
/// and none that Windows reads as a device.
fn fits(name: &str) -> bool {
    const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin", "conout"];
    let part_fits = |part: &str| {
        let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
        let stem = part.split('.').next().unwrap_or("").to_ascii_lowercase();
        let port = |kind| {
            stem.strip_prefix(kind)
                .is_some_and(|n: &str| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
        };
        !part.is_empty()
            && part.bytes().all(plain)
            && !part.starts_with('.')
            && !part.ends_with('.')
            && !DEVICES.contains(&stem.as_str())
            && !port("com")
            && !port("lpt")
    };
    let folder = name.split_once('/').map(|(first, _)| first);
    name.len() <= LONG && folder.is_none_or(|first| first == DATA) && name.split('/').all(part_fits)
}

/// The text of the file `path` (no link), if it has at most `most` bytes.
pub(crate) fn text(path: &Path, most: u64) -> Option<String> {
    let mut text = String::new();
    let file = is_file(path).then(|| File::open(path).ok()).flatten()?;
    let read = file.take(most + 1).read_to_string(&mut text).ok()?;
    (read as u64 <= most).then_some(text)
}

/// The folder of this program's own package, when it runs from an unpacked one (one with a list of
/// its files, under whatever name of its own); none for a build in a checkout.
///
/// # Errors
/// It is one, by what else lies there, but its list does not read, or an update of it was broken off:
/// the player's settings and saves are there, and nobody may go on as if they were not.
pub fn here() -> Result<Option<PathBuf>, String> {
    // An adapter's ambient input.
    let exe = std::env::current_exe().ok();
    exe.as_deref()
        .and_then(Path::parent)
        .map_or(Ok(None), here_in)
}

pub(crate) fn here_in(dir: &Path) -> Result<Option<PathBuf>, String> {
    let why = match Package::at(dir) {
        Ok(_) => return Ok(Some(dir.to_path_buf())),
        Err(why) => why,
    };
    if update::is_there(dir) {
        return Err(update::broken_off(dir));
    }
    let has = |name: &str| dir.join(name).symlink_metadata().is_ok();
    if has(FILES) || has(install::REMEMBERED) {
        // Not the words for an older install: this one is asked to be mended, not left.
        let why = if has(FILES) {
            why
        } else {
            format!(
                "{}: the list of its files, {FILES}, is missing",
                dir.display()
            )
        };
        return Err(format!(
            "{why}\nThis is the program's own folder, and it is not whole. What is yours in it (settings, \
             saves) is untouched. Take the file {FILES} out of this version's archive and put it there \
             again"
        ));
    }
    Ok(None)
}

/// Whether `a` and `b` are one folder.
pub(crate) fn same(a: &Path, b: &Path) -> bool {
    a == b
        || match (a.canonicalize(), b.canonicalize()) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
}

/// Whether this program may and can write into the folder `dir`: a file made there and removed.
///
/// # Errors
/// Why not.
pub fn writable(dir: &Path) -> Result<(), String> {
    /// Each try its own name: two threads ask at once, and a stopped program may have left one.
    static TRIED: AtomicU32 = AtomicU32::new(0);
    writes::guard(dir)?;
    loop {
        let tried = TRIED.fetch_add(1, Ordering::Relaxed);
        let file = dir.join(format!("write-{}-{tried}.part", std::process::id()));
        let done = (writes::create_new(&file).map(drop))
            .and_then(|()| writes::remove_file(&file))
            .map_err(|e| {
                (
                    e.kind(),
                    format!("{} cannot be written: {e}", dir.display()),
                )
            });
        match done {
            Err((ErrorKind::AlreadyExists, _)) => {}
            done => return done.map_err(|(_, why)| why),
        }
    }
}

/// Whether the install in `dir` is set up: its questions were answered, or an update left them for
/// its next start.
#[must_use]
pub fn is_set_up(dir: &Path) -> bool {
    is_file(&dir.join(install::REMEMBERED))
}

/// The folders set up that the list in the user's folder `own` names, the last one first.
#[must_use]
pub fn installs(own: &Path) -> Vec<PathBuf> {
    listed_in(own, INSTALLS)
}

/// The folders that the file `file` of the user's folder `own` names.
fn listed_in(own: &Path, file: &str) -> Vec<PathBuf> {
    text(&own.join(file), MOST)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(PathBuf::from)
        .take(KEPT)
        .collect()
}

/// Whether the list in the user's folder `own` has the folder `dir`.
#[must_use]
pub fn is_listed(own: &Path, dir: &Path) -> bool {
    installs(own).iter().any(|other| same(other, dir))
}

/// The install to propose for an update by the one in `here`: the last set up that is still there, one
/// whose update was broken off too.
#[must_use]
pub fn last(own: &Path, here: &Path) -> Option<(PathBuf, Package)> {
    installs(own)
        .into_iter()
        .filter(|dir| !same(dir, here) && writes::guard(dir).is_ok())
        .find_map(|dir| {
            let package = Package::at(&dir).ok().or_else(|| update::before(&dir))?;
            Some((dir, package))
        })
}

/// Puts `dir` first on the list in the user's folder `own`; what is gone leaves it.
///
/// # Errors
/// A path that is no line of text, or the file does not write.
pub fn list(own: &Path, dir: &Path) -> Result<(), String> {
    keep(own, (INSTALLS, HEADER), dir)
}

/// Whether the player goes on with the install in `dir` though it cannot be written: they were asked
/// ([`go_on`]).
#[must_use]
pub fn goes_on(own: &Path, dir: &Path) -> bool {
    (listed_in(own, CLOSED).iter()).any(|other| same(other, dir))
}

/// Keeps that answer.
///
/// # Errors
/// [`list`]'s.
pub fn go_on(own: &Path, dir: &Path) -> Result<(), String> {
    keep(own, (CLOSED, CLOSED_HEADER), dir)
}

/// Takes the install in `dir`, which can be written again, off that list.
///
/// # Errors
/// The file does not write.
pub fn written_again(own: &Path, dir: &Path) -> Result<(), String> {
    set(own, (CLOSED, CLOSED_HEADER), None, dir)
}

/// Puts `dir` first in the `file` (its first line `header`) of the user's folder `own`.
fn keep(own: &Path, (file, header): (&str, &str), dir: &Path) -> Result<(), String> {
    let first = line(dir)
        .ok_or_else(|| format!("{}: a path that cannot be kept as text", dir.display()))?;
    set(own, (file, header), Some(first), dir)
}

/// The folder `dir` as a line of a list.
fn line(dir: &Path) -> Option<String> {
    let path = dir.to_str().filter(|p| !p.contains(['\n', '\r']));
    path.map(str::to_owned)
}

/// Writes the `file` (its first line `header`) of the user's folder `own` anew: the line `first`, then
/// those that are there but for the folder `dir`'s; what is gone leaves it.
fn set(
    own: &Path,
    (file, header): (&str, &str),
    first: Option<String>,
    dir: &Path,
) -> Result<(), String> {
    let others = listed_in(own, file)
        .into_iter()
        .filter(|other| !same(other, dir) && is_dir(other))
        .filter_map(|other| line(&other));
    let lines: Vec<String> = [Some(header.to_owned()), first]
        .into_iter()
        .flatten()
        .chain(others)
        .take(KEPT + 1)
        .collect();
    connect::write(&own.join(file), &format!("{}\n", lines.join("\n")))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;

    use super::*;

    /// The system the packages of the tests are for.
    const TARGET: &str = "x86_64-test";

    /// The list's lines before the files'.
    fn first(version: &str, program: &str) -> String {
        format!("{FORM}\nversion {version}\ntarget {TARGET}\nprogram {program}\n")
    }

    /// A package of `version` in `dir`: `program`, its `data`, the files `more`, each with its version
    /// in it, and the list of them all.
    pub(crate) fn package(dir: &Path, version: &str, program: &str, more: &[&str]) {
        let own = [
            program,
            "README.txt",
            "data/clients/assets/base.toml",
            "data/packs/base/core.toml",
        ];
        let mut list = format!("{}file {FILES}\n", first(version, program));
        for name in own.iter().chain(more) {
            let file = dir.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, format!("{name} of {version}\n")).unwrap();
            list.push_str(&format!("file {name}\n"));
        }
        fs::write(dir.join(FILES), list).unwrap();
    }

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("h3-package-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn a_package_is_told_by_its_list_whatever_its_program_is_called() {
        let root = scratch("told");
        for program in ["h3-client.exe", "hommage"] {
            let dir = root.join(program);
            package(&dir, "0.12.3", program, &["data/x.toml"]);
            let there = Package::at(&dir).unwrap();
            assert_eq!(there.version, [0, 12, 3]);
            assert_eq!(there.named(), "0.12.3");
            assert_eq!(
                (there.target.as_str(), there.program.as_str()),
                (TARGET, program)
            );
            assert_eq!(there.files.len(), 6);
            // Its own folder all the same when a scanner took the program, or it has another name.
            fs::rename(dir.join(program), dir.join("renamed")).unwrap();
            assert_eq!(Package::at(&dir).unwrap(), there);
            assert_eq!(here_in(&dir), Ok(Some(dir.clone())));
        }
        // One of the packages before the list, and what is none.
        let dir = root.join("before");
        package(&dir, "0.1.0", "hommage", &[]);
        fs::remove_file(dir.join(FILES)).unwrap();
        let before = Package::at(&dir).unwrap_err();
        assert!(before.contains("Make a new install"), "{before}");
        // What else lies there nobody knows.
        assert!(!before.contains("delete"), "{before}");
        let none = Package::at(&root).unwrap_err();
        assert!(none.contains("no install of this program"), "{none}");
        // A test's own program is in no package.
        assert_eq!(here(), Ok(None));
        fs::remove_dir_all(&root).unwrap();
    }

    /// The second review's D: the files that a later version of the program must read, as 0.1.0 writes
    /// them, word for word. A change of a constant that breaks this test breaks every install there is:
    /// the later version then has to read both. (The update's is in `update`'s tests, the copy's in
    /// `copy`'s.)
    #[test]
    fn what_0_1_0_writes_is_read_for_good() {
        let root = scratch("for-good");
        let own = root.join("own");
        fs::create_dir_all(&own).unwrap();
        fs::write(
            root.join("FILES.txt"),
            "The files of a package of an unofficial rules engine for Heroes III, form 1\n\
             version 0.1.0\ntarget x86_64-pc-windows-gnu\nprogram hommage.exe\n\
             file FILES.txt\nfile data/clients/assets/base.toml\nfile hommage.exe\n",
        )
        .unwrap();
        let there = Package::at(&root).unwrap();
        assert_eq!((there.named().as_str(), there.files.len()), ("0.1.0", 3));
        // Each list by its lines alone, whatever is said in the comments.
        let [one, two] = ["one", "two"].map(|name| root.join(name));
        for comment in [
            "# The folders this program is set up in, the last one first.\n",
            "",
        ] {
            let lines = format!(
                "{comment}{}\n# Other words.\n\n{}\n",
                one.display(),
                two.display()
            );
            fs::write(own.join("installs.txt"), &lines).unwrap();
            fs::write(own.join("installs-not-written.txt"), &lines).unwrap();
            assert_eq!(installs(&own), [one.clone(), two.clone()]);
            assert!(goes_on(&own, &one) && goes_on(&own, &two) && !goes_on(&own, &own));
            let line = lines.replace(&*two.to_string_lossy(), "");
            fs::write(root.join("install.txt"), line).unwrap();
            assert!(is_set_up(&root));
            assert_eq!(install::remembered(&root), Some(one.clone()));
        }
        fs::remove_dir_all(&root).unwrap();
    }

    /// E22 M4 T8, the review's 6: going on from another folder, the settings and saves looked lost.
    #[test]
    fn a_program_s_own_folder_that_is_not_whole_stops_the_start() {
        let root = scratch("whole");
        package(&root, "0.1.0", "hommage", &[]);
        let list = fs::read_to_string(root.join(FILES)).unwrap();
        let lost = |why: &str| {
            let told = here_in(&root).unwrap_err();
            assert!(
                told.contains(why) && told.contains("is untouched") && told.contains(FILES),
                "{told}"
            );
        };
        fs::write(root.join(FILES), "x").unwrap();
        lost("no list of a package");
        // The list gone: an install by the player's file in it, a build's folder without one.
        fs::remove_file(root.join(FILES)).unwrap();
        assert_eq!(here_in(&root), Ok(None));
        fs::write(root.join(install::REMEMBERED), "").unwrap();
        lost("is missing");
        assert!(!here_in(&root).unwrap_err().contains("new install"));
        // An update broken off, whatever else is there.
        fs::remove_file(root.join(install::REMEMBERED)).unwrap();
        fs::create_dir(root.join(update::WORK)).unwrap();
        fs::write(root.join(update::WORK).join("about-this-update.txt"), "").unwrap();
        let told = here_in(&root).unwrap_err();
        assert!(told.contains("broken off") && told.contains("choose Update again"));
        fs::write(root.join(FILES), list).unwrap();
        assert_eq!(here_in(&root), Ok(Some(root.clone())));
        fs::remove_dir_all(&root).unwrap();
    }

    /// The review's 1: a folder is called one to delete only if nothing else is in it.
    #[test]
    fn a_package_is_alone_when_nothing_but_its_files_is_there() {
        let root = scratch("alone");
        package(&root, "0.1.0", "hommage", &["data/clients/a.toml"]);
        let package = Package::at(&root).unwrap();
        assert!(package.is_alone_in(&root));
        for other in ["notes.txt", "data/mine", "data/clients/b.toml", "saves/a"] {
            let path = root.join(other);
            let folder = path.parent().unwrap().exists();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "x").unwrap();
            assert!(!package.is_alone_in(&root), "{other}");
            fs::remove_file(&path).unwrap();
            if !folder {
                // An empty folder may be somebody's too.
                assert!(!package.is_alone_in(&root), "{other}");
                fs::remove_dir(path.parent().unwrap()).unwrap();
            }
        }
        #[cfg(unix)]
        {
            fs::remove_file(root.join("hommage")).unwrap();
            std::os::unix::fs::symlink("/", root.join("hommage")).unwrap();
            assert!(!package.is_alone_in(&root));
            fs::remove_file(root.join("hommage")).unwrap();
        }
        // One of its files gone: the rest is still no more than it.
        assert!(package.is_alone_in(&root));
        // In an installation, or around one.
        let game = scratch("alone-game");
        install::tests::installation(&game);
        self::package(&game.join("hommage"), "0.1.0", "hommage", &[]);
        assert!(!package.is_alone_in(&game.join("hommage")));
        assert!(!package.is_alone_in(&game));
        assert!(!package.is_alone_in(&root.join("nowhere")));
        fs::remove_dir_all(&game).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_list_with_one_name_that_leads_elsewhere_is_refused_whole() {
        let head = format!("{}file h3\nfile {FILES}\n", first("1.2.3", "h3"));
        let list = |more: &str| Package::listed(&format!("{head}{more}"));
        for fine in [
            "",
            "file a.txt\r\n",
            "file data/a/b-c_D.1.toml\n",
            "file Cargo.lock\nfile data/console.txt\n",
        ] {
            assert!(list(fine).is_ok(), "{fine}");
        }
        let long = format!("data/{}", "a".repeat(LONG));
        for hostile in [
            "../x",
            "data/../../x",
            "data/..",
            "./x",
            "data/./x",
            "/etc/passwd",
            "//server/share/x",
            "\\\\server\\share\\x",
            "..\\x",
            "data\\..\\..\\x",
            "C:\\x",
            "C:x",
            "x:stream",
            "data//x",
            "data/",
            "/",
            "",
            " ",
            "a b",
            "x.",
            "data/x./y",
            "NUL",
            "data/con.txt",
            "Com1.txt",
            "lpt9",
            "x\u{0}y",
            "x\u{1b}[2J",
            "\u{e9}",
            // Another folder than the program's: the copy of the game, the player's saves.
            "game/Data/H3bitmap.lod",
            "games/1.save",
            "DATA/x",
            "update.part/x",
            "saves/a.GM1",
            "settings.toml",
            "Keys.toml",
            "scores.toml",
            "install.txt",
            "accounts.txt",
            &long,
            // The folder itself, a file with another's folder's name, one name twice.
            "data",
            "data/a\nfile data/a/b",
            "data/A\nfile data/a/b",
            "a\nfile A",
            "FILES.TXT",
        ] {
            let why = list(&format!("file {hostile}\n")).unwrap_err();
            assert!(!why.chars().any(char::is_control), "{hostile}: {why}");
        }
        assert!(list("a.txt\n").is_err());
        assert!(list(&"file x\n".repeat(NAMES + 1)).is_err());
        // Without the program, or without itself; a program elsewhere.
        for lacks in ["h3", FILES] {
            let text = format!("{}file {lacks}\n", first("1.2.3", "h3"));
            assert!(
                Package::listed(&text)
                    .unwrap_err()
                    .contains("does not name")
            );
        }
        for program in ["../h3", "data/h3", "", "/bin/sh"] {
            let text = format!("{}file h3\nfile {FILES}\n", first("1.2.3", program));
            assert!(Package::listed(&text).is_err(), "{program}");
        }
        for version in [
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1..3",
            "+1.2.3",
            "1.2.9999999999",
            "",
        ] {
            let text = format!("{}file h3\nfile {FILES}\n", first(version, "h3"));
            assert!(Package::listed(&text).is_err(), "{version}");
        }
        for text in [
            "",
            FORM,
            "another list\n",
            &head.replace("target", "system"),
        ] {
            assert!(Package::listed(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_list_too_long_or_behind_a_link_is_not_read() {
        let root = scratch("long");
        package(&root, "1.0.0", "h3", &[]);
        let long = "x".repeat(usize::try_from(MOST).unwrap() + 1);
        fs::write(root.join(FILES), long).unwrap();
        assert!(Package::at(&root).unwrap_err().contains("does not read"));
        #[cfg(unix)]
        {
            package(&root, "1.0.0", "h3", &[]);
            fs::rename(root.join(FILES), root.join("list")).unwrap();
            std::os::unix::fs::symlink("list", root.join(FILES)).unwrap();
            assert!(Package::at(&root).unwrap_err().contains("does not read"));
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_installs_are_listed_the_last_one_first() {
        let root = scratch("installs");
        let own = root.join("own");
        let folders: Vec<PathBuf> = (0..KEPT + 3)
            .map(|i| root.join(format!("HoMMage {i}")))
            .collect();
        for dir in &folders {
            package(dir, "0.1.0", "h3", &[]);
        }
        assert_eq!(installs(&own), Vec::<PathBuf>::new());
        assert_eq!(last(&own, &folders[0]), None);
        for dir in &folders[..3] {
            list(&own, dir).unwrap();
        }
        list(&own, &folders[1]).unwrap();
        let named = |at: &[usize]| at.iter().map(|&i| folders[i].clone()).collect::<Vec<_>>();
        assert_eq!(installs(&own), named(&[1, 2, 0]));
        assert!(is_listed(&own, &folders[2]) && !is_listed(&own, &folders[3]));
        // Never the one that asks, and none that is gone.
        let last_at = |here: usize| last(&own, &folders[here]).map(|(dir, _)| dir);
        assert_eq!(last_at(1), Some(folders[2].clone()));
        assert_eq!(last_at(3), Some(folders[1].clone()));
        fs::remove_dir_all(&folders[1]).unwrap();
        assert_eq!(last_at(3), Some(folders[2].clone()));
        list(&own, &folders[3]).unwrap();
        assert_eq!(installs(&own), named(&[3, 2, 0]));
        assert!(list(&own, Path::new("a\nb")).is_err());
        for dir in &folders[2..] {
            list(&own, dir).unwrap();
        }
        assert_eq!(installs(&own).len(), KEPT);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_folder_that_can_be_written_is_left_as_it_was() {
        let root = scratch("writable");
        fs::create_dir_all(root.join("game/Data")).unwrap();
        fs::create_dir_all(root.join("own")).unwrap();
        fs::write(root.join("game/Data/H3bitmap.lod"), "x").unwrap();
        assert_eq!(writable(&root.join("own")), Ok(()));
        assert_eq!(fs::read_dir(root.join("own")).unwrap().count(), 0);
        // Asked by several at once: each has its answer.
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..50 {
                        assert_eq!(writable(&root.join("own")), Ok(()));
                    }
                });
            }
        });
        assert_eq!(fs::read_dir(root.join("own")).unwrap().count(), 0);
        for no in ["game", "game/Data", "nowhere"] {
            assert!(writable(&root.join(no)).is_err(), "{no}");
        }
        assert_eq!(fs::read_dir(root.join("game")).unwrap().count(), 1);
        fs::remove_dir_all(&root).unwrap();
    }
}
