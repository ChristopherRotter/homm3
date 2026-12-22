//! `h3-server restore` (E22 M2 T2): an empty data directory filled from a backup.
//!
//! The data directory is not one inside the backup (its configuration's own `data`, say). Every
//! file is checked against the manifest before anything is written, and again as it is copied.
//! While the copy runs the data directory's key file holds [`UNFINISHED`], which no build's start
//! accepts as a key and none replaces: a restore that was cut short is never served from. The key
//! goes in last, renamed into its place. What a start on it would do is said then, by
//! `h3-server check`'s own look (`crate::check`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{
    BACKUP_FORMAT_VERSION, Entry, Error, MANIFEST, Made, Manifest, NO_DATA, all_or_nothing, failed,
    known, path_shown, plain, read_own, real, sha256, sync_dir,
};
use crate::card::wall_ms;
use crate::config::Config;
use crate::key::{self, KEY_FILE, ServerKey, UNFINISHED};
use crate::shown;

/// Fills the data directory the configuration `config` names, which holds nothing yet, from the
/// backup in the directory `backup` (`h3-server restore`): what the operator is told. The
/// configuration in the backup is not put anywhere. An error leaves the data directory as it was.
pub fn restore(config: &Path, backup: &Path) -> Result<Vec<String>, Error> {
    let read = Config::load(config)?;
    let manifest = manifest(backup)?;
    let data = &read.server.data;
    if real(data)?.starts_with(real(backup)?) {
        return Err(failed(
            data,
            &"inside the backup: put a copy of the configuration outside it and restore with that",
        ));
    }
    for entry in &manifest.entries {
        checked(backup, entry)?;
    }
    // One server, or one operator's command, at a time; the directory is made if it is not there.
    let _lock = crate::lock(data)?;
    let data = fs::canonicalize(data).map_err(|e| failed(data, &e))?;
    if let Some(name) = holds(&data)? {
        return Err(failed(
            &data,
            &format!(
                "not empty (`{}`): a restore fills an empty data directory; move what is there \
                 away first",
                shown(&name, NAME)
            ),
        ));
    }
    let mut made = Made::default();
    let done = fill(&data, (backup, &manifest), &mut made);
    all_or_nothing(done, made)?;
    let mut told = told(&manifest, (config, backup, &data));
    // What a start will make of it, before there is one (E22 M1 T2): another engine's games, a
    // configuration that is not the backup's.
    let report = crate::check::checked(Ok(read));
    told.extend(report.text.lines().map(String::from));
    Ok(told)
}

/// Copies the data of the backup `backup` into the empty directory `data`, all of it on the disk
/// before the key is.
fn fill(data: &Path, (backup, manifest): (&Path, &Manifest), made: &mut Made) -> Result<(), Error> {
    made.file((data, KEY_FILE), UNFINISHED.as_bytes(), wall_ms())?;
    made.sync(&[data])?;
    let mut key = None;
    for entry in &manifest.entries {
        let Some(name) = entry.path.strip_prefix("data/") else {
            continue;
        };
        let bytes = checked(backup, entry)?;
        if name == KEY_FILE {
            key = Some(bytes);
        } else {
            made.file((data, name), &bytes, entry.modified_ms)?;
        }
    }
    made.sync(&[data])?;
    let path = data.join(KEY_FILE);
    let text = key.and_then(|bytes| String::from_utf8(bytes).ok());
    let text = text.ok_or_else(|| failed(&path, &"not a key"))?;
    key::write_private(&path, &text).map_err(|e| failed(&path, &e))?;
    ServerKey::existing(data)?;
    sync_dir(data)
}

/// The name of something the directory `data` holds that is data, if any.
fn holds(data: &Path) -> Result<Option<String>, Error> {
    for entry in fs::read_dir(data).map_err(|e| failed(data, &e))? {
        let name = entry.map_err(|e| failed(data, &e))?.file_name();
        let name = name.to_string_lossy();
        if !NO_DATA.contains(&&*name) {
            return Ok(Some(name.into_owned()));
        }
    }
    Ok(None)
}

/// How much of a name, or of what the manifest says, is shown.
const NAME: usize = 64;

/// Where the manifest `text` does not read, and none of its words: they may be anything.
fn unread(text: &str, e: &toml::de::Error) -> String {
    let at = e.span().map_or(0, |span| span.start);
    let before = text.get(..at).unwrap_or_default();
    let line = before.matches('\n').count() + 1;
    let column = before.chars().rev().take_while(|&c| c != '\n').count() + 1;
    format!("no manifest this build reads (line {line}, column {column})")
}

