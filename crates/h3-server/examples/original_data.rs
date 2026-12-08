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

use std::collections::BTreeSet;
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
        Some((install, more)) if install != "--print" => {
            let mut dirs = vec![Path::new(install).join("Maps")];
            dirs.extend(more.iter().map(PathBuf::from));
            check(&dirs)
        }
        _ => Err(String::from(
            "usage: original_data <install> [<Maps directory>...] | --print <Maps directory>...",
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
