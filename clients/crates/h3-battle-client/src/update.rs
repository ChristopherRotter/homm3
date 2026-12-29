//! An older install of this program replaced by the package the program runs from (E22 M4 T8; the
//! user, 2026-12-28), or that package put into a new folder. It never is about the original game:
//! a folder in an installation of Heroes III is refused as every write there is.
//!
//! - **What is touched** in the install's folder: the files the new package's list names
//!   ([`crate::package`]) are replaced, those the old package's list names and the new one's does not
//!   are removed; so a program that is called otherwise now takes the old one's place. The copy of the
//!   game's files ([`crate::copy`]) and whatever else lies there stay. Where a link, a folder, or a
//!   file that the old list does not name (so the player's) has the place of one of those files,
//!   nothing is done.
//! - **How** ([`Update::make`]): in the folder [`WORK`] in it. First every new file is copied there,
//!   read back and compared (`new`); then, one by one, the old file moves to `old` and the new one to
//!   its place; the list of the files moves last. Until that last step everything can go back by
//!   moving, and does when a step fails. After it the old files are removed.
//! - **One broken off** (the machine stopped) is known by that folder, whose own file ([`ABOUT`]) holds
//!   the new package's list and the old one's ([`told`]): the next try ([`Update::of`]) puts the old
//!   files back before it looks at the install, whose program or list may be on the way; or it removes
//!   what a finished one left ([`left`] is the start's look at it). A start that is still at work holds
//!   it locked.
//! - **An archive unpacked over one broken off**, a player's own way to mend it: the version whose list
//!   is there then, whole, is the one that stays ([`done`]). With the old one's it goes back as any does,
//!   and what lies in an old file's place already is kept, or gives way when it is another ([`back`]).
//! - **A file may go meanwhile** (a virus scanner takes a fresh program away). What was to move and is
//!   not there is an error; an old file at its place is never taken for a new one; and an old file
//!   that cannot come back is told.
//! - **A program the player gave another name** is no file of the old list's: it stays, as the old
//!   version. Told with the program to start from now on ([`Update::renamed`]).
//! - **A program that runs** is locked by the system: told before anything is moved.

use std::cmp::Ordering;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

#[cfg(test)]
use self::tests::moment;
use crate::package::{self, FILES, Package, same};
use crate::work::{There, alike, begin, copied, end, idle, is_dir, is_file, look};
use crate::{install, writes};

/// The folder of the work, in the install's.
pub const WORK: &str = "update.part";

/// The file in it that says what it is.
const ABOUT: &str = "about-this-update.txt";

/// Its text, before the lists: for a player who looks into it, and no version reads it ([`told`]).
const TEXT: &str = "The program makes this folder while it is updated, and removes it again. If \
                    it is still here, start the new version once more and choose Update.\r\n\r\n";

/// The most bytes read of a package's list, and of the file with two of them and some words.
const LIST: u64 = 256 << 10;
const MOST: u64 = 2 * LIST + (16 << 10);

/// The new files until each is at its place, and the old ones after that; what of the old ones is to
/// be removed.
const NEW: &str = "new";
const OLD: &str = "old";
const GONE: &str = "gone";

/// Asked with a file's name before it goes to its place.
type Before<'a> = &'a mut dyn FnMut(&str) -> Result<(), String>;

/// A package to put into the folder of another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    from: PathBuf,
    to: PathBuf,
    /// The new package's files, the list itself the last.
    files: Vec<String>,
    /// The new package.
    pub new: Package,
    /// The one that is there; none in a new folder.
    pub old: Option<Package>,
}

impl Update {
    /// The package in the folder `from` in place of the install in the folder `to`.
    ///
    /// # Errors
    /// `to` is no older or other install of this program's to replace, or `from` is not whole: the
    /// reason. What an update broken off left in `to` is put right first, or that cannot be done.
    pub fn of(from: &Path, to: &Path) -> Result<Self, String> {
        let mut to = std::path::absolute(to).map_err(|e| format!("{}: {e}", to.display()))?;
        // As the program there knows its own path, by which its links are registered.
        if cfg!(unix)
            && let Ok(resolved) = to.canonicalize()
        {
            to = resolved;
        }
        let shown = to.display();
        if same(from, &to) {
            return Err(format!(
                "{shown}: this is the new version's own folder; choose the older install's"
            ));
        }
        if writes::guard(&to).is_err() || install::check(&to).is_ok() {
            return Err(format!(
                "{shown}: this belongs to Heroes III itself, which this program never changes; \
                 choose the folder of an older install of this program"
            ));
        }
        clean(&to)?;
        let old = Package::at(&to)?;
        let update = Self::whole(from, to.clone(), Some(old))?;
        if (update.old.as_ref()).is_some_and(|old| old.target != update.new.target) {
            return Err(format!("{shown}: an install for another system"));
        }
        Ok(update)
    }

    /// The package in the folder `from` in the new folder `to`: not there yet, or empty.
    ///
    /// # Errors
    /// There is something (but what such a try broken off left, which goes), it is in an installation
    /// of the original's, or `from` is not whole.
    pub fn into_new(from: &Path, to: &Path) -> Result<Self, String> {
        let to = std::path::absolute(to).map_err(|e| format!("{}: {e}", to.display()))?;
        writes::guard(&to)?;
        clean(&to)?;
        match look(&to, WORK)? {
            There::Nothing | There::Empty => Self::whole(from, to, None),
            _ => Err(format!("{}: there is something already", to.display())),
        }
    }

    fn whole(from: &Path, to: PathBuf, old: Option<Package>) -> Result<Self, String> {
        let new = Package::at(from)?;
        let mut files = new.files.clone();
        if let Some(missing) = files.iter().find(|name| !is_file(&from.join(name))) {
            return Err(format!(
                "{}: not whole, {missing} is missing: unpack the archive again",
                from.display()
            ));
        }
        files.retain(|name| name != FILES);
        files.push(FILES.to_owned());
        Ok(Self {
            from: from.to_path_buf(),
            to,
            files,
            new,
            old,
        })
    }

