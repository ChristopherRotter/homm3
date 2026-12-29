//! Writes the harvested files of the `hota` pack (E34 M2 T2b), or checks the committed ones:
//!
//! ```text
//! cargo run -p h3-harvest --example hota_pack -- <HotA's folder> <packs folder> [--check]
//! ```
//!
//! HotA's folder is the installation or its staged copy (`original-data/hota/install`), 1.8.1's
//! files by their hashes; it is only read, and a packs folder inside it is refused. The packs
//! folder holds the committed `base`, `ab` and `sod` the pack stands on. `adventure.toml` is
//! hand-written and never written here; its numbers are checked either way.

use std::path::Path;
use std::process::ExitCode;

use h3_harvest::hota::pack;

fn write(dir: &Path, packs: &Path) -> Result<String, String> {
    let root = std::fs::canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let target = std::fs::canonicalize(packs).map_err(|e| format!("{}: {e}", packs.display()))?;
    if target.starts_with(&root) {
        return Err("refusing to write into the installation".to_owned());
    }
    let own = target.join(pack::ID);
    std::fs::create_dir_all(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    for (file, text) in pack::harvest_from(dir, packs)?.0 {
        let path = own.join(file);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }
    pack::check(dir, packs)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [dir, packs] => write(Path::new(dir), Path::new(packs)),
        [dir, packs, "--check"] => pack::check(Path::new(dir), Path::new(packs)),
        _ => Err("usage: hota_pack <HotA's folder> <packs folder> [--check]".to_owned()),
    };
    match done {
        Ok(summary) => {
            println!("h3-harvest hota: {summary}");
            ExitCode::SUCCESS
        }
        Err(wrong) => {
            eprintln!("h3-harvest hota: {wrong}");
            ExitCode::FAILURE
        }
    }
}
