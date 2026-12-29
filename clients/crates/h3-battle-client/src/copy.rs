//! The player's own copy of the game's files (E22 M4 T8; the user, 2026-12-28): offered at a new
//! install's first start (`h3_client::first`), and made by `hommage install --copy`. The client
//! then reads the copy, and the installation is neither needed nor touched any more.
//!
//! - **What it holds** ([`Plan`]): the files the client opens in an installation, byte for byte, and
//!   no other (no save, no DLL, no program but the one whose texts are read): `Heroes3.exe`; of
//!   `Data` the four LODs, the two sound and the two video archives; every `*.mp3` of `MP3`; every
//!   `*.h3m` of `Maps`. A sound, a video, a piece of music or a map that is not there is left out.
//!   A test holds the list against what the sources open.
//! - **Where** ([`place`]): in the program's own folder, beside the program, so that the player sees
//!   where it is (the user's words). An update of that folder leaves it alone (`h3_client::update`).
//! - **How** ([`make`]): into `<folder>.part` beside it, each file new, written to the disk, read
//!   back and compared by its sum and its length, then only readable; then the folder gets its name,
//!   and last of all the archive that tells an installation its own ([`writes::rename_new`]). So
//!   what is there under the copy's name and looks like an installation is whole.
//! - **The guard** ([`crate::writes`]) has no exception for it. Until the last step the copy is no
//!   installation, and every write of it is held to the same rule as any: a place inside one, by its
//!   name or by a link, is refused. After it nothing is written there. The installation copied is
//!   opened for reading alone.
//! - **One broken off** ([`clean`]) is recognised by its [`ABOUT`] file, which names each file copied
//!   with its length, and removed at the next try to make one: file by file, only those named there,
//!   never through a link. With anything else in it nothing is removed at all, and what is in the way
//!   is told. A start that is still at work holds that file locked. A name that is no text (a map's, on
//!   Linux) stands there as the system shows it, and is looked for in the same form ([`named`]).
//! - **A finished one that lost a file** ([`free`]) is not mended: with the archive that tells an
//!   installation it is one to the guard, and a way around that for a folder that says it is ours would
//!   be one into an installation that this file was copied to. The player is told what to do.
//!
//! *Provisional*: the folder's name (`game`), and that it is made anew, not completed, when a later
//! version reads more of the game's files (delete it, then `hommage install --copy` again).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::gate::find_ci;
use crate::install;
use crate::work::{PART, There, begin, copied, end, idle, is_dir, look};
use crate::{lods, maps, package, sounds, videos, writes};

/// The copy's folder in the program's.
pub const FOLDER: &str = "game";

/// The file of the copy that says what it is and where it came from; no file of the game's.
pub const ABOUT: &str = "about-this-copy.txt";

/// Its first line, by which a copy is known whatever the project is called; the second is the
/// installation's path. A later version reads the copies of the earlier ones by this line and [`LIST`]
/// alone: never change either.
const HEADER: &str =
    "A copy of the files of Heroes of Might and Magic III that this program reads, made from:";

/// The program whose texts the client reads.
const PROGRAM: &str = "Heroes3.exe";

/// The installation's folders the client reads: the archives, the music and the maps.
const DATA: &str = "Data";
const MUSIC: &str = "MP3";

/// The line before the files in it, each with its length before it.
const LIST: &str = "The files copied, each after its length:";

/// The most bytes of the [`ABOUT`] file read: thousands of maps.
const MOST: u64 = 4 << 20;

/// The place of the copy beside this program, there or not; none for a program that is not in the
/// folder of its package.
#[must_use]
pub fn place() -> Option<PathBuf> {
    Some(package::here().ok()??.join(FOLDER))
}

/// The installation the finished copy `dir` was made from; none for a folder that is no copy of this
/// program's.
#[must_use]
pub fn made_from(dir: &Path) -> Option<PathBuf> {
    install::check(dir).ok()?;
    About::of(dir).map(|about| about.source)
}

/// What the [`ABOUT`] file of a copy, finished or not, says.
struct About {
    source: PathBuf,
    /// The files copied, by their paths in the copy as [`named`] has them, each with its length, or
    /// those of all that have one such name, the shortest first.
    files: BTreeMap<String, Vec<u64>>,
}

impl About {
    /// The one in the folder `dir`; none without such a file.
    fn of(dir: &Path) -> Option<Self> {
        let text = package::text(&dir.join(ABOUT), MOST)?;
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            return None;
        }
        let source = PathBuf::from(lines.next()?);
        let mut files: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for line in lines.skip_while(|line| *line != LIST).skip(1) {
            if let Some((bytes, name)) = line.split_once(' ')
                && let Ok(bytes) = bytes.parse()
            {
                files.entry(name.to_owned()).or_default().push(bytes);
            }
        }
        files
            .values_mut()
            .for_each(|lengths| lengths.sort_unstable());
        Some(Self { source, files })
    }

    /// Whether the file `name` of `bytes` in the folder is this program's: itself, the one [`room`]
    /// makes, or one it copied, of the length it copied, or of any up to that while it was at work. That
    /// one is then off the list: another file of the same name to [`named`] is somebody else's.
    ///
    /// [`room`]: writes::room
    fn has(&mut self, name: &str, bytes: u64, at_work: bool) -> bool {
        if name == ABOUT || name == writes::ROOM {
            return true;
        }
        // The archive that tells an installation, by its other name.
        let tells = |named: &&str| {
            let file = named.rsplit('/').next();
            file.is_some_and(|file| file.eq_ignore_ascii_case(writes::MARK.1))
        };
        let name = name.strip_suffix(PART).filter(tells).unwrap_or(name);
        let Some(lengths) = self.files.get_mut(name) else {
            return false;
        };
        let fits = |&whole: &u64| bytes == whole || (at_work && bytes < whole);
        lengths
            .iter()
            .position(fits)
            .map(|at| lengths.remove(at))
            .is_some()
    }

    /// The first file that is still on the list.
    fn lacks(&self) -> Option<&str> {
        let mut left = self.files.iter().filter(|(_, lengths)| !lengths.is_empty());
        left.next().map(|(name, _)| name.as_str())
    }
}

