//! `h3-server`'s check against the original data (`cargo xtask verify --with-original-data`; E24
//! M8 T2c3a): the committed table of the shipped maps' identities (`h3_server::shipped`) against
//! the installation's `Maps`.
//!
//! `original_data <install> [<Maps directory>...]` reads every file of `<install>/Maps` and of the
//! further directories: a file whose name the table lists must have one of that name's hashes (a
//! copy saved again, or one of another edition the table does not know, fails the check); a name
//! it does not list is counted as not shipped (a map of the user's own). The rows no directory
//! holds are named: the SoD installation's 1999 Faeries needs that installation's `Maps` (staged
//! as `original-data/maps-installs/maps-SoD.tar`, E24 M8 T2c3a).
//!
//! `original_data --print <Maps directory>...` prints the table of every file in the directories
//! (each name and hash once), as `shipped-maps.toml` is written: only shipped installations'
//! directories go in (`original-data/install/Maps` and the SoD installation's).
//!
//! Since E24 M8 T7b3 the check compares each `<install>/Maps` map's summary, as a game in setup's
//! Begin reads it, with `shipped-summaries.txt` (`h3_server::shipped::SUMMARIES`), and
//! `original_data --print-summaries <Maps directory>` prints that file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_server::shipped::{self, ShippedMap};
use h3_sim::adventure::replay::map_content_hash;

/// Every regular file of `dir` with its content hash, by name.
fn hashed(dir: &Path) -> Result<Vec<ShippedMap>, String> {
    let listing = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut maps = Vec::new();
    for entry in listing {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if !path.is_file() {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned());
        maps.push(ShippedMap {
            file: file.unwrap_or_default(),
            hash: map_content_hash(&bytes),
        });
    }
    maps.sort();
    Ok(maps)
}

/// Each map of `dir` (`*.h3m`, any case) that reads: a line of its content hash and its summary's.
fn summaries(dir: &Path) -> Result<BTreeSet<String>, String> {
    let listing = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut lines = BTreeSet::new();
    for entry in listing {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let h3m = path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("h3m"));
        if !h3m {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if let Ok(raw) = h3_map::read(&bytes, &h3_map::Limits::default()) {
            let (map, summary) = (map_content_hash(&bytes), shipped::summary_hash(&raw));
            lines.insert(format!("{map:#018x} {summary:#018x}"));
        }
    }
    Ok(lines)
}

/// The maps of `dir` whose file the committed summaries know are read as they say.
fn check_summaries(dir: &Path) -> Result<(), String> {
    let table: BTreeMap<&str, &str> = shipped::SUMMARIES
        .lines()
        .filter_map(|line| line.split_once(' '))
        .collect();
    let (mut same, mut other) = (0, Vec::new());
    for line in summaries(dir)? {
        let read = line.split_once(' ').unwrap_or_default();
        match table.get(read.0) {
            Some(&summary) if summary == read.1 => same += 1,
            Some(_) => other.push(read.0.to_owned()),
            None => {}
        }
    }
    println!(
        "shipped maps' summaries: {} rows; {same} alike",
        table.len()
    );
    if other.is_empty() {
        Ok(())
    } else {
        let other = other.join(", ");
        Err(format!(
            "maps whose summary is not the committed one: {other}"
        ))
    }
}

/// The files of every directory in `dirs`, each name and hash once.
fn found(dirs: &[PathBuf]) -> Result<BTreeSet<ShippedMap>, String> {
    let mut found = BTreeSet::new();
    for dir in dirs {
        found.extend(hashed(dir)?);
    }
    Ok(found)
}

fn check(dirs: &[PathBuf]) -> Result<(), String> {
    let table = shipped::table()?;
    let found = found(dirs)?;
    let listed: BTreeSet<&str> = table.iter().map(|row| row.file.as_str()).collect();
    let (mut matched, mut unlisted, mut differing) = (0, 0, Vec::new());
    for map in &found {
        if table.contains(map) {
            matched += 1;
        } else if listed.contains(map.file.as_str()) {
            differing.push(format!("{} ({:#018x})", map.file, map.hash));
        } else {
            unlisted += 1;
        }
    }
    let missing: Vec<_> = (table.iter().filter(|row| !found.contains(*row)))
        .map(|row| format!("{} ({:#018x})", row.file, row.hash))
        .collect();
    println!(
        "shipped maps: {} rows; {matched} copies found, {unlisted} files not shipped",
        table.len()
    );
    if !missing.is_empty() {
        println!("  not in these directories: {}", missing.join(", "));
    }
    if differing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "a shipped map's file whose bytes the table does not list: {}",
            differing.join(", ")
        ))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.split_first() {
        Some((flag, dirs)) if flag == "--print" && !dirs.is_empty() => {
            let dirs: Vec<PathBuf> = dirs.iter().map(PathBuf::from).collect();
            found(&dirs).map(|found| {
                let rows: Vec<ShippedMap> = found.into_iter().collect();
                print!("{}", shipped::render(&rows));
            })
        }
        Some((flag, dirs)) if flag == "--print-summaries" && dirs.len() == 1 => {
            summaries(Path::new(&dirs[0])).map(|lines| lines.iter().for_each(|l| println!("{l}")))
        }
        Some((install, more)) if !install.starts_with("--") => {
            let mut dirs = vec![Path::new(install).join("Maps")];
            dirs.extend(more.iter().map(PathBuf::from));
            check(&dirs).and_then(|()| check_summaries(&dirs[0]))
        }
        _ => Err(String::from(
            "usage: original_data <install> [<Maps directory>...] | --print <Maps directory>... | \
             --print-summaries <Maps directory>",
        )),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("h3-server original_data: {e}");
            ExitCode::FAILURE
        }
    }
}