    /// The folder that is updated.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.to
    }

    /// The program that is started there from now on.
    #[must_use]
    pub fn program(&self) -> PathBuf {
        self.to.join(&self.new.program)
    }

    /// The program that was started there before.
    #[must_use]
    pub fn program_before(&self) -> Option<PathBuf> {
        self.old.as_ref().map(|old| self.to.join(&old.program))
    }

    /// The files in the install's folder that may be the old program under another name, when the one
    /// its list names is not there: programs that no list names.
    fn strays(&self) -> Vec<PathBuf> {
        let Some(old) = (self.old.as_ref()).filter(|old| !is_file(&self.to.join(&old.program)))
        else {
            return Vec::new();
        };
        let unnamed = |path: &PathBuf| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_none_or(|name| !old.names(name) && !self.new.names(name))
        };
        let mut strays = entries(&self.to).unwrap_or_default();
        strays.retain(|path| is_program(path) && unnamed(path));
        strays.sort();
        strays
    }

    /// Asked before [`Update::make`]: what to tell after it when the old version's program is not there
    /// under its own name, and the files that may be it.
    #[must_use]
    pub fn renamed(&self) -> Option<(String, Vec<PathBuf>)> {
        const NAMED: usize = 3;
        let before = self.program_before().filter(|exe| !is_file(exe))?;
        let strays = self.strays();
        let name = |path: &PathBuf| {
            let name = path.file_name().unwrap_or_default();
            crate::connect::printable(&name.to_string_lossy())
        };
        let names: Vec<String> = strays.iter().take(NAMED).map(name).collect();
        let which = if names.is_empty() {
            String::new()
        } else {
            format!(" ({}?)", names.join(", "))
        };
        let line = format!(
            "The older version's program, {}, was not there. If you gave it another name{which}, that one \
             is still the old version: from now on start {}",
            name(&before),
            self.new.program
        );
        Some((line, strays))
    }

    /// How the version there compares with the new one: [`Ordering::Less`] is an older one, all a
    /// new folder has.
    #[must_use]
    pub fn there(&self) -> Ordering {
        (self.old.as_ref()).map_or(Ordering::Less, |old| old.version.cmp(&self.new.version))
    }

    /// The files of the old package that the new one has no more.
    fn gone(&self) -> impl Iterator<Item = &String> {
        let old = self.old.iter().flat_map(|old| &old.files);
        old.filter(|name| !self.new.names(name))
    }

    /// Does it; what is left to tell when the update is done but the old files are not all removed.
    ///
    /// # Errors
    /// The reason, and the folder is as it was; or what could not be put back.
    pub fn make(&self) -> Result<Option<String>, String> {
        self.make_with(&mut |_| Ok(()))
    }

    /// [`Update::make`], `before` asked before each file of the new package goes to its place: a
    /// test's fault.
    fn make_with(&self, before: Before<'_>) -> Result<Option<String>, String> {
        let made = !self.to.exists();
        writes::create_dir_all(&self.to).map_err(|e| format!("{}: {e}", self.to.display()))?;
        let done = self.in_place(before);
        if done.is_err() && made {
            // Only when it is empty.
            let _ = writes::remove_dir(&self.to);
        }
        done
    }

    fn in_place(&self, before: Before<'_>) -> Result<Option<String>, String> {
        package::writable(&self.to)?;
        clean(&self.to)?;
        if let Some(exe) = self.program_before().filter(|exe| is_file(exe))
            && writes::runs(&exe).map_err(|e| format!("{}: {e}", exe.display()))?
        {
            return Err(format!(
                "{}: this program runs just now: close it first",
                exe.display()
            ));
        }
        // One that cannot be asked is not known to run, and may be no program of this project's.
        let running = |path: &PathBuf| writes::runs(path).unwrap_or(false);
        if let Some(stray) = self.strays().into_iter().find(running) {
            return Err(format!(
                "{}: this program runs just now, and may be the old version under another name: close it \
                 first",
                stray.display()
            ));
        }
        for name in self.files.iter().chain(self.gone()) {
            free(&self.to, name)?;
        }
        // The very same one is nobody's loss: the new version was unpacked there by hand, in part.
        let theirs = |name: &&String| {
            let (new, there) = (self.from.join(name), self.to.join(name));
            there.symlink_metadata().is_ok() && !alike(&new, &there).unwrap_or(false)
        };
        if let Some(old) = &self.old
            && let Some(theirs) = (self.files.iter())
                .filter(|name| !old.names(name))
                .find(theirs)
        {
            return Err(format!(
                "{}: this file is not the program's, and the new version has one of that name. Move \
                 yours elsewhere, or give it another name",
                self.to.join(theirs).display()
            ));
        }
        let had = |name: &&String| is_file(&self.to.join(name));
        let old: Vec<String> = (self.old.iter())
            .flat_map(|old| old.files.iter().filter(had).cloned())
            .collect();
        let work = self.to.join(WORK);
        let held = self.begin(&work)?;
        let mut moved = Vec::new();
        let done = self
            .stage(&work)
            .and_then(|()| self.swap(&work, before, &mut moved));
        // Windows removes no file that is open.
        end(held);
        let why = match done {
            Ok(()) => {
                return Ok(clean(&self.to).err().map(|left| {
                    format!("the update is done, but its old files are not all removed: {left}")
                }));
            }
            Err(why) => why,
        };
        // Moved out of the way, and not there to come back.
        moved.retain(|name| !is_file(&work.join(OLD).join(name)));
        if let Err(left) = clean(&self.to) {
            return Err(format!("{why}\nand it is not all put back: {left}"));
        }
        let lost: Vec<&str> = (old.iter())
            .filter(|name| moved.contains(name) || !is_file(&self.to.join(name)))
            .map(String::as_str)
            .collect();
        if lost.is_empty() {
            return Err(why);
        }
        Err(format!(
            "{why}\nThe old version is back, but not whole: another program has taken away {}",
            lost.join(", ")
        ))
    }

    /// Begins the work in the folder `work`: the new package's list and the old one's are in its own
    /// file, so that what is found there later is known by them whatever becomes of the other files.
    fn begin(&self, work: &Path) -> Result<File, String> {
        let mut text = TEXT.to_owned();
        for dir in [Some(&self.from), self.old.as_ref().map(|_| &self.to)] {
            let Some(list) = dir.map(|dir| dir.join(FILES)) else {
                continue;
            };
            let list = package::text(&list, LIST)
                .ok_or_else(|| format!("{}: it does not read", list.display()))?;
            // Each ends with an empty line.
            text.push_str(&format!("{}\n\n", list.trim_end()));
        }
        begin(work, ABOUT, &text).map_err(|e| format!("{}: {e}", work.display()))
    }

    /// Copies the new files into `work`.
    fn stage(&self, work: &Path) -> Result<(), String> {
        for name in &self.files {
            moment();
            let (from, to) = (self.from.join(name), work.join(NEW).join(name));
            let failed = |e: io::Error| format!("{}: {e}", to.display());
            folder_of(&to)?;
            let bytes = from.metadata().map_err(failed)?.len();
            match copied(&from, &to, bytes, &mut |_| true).map_err(failed)? {
                Some((file, true)) => File::open(&from)
                    .and_then(|from| writes::permissions_of(&file, &from))
                    .map_err(failed)?,
                _ => return Err(format!("{}: its copy is not the same", from.display())),
            }
        }
        Ok(())
    }

    /// Moves each old file out of the way (`moved` then names it) and each new one to its place, the
    /// list last, once all the others are there.
    fn swap(&self, work: &Path, before: Before<'_>, moved: &mut Vec<String>) -> Result<(), String> {
        let (new, old) = (work.join(NEW), work.join(OLD));
        writes::create_dir_all(&old).map_err(|e| format!("{}: {e}", old.display()))?;
        let mut away = |name: &String| -> Result<(), String> {
            if step(&self.to, &old, name)? {
                moved.push(name.clone());
            }
            Ok(())
        };
        for name in self.gone() {
            away(name)?;
        }
        let taken = |file: PathBuf| {
            Err(format!(
                "{}: another program has taken it away (a virus scanner?)",
                file.display()
            ))
        };
        for name in &self.files {
            away(name)?;
            before(name)?;
            if name == FILES
                && let Some(gone) = (self.files.iter())
                    .find(|other| *other != FILES && !is_file(&self.to.join(other)))
            {
                return taken(self.to.join(gone));
            }
            if !step(&new, &self.to, name)? {
                return taken(new.join(name));
            }
        }
        Ok(())
    }
}

/// Moves the file `name` from the folder `from` to the folder `to`; whether it was there.
fn step(from: &Path, to: &Path, name: &str) -> Result<bool, String> {
    let (from, to) = (from.join(name), to.join(name));
    if from.symlink_metadata().is_err() {
        return Ok(false);
    }
    folder_of(&to)?;
    moment();
    writes::rename_new(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
    moment();
    Ok(true)
}

/// Between two steps: where the machine may stop. The tests stop it there.
#[cfg(not(test))]
fn moment() {}

fn folder_of(file: &Path) -> Result<(), String> {
    file.parent().map_or(Ok(()), |dir| {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))
    })
}