/// The path or name `path` as the [`ABOUT`] file has it: its parts with `/` between them, and what is no
/// text or would break the line replaced. Two names may be one then: their lengths are both on the list.
fn named(path: &Path) -> String {
    let parts = path
        .iter()
        .map(|part| in_a_line(&part.to_string_lossy()))
        .collect::<Vec<_>>();
    parts.join("/")
}

fn in_a_line(text: &str) -> String {
    text.replace(char::is_control, "\u{fffd}")
}

/// `bytes` as a player reads it: `1.1 GB`, `230 MB`.
#[must_use]
pub fn size(bytes: u64) -> String {
    const MB: u64 = 1_000_000;
    let tenths = bytes.div_ceil(100 * MB);
    if tenths >= 10 {
        format!("{}.{} GB", tenths / 10, tenths % 10)
    } else {
        format!("{} MB", bytes.div_ceil(MB))
    }
}

/// A file to copy: where it is, its place in the copy, its length.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    from: PathBuf,
    to: PathBuf,
    bytes: u64,
}

impl Item {
    /// Its place while the copy is made: the archive that tells an installation under another name.
    fn made(&self) -> PathBuf {
        if self.tells() {
            let mut name = self.to.clone().into_os_string();
            name.push(PART);
            name.into()
        } else {
            self.to.clone()
        }
    }

    /// Whether it is the archive that tells an installation.
    fn tells(&self) -> bool {
        self.to
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(writes::MARK.1))
    }
}

/// What a copy of an installation holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    source: PathBuf,
    items: Vec<Item>,
}

impl Plan {
    /// The files of the installation `source` that the client reads.
    ///
    /// # Errors
    /// [`install::check`]'s, or a file or folder that cannot be looked at.
    pub fn of(source: &Path) -> Result<Self, String> {
        install::check(source)?;
        let mut items = Vec::new();
        let mut add = |from: PathBuf, folder: &str| -> Result<(), String> {
            let failed = |e: io::Error| format!("{}: {e}", from.display());
            let there = from.metadata().map_err(failed)?;
            if let Some(name) = from.file_name().filter(|_| there.is_file()) {
                let (to, bytes) = (Path::new(folder).join(name), there.len());
                items.push(Item { from, to, bytes });
            }
            Ok(())
        };
        let lacks = |name: &str| format!("{}: no {name}", source.display());
        add(find_ci(source, PROGRAM).map_err(|_| lacks(PROGRAM))?, "")?;
        let data = find_ci(source, DATA).map_err(|_| lacks(DATA))?;
        for name in lods::SPRITES.iter().chain(&lods::BITMAPS) {
            add(find_ci(&data, name).map_err(|_| lacks(name))?, DATA)?;
        }
        for name in sounds::SOUND_ARCHIVES.iter().chain(&videos::ARCHIVES) {
            if let Ok(archive) = find_ci(&data, name) {
                add(archive, DATA)?;
            }
        }
        for (folder, ending) in [(MUSIC, "mp3"), (maps::MAPS, "h3m")] {
            for file in files(source, folder, ending)? {
                add(file, folder)?;
            }
        }
        Ok(Self {
            source: source.to_path_buf(),
            items,
        })
    }

    /// The bytes the copy takes on the disk.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.items.iter().map(|item| item.bytes).sum()
    }
}

/// The files of `source`'s folder `folder` that end in `ending` (in any letters), by their names;
/// none without the folder.
fn files(source: &Path, folder: &str, ending: &str) -> Result<Vec<PathBuf>, String> {
    // By its own letters first, as the maps are read (`crate::maps::entries`).
    let named = source.join(folder);
    let dir = if named.is_dir() {
        named
    } else {
        match find_ci(source, folder) {
            Ok(dir) => dir,
            Err(_) => return Ok(Vec::new()),
        }
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if ends_in(&path, ending) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn ends_in(path: &Path, ending: &str) -> bool {
    path.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case(ending))
}

/// What lies in a copy.
struct Holds {
    /// This program's files.
    ours: Vec<PathBuf>,
    /// What it did not put there, by name: a map of the player's, a link.
    others: Vec<String>,
    /// The first of the files copied that is not there as it was copied.
    lacks: Option<String>,
}

/// What lies in the copy `folder`, still `at_work` or under its name already.
///
/// # Errors
/// A folder that cannot be looked at.
fn holds(folder: &Path, at_work: bool) -> Result<Holds, String> {
    let mut about = About::of(folder);
    let (mut ours, mut others) = (Vec::new(), Vec::new());
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((dir, before)) = folders.pop() {
        let failed = |e: io::Error| format!("{}: {e}", dir.display());
        for entry in fs::read_dir(&dir).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let path = entry.path();
            let there = path.symlink_metadata().map_err(failed)?;
            let name = format!("{before}{}", named(Path::new(&entry.file_name())));
            // The folders of a copy, no link to one.
            if there.is_dir() && [DATA, MUSIC, maps::MAPS].contains(&&*name) {
                folders.push((path, format!("{name}/")));
                continue;
            }
            let is_ours = there.is_file()
                && (about.as_mut()).map_or(name == ABOUT, |about| {
                    about.has(&name, there.len(), at_work)
                });
            if is_ours {
                ours.push(path);
            } else {
                others.push(name);
            }
        }
    }
    others.sort();
    let lacks = (about.as_ref()).and_then(|about| about.lacks().map(str::to_owned));
    Ok(Holds {
        ours,
        others,
        lacks,
    })
}

