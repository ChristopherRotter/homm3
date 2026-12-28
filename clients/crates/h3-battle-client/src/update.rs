//! An older install of this program replaced by the package the program runs from (E22 M4 T8; the
//! user, 2026-12-28), or that package put into a new folder. It never is about the original game:
//! a folder in an installation of Heroes III is refused as every write there is.
//!
//! - **What is touched** in the install's folder: the files the new package's list names
//!   ([`crate::package`]) are replaced, those the old package's list names and the new one's does not
//!   are removed; so a program that is called otherwise now takes the old one's place. The copy of the
//!   game's files ([`crate::copy`]) and whatever else lies there stay. Where a link, or a folder, has
//!   the place of one of those files, nothing is done.
//! - **How** ([`Update::make`]): in the folder [`WORK`] in it. First every new file is copied there,
//!   read back and compared (`new`); then, one by one, the old file moves to `old` and the new one to
//!   its place; the list of the files moves last. Until that last step everything can go back by
//!   moving, and does when a step fails. After it the old files are removed.
//! - **One broken off** (the machine stopped) is known by that folder at the next try, which puts
//!   the old files back first, or removes what a finished one left ([`left`] is the start's look at
//!   it). A start that is still at work holds it locked.
//! - **A program that runs** is locked by the system: told before anything is moved.

use std::cmp::Ordering;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::package::{self, FILES, Package, same};
use crate::work::{There, begin, copied, idle, is_dir, is_file, look};
use crate::{install, writes};

/// The folder of the work, in the install's.
pub const WORK: &str = "update.part";

/// The file in it that says what it is.
const ABOUT: &str = "about-this-update.txt";

/// Its text.
const TEXT: &str = "The program makes this folder while it is updated, and removes it again. If \
                    it is still here, start the new version once more and choose Update.\r\n";

/// The new files until each is at its place, and the old ones after that.
const NEW: &str = "new";
const OLD: &str = "old";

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
    /// reason.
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
    /// There is something, it is in an installation of the original's, or `from` is not whole.
    pub fn into_new(from: &Path, to: &Path) -> Result<Self, String> {
        let to = std::path::absolute(to).map_err(|e| format!("{}: {e}", to.display()))?;
        writes::guard(&to)?;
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

    /// How the version there compares with the new one: [`Ordering::Less`] is an older one, all a
    /// new folder has.
    #[must_use]
    pub fn there(&self) -> Ordering {
        (self.old.as_ref()).map_or(Ordering::Less, |old| old.version.cmp(&self.new.version))
    }

    /// The files of the old package that the new one has no more.
    fn gone(&self) -> impl Iterator<Item = &String> {
        let old = self.old.iter().flat_map(|old| &old.files);
        old.filter(|name| {
            let has = |new: &String| new.eq_ignore_ascii_case(name.as_str());
            !self.files.iter().any(has)
        })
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
        if let Some(old) = &self.old {
            let exe = self.to.join(&old.program);
            if writes::runs(&exe).map_err(|e| format!("{}: {e}", exe.display()))? {
                return Err(format!(
                    "{}: this program runs just now: close it first",
                    exe.display()
                ));
            }
        }
        for name in self.files.iter().chain(self.gone()) {
            free(&self.to, name)?;
        }
        let work = self.to.join(WORK);
        let held = begin(&work, ABOUT, TEXT).map_err(|e| format!("{}: {e}", work.display()))?;
        let done = self.stage(&work).and_then(|()| self.swap(&work, before));
        // Windows removes no file that is open.
        drop(held);
        match done {
            Ok(()) => Ok(clean(&self.to).err().map(|left| {
                format!("the update is done, but its old files are not all removed: {left}")
            })),
            Err(why) => match clean(&self.to) {
                Ok(_) => Err(why),
                Err(left) => Err(format!("{why}\nand it is not all put back: {left}")),
            },
        }
    }

    /// Copies the new files into `work`, the list first: by it an update broken off is put back.
    fn stage(&self, work: &Path) -> Result<(), String> {
        for name in self.files.iter().rev() {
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

    /// Moves each old file out of the way and each new one to its place, the list last.
    fn swap(&self, work: &Path, before: Before<'_>) -> Result<(), String> {
        let (new, old) = (work.join(NEW), work.join(OLD));
        writes::create_dir_all(&old).map_err(|e| format!("{}: {e}", old.display()))?;
        for name in self.gone() {
            step(&self.to, &old, name)?;
        }
        for name in &self.files {
            step(&self.to, &old, name)?;
            before(name)?;
            step(&new, &self.to, name)?;
        }
        Ok(())
    }
}

/// Moves the file `name` from the folder `from` to the folder `to`, when it is there.
fn step(from: &Path, to: &Path, name: &str) -> Result<(), String> {
    let (from, to) = (from.join(name), to.join(name));
    if from.symlink_metadata().is_err() {
        return Ok(());
    }
    folder_of(&to)?;
    writes::rename_new(&from, &to).map_err(|e| format!("{}: {e}", from.display()))
}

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
        There::Nothing | There::Empty => return Ok(false),
        There::Ours => idle(&work, ABOUT)?,
        There::Another => {
            return Err(format!(
                "{}: there is something in the way that this program did not put there",
                work.display()
            ));
        }
    }
    if half(&work) {
        back(to, &work)?;
    }
    let mut folders = vec![work.join(NEW), work.join(OLD)];
    let failed = |path: &Path, e: io::Error| format!("{}: {e}", path.display());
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
                writes::remove_file(&path).map_err(|e| failed(&path, e))?;
            }
        }
    }
    for dir in folders.iter().rev().filter(|dir| is_dir(dir)) {
        writes::remove_dir(dir).map_err(|e| failed(dir, e))?;
    }
    // Last, so that a removal broken off is one to go on with.
    let about = work.join(ABOUT);
    writes::remove_file(&about).map_err(|e| failed(&about, e))?;
    writes::remove_dir(&work).map_err(|e| failed(&work, e))?;
    Ok(true)
}