/// Whether the place of the file `name` in the folder `to` is free or a file's, and each folder on
/// the way there a folder: no link leads anywhere else.
fn free(to: &Path, name: &str) -> Result<(), String> {
    let mut path = to.to_path_buf();
    let mut parts = name.split('/').peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        let fits = if parts.peek().is_some() {
            is_dir
        } else {
            is_file
        };
        if path.symlink_metadata().is_ok() && !fits(&path) {
            return Err(format!(
                "{}: a link or something else in the place of the program's own; left as it is",
                path.display()
            ));
        }
    }
    Ok(())
}

/// Puts right what an update broken off has left in the folder `to`: the old files back, or, when
/// the new ones were all at their places, the old ones removed; whether there was something.
///
/// # Errors
/// Another start is at work there, or something could not be moved or removed.
fn clean(to: &Path) -> Result<bool, String> {
    let work = to.join(WORK);
    match look(&work, ABOUT)? {
        There::Nothing => return Ok(false),
        There::Empty => {
            return writes::remove_dir(&work)
                .map(|()| false)
                .map_err(|e| format!("{}: {e}", work.display()));
        }
        There::Ours => idle(&work, ABOUT)?,
        There::Another => {
            return Err(format!(
                "{}: there is something in the way that this program did not put there",
                work.display()
            ));
        }
    }
    if half(to, &work) {
        back(to, &work)?;
    } else if is_dir(&work.join(OLD)) {
        rest(to, &work)?;
    }
    let failed = |path: &Path, e: io::Error| format!("{}: {e}", path.display());
    let (old, gone) = (work.join(OLD), work.join(GONE));
    // In one step: with some of them removed under their own name it would look half done again.
    remove(&gone)?;
    if is_dir(&old) {
        writes::rename_new(&old, &gone).map_err(|e| failed(&old, e))?;
    }
    remove(&gone)?;
    remove(&work.join(NEW))?;
    moment();
    // Last, so that a removal broken off is one to go on with.
    let about = work.join(ABOUT);
    writes::remove_file(&about).map_err(|e| failed(&about, e))?;
    moment();
    writes::remove_dir(&work).map_err(|e| failed(&work, e))?;
    Ok(true)
}

/// Removes the folder `dir` of the work, if it is there, with the files in it; no link in it is
/// followed.
fn remove(dir: &Path) -> Result<(), String> {
    let failed = |path: &Path, e: io::Error| format!("{}: {e}", path.display());
    let mut folders = vec![dir.to_path_buf()];
    // Each folder after those in it.
    let mut at = 0;
    while let Some(dir) = folders.get(at).cloned() {
        at += 1;
        if !is_dir(&dir) {
            continue;
        }
        for path in entries(&dir)? {
            if is_dir(&path) {
                folders.push(path);
            } else if is_file(&path) {
                moment();
                writes::remove_read_only(&path).map_err(|e| failed(&path, e))?;
            }
        }
    }
    for dir in folders.iter().rev().filter(|dir| is_dir(dir)) {
        moment();
        writes::remove_dir(dir).map_err(|e| failed(dir, e))?;
    }
    Ok(())
}

/// The new package, and the one that was there before it, if any: by the lists in the file of the work
/// in `work`, the new one's first. Each is found by its own first line: the words around them may be
/// another version's.
fn told(work: &Path) -> Result<(Package, Option<Package>), String> {
    let about = work.join(ABOUT);
    package::text(&about, MOST)
        .ok_or_else(|| "it does not read".to_owned())
        .and_then(|text| Package::listed_among(&text))
        .and_then(|lists| {
            let mut lists = lists.into_iter();
            let new = lists.next().ok_or("it has no list of a package")?;
            Ok((new, lists.next()))
        })
        .map_err(|why| {
            format!(
                "{}: {why}; a newer version of the program may read it",
                about.display()
            )
        })
}

/// Whether the update of the folder `to` in `work` was at moving files and came neither to its end nor
/// back. The folder of the old files is there from the first move on, and goes first after either.
fn half(to: &Path, work: &Path) -> bool {
    is_dir(&work.join(OLD)) && !done(to, work)
}

/// Whether the folder `to` has a whole version other than the one before the update: the last to move
/// was the list, so the new one is there and no longer here. No sign of it is one file that is missing,
/// which another program may have taken. Or an archive was unpacked over it, the new version's or a
/// third one's: then every file of the list that is there must be at its place.
fn done(to: &Path, work: &Path) -> bool {
    let (Ok(there), Ok((new, old))) = (Package::read(&to.join(FILES)), told(work)) else {
        return false;
    };
    let staged = is_file(&work.join(NEW).join(FILES));
    if old.as_ref() == Some(&there) {
        // The same version once more: its list is the new one only when the old one is out of the way.
        return there == new && !staged && is_file(&work.join(OLD).join(FILES));
    }
    (there == new && !staged) || there.files.iter().all(|name| is_file(&to.join(name)))
}

/// Whether the old version is at its place in the folder `to` again though the update in `work` came to
/// no end: its archive was unpacked over it, so every file moved out of the way has its like there.
fn mended(to: &Path, work: &Path) -> bool {
    let Ok((_, Some(old))) = told(work) else {
        return false;
    };
    let old_files = work.join(OLD);
    Package::read(&to.join(FILES)).as_ref() == Ok(&old)
        && old.files.iter().all(|name| {
            let (there, away) = (to.join(name), old_files.join(name));
            is_file(&there) && (!is_file(&away) || alike(&there, &away).unwrap_or(false))
        })
}

/// Moves to the old files in `work` what is left in the folder `to` of a version that an archive unpacked
/// over it by hand has replaced: files that only the old version has and the update did not move yet, and
/// those that only the new one has and it did.
fn rest(to: &Path, work: &Path) -> Result<(), String> {
    let (staged, old_files) = (work.join(NEW), work.join(OLD));
    // The update's own end leaves nothing: what has such a name now is the player's.
    if !is_file(&staged.join(FILES)) {
        return Ok(());
    }
    let (new, old) = told(work)?;
    let there = Package::read(&to.join(FILES))?;
    let olds = old.iter().flat_map(|old| &old.files);
    let news = (new.files.iter())
        .filter(|name| old.as_ref().is_none_or(|old| !old.names(name)))
        .filter(|name| !staged.join(name).exists());
    for name in olds.chain(news).filter(|name| !there.names(name)) {
        if is_file(&to.join(name)) && !old_files.join(name).exists() && free(to, name).is_ok() {
            step(to, &old_files, name)?;
        }
    }
    Ok(())
}