/// Why no copy is made in the folder `target`, where one is that is not whole any more; none when
/// there is no such copy.
fn damaged(target: &Path) -> Result<Option<String>, String> {
    if About::of(target).is_none() {
        return Ok(None);
    }
    let Holds { others, lacks, .. } = holds(target, false)?;
    // Without the archive that tells an installation, and with nothing else in it, it is one to make
    // anew.
    if others.is_empty() && writes::guard(target).is_ok() {
        return Ok(None);
    }
    let lacks = lacks.map_or_else(String::new, |name| format!(" ({name})"));
    let mut why = format!(
        "{}: the copy there is not whole any more{lacks}, and the program does not touch it.",
        target.display()
    );
    if let [first, rest @ ..] = &others[..] {
        why.push_str(&format!(
            " There is something in it that is not of the copy: {first}"
        ));
        if !rest.is_empty() {
            why.push_str(&format!(" and {} more", rest.len()));
        }
        why.push('.');
    }
    why.push_str(" Move what is yours in it elsewhere, delete that folder and have it copied anew");
    Ok(Some(why))
}

/// Whether a copy can be made in the folder `target`: it is not there, or empty, or what a try
/// broken off has left and nothing else; and it is in no installation, by its name or by a link.
///
/// # Errors
/// Why not.
pub fn free(target: &Path) -> Result<(), String> {
    let shown = target.display();
    if made_from(target).is_some() {
        return Err(format!(
            "{shown}: there is a copy already; to have it made anew move maps of your own out of it and \
             delete that folder first"
        ));
    }
    if install::check(target).is_ok() {
        return Err(format!(
            "{shown}: an installation itself, not a place for a copy"
        ));
    }
    // Asked before the guard, to which such a copy is an installation; the folder it lies in is not.
    let around = target.parent().is_none_or(|dir| writes::guard(dir).is_ok());
    if around
        && is_dir(target)
        && let Some(why) = damaged(target)?
    {
        return Err(why);
    }
    for (folder, at_work) in [(target, false), (&*unfinished(target)?, true)] {
        writes::guard(folder)?;
        let there = look(folder, ABOUT)?;
        let other = match there {
            There::Nothing | There::Empty => continue,
            There::Ours => holds(folder, at_work)?.others.into_iter().next(),
            There::Another => Some(String::new()),
        };
        if let Some(name) = other {
            return Err(format!(
                "{}: there is something in the way that this program did not put there",
                folder.join(name).display()
            ));
        }
    }
    Ok(())
}

/// Where the copy `target` is made: a folder beside it, on the same disk.
fn unfinished(target: &Path) -> Result<PathBuf, String> {
    let mut name = target
        .file_name()
        .ok_or_else(|| format!("{}: no name for a folder", target.display()))?
        .to_owned();
    name.push(PART);
    Ok(target.with_file_name(name))
}

/// Removes what a try to make the copy `target` left when it was broken off; whether there was
/// something. A finished copy stays, as every installation does.
///
/// # Errors
/// Another start is making it, there is something else in it (then all of it stays), or it cannot be
/// removed.
pub fn clean(target: &Path) -> Result<bool, String> {
    let mut cleaned = false;
    for (folder, at_work) in [(target, false), (&*unfinished(target)?, true)] {
        if writes::guard(folder).is_ok() && look(folder, ABOUT)? == There::Ours {
            idle(folder, ABOUT)?;
            if let Some(name) = holds(folder, at_work)?.others.first() {
                return Err(format!(
                    "{}: not of the copy that was broken off there, so all of it stays",
                    folder.join(name).display()
                ));
            }
            remove(folder, at_work)?;
            cleaned = true;
        }
    }
    Ok(cleaned)
}

/// Removes the unfinished copy `folder`, which holds nothing else ([`holds`]): its files one by one
/// ([`writes::remove_read_only`] refuses each that lies in an installation, wherever a link leads),
/// then the folders, which only go when they are empty: something put there since stays.
fn remove(folder: &Path, at_work: bool) -> Result<(), String> {
    let failed = |path: &Path, e: io::Error| format!("{}: {e}", path.display());
    let about = folder.join(ABOUT);
    for path in holds(folder, at_work)?.ours {
        if path != about {
            writes::remove_read_only(&path).map_err(|e| failed(&path, e))?;
        }
    }
    for part in [DATA, MUSIC, maps::MAPS] {
        let dir = folder.join(part);
        if is_dir(&dir) {
            writes::remove_dir(&dir).map_err(|e| failed(&dir, e))?;
        }
    }
    // Last, so that a removal broken off is one to go on with.
    writes::remove_read_only(&about).map_err(|e| failed(&about, e))?;
    writes::remove_dir(folder).map_err(|e| failed(folder, e))
}

