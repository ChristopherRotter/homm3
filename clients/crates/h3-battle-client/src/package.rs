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
use crate::{connect, folder, install, writes};

/// The package's list of its own files, one of them.
pub const FILES: &str = "FILES.txt";

/// Its first line, the same whatever the project is called.
const FORM: &str = "The files of a package of the unofficial client for Heroes III, form 1";

/// The words before the version, the system, the program and each file, in this order.
const WORDS: [&str; 4] = ["version", "target", "program", "file"];

/// The folder of the program's own files, the only one of a package.
const DATA: &str = "data";

/// The file of the user's own folder that lists the folders this program is set up in.
pub const INSTALLS: &str = "installs.txt";

/// Its first line.
const HEADER: &str = "# The folders this program is set up in, the last one first.";

/// The most folders kept there.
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
    /// The package unpacked in `dir`.
    ///
    /// # Errors
    /// There is none of this project's, or its list is not one to go by: the reason.
    pub fn at(dir: &Path) -> Result<Self, String> {
        let shown = dir.display();
        if dir.join(FILES).symlink_metadata().is_ok() {
            let package = Self::read(&dir.join(FILES))?;
            return if is_file(&dir.join(&package.program)) {
                Ok(package)
            } else {
                let program = &package.program;
                Err(format!("{shown}: not whole, {program} is missing"))
            };
        }
        Err(
            if is_file(&dir.join(crate::assets::PACKAGED).join("assets/base.toml")) {
                format!(
                    "{shown}: an install of the first version, which has no list of its files ({FILES}) \
                 and cannot be updated. Make a new install and delete that folder: your settings and \
                 saves are not in it"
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
        text(path)
            .ok_or_else(|| "it does not read".to_owned())
            .and_then(|text| Self::listed(&text))
            .map_err(|why| format!("{}: {why}", path.display()))
    }

    /// The package that `text`, a list of its files, tells.
    fn listed(text: &str) -> Result<Self, String> {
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

/// The text of the file `path` (no link), if it is one of a size to read.
fn text(path: &Path) -> Option<String> {
    let mut text = String::new();
    let file = is_file(path).then(|| File::open(path).ok()).flatten()?;
    let read = file.take(MOST + 1).read_to_string(&mut text).ok()?;
    (read as u64 <= MOST).then_some(text)
}

/// The folder of this program's own package, when it runs from an unpacked one (one with a list of
/// its files): a build in a checkout has none.
#[must_use]
pub fn here() -> Option<PathBuf> {
    // An adapter's ambient input.
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    Package::at(dir).ok().map(|_| dir.to_path_buf())
}

/// This program's own file name without its ending, as it is typed: what it calls itself in what it
/// says.
#[must_use]
pub fn called() -> String {
    // An adapter's ambient input.
    let exe = std::env::current_exe().ok();
    exe.as_deref().and_then(Path::file_stem).map_or_else(
        || "the program".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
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
    text(&own.join(INSTALLS))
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

/// The install to propose for an update by the one in `here`: the last set up that is still there.
#[must_use]
pub fn last(own: &Path, here: &Path) -> Option<(PathBuf, Package)> {
    installs(own)
        .into_iter()
        .filter(|dir| !same(dir, here) && writes::guard(dir).is_ok())
        .find_map(|dir| Package::at(&dir).ok().map(|package| (dir, package)))
}

/// Puts `dir` first on the list in the user's folder `own`; what is gone leaves it.
///
/// # Errors
/// A path that is no line of text, or the file does not write.
pub fn list(own: &Path, dir: &Path) -> Result<(), String> {
    let line = |dir: &Path| {
        let path = dir.to_str().filter(|p| !p.contains(['\n', '\r']));
        path.map(str::to_owned)
    };
    let first = line(dir)
        .ok_or_else(|| format!("{}: a path that cannot be kept as text", dir.display()))?;
    let others = installs(own)
        .into_iter()
        .filter(|other| !same(other, dir) && is_dir(other))
        .filter_map(|other| line(&other));
    let lines: Vec<String> = [HEADER.to_owned(), first]
        .into_iter()
        .chain(others)
        .take(KEPT + 1)
        .collect();
    connect::write(&own.join(INSTALLS), &format!("{}\n", lines.join("\n")))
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
            fs::remove_file(dir.join(program)).unwrap();
            assert!(Package::at(&dir).unwrap_err().contains("not whole"));
        }
        // One of the packages before the list, and what is none.
        let dir = root.join("before");
        package(&dir, "0.1.0", "h3-client", &[]);
        fs::remove_file(dir.join(FILES)).unwrap();
        let before = Package::at(&dir).unwrap_err();
        assert!(before.contains("Make a new install"), "{before}");
        let none = Package::at(&root).unwrap_err();
        assert!(none.contains("no install of this program"), "{none}");
        // A test's own program is in no package.
        assert_eq!(here(), None);
        assert!(called().starts_with("h3_battle_client"), "{}", called());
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
            .map(|i| root.join(format!("homm3 {i}")))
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