/// Moves every new file of the update in `work` back out of the folder `to`, and every old one back
/// to its place; then the old files' folder goes, and it is no [`half`] update any more.
fn back(to: &Path, work: &Path) -> Result<(), String> {
    let (new, old, gone) = (work.join(NEW), work.join(OLD), work.join(GONE));
    let (theirs, before) = told(work)?;
    // What an earlier try to do this moved out of an old file's place.
    remove(&gone)?;
    let is_old = |name: &str| {
        let (there, old) = (to.join(name), old.join(name));
        is_file(&old) && is_file(&there) && alike(&there, &old).unwrap_or(false)
    };
    for name in theirs.files {
        // At its place, and no longer here. It is the new one only if the old one is out of the way, or
        // there was none: else the new one is gone, and the old one was not moved yet.
        let news = old.join(&name).exists() || before.as_ref().is_none_or(|old| !old.names(&name));
        // Nor is it when the old version was unpacked over it.
        if !news || is_old(&name) {
            continue;
        }
        let moved = !new.join(&name).exists() && is_file(&to.join(&name));
        match free(to, &name) {
            Ok(()) if moved => drop(step(to, &new, &name)?),
            Err(why) if moved => return Err(why),
            Ok(()) => {}
            Err(_) => continue,
        }
        // A folder only the new package has, made for its file, moved or not: gone when it is empty.
        for dir in Path::new(&name).ancestors().skip(1) {
            if !dir.as_os_str().is_empty() {
                let _ = writes::remove_dir(&to.join(dir));
            }
        }
    }
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        for path in entries(&old.join(&folder))? {
            let name = folder.join(path.file_name().unwrap_or_default());
            let (there, shown) = (to.join(&name), name.to_string_lossy());
            if is_dir(&path) {
                folders.push(name);
                continue;
            }
            if is_old(&shown) {
                continue;
            }
            // Another build's, or a damaged one.
            if is_file(&there) {
                step(to, &gone, &shown)?;
            }
            if there.symlink_metadata().is_ok() {
                return Err(format!("{}: there is another", there.display()));
            }
            step(&old, to, &shown)?;
        }
    }
    // Only folders are left in it, and files that are at their places already.
    remove(&old)
}

/// Whether the file `path`, no link, is a program of this system: by how it begins, and on Windows by
/// its ending too.
fn is_program(path: &Path) -> bool {
    let (begins, named): (&[u8], bool) = if cfg!(windows) {
        let ending = path.extension();
        (b"MZ", ending.is_some_and(|e| e.eq_ignore_ascii_case("exe")))
    } else {
        (b"\x7fELF", true)
    };
    let mut first = vec![0; begins.len()];
    let read = |mut file: File| file.read_exact(&mut first);
    named && is_file(path) && File::open(path).and_then(read).is_ok() && first == begins
}

/// Whether a work of an update's lies in the folder `dir`.
pub(crate) fn is_there(dir: &Path) -> bool {
    look(&dir.join(WORK), ABOUT) == Ok(There::Ours)
}

/// The package that was in the folder `dir` before the update that was broken off there.
pub(crate) fn before(dir: &Path) -> Option<Package> {
    let told = is_there(dir).then(|| told(&dir.join(WORK)))?;
    told.ok()?.1
}

/// What a start says of an update broken off in its own folder `here`.
pub(crate) fn broken_off(here: &Path) -> String {
    format!(
        "{}: an update of this folder was broken off, so the program here is not whole. What is yours in \
         it (settings, saves) is untouched. Start the new version from the folder it was unpacked in and \
         choose Update again: it puts this right first",
        here.display()
    )
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::read_dir(dir)
        .and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect())
        .map_err(|e| format!("{}: {e}", dir.display()))
}

/// A start's look at what an update has left in this program's own folder `here`: what a finished one
/// did not remove is removed (told by nobody when it cannot be yet).
///
/// # Errors
/// The update did not come to its end, or is going on: the files here are of two versions.
pub fn left(here: &Path) -> Result<(), String> {
    let work = here.join(WORK);
    match look(&work, ABOUT) {
        Ok(There::Ours) => idle(&work, ABOUT)?,
        Ok(There::Empty) => {}
        _ => return Ok(()),
    }
    // Its archive unpacked over it by hand: nothing of the version that runs here now has to move.
    if half(here, &work) && !mended(here, &work) {
        return Err(broken_off(here));
    }
    let _ = clean(here);
    Ok(())
}