/// Makes the copy `plan` in the folder `target`; `going` is told the bytes done and all there are to
/// do, and says whether to go on: false when it said no. What is not finished is removed again.
///
/// # Errors
/// [`free`]'s, or a file that cannot be read, written or compared: the reason, and what could not be
/// removed.
pub fn make(
    plan: &Plan,
    target: &Path,
    going: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<bool, String> {
    let target = std::path::absolute(target).map_err(|e| format!("{}: {e}", target.display()))?;
    free(&target)?;
    clean(&target)?;
    let done = fill(plan, &target, going);
    if done != Ok(true)
        && let Err(left) = clean(&target)
    {
        let why = done.map_or_else(|why| why, |_| "stopped".to_owned());
        return Err(format!(
            "{why}\nand what was made of it is still there: {left}"
        ));
    }
    done
}

fn fill(
    plan: &Plan,
    target: &Path,
    going: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<bool, String> {
    let work = unfinished(target)?;
    let failed = |path: &Path, e: &io::Error| {
        if e.kind() == io::ErrorKind::StorageFull {
            let bytes = size(plan.bytes());
            format!("{}: no room: the copy takes {bytes}", target.display())
        } else {
            format!("{}: {e}", path.display())
        }
    };
    let about = begin(&work, ABOUT, &about_text(plan)).map_err(|e| failed(&work, &e))?;
    (writes::read_only(&about))
        .and_then(|()| writes::room(&work, plan.bytes()))
        .map_err(|e| failed(&work, &e))?;

    // Each byte is written, then read back.
    let (mut done, all) = (0, 2 * plan.bytes());
    for item in &plan.items {
        let to = work.join(item.made());
        if let Some(dir) = to.parent() {
            writes::create_dir_all(dir).map_err(|e| failed(dir, &e))?;
        }
        let mut tell = |bytes| {
            done += bytes;
            going(done, all)
        };
        match copied(&item.from, &to, item.bytes, &mut tell) {
            Ok(Some((copy, true))) => {
                writes::read_only(&copy).map_err(|e| failed(&to, &e))?;
            }
            Ok(Some((_, false))) => {
                return Err(format!(
                    "{}: its copy is not the same: a fault of the disk, or the file was changed \
                     meanwhile",
                    item.from.display()
                ));
            }
            Ok(None) => return Ok(false),
            Err(e) => return Err(failed(&item.from, &e)),
        }
    }
    // Windows renames no folder with a file open in it.
    end(about);
    if look(target, ABOUT)? == There::Empty {
        writes::remove_dir(target).map_err(|e| failed(target, &e))?;
    }
    writes::rename_new(&work, target).map_err(|e| failed(target, &e))?;
    // All there once more, before it may be taken for whole.
    for item in &plan.items {
        let path = target.join(item.made());
        let there = path.symlink_metadata().map_err(|e| failed(&path, &e))?;
        if !there.is_file() || there.len() != item.bytes {
            return Err(format!("{}: changed by another program", path.display()));
        }
    }
    // The last write: the copy is an installation from here on.
    for item in plan.items.iter().filter(|item| item.tells()) {
        let path = target.join(&item.to);
        writes::rename_new(&target.join(item.made()), &path).map_err(|e| failed(&path, &e))?;
    }
    install::check(target).map(|()| true)
}

/// The [`ABOUT`] file's text for the copy `plan`.
fn about_text(plan: &Plan) -> String {
    let source = in_a_line(&plan.source.to_string_lossy());
    let files: Vec<String> = (plan.items.iter())
        .map(|item| format!("{} {}", item.bytes, named(&item.to)))
        .collect();
    let lines = [
        HEADER,
        &source,
        "",
        "The program reads this copy in place of that installation and never changes it.",
        "Maps you put into the folder Maps here are offered in the game.",
        "To be rid of the copy, move maps of your own elsewhere, then delete this whole folder. The",
        "program then asks at its next start where the game is, or takes the installation it",
        "remembers.",
        "",
        LIST,
    ];
    // As Windows' editors want it, on every system.
    let lines = lines.into_iter().chain(files.iter().map(String::as_str));
    lines.chain([""]).collect::<Vec<_>>().join("\r\n")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::install::tests::installation;
    use crate::work::PIECE;

    use super::*;

    /// A scratch folder with an installation that has everything the client reads, and what it does
    /// not.
    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("h3-copy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let game = root.join("HoMM 3 Complete");
        installation(&game);
        let long = usize::try_from(2 * PIECE + 13).unwrap();
        let video: Vec<u8> = (0..long).map(|i| (i % 251) as u8).collect();
        fs::write(game.join("Data/VIDEO.VID"), video).unwrap();
        for file in [
            "Data/Heroes3.snd",
            "Data/h3ab_ahd.vid",
            "mp3/AITheme0.mp3",
            "mp3/Grass.MP3",
            "Maps/Arrogance.h3m",
            "Maps/Žofie's.H3M",
            // Not read.
            "Data/H3ab_ahd.snd.bak",
            "Data/more/Heroes3.snd",
            "mp3/list.txt",
            "Maps/Tutorial.tut",
            "Maps/old/Older.h3m",
            "games/save.GM1",
            "h3maped.exe",
            "binkw32.dll",
        ] {
            let path = game.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("the bytes of {file}")).unwrap();
        }
        (root, game)
    }

    /// Each path under `dir`, a file's with its content, a link's with its end; links not followed.
    fn tree(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut found = BTreeMap::new();
        let mut folders = vec![dir.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(dir).unwrap().to_path_buf();
                if is_dir(&path) {
                    folders.push(path);
                    found.insert(name, None);
                } else {
                    let link = path
                        .read_link()
                        .map(|to| to.display().to_string().into_bytes());
                    found.insert(
                        name,
                        Some(link.unwrap_or_else(|_| fs::read(&path).unwrap())),
                    );
                }
            }
        }
        found
    }

    fn all(_: u64, _: u64) -> bool {
        true
    }

    /// The copy `plan` broken off, as by the machine, once more than `bytes` are done.
    fn broken_off(plan: &Plan, target: &Path, bytes: u64) {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let done = catch_unwind(AssertUnwindSafe(|| {
            make(plan, target, &mut |done, _| {
                assert!(done <= bytes);
                true
            })
        }));
        std::panic::set_hook(hook);
        assert!(done.is_err());
    }

    #[test]
    fn a_copy_holds_what_is_read_and_nothing_else() {
        let (root, game) = scratch("holds");
        let before = tree(&game);
        let plan = Plan::of(&game).unwrap();
        let target = root.join("program").join(FOLDER);
        let work = unfinished(&target).unwrap();
        let mut last = 0;
        let made = make(&plan, &target, &mut |done, whole| {
            assert!(last < done && done <= whole && whole == 2 * plan.bytes());
            last = done;
            // No installation before it is whole.
            assert!(install::check(&work).is_err() && !target.exists());
            assert_eq!(writes::guard(&work), Ok(()));
            true
        });
        assert_eq!((made, last), (Ok(true), 2 * plan.bytes()));
        assert!(!work.exists());
        let copied = tree(&target);
        let mut names: Vec<String> = (copied.iter().filter(|(_, bytes)| bytes.is_some()))
            .map(|(name, _)| name.to_string_lossy().replace('\\', "/"))
            .collect();
        names.sort();
        let mut want = [
            "Data/H3ab_bmp.lod",
            "Data/H3ab_spr.lod",
            "Data/H3bitmap.lod",
            "Data/H3sprite.lod",
            "Data/Heroes3.snd",
            "Data/VIDEO.VID",
            "Data/h3ab_ahd.vid",
            "HEROES3.EXE",
            "MP3/AITheme0.mp3",
            "MP3/Grass.MP3",
            "Maps/Arrogance.h3m",
            "Maps/Žofie's.H3M",
            ABOUT,
        ];
        want.sort_unstable();
        assert_eq!(names, want);
        for item in &plan.items {
            assert_eq!(
                fs::read(target.join(&item.to)).unwrap(),
                fs::read(&item.from).unwrap()
            );
            let permissions = target.join(&item.to).metadata().unwrap().permissions();
            assert!(permissions.readonly(), "{}", item.to.display());
        }
        assert_eq!(tree(&game), before);
        assert_eq!(install::check(&target), Ok(()));
        assert_eq!(made_from(&target), Some(game.clone()));
        assert_eq!(made_from(&game), None);

        // From here on it is an installation: nothing writes there, a second copy neither.
        for file in ["x", "Data/x", "Maps/x", ABOUT] {
            assert!(writes::write(target.join(file), "x").is_err(), "{file}");
            assert!(writes::remove_file(target.join(file)).is_err(), "{file}");
        }
        let again = make(&plan, &target, &mut all).unwrap_err();
        assert!(again.contains("a copy already"), "{again}");
        assert_eq!(clean(&target), Ok(false));
        assert_eq!(tree(&target), copied);
        // What lies beside it stays the player's; and a copy may be copied.
        writes::write(root.join("program/settings.toml"), "x").unwrap();
        let second = root.join("second");
        assert_eq!(
            make(&Plan::of(&target).unwrap(), &second, &mut all),
            Ok(true)
        );
        assert_eq!(made_from(&second), Some(target));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_is_not_there_is_left_out() {
        let root = std::env::temp_dir().join(format!("h3-copy-bare-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let game = root.join("game");
        installation(&game);
        fs::create_dir_all(game.join("Maps/a.h3m")).unwrap();
        let plan = Plan::of(&game).unwrap();
        assert_eq!(plan.items.len(), 5);
        assert_eq!(plan.items.iter().filter(|item| item.tells()).count(), 1);
        assert_eq!(make(&plan, &root.join("copy"), &mut all), Ok(true));
        fs::remove_file(game.join("Data/H3sprite.lod")).unwrap();
        assert!(Plan::of(&game).unwrap_err().contains("H3sprite.lod"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn no_copy_is_made_where_a_write_could_reach_the_installation() {
        let (root, game) = scratch("places");
        let plan = Plan::of(&game).unwrap();
        fs::create_dir_all(root.join("taken")).unwrap();
        fs::write(root.join("taken/x"), "x").unwrap();
        fs::write(root.join("a file"), "x").unwrap();
        fs::create_dir_all(root.join("beside.part")).unwrap();
        fs::write(root.join("beside.part/x"), "x").unwrap();
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut places = vec![
            // In it, and the program's own folder in it.
            game.clone(),
            game.join("copy"),
            game.join("Data"),
            game.join("Data/copy"),
            game.join("Maps/copy"),
            game.join("hommage/game"),
            root.join("other/../HoMM 3 Complete/copy"),
            // Around it, and what is somebody's.
            root.clone(),
            root.join("taken"),
            root.join("a file"),
            root.join("beside"),
            PathBuf::from("/"),
        ];
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            fs::create_dir(root.join("empty")).unwrap();
            for (name, to) in [
                ("to it", game.clone()),
                ("to its data", game.join("Data")),
                ("to nothing in it", game.join("new")),
                ("to an empty one", root.join("empty")),
                ("work.part", game.join("Maps")),
            ] {
                symlink(to, root.join(name)).unwrap();
            }
            for link in [
                "to it",
                "to its data",
                "to nothing in it",
                "to an empty one",
                "work",
            ] {
                places.push(root.join(link));
            }
            places.push(root.join("to it/copy"));
            places.push(root.join("to its data/copy"));
        }
        let before = tree(&root);
        for place in places {
            let refused = make(&plan, &place, &mut all);
            assert!(refused.is_err(), "{}: {refused:?}", place.display());
            assert_eq!(tree(&root), before, "{}", place.display());
        }
        // The installation in the target, or in the folder of the work.
        for place in ["around", "around.part"] {
            fs::create_dir(root.join(place)).unwrap();
            let inside = root.join(place).join("game");
            fs::rename(&game, &inside).unwrap();
            let before = tree(&root);
            let plan = Plan::of(&inside).unwrap();
            assert!(make(&plan, &root.join("around"), &mut all).is_err());
            assert_eq!(tree(&root), before);
            fs::rename(&inside, &game).unwrap();
            fs::remove_dir(root.join(place)).unwrap();
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_copy_stopped_or_broken_off_leaves_nothing_for_good() {
        let (root, game) = scratch("stopped");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let before = tree(&root);
        for bytes in [0, PIECE, plan.bytes(), 2 * plan.bytes() - 1] {
            let stopped = make(&plan, &target, &mut |done, _| done <= bytes);
            assert_eq!(stopped, Ok(false));
            assert_eq!(tree(&root), before);
            // Broken off: known for what it is, no installation, and gone at the next look.
            broken_off(&plan, &target, bytes);
            assert_ne!(tree(&root), before);
            assert!(install::check(&unfinished(&target).unwrap()).is_err());
            assert_eq!(clean(&target), Ok(true));
            assert_eq!(tree(&root), before);
        }
        // Or at the next try.
        broken_off(&plan, &target, PIECE);
        assert_eq!(make(&plan, &target, &mut all), Ok(true));
        assert!(!unfinished(&target).unwrap().exists());

        // Broken off between the last two steps: under its name, and no installation.
        let second = root.join("second");
        make(&plan, &second, &mut all).unwrap();
        let told = second.join("Data").join("H3bitmap.lod");
        fs::rename(&told, second.join("Data/H3bitmap.lod.part")).unwrap();
        assert_eq!(made_from(&second), None);
        assert_eq!(make(&plan, &second, &mut all), Ok(true));
        assert_eq!(made_from(&second), Some(game));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_somebody_put_into_an_unfinished_copy_stays() {
        let (root, game) = scratch("foreign");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let work = unfinished(&target).unwrap();
        broken_off(&plan, &target, plan.bytes());
        fs::write(work.join("Data/mine.txt"), "x").unwrap();
        let told = make(&plan, &target, &mut all).unwrap_err();
        assert!(told.contains("mine.txt"), "{told}");
        assert_eq!(fs::read(work.join("Data/mine.txt")).unwrap(), b"x");
        // Nor is anything else there removed.
        assert!(work.join("HEROES3.EXE").is_file());
        // Out of the way, it goes on.
        fs::remove_file(work.join("Data/mine.txt")).unwrap();
        assert_eq!(make(&plan, &target, &mut all), Ok(true));
        fs::remove_dir_all(&root).unwrap();
    }

    /// The file `path` of a copy gone, though it is marked as only read: a virus scanner's work.
    fn lose(path: &Path) {
        let mut permissions = path.metadata().unwrap().permissions();
        #[expect(clippy::permissions_set_readonly_false, reason = "it goes at once")]
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions).unwrap();
        fs::remove_file(path).unwrap();
    }

    /// E22 M4 T8, the review's 8: without the archive that tells an installation a finished copy looked
    /// like one broken off, and was cleared with the player's own maps in it; without another file it
    /// looked like an installation in the way.
    #[test]
    fn a_finished_copy_that_lost_a_file_keeps_the_player_s_maps() {
        let (root, game) = scratch("damaged");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        for lost in ["Data/H3bitmap.lod", "Data/H3sprite.lod", "HEROES3.EXE"] {
            make(&plan, &target, &mut all).unwrap();
            fs::write(target.join("Maps/mine.h3m"), "mine").unwrap();
            lose(&target.join(lost));
            let before = tree(&target);
            let told = make(&plan, &target, &mut all).unwrap_err();
            for word in ["not whole any more", lost, "Maps/mine.h3m", "elsewhere"] {
                assert!(told.contains(word), "{word}: {told}");
            }
            assert_eq!(free(&target), Err(told));
            assert_ne!(clean(&target), Ok(true));
            assert_eq!(tree(&target), before, "{lost}");
            fs::rename(&target, root.join(lost.replace('/', " "))).unwrap();
        }
        // One of the player's under a name of the original's, and two more.
        make(&plan, &target, &mut all).unwrap();
        for name in ["Maps/a.h3m", "b.txt"] {
            fs::write(target.join(name), "mine").unwrap();
        }
        lose(&target.join("Maps/Arrogance.h3m"));
        fs::write(target.join("Maps/Arrogance.h3m"), "mine").unwrap();
        lose(&target.join("Data/H3bitmap.lod"));
        let told = free(&target).unwrap_err();
        assert!(told.contains("Maps/Arrogance.h3m and 2 more"), "{told}");
        fs::rename(&target, root.join("aside")).unwrap();
        // Nothing of the player's in it: made anew without the archive that tells an installation, and
        // told with it.
        make(&plan, &target, &mut all).unwrap();
        let whole = tree(&target);
        lose(&target.join("Data/H3bitmap.lod"));
        assert_eq!(make(&plan, &target, &mut all), Ok(true));
        assert_eq!(tree(&target), whole);
        lose(&target.join("HEROES3.EXE"));
        let told = make(&plan, &target, &mut all).unwrap_err();
        assert!(told.contains("(HEROES3.EXE)") && told.contains("delete that folder"));
        // An installation that such a file came into stays one that nothing is written to.
        fs::copy(target.join(ABOUT), game.join(ABOUT)).unwrap();
        fs::remove_file(game.join("Data/H3sprite.lod")).unwrap();
        let before = tree(&game);
        assert!(make(&plan, &game, &mut all).is_err());
        assert_eq!(clean(&game), Ok(false));
        assert_eq!(tree(&game), before);
        fs::remove_dir_all(&root).unwrap();
    }

    /// The second review's D: a copy as 0.1.0 writes it, word for word where a later version must read
    /// it. A change of a constant that breaks this test breaks every copy there is.
    #[test]
    fn a_copy_as_0_1_0_writes_it_is_read_for_good() {
        let (root, _) = scratch("for-good");
        let dir = root.join("game.part");
        fs::create_dir_all(dir.join("Maps")).unwrap();
        fs::write(dir.join("Maps/A map.h3m"), "1234567").unwrap();
        fs::write(
            dir.join("about-this-copy.txt"),
            "A copy of the files of Heroes of Might and Magic III that this program reads, made from:\r\n\
             C:\\Heroes 3\r\n\r\nOther words, as many as a later version likes.\r\n\r\n\
             The files copied, each after its length:\r\n7 Maps/A map.h3m\r\n9 Data/VIDEO.VID\r\n",
        )
        .unwrap();
        let about = About::of(&dir).unwrap();
        assert_eq!(about.source, PathBuf::from("C:\\Heroes 3"));
        let there = holds(&dir, false).unwrap();
        assert_eq!((there.ours.len(), there.others.len()), (2, 0));
        assert_eq!(there.lacks.as_deref(), Some("Data/VIDEO.VID"));
        assert_eq!(clean(&root.join("game")), Ok(true));
        assert!(!dir.exists());
        fs::remove_dir_all(&root).unwrap();
    }

    /// The second review's B: a map whose name is no text blocked the copy for good once it broke off, as
    /// its list and the look at the files had two forms of the name.
    #[cfg(unix)]
    #[test]
    fn a_map_whose_name_is_no_text_is_copied_and_cleared_as_any() {
        use std::os::unix::ffi::OsStrExt as _;
        let (root, game) = scratch("no-text");
        let map = |name: &[u8]| Path::new("Maps").join(std::ffi::OsStr::from_bytes(name));
        // Two of one form, too; a line's end and a separator of Windows'.
        let maps = [
            (map(b"Dw\xf3r.h3m"), "123"),
            (map(b"Dw\xf4r.h3m"), "12345"),
            (map(b"Two\nlines.h3m"), "1234"),
            (map(b"a\\b.h3m"), "12"),
            (map(b"end\r.h3m"), "1"),
        ];
        for (name, bytes) in &maps {
            fs::write(game.join(name), bytes).unwrap();
        }
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let work = unfinished(&target).unwrap();
        let mut cut = 0;
        while cut < 2 * plan.bytes() {
            broken_off(&plan, &target, cut);
            assert!(work.is_dir());
            assert_eq!(clean(&target), Ok(true), "{cut}");
            assert!(!work.exists());
            // The maps are the last: each of their moments, and some before.
            cut += if cut + 400 > 2 * plan.bytes() {
                3
            } else {
                PIECE / 2
            };
        }
        broken_off(&plan, &target, 2 * plan.bytes() - 1);
        assert_eq!(make(&plan, &target, &mut all), Ok(true));
        for (name, bytes) in &maps {
            assert_eq!(fs::read(target.join(name)).unwrap(), bytes.as_bytes());
        }
        let whole = tree(&target);
        // One that lost its first archive is made anew, unless one more of such a name is in it.
        lose(&target.join("Data/H3bitmap.lod"));
        for bytes in ["1234567", "123"] {
            let mine = target.join(map(b"Dw\xf5r.h3m"));
            fs::write(&mine, bytes).unwrap();
            let before = tree(&target);
            let told = make(&plan, &target, &mut all).unwrap_err();
            assert!(
                told.contains("not of the copy: Maps/Dw\u{fffd}r.h3m"),
                "{told}"
            );
            assert_eq!(tree(&target), before);
            fs::remove_file(mine).unwrap();
        }
        assert_eq!(make(&plan, &target, &mut all), Ok(true));
        assert_eq!(tree(&target), whole);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn no_link_in_an_unfinished_copy_is_followed() {
        use std::os::unix::fs::symlink;
        let (root, game) = scratch("links");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let work = unfinished(&target).unwrap();
        let away = root.join("away");
        fs::create_dir_all(&away).unwrap();
        for file in ["a.mp3", "a.h3m", "H3sprite.lod", ABOUT] {
            fs::write(away.join(file), "x").unwrap();
        }
        let (kept, installed) = (tree(&away), tree(&game));
        // The folders of a leftover, each led to the player's own and to the installation's.
        for to in [&away, &game.join("Maps"), &game.join("Data"), &game] {
            fs::create_dir(&work).unwrap();
            fs::write(work.join(ABOUT), "x").unwrap();
            for folder in [DATA, MUSIC, maps::MAPS] {
                symlink(to, work.join(folder)).unwrap();
            }
            // Refused, or passed over as the installation it looks like through the link.
            assert_ne!(clean(&target), Ok(true), "{}", to.display());
            assert!(make(&plan, &target, &mut all).is_err());
            assert_eq!(
                (tree(&away), tree(&game)),
                (kept.clone(), installed.clone())
            );
            fs::remove_dir_all(&work).unwrap();
            // The folder of the work itself.
            symlink(to, &work).unwrap();
            assert!(make(&plan, &target, &mut all).is_err());
            assert_eq!(
                (tree(&away), tree(&game)),
                (kept.clone(), installed.clone())
            );
            fs::remove_file(&work).unwrap();
        }
        // The folder swapped for a link to the installation while the copy is made.
        let mut swapped = false;
        let done = make(&plan, &target, &mut |done, _| {
            if done > PIECE && !swapped {
                swapped = true;
                fs::rename(&work, root.join("aside")).unwrap();
                symlink(&game, &work).unwrap();
            }
            true
        });
        assert!(done.is_err() && swapped, "{done:?}");
        assert_eq!(tree(&game), installed);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn two_starts_do_not_make_one_copy_at_once() {
        let (root, game) = scratch("two");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let mut asked = false;
        let done = make(&plan, &target, &mut |_, _| {
            if !asked {
                asked = true;
                let second = make(&plan, &target, &mut all).unwrap_err();
                assert!(second.contains("at work there now"), "{second}");
                assert!(clean(&target).is_err());
            }
            true
        });
        assert_eq!((done, asked), (Ok(true), true));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_copy_that_is_not_the_same_is_none() {
        let (root, game) = scratch("faults");
        let plan = Plan::of(&game).unwrap();
        let target = root.join("copy");
        let work = unfinished(&target).unwrap();
        let before = tree(&root);
        // A file that grew since the plan.
        let mut other = plan.clone();
        other.items[3].bytes += 1;
        let why = make(&other, &target, &mut all).unwrap_err();
        assert!(why.contains("not the same"), "{why}");
        assert_eq!(tree(&root), before);
        // The bytes on the disk are others than those written: the first file's, two of them.
        let why = make(&plan, &target, &mut |done, _| {
            if done == 2 {
                fs::write(work.join("HEROES3.EXE"), "MX").unwrap();
            }
            true
        });
        assert!(why.clone().unwrap_err().contains("not the same"), "{why:?}");
        assert_eq!(tree(&root), before);
        // One that cannot be read.
        let mut other = plan.clone();
        other.items[4].from = root.join("gone");
        assert!(
            make(&other, &target, &mut all)
                .unwrap_err()
                .contains("gone")
        );
        assert_eq!(tree(&root), before);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_size_is_told_as_a_player_reads_it() {
        for (bytes, told) in [
            (0, "0 MB"),
            (1, "1 MB"),
            (230_000_000, "230 MB"),
            (900_000_000, "900 MB"),
            (900_000_001, "1.0 GB"),
            (1_010_000_000, "1.1 GB"),
            (12_345_000_000, "12.4 GB"),
        ] {
            assert_eq!(size(bytes), told, "{bytes}");
        }
    }

    /// Every file the clients' sources open in an installation is one the copy has: a new one is
    /// entered here once it is in [`Plan::of`] and [`of_a_copy`], or once it is known not to be the
    /// player's program's.
    #[test]
    fn the_copy_has_every_file_the_clients_open() {
        const KNOWN: [&str; 16] = [
            "\"Data\"",
            "\"Heroes3.exe\"",
            "\"MP3\"",
            "\"Maps\"",
            "\"Video.vid\"",
            "ARCHIVES[0]",
            "ARCHIVES[1]",
            "archive",
            "name",
            "&file",
            "MAPS",
            "maps::MAPS",
            "h3_battle_client::maps::MAPS",
            "exe",
            "PROGRAM",
            "DATA",
        ];
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut folders: Vec<PathBuf> = (fs::read_dir(crates).unwrap())
            .map(|entry| entry.unwrap().path().join("src"))
            .filter(|src| src.is_dir())
            .collect();
        let mut seen = 0;
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let left_out = ["copy.rs", "tests.rs"]
                    .iter()
                    .any(|name| path.ends_with(name));
                if path.extension().is_none_or(|x| x != "rs") || left_out {
                    continue;
                }
                let text = fs::read_to_string(&path).unwrap();
                let code = text.split("#[cfg(test)]\nmod ").next().unwrap();
                let code = code.split("#[cfg(test)]\npub(crate) mod ").next().unwrap();
                for (call, second) in [("find_ci(", true), ("install.join(", false)] {
                    for (at, _) in code.match_indices(call) {
                        if code[..at].ends_with("fn ") {
                            continue;
                        }
                        let given = arguments(&code[at + call.len()..]);
                        let named = given.get(usize::from(second)).copied().unwrap_or("");
                        assert!(
                            KNOWN.contains(&named),
                            "{}: `{call}` with `{named}`: is it in the player's copy?",
                            path.display()
                        );
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 10, "{seen}");
    }

    /// The arguments of the call whose text after its opening bracket is `text`.
    fn arguments(text: &str) -> Vec<&str> {
        let (mut depth, mut from, mut found) = (0, 0, Vec::new());
        for (at, c) in text.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' if depth == 0 => {
                    found.push(text[from..at].trim());
                    break;
                }
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => {
                    found.push(text[from..at].trim());
                    from = at + 1;
                }
                _ => {}
            }
        }
        found.retain(|argument| !argument.is_empty());
        found
    }
}