/// Whether the update in `work` was at moving files and did not come to its end: the list of the new
/// files, the last to move, is still there.
fn half(work: &Path) -> bool {
    is_dir(&work.join(OLD)) && is_file(&work.join(NEW).join(FILES))
}

/// Moves every new file of the update in `work` back out of the folder `to`, and every old one back
/// to its place; then the list of the new files goes, and it is no [`half`] update any more: an old
/// file at its place must not be taken for a new one while the rest is removed.
fn back(to: &Path, work: &Path) -> Result<(), String> {
    let (new, old) = (work.join(NEW), work.join(OLD));
    for name in Package::read(&new.join(FILES))?.files {
        // At its place, and no longer here: moved.
        if !new.join(&name).exists() && is_file(&to.join(&name)) {
            free(to, &name)?;
            step(to, &new, &name)?;
            // A folder only the new package has.
            for dir in Path::new(&name).ancestors().skip(1) {
                if !dir.as_os_str().is_empty() {
                    let _ = writes::remove_dir(&to.join(dir));
                }
            }
        }
    }
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        for path in entries(&old.join(&folder))? {
            let name = folder.join(path.file_name().unwrap_or_default());
            if is_dir(&path) {
                folders.push(name);
            } else if to.join(&name).symlink_metadata().is_err() {
                step(&old, to, &name.to_string_lossy())?;
            } else {
                return Err(format!("{}: there is another", to.join(&name).display()));
            }
        }
    }
    let list = new.join(FILES);
    writes::remove_file(&list).map_err(|e| format!("{}: {e}", list.display()))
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
    if look(&work, ABOUT) != Ok(There::Ours) {
        return Ok(());
    }
    idle(&work, ABOUT)?;
    if half(&work) {
        return Err(format!(
            "{}: an update of this folder was broken off, so the program here is not whole. Start \
             the new version from the folder it was unpacked in and choose Update again: it puts \
             this right first",
            here.display()
        ));
    }
    let _ = clean(here);
    Ok(())
}

/// The folder a program is put in under the folder `chosen`: that one when it is empty or not there,
/// else a new one in it of the name of `from`, the folder it was unpacked in.
#[must_use]
pub fn place_in(chosen: &Path, from: &Path) -> PathBuf {
    match (look(chosen, WORK), from.file_name()) {
        (Ok(There::Nothing | There::Empty), _) | (_, None) => chosen.to_path_buf(),
        (_, Some(name)) => chosen.join(name),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::panic::{AssertUnwindSafe, catch_unwind};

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

    /// The program's file in the old package and in the new one: it has another name since.
    const OLD_PROGRAM: &str = "h3-client.exe";
    const PROGRAM: &str = "hommage.exe";

    /// A scratch folder with an old install in `old`, its copy of the game and the player's own files
    /// in it, a new package in `new`.
    fn scratch(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("h3-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new) = (root.join("old"), root.join("new"));
        package(
            &old,
            "0.1.0",
            OLD_PROGRAM,
            &["LICENSE.txt", "data/gone/a.toml", "data/clients/b.toml"],
        );
        installation(&old.join(copy::FOLDER));
        for own in OWN {
            let file = old.join(own);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "mine").unwrap();
        }
        package(
            &new,
            "0.2.0",
            PROGRAM,
            &["NOTICES.txt", "data/clients/b.toml", "data/fresh/c.toml"],
        );
        (root, old, new)
    }

    /// Each path under `dir`, a file's with its content; links not followed.
    fn tree(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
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
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let done = catch_unwind(AssertUnwindSafe(|| {
            update.make_with(&mut |name| {
                assert_ne!(name, at);
                Ok(())
            })
        }));
        std::panic::set_hook(hook);
        assert!(done.is_err());
    }

    #[test]
    fn a_machine_stopped_while_it_is_put_back_loses_no_old_file() {
        let (root, old, new) = scratch("twice");
        let before = tree(&old);
        let update = Update::of(&new, &old).unwrap();
        stopped(&update, FILES);
        let work = old.join(WORK);
        assert!(half(&work));
        back(&old, &work).unwrap();
        // The old files are at their places, and part of the new ones is removed: stopped here.
        assert!(!half(&work));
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
        // The next try goes through, whatever the one before has left. The folder may lack its
        // program then: it is an install all the same to who finishes it.
        stopped(&update, FILES);
        assert_eq!(update.make(), Ok(None));
        assert_eq!(Package::at(&old).unwrap().version, [0, 2, 0]);
        // Copying alone was done: nothing to put back. All moved: what is old goes.
        let work = old.join(WORK);
        let again = Update::of(&new, &old).unwrap();
        let done = tree(&old);
        drop(begin(&work, ABOUT, TEXT).unwrap());
        again.stage(&work).unwrap();
        assert_eq!(left(&old), Ok(()));
        assert_eq!(tree(&old), done);
        drop(begin(&work, ABOUT, TEXT).unwrap());
        again.stage(&work).unwrap();
        again.swap(&work, &mut |_| Ok(())).unwrap();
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