/// The folder a program is put in under the folder `chosen`: that one when it is empty, not there or
/// left by a try broken off, else a new one in it of the name of `from`, the folder it was unpacked in.
#[must_use]
pub fn place_in(chosen: &Path, from: &Path) -> PathBuf {
    let broken_off = is_there(chosen) && !chosen.join(FILES).exists();
    match (look(chosen, WORK), from.file_name()) {
        _ if broken_off => chosen.to_path_buf(),
        (Ok(There::Nothing | There::Empty), _) | (_, None) => chosen.to_path_buf(),
        (_, Some(name)) => chosen.join(name),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

    use crate::copy;
    use crate::install::tests::installation;
    use crate::package::tests::package;

    use super::*;

    /// What the player has in the old install beside the copy of the game.
    const OWN: [&str; 9] = [
        "notes.txt",
        "data/mine.toml",
        "data/gone/mine",
        "saves/Week one.GM1",
        "settings.toml",
        "keys.toml",
        "scores.toml",
        "install.txt",
        // Not kept here by the program, and the player's all the same.
        "accounts.txt",
    ];

    /// The files of the old package and of the new one, their programs and what every one has apart.
    const OLDS: [&str; 3] = ["LICENSE.txt", "data/gone/a.toml", "data/clients/b.toml"];
    const NEWS: [&str; 3] = ["NOTICES.txt", "data/clients/b.toml", "data/fresh/c.toml"];

    /// The program's file in the old package and in the new one: it has another name since.
    const OLD_PROGRAM: &str = "h3-client.exe";
    const PROGRAM: &str = "hommage.exe";

    thread_local! {
        /// The moments left until the machine stops; none: it does not.
        static STOPS: Cell<Option<u32>> = const { Cell::new(None) };
    }

    /// The test's end of [`super::moment`].
    pub(super) fn moment() {
        if let Some(left) = STOPS.get() {
            let left = left.checked_sub(1).unwrap_or_else(|| stop());
            STOPS.set(Some(left));
        }
    }

    /// `done` with the machine stopped at its moment `at`: none when it was stopped.
    fn stopping<T>(at: u32, done: impl FnOnce() -> T) -> Option<T> {
        STOPS.set(Some(at));
        let done = catch_unwind(AssertUnwindSafe(done));
        STOPS.set(None);
        done.ok()
    }

    /// The machine stops: nothing after it is done, and nothing is printed of it.
    fn stop() -> ! {
        resume_unwind(Box::new("stopped"))
    }

    /// A scratch folder with an old install in `old`, its copy of the game and the player's own files
    /// in it, a new package in `new`.
    fn scratch(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        scratch_of(name, PROGRAM)
    }

    /// The same with the new package's program called `program`.
    fn scratch_of(name: &str, program: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("h3-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new) = (root.join("old"), root.join("new"));
        package(&old, "0.1.0", OLD_PROGRAM, &OLDS);
        installation(&old.join(copy::FOLDER));
        for own in OWN {
            let file = old.join(own);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "mine").unwrap();
        }
        package(&new, "0.2.0", program, &NEWS);
        (root, old, new)
    }

    type Tree = BTreeMap<PathBuf, Option<Vec<u8>>>;

    /// Each path under `dir`, a file's with its content; links not followed.
    fn tree(dir: &Path) -> Tree {
        let mut found = BTreeMap::new();
        let mut folders = vec![dir.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for path in entries(&folder).unwrap() {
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

    /// Whether the folder `old` is as it was `before` or as it is `after` the update: what differs from
    /// both.
    fn one_of(old: &Path, before: &Tree, after: &Tree) -> Result<(), Vec<PathBuf>> {
        let there = tree(old);
        let differs = |from: &Tree| -> Vec<PathBuf> {
            let names = there.keys().chain(from.keys());
            names
                .filter(|name| there.get(*name) != from.get(*name))
                .cloned()
                .collect()
        };
        match (differs(before), differs(after)) {
            (same, _) | (_, same) if same.is_empty() => Ok(()),
            (before, after) => Err(before
                .into_iter()
                .chain([PathBuf::from("//")])
                .chain(after)
                .collect()),
        }
    }

    /// What `before` says stands in the way of one file.
    fn failing(at: &str) -> impl FnMut(&str) -> Result<(), String> + '_ {
        move |name| {
            if name == at {
                Err(format!("{name}: a fault"))
            } else {
                Ok(())
            }
        }
    }

    /// The update `update` stopped, as by the machine, before the file `at` goes to its place.
    fn stopped(update: &Update, at: &str) {
        let done = catch_unwind(AssertUnwindSafe(|| {
            update.make_with(&mut |name| if name == at { stop() } else { Ok(()) })
        }));
        assert!(done.is_err());
    }

    /// E22 M4 T8, the review's 2: the update was asked for anew, by a new start, and refused, as the
    /// program or its list was on the way; the folder was even called one to delete.
    #[test]
    fn an_update_stopped_at_any_moment_goes_on_at_a_new_start() {
        for program in [PROGRAM, OLD_PROGRAM] {
            let (root, old, new) = scratch_of("moments", program);
            let before = tree(&old);
            Update::of(&new, &old).unwrap().make().unwrap();
            let after = tree(&old);
            let mut stops = 0;
            loop {
                let (_, old, new) = scratch_of("moments", program);
                let update = Update::of(&new, &old).unwrap();
                let made = stopping(stops, || update.make());
                if made.is_some() {
                    assert_eq!(made, Some(Ok(None)));
                    break;
                }
                // A start of the program there says so, or has nothing to say: it is whole.
                let at_its_start = package::last(&root.join("nobody"), &new);
                assert_eq!(at_its_start, None);
                match left(&old) {
                    Ok(()) => assert_eq!(one_of(&old, &before, &after), Ok(()), "{stops}"),
                    Err(told) => assert!(told.contains("broken off"), "{stops}: {told}"),
                }
                // Proposed all the same.
                let own = root.join("own");
                fs::create_dir_all(&own).unwrap();
                package::list(&own, &old).unwrap();
                assert!(package::last(&own, &new).is_some(), "{stops}");
                // The next try stopped too, at a moment of its own.
                let again = stopping(stops % 7, || Update::of(&new, &old).map(drop));
                assert!(again.is_none_or(|again| again == Ok(())), "{stops}");
                let update = Update::of(&new, &old);
                let update = update.unwrap_or_else(|why| panic!("{stops}: {why}"));
                assert_eq!(one_of(&old, &before, &after), Ok(()), "{stops}");
                assert_eq!(update.make(), Ok(None), "{stops}");
                assert_eq!(tree(&old), after, "{stops}");
                stops += 1;
            }
            assert!(stops > 40, "{stops}");
            fs::remove_dir_all(&root).unwrap();
        }
    }

    /// The archive unpacked in `from` once more unpacked over the folder `to`.
    fn unpack(from: &Path, to: &Path) {
        for (name, bytes) in tree(from) {
            match bytes {
                Some(bytes) => {
                    fs::create_dir_all(to.join(&name).parent().unwrap()).unwrap();
                    fs::write(to.join(&name), bytes).unwrap();
                }
                None => fs::create_dir_all(to.join(&name)).unwrap(),
            }
        }
    }

    /// The second review's A: an archive unpacked over an update broken off, the old version's or the
    /// new one's, is a player's own way to mend it. The start refused it all the same, and every later
    /// update found "another" file in an old one's place.
    #[test]
    fn an_archive_unpacked_over_a_broken_off_update_mends_it() {
        let archives =
            std::env::temp_dir().join(format!("h3-update-archives-{}", std::process::id()));
        let _ = fs::remove_dir_all(&archives);
        for program in [PROGRAM, OLD_PROGRAM] {
            let [older, newer, third] = ["older", "newer", "third"].map(|name| archives.join(name));
            package(&older, "0.1.0", OLD_PROGRAM, &OLDS);
            package(&newer, "0.2.0", program, &NEWS);
            package(
                &third,
                "0.1.5",
                OLD_PROGRAM,
                &["LICENSE.txt", "data/third.toml"],
            );
            let (root, old, new) = scratch_of("by-hand", program);
            let before = tree(&old);
            Update::of(&new, &old).unwrap().make().unwrap();
            let after = tree(&old);
            let (mut stops, mut halves) = (0, 0);
            'moments: loop {
                for (n, (archive, whole)) in (0..).zip([
                    (&older, Some(&before)),
                    (&newer, Some(&after)),
                    (&third, None),
                ]) {
                    let shown = format!("{program}, {stops}, {}", archive.display());
                    let (_, old, new) = scratch_of("by-hand", program);
                    let update = Update::of(&new, &old).unwrap();
                    if stopping(stops, || update.make()).is_some() {
                        break 'moments;
                    }
                    let half = half(&old, &old.join(WORK));
                    halves += u32::from(half);
                    if whole.is_none() && !half {
                        // A third version unpacked over a whole install: what is left of the one
                        // before is in no list then, as without any update.
                        continue;
                    }
                    unpack(archive, &old);
                    // By the start of the program there, or by the next update alone.
                    if (stops + n) % 2 == 0 {
                        assert_eq!(left(&old), Ok(()), "{shown}");
                        assert!(!is_there(&old), "{shown}");
                        let there = tree(&old);
                        for (name, bytes) in tree(archive) {
                            assert_eq!(there.get(&name), Some(&bytes), "{shown}");
                        }
                        // With nothing of the other version beside it.
                        if let Some(whole) = whole.filter(|_| half) {
                            assert_eq!(&there, whole, "{shown}");
                        }
                    }
                    let update =
                        Update::of(&new, &old).unwrap_or_else(|why| panic!("{shown}: {why}"));
                    assert_eq!(update.make(), Ok(None), "{shown}");
                    let there = tree(&old);
                    for (name, bytes) in &after {
                        assert_eq!(there.get(name), Some(bytes), "{shown}");
                    }
                }
                // The second time around each kind of moment is enough.
                stops += if program == PROGRAM { 1 } else { 5 };
            }
            assert!(halves > 15, "{halves}");
            fs::remove_dir_all(&root).unwrap();
            fs::remove_dir_all(&archives).unwrap();
        }
    }

    /// Another file than the old one in its place: the old one comes back.
    #[test]
    fn a_file_put_in_an_old_one_s_place_gives_way() {
        for at in ["README.txt", "data/packs/base/core.toml", FILES] {
            let (root, old, new) = scratch("place");
            let before = tree(&old);
            stopped(&Update::of(&new, &old).unwrap(), at);
            assert!(old.join(WORK).join(OLD).join(at).is_file());
            fs::write(old.join(at), "another build's").unwrap();
            assert!(left(&old).unwrap_err().contains("broken off"));
            // Stopped while it is put back, and another put there once more.
            for stops in 0.. {
                if stopping(stops, || back(&old, &old.join(WORK))).is_some() {
                    break;
                }
                if old.join(WORK).join(OLD).join(at).is_file() && stops % 5 == 0 {
                    fs::write(old.join(at), "a third one").unwrap();
                }
            }
            Update::of(&new, &old).unwrap();
            assert_eq!(tree(&old), before, "{at}");
            fs::remove_dir_all(&root).unwrap();
        }
    }

    /// The program that runs just now may be one of those the archive put there: Windows removes no file
    /// that is open.
    #[cfg(unix)]
    #[test]
    fn a_file_that_is_the_old_one_again_is_not_touched() {
        use std::os::unix::fs::MetadataExt as _;
        for program in [PROGRAM, OLD_PROGRAM] {
            let (root, old, new) = scratch_of("untouched", program);
            let before = tree(&old);
            stopped(&Update::of(&new, &old).unwrap(), FILES);
            let place = |name: &str| old.join(name);
            let names = [OLD_PROGRAM, "README.txt"];
            for name in names {
                fs::copy(old.join(WORK).join(OLD).join(name), place(name)).unwrap();
            }
            let files = || names.map(|name| place(name).metadata().unwrap().ino());
            let there = files();
            assert_eq!(clean(&old), Ok(true));
            assert_eq!(files(), there, "{program}");
            assert_eq!(tree(&old), before);
            fs::remove_dir_all(&root).unwrap();
        }
    }

    /// The second review's D: the lists were found behind a sentence that no version could ever have
    /// changed. What stands here is what 0.1.0 and any later version write: not to be changed with the
    /// program's constants.
    #[test]
    fn a_work_left_by_another_version_is_read_by_its_lists_alone() {
        let list = |version: &str, more: &str| {
            format!(
                "The files of a package of an unofficial rules engine for Heroes III, form 1\n\
                 version {version}\ntarget x86_64-test\nprogram hommage\nfile FILES.txt\n\
                 file hommage\nfile {more}\n"
            )
        };
        let (new, old) = (list("0.3.0", "new.txt"), list("0.2.0", "old.txt"));
        for text in [
            format!("Other words, in lines of their own.\r\nMore.\r\n\r\n{new}\n{old}"),
            format!("{new}\nWords between them.\nversion 9\n\n{old}\nAnd after them.\n"),
            format!("{new}\n\n{old}\n\n").replace('\n', "\r\n"),
        ] {
            let (root, _, _) = scratch("words");
            let dir = root.join("install");
            let work = dir.join("update.part");
            for (file, holds) in [
                ("update.part/about-this-update.txt", text.as_str()),
                ("update.part/new/hommage", "0.3.0"),
                ("update.part/new/FILES.txt", &new),
                ("update.part/old/old.txt", "0.2.0"),
                ("FILES.txt", &old),
                ("hommage", "0.2.0"),
                ("new.txt", "0.3.0"),
            ] {
                let file = dir.join(file);
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                fs::write(file, holds).unwrap();
            }
            assert_eq!(
                before(&dir).map(|old| old.named()),
                Some("0.2.0".to_owned())
            );
            assert!(left(&dir).unwrap_err().contains("broken off"));
            assert_eq!(clean(&dir), Ok(true), "{text}");
            assert!(!work.exists());
            let names: Vec<PathBuf> = tree(&dir).into_keys().collect();
            assert_eq!(
                names,
                ["FILES.txt", "hommage", "old.txt"].map(PathBuf::from)
            );
            assert_eq!(fs::read_to_string(dir.join("hommage")).unwrap(), "0.2.0");
            fs::remove_dir_all(&root).unwrap();
        }
        // None in it, or one of a later form: told, and nothing touched.
        let (root, old, new) = scratch("words");
        stopped(&Update::of(&new, &old).unwrap(), "README.txt");
        let about = old.join(WORK).join(ABOUT);
        for text in [
            "Nothing.",
            &list("0.3.0", "new.txt").replace("form 1", "form 2"),
        ] {
            fs::write(&about, text).unwrap();
            let before = tree(&old);
            let why = Update::of(&new, &old).unwrap_err();
            assert!(why.contains("a newer version"), "{why}");
            assert_eq!(tree(&old), before);
        }
        fs::remove_dir_all(&root).unwrap();
    }

    /// Set for this test's own program when the test of a running one starts it.
    const RUNS: &str = "H3_UPDATE_TEST";

    #[test]
    fn a_program_that_waits() {
        // An adapter's ambient input.
        if std::env::var_os(RUNS).is_some() {
            println!("runs");
            let _ = io::stdin().read_to_string(&mut String::new());
        }
    }

    /// The second review's E: a program of another name stayed as the old version, with the new one's
    /// data beside it, and nobody said so.
    #[test]
    fn a_program_of_another_name_is_told_and_stops_the_update_while_it_runs() {
        use std::process::{Command, Stdio};
        for program in [PROGRAM, OLD_PROGRAM] {
            let (root, old, new) = scratch_of("renamed", program);
            let update = Update::of(&new, &old).unwrap();
            assert_eq!(update.renamed(), None);
            let play = old.join("My Heroes.exe");
            // This test's own program, which is one to the system.
            fs::remove_file(old.join(OLD_PROGRAM)).unwrap();
            let (told, strays) = update.renamed().unwrap();
            assert!(
                told.contains("was not there") && !told.contains('?'),
                "{told}"
            );
            assert!(strays.is_empty());
            fs::copy(std::env::current_exe().unwrap(), &play).unwrap();
            let (told, strays) = update.renamed().unwrap();
            for word in [
                OLD_PROGRAM,
                "(My Heroes.exe?)",
                "still the old version",
                &format!("from now on start {program}"),
            ] {
                assert!(told.contains(word), "{word}: {told}");
            }
            assert_eq!(strays, std::slice::from_ref(&play));

            let mut runs = Command::new(&play)
                .args([
                    "--exact",
                    "--nocapture",
                    "update::tests::a_program_that_waits",
                ])
                .env(RUNS, "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut said = io::BufReader::new(runs.stdout.take().unwrap());
            let mut line = String::new();
            while !line.contains("runs\n") {
                line.clear();
                assert!(io::BufRead::read_line(&mut said, &mut line).unwrap() > 0);
            }
            let before = tree(&old);
            let why = update.make().unwrap_err();
            assert!(
                why.contains("My Heroes.exe") && why.contains("runs just now"),
                "{why}"
            );
            assert_eq!(tree(&old), before);
            drop(runs.stdin.take());
            assert!(runs.wait().unwrap().success());

            assert_eq!(update.make(), Ok(None));
            assert!(play.is_file() && old.join(program).is_file());
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn a_new_folder_begun_and_stopped_is_taken_up_again() {
        let (root, _, new) = scratch("begun");
        let place = root.join("place");
        for stops in 0.. {
            let into = Update::into_new(&new, &place).unwrap();
            if stopping(stops, || into.make()).is_some() {
                break;
            }
            let whole = place.join(FILES).exists();
            assert_eq!(package::here_in(&place).is_ok(), whole || !is_there(&place));
            if whole {
                // The list was the last: a start there removes the rest.
                assert_eq!(left(&place), Ok(()), "{stops}");
                assert_eq!(tree(&place), tree(&new), "{stops}");
                fs::remove_dir_all(&place).unwrap();
            } else {
                assert_eq!(place_in(&place, &new), place, "{stops}");
            }
        }
        assert_eq!(tree(&place), tree(&new));
        fs::remove_dir_all(&root).unwrap();
    }

    /// The review's 3: a virus scanner takes a file away while the update is made. It said that all went
    /// well without the program there, or took the old program for the new one and removed it.
    #[test]
    fn a_file_taken_away_meanwhile_is_an_error_and_no_old_file_is_lost() {
        for program in [PROGRAM, OLD_PROGRAM] {
            let (root, _, _) = scratch_of("taken", program);
            let files = {
                let (_, old, new) = scratch_of("taken", program);
                Update::of(&new, &old).unwrap().files
            };
            // One that only the new version has, one that both have, the program, the list.
            let some = ["NOTICES.txt", "data/clients/b.toml", program, FILES];
            let some = || {
                files
                    .iter()
                    .enumerate()
                    .filter(|(_, name)| some.contains(&&***name))
            };
            for (now, at) in some() {
                for (its, victim) in some() {
                    let (_, old, new) = scratch_of("taken", program);
                    let before = tree(&old);
                    let update = Update::of(&new, &old).unwrap();
                    let shown = format!("{program}: {victim} at {at}");
                    // From where it is just then: among the staged, or at its place.
                    let from = if its < now {
                        old.clone()
                    } else {
                        old.join(WORK).join(NEW)
                    };
                    let done = update.make_with(&mut |name| {
                        if name == at {
                            fs::remove_file(from.join(victim)).unwrap();
                        }
                        Ok(())
                    });
                    let why = done.expect_err(&shown);
                    assert!(
                        why.contains("taken it away") && why.contains(victim),
                        "{why}"
                    );
                    assert!(!why.contains("not whole"), "{why}");
                    assert_eq!(tree(&old), before, "{shown}");
                    // The next try goes through.
                    assert_eq!(Update::of(&new, &old).unwrap().make(), Ok(None), "{shown}");

                    // Gone before its turn, and the update fails at another: the old one, still at its
                    // place, is not the new one.
                    let (_, old, new) = scratch_of("taken", program);
                    let staged = old.join(WORK).join(NEW).join(victim);
                    let done = Update::of(&new, &old).unwrap().make_with(&mut |name| {
                        if name == at && its >= now {
                            fs::remove_file(&staged).unwrap();
                        }
                        failing(at)(name)
                    });
                    assert_eq!(done, Err(format!("{at}: a fault")), "{shown}");
                    assert_eq!(tree(&old), before, "{shown}");

                    // An old file, moved out of the way, and the update fails: it is told as lost.
                    let (_, old, new) = scratch_of("taken", program);
                    let update = Update::of(&new, &old).unwrap();
                    let kept = old.join(WORK).join(OLD).join(victim);
                    let mut lost = false;
                    let why = update
                        .make_with(&mut |name| {
                            lost |= name == at && fs::remove_file(&kept).is_ok();
                            failing(at)(name)
                        })
                        .unwrap_err();
                    assert_eq!(why.contains("not whole"), lost, "{shown}: {why}");
                    let there = tree(&old);
                    for (name, content) in &before {
                        if lost && name == Path::new(victim) {
                            assert!(why.contains(victim), "{shown}: {why}");
                        } else {
                            assert_eq!(there.get(name), Some(content), "{shown}");
                        }
                    }
                    // And that is no reason to refuse the next try.
                    if victim != FILES {
                        assert_eq!(Update::of(&new, &old).unwrap().make(), Ok(None), "{shown}");
                    }
                }
            }
            fs::remove_dir_all(&root).unwrap();
        }
    }

    /// The review's 10: a file of the player's with the name of one that only the new version has.
    #[test]
    fn a_file_of_the_player_s_in_the_place_of_a_new_one_stops_it() {
        let (root, old, new) = scratch("theirs");
        for name in ["NOTICES.txt", "data/fresh/c.toml", PROGRAM] {
            let place = old.join(name);
            fs::create_dir_all(place.parent().unwrap()).unwrap();
            fs::write(&place, "mine").unwrap();
            let before = tree(&old);
            let why = Update::of(&new, &old).unwrap().make().unwrap_err();
            assert!(
                why.starts_with(&place.display().to_string())
                    && why.contains("is not the program's"),
                "{why}"
            );
            assert_eq!(tree(&old), before);
            fs::remove_file(&place).unwrap();
        }
        // The program itself may be gone: the update brings it back.
        fs::remove_file(old.join(OLD_PROGRAM)).unwrap();
        assert_eq!(Update::of(&new, &old).unwrap().make(), Ok(None));
        assert!(old.join(PROGRAM).is_file());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_machine_stopped_while_it_is_put_back_loses_no_old_file() {
        let (root, old, new) = scratch("twice");
        let before = tree(&old);
        let update = Update::of(&new, &old).unwrap();
        stopped(&update, FILES);
        let work = old.join(WORK);
        assert!(half(&old, &work));
        back(&old, &work).unwrap();
        // The old files are at their places, and part of the new ones is removed: stopped here.
        assert!(!half(&old, &work));
        for name in ["data/clients/b.toml", "NOTICES.txt"] {
            fs::remove_file(work.join(NEW).join(name)).unwrap();
        }
        assert_eq!(clean(&old), Ok(true));
        assert_eq!(tree(&old), before);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_update_replaces_the_program_s_files_and_no_other() {
        let (root, old, new) = scratch("replaces");
        const GONE: [&str; 3] = ["LICENSE.txt", "data/gone/a.toml", OLD_PROGRAM];
        let (before, from) = (tree(&old), tree(&new));
        let update = Update::of(&new, &old).unwrap();
        assert_eq!(update.there(), Ordering::Less);
        #[cfg(unix)]
        {
            let by_the_way = Update::of(&new, &new.join("../old")).unwrap();
            assert_eq!(by_the_way.folder(), old.canonicalize().unwrap());
        }
        assert_eq!(update.make(), Ok(None));
        assert_eq!(tree(&new), from);
        let after = tree(&old);
        let files = &update.new.files;
        for name in files {
            assert_eq!(after[Path::new(name)], from[Path::new(name)], "{name}");
        }
        for gone in GONE {
            assert!(!after.contains_key(Path::new(gone)), "{gone}");
        }
        // Every other path as it was: the copy, the player's files, their folders.
        let program = |name: &&PathBuf| {
            files.iter().any(|f| name.as_path() == Path::new(f))
                || GONE.iter().any(|f| name.as_path() == Path::new(f))
        };
        for (name, content) in before.iter().filter(|(name, _)| !program(name)) {
            assert_eq!(&after[name], content, "{}", name.display());
        }
        assert_eq!(install::check(&old.join(copy::FOLDER)), Ok(()));
        for own in OWN {
            assert_eq!(
                after[Path::new(own)].as_deref(),
                Some(&b"mine"[..]),
                "{own}"
            );
        }
        for name in after.keys().filter(|name| !before.contains_key(*name)) {
            let fresh = [PROGRAM, "NOTICES.txt", "data/fresh", "data/fresh/c.toml"];
            assert!(
                fresh.iter().any(|f| name == Path::new(f)),
                "{}",
                name.display()
            );
        }
        assert_eq!(left(&old), Ok(()));
        // The same version there now, then an older one over it: told, by whoever asks first.
        assert_eq!(Update::of(&new, &old).unwrap().there(), Ordering::Equal);
        package(&new, "0.1.9", PROGRAM, &[]);
        assert_eq!(Update::of(&new, &old).unwrap().there(), Ordering::Greater);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_program_can_be_started_after_it() {
        use std::os::unix::fs::PermissionsExt as _;
        let (root, old, new) = scratch("mode");
        fs::set_permissions(new.join(PROGRAM), fs::Permissions::from_mode(0o755)).unwrap();
        Update::of(&new, &old).unwrap().make().unwrap();
        let mode = |name: &str| old.join(name).metadata().unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(PROGRAM), 0o755);
        assert_eq!(mode("README.txt") & 0o111, 0);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_package_before_the_list_is_refused_with_the_way_out() {
        let (root, old, new) = scratch("before");
        fs::remove_file(old.join(FILES)).unwrap();
        let before = tree(&old);
        let why = Update::of(&new, &old).unwrap_err();
        assert!(why.contains("Make a new install"), "{why}");
        assert_eq!(tree(&old), before);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_fault_at_any_file_puts_everything_back() {
        let (root, old, new) = scratch("fault");
        let before = tree(&old);
        let update = Update::of(&new, &old).unwrap();
        for at in &update.files {
            let why = update.make_with(&mut failing(at)).unwrap_err();
            assert_eq!(why, format!("{at}: a fault"));
            assert_eq!(tree(&old), before, "{at}");
        }
        // Into a new folder: it goes again.
        let place = root.join("place");
        let into = Update::into_new(&new, &place).unwrap();
        into.make_with(&mut failing("README.txt")).unwrap_err();
        assert!(!place.exists());
        assert_eq!(into.make(), Ok(None));
        assert_eq!(tree(&place), tree(&new));
        assert!(Update::into_new(&new, &place).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_update_broken_off_is_told_and_put_right_by_the_next() {
        let (root, old, new) = scratch("broken");
        let before = tree(&old);
        let update = Update::of(&new, &old).unwrap();
        for at in update.files.clone() {
            stopped(&update, &at);
            let told = left(&old).unwrap_err();
            assert!(told.contains("broken off"), "{at}: {told}");
            assert_eq!(clean(&old), Ok(true), "{at}");
            assert_eq!(tree(&old), before, "{at}");
            // With nothing of the kind there the look is silent.
            assert_eq!(left(&old), Ok(()));
        }
        // The next try goes through, whatever the one before has left.
        stopped(&update, FILES);
        assert_eq!(update.make(), Ok(None));
        assert_eq!(Package::at(&old).unwrap().version, [0, 2, 0]);
        // Copying alone was done: nothing to put back. All moved: what is old goes.
        let work = old.join(WORK);
        let again = Update::of(&new, &old).unwrap();
        let done = tree(&old);
        drop(again.begin(&work).unwrap());
        again.stage(&work).unwrap();
        assert_eq!(left(&old), Ok(()));
        assert_eq!(tree(&old), done);
        drop(again.begin(&work).unwrap());
        again.stage(&work).unwrap();
        again.swap(&work, &mut |_| Ok(()), &mut Vec::new()).unwrap();
        assert!(work.join(OLD).join(PROGRAM).is_file());
        assert_eq!(left(&old), Ok(()));
        assert_eq!(tree(&old), done);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn two_starts_do_not_update_one_folder_at_once() {
        let (root, old, new) = scratch("two");
        let update = Update::of(&new, &old).unwrap();
        let mut asked = 0;
        let done = update.make_with(&mut |_| {
            asked += 1;
            let second = update.make().unwrap_err();
            assert!(second.contains("at work there now"), "{second}");
            assert!(left(&old).unwrap_err().contains("at work there now"));
            Ok(())
        });
        assert_eq!(done, Ok(None));
        assert_eq!(asked, update.files.len());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn heroes_iii_itself_and_what_is_no_install_are_refused() {
        let (root, old, new) = scratch("refused");
        let game = root.join("HoMM 3 Complete");
        installation(&game);
        // The program unpacked into it too.
        package(&game, "0.1.0", PROGRAM, &[]);
        package(&game.join("hommage"), "0.1.0", PROGRAM, &[]);
        let before = tree(&root);
        for dir in [
            &game,
            &game.join("Data"),
            &game.join("hommage"),
            &old.join(copy::FOLDER),
        ] {
            let why = Update::of(&new, dir).unwrap_err();
            assert!(why.contains("Heroes III itself"), "{why}");
            assert!(Update::into_new(&new, &dir.join("sub")).is_err());
        }
        #[cfg(unix)]
        {
            let link = root.join("link");
            std::os::unix::fs::symlink(game.join("hommage"), &link).unwrap();
            let why = Update::of(&new, &link).unwrap_err();
            assert!(why.contains("Heroes III itself"), "{why}");
            fs::remove_file(&link).unwrap();
        }
        for (dir, why) in [
            (new.clone(), "own folder"),
            (new.join("../new"), "own folder"),
            (root.join("nowhere"), "no install of this program"),
            (root.clone(), "no install of this program"),
            (old.join("data"), "no install of this program"),
        ] {
            let told = Update::of(&new, &dir).unwrap_err();
            assert!(told.contains(why), "{told}");
        }
        assert_eq!(tree(&root), before);
        // For another system; a new package that is not whole, or has no list.
        let list = fs::read_to_string(old.join(FILES)).unwrap();
        fs::write(old.join(FILES), list.replace("-test", "-other")).unwrap();
        assert!(
            Update::of(&new, &old)
                .unwrap_err()
                .contains("another system")
        );
        fs::write(old.join(FILES), list).unwrap();
        fs::remove_file(new.join("data/fresh/c.toml")).unwrap();
        assert!(Update::of(&new, &old).unwrap_err().contains("not whole"));
        fs::remove_file(new.join(FILES)).unwrap();
        assert!(Update::of(&new, &old).unwrap_err().contains(FILES));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_hostile_list_moves_and_removes_nothing() {
        let (root, old, new) = scratch("hostile");
        fs::write(root.join("precious"), "x").unwrap();
        let list = fs::read_to_string(old.join(FILES)).unwrap();
        for name in [
            "../precious",
            "game/Data/H3bitmap.lod",
            "saves/a.GM1",
            "settings.toml",
            "/etc/passwd",
        ] {
            fs::write(old.join(FILES), format!("{list}file {name}\n")).unwrap();
            let before = tree(&root);
            assert!(
                Update::of(&new, &old)
                    .unwrap_err()
                    .contains("names no file")
            );
            assert_eq!(tree(&root), before);
        }
        fs::write(old.join(FILES), &list).unwrap();
        let list = fs::read_to_string(new.join(FILES)).unwrap();
        fs::write(new.join(FILES), format!("{list}file ../precious\n")).unwrap();
        assert!(Update::of(&new, &old).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_place_of_a_file_or_folder_stops_it() {
        use std::os::unix::fs::symlink;
        let (root, old, new) = scratch("links");
        let away = root.join("away");
        fs::create_dir_all(away.join("clients")).unwrap();
        fs::write(away.join("README.txt"), "x").unwrap();
        let update = Update::of(&new, &old).unwrap();
        // A file of it a link, a folder of it one, a folder in a file's place.
        let kept = old.join("kept");
        for (name, link) in [("README.txt", true), ("data", true), ("NOTICES.txt", false)] {
            let place = old.join(name);
            let was = place.exists();
            if was {
                fs::rename(&place, &kept).unwrap();
            }
            if link {
                symlink(away.join(if name == "data" { "" } else { name }), &place).unwrap();
            } else {
                fs::create_dir(&place).unwrap();
            }
            let before = tree(&root);
            let why = update.make().unwrap_err();
            assert!(why.contains("left as it is"), "{why}");
            assert_eq!(tree(&root), before, "{name}");
            if link {
                fs::remove_file(&place).unwrap();
            } else {
                fs::remove_dir(&place).unwrap();
            }
            if was {
                fs::rename(&kept, &place).unwrap();
            }
        }
        // The folder of the work one, or somebody else's.
        symlink(&away, old.join(WORK)).unwrap();
        assert!(update.make().unwrap_err().contains("in the way"));
        fs::remove_file(old.join(WORK)).unwrap();
        fs::create_dir(old.join(WORK)).unwrap();
        fs::write(old.join(WORK).join("x"), "x").unwrap();
        assert!(update.make().unwrap_err().contains("in the way"));
        assert_eq!(left(&old), Ok(()));
        assert!(old.join(WORK).join("x").is_file());
        assert_eq!(tree(&away).len(), 2);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_new_folder_is_the_one_chosen_or_one_in_it() {
        let (root, _, new) = scratch("place");
        let empty = root.join("empty");
        assert_eq!(place_in(&empty, &new), empty);
        fs::create_dir(&empty).unwrap();
        assert_eq!(place_in(&empty, &new), empty);
        assert_eq!(
            place_in(&root, &root.join("a/hommage-client-0.2.0")),
            root.join("hommage-client-0.2.0")
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