/// The backup's file `entry`, as the manifest says it is.
fn checked(backup: &Path, entry: &Entry) -> Result<Vec<u8>, Error> {
    let path = || backup.join(&entry.path);
    let found = read_own(backup, &entry.path)?
        .ok_or_else(|| failed(&path(), &"missing: the backup is not whole"))?;
    let len = u64::try_from(found.bytes.len()).ok();
    if len != Some(entry.bytes) || sha256::hex(&found.bytes) != entry.sha256 {
        return Err(failed(
            &path(),
            &"not as the manifest says: the backup is damaged",
        ));
    }
    Ok(found.bytes)
}

/// The manifest of the backup in `backup`, one this build can restore.
fn manifest(backup: &Path) -> Result<Manifest, Error> {
    /// What a later format keeps: who wrote it.
    #[derive(Deserialize)]
    struct Head {
        format: u32,
        program: String,
    }
    let path = backup.join(MANIFEST);
    // The backup's directory is the operator's word, a link or not.
    let root = fs::canonicalize(backup).map_err(|e| failed(backup, &e))?;
    let found = read_own(&root, MANIFEST)?.ok_or_else(|| {
        failed(
            &path,
            &"no such file: not a backup, or one that was cut short",
        )
    })?;
    let text = String::from_utf8(found.bytes).map_err(|e| failed(&path, &e))?;
    let head: Head = toml::from_str(&text).map_err(|e| failed(&path, &unread(&text, &e)))?;
    if head.format > BACKUP_FORMAT_VERSION {
        return Err(failed(
            &path,
            &format!(
                "a backup in format {}, by {}; this build ({}) restores formats up to \
                 {BACKUP_FORMAT_VERSION}",
                head.format,
                shown(&head.program, NAME),
                crate::server_name()
            ),
        ));
    }
    let manifest: Manifest =
        toml::from_str(&text).map_err(|e| failed(&path, &unread(&text, &e)))?;
    (manifest.formats.check()).map_err(|e| {
        failed(
            &path,
            &format!("by {}: {e}", shown(&manifest.program, NAME)),
        )
    })?;
    let paths: BTreeSet<&str> = manifest.entries.iter().map(|e| e.path.as_str()).collect();
    if paths.len() != manifest.files || manifest.entries.len() != manifest.files {
        return Err(failed(
            &path,
            &format!(
                "it names {} files, not {}: cut short",
                paths.len(),
                manifest.files
            ),
        ));
    }
    if let Some(odd) = paths.iter().find(|path| !is_backups(path)) {
        return Err(failed(&path, &format!("{odd:?}: no file of a backup's")));
    }
    for needed in [&format!("data/{KEY_FILE}"), &manifest.config] {
        if !paths.contains(needed.as_str()) {
            let why = format!("it names no {}", shown(needed, NAME));
            return Err(failed(&path, &why));
        }
    }
    Ok(manifest)
}

/// Whether `path` is one a backup's file may have: a file the server keeps in its data directory,
/// or one beside the configuration.
fn is_backups(path: &str) -> bool {
    match path.split_once('/') {
        Some(("data", name)) => {
            let (dir, name) = name.rsplit_once('/').unwrap_or(("", name));
            known(dir, name)
        }
        Some(("config", name)) => name.split('/').all(plain),
        _ => false,
    }
}

/// What the operator is told of the restored backup.
fn told(manifest: &Manifest, (config, backup, data): (&Path, &Path, &PathBuf)) -> Vec<String> {
    let kept = |dir: &str| {
        let paths = manifest.entries.iter().map(|entry| &entry.path);
        paths.filter(|path| path.starts_with(dir)).count()
    };
    let open = kept("data/games/") + kept("data/whole/");
    let mut told = vec![format!(
        "{} is restored from {}, as {} left it at {}: {open} games in progress",
        data.display(),
        backup.display(),
        shown(&manifest.program, NAME),
        shown(&manifest.taken, NAME),
    )];
    told.push(String::from(
        "what came after the backup is gone: accounts made, keys and names changed, games played \
         and rated since",
    ));
    told.push(String::from(
        "never start the server the backup is of again beside this one: two servers on one key \
         are one identity with two histories",
    ));
    let was = backup.join(&manifest.config);
    told.push(format!(
        "the configuration then is {}; {} is as it was",
        path_shown(&was),
        config.display()
    ));
    told
}
