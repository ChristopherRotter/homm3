//! The asset tables in the adapters (E17 M1 T4): reading `clients/assets/*.toml` and the real-asset
//! gate's check of every name they hold against the archives.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use h3_view::tables::{self, Tables};

/// The table files, dependencies first, and the selection that holds them all.
pub const TABLES: [&str; 3] = ["base", "ab", "sod"];
pub const ALL: &str = "sod";

/// The committed tables' directory.
pub fn default_dir() -> PathBuf {
    clients_dir().join("assets")
}

/// The variable that names the client folder in the program's place (a test's or a harness's).
pub const CLIENTS_VAR: &str = "H3_CLIENTS_DIR";

/// The client folder of a package, from the folder that holds the program: the same tree as a
/// checkout's (`clients/` and `packs/` side by side, under `data/`), so every path from
/// [`clients_dir`] is the same in both.
pub const PACKAGED: &str = "data/clients";

/// The client folder (`clients/`: the asset tables, layouts and texts; the packs beside it,
/// [`packs_dir`]): `$H3_CLIENTS_DIR`, else the nearest above the executable (a package's `data/`,
/// or the checkout an executable was built in or copied into), else the nearest above the working
/// directory (a build whose target directory lies elsewhere, run by cargo), else the working
/// directory. No path of the machine that built the program is in it (E22 M4).
pub fn clients_dir() -> PathBuf {
    // An adapter's ambient input.
    let named = std::env::var_os(CLIENTS_VAR).filter(|v| !v.is_empty());
    let exe = std::env::current_exe().ok();
    let here = std::env::current_dir().ok();
    named
        .map(PathBuf::from)
        .or_else(|| nearest(exe.as_deref().and_then(Path::parent), here.as_deref()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The first client folder in, or beside, the folders from `beside` up, then from `here` up.
fn nearest(beside: Option<&Path>, here: Option<&Path>) -> Option<PathBuf> {
    [beside, here]
        .into_iter()
        .flatten()
        .flat_map(Path::ancestors)
        .flat_map(|d| [d.join(PACKAGED), d.to_path_buf(), d.join("clients")])
        .find(|d| holds(d))
}

/// Whether `dir` is a client folder: it holds the asset tables' first file.
fn holds(dir: &Path) -> bool {
    dir.join("assets").join("base.toml").is_file()
}

/// The packs (`packs/`, beside the client folder).
pub fn packs_dir() -> PathBuf {
    clients_dir().join("../packs")
}

/// A checkout's original data (`original-data/`, beside the client folder, gitignored); a package
/// has none.
pub fn original_data() -> PathBuf {
    clients_dir().join("../original-data")
}

/// Whether the client folder and the packs are found, for a message to a player whose program was
/// moved away from them.
///
/// # Errors
/// What is missing and where the program looks.
pub fn check_data() -> Result<(), String> {
    let clients = clients_dir();
    if holds(&clients) && packs_dir().join("base").is_dir() {
        return Ok(());
    }
    Err(format!(
        "the program's own files are not here: keep it in the folder it was unpacked in, beside \
         `data` (or name a checkout's `clients` folder in {CLIENTS_VAR})"
    ))
}

/// Reads and loads the selection `top` from `dir`.
pub fn load(dir: &Path, top: &str) -> Result<Tables, String> {
    let mut files = Vec::new();
    for id in TABLES {
        let path = dir.join(format!("{id}.toml"));
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        files.push(tables::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    tables::load(&files, top).map_err(|e| format!("{}: {e}", dir.display()))
}

/// Where the game searches a name (`docs/epics/E17-design.md` §3.1): DEFs in `H3sprite`, then
/// `H3ab_spr`; pictures in `H3bitmap`, then `H3ab_bmp` (indices into the gate's archive list).
pub fn search(name: &str) -> &'static [usize] {
    if name.ends_with(".DEF") {
        &[1, 3]
    } else {
        &[0, 2]
    }
}

/// Checks every name of `tables`: found in the first archive of its search list that holds it,
/// and decoded there. `decoded` maps (archive, upper-cased name) to whether it decoded.
pub fn check(tables: &Tables, decoded: &BTreeMap<(usize, String), bool>) -> (usize, Vec<String>) {
    let names = tables.names();
    let mut problems = Vec::new();
    for name in &names {
        let found = search(name)
            .iter()
            .find_map(|&a| decoded.get(&(a, name.clone())));
        match found {
            Some(true) => {}
            Some(false) => problems.push(format!("{name}: does not decode")),
            None => problems.push(format!("{name}: in no archive")),
        }
    }
    (names.len(), problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_folder_is_the_nearest_to_the_program_then_to_the_working_directory() {
        let root = std::env::temp_dir().join(format!("h3-clients-dir-{}", std::process::id()));
        let make = |d: &str| {
            let dir = root.join(d);
            fs::create_dir_all(dir.join("assets")).unwrap();
            fs::write(dir.join("assets/base.toml"), "").unwrap();
            dir
        };
        // A package: `data/clients` beside the program, before a checkout around it.
        let (package, checkout) = (make("clients/out/pkg/data/clients"), make("clients"));
        let pkg = root.join("clients/out/pkg");
        assert_eq!(nearest(Some(&pkg), None), Some(package.clone()));
        // A build of a checkout, or a copy put into it: the checkout's.
        let release = root.join("clients/target/release");
        assert_eq!(nearest(Some(&release), None), Some(checkout.clone()));
        // Built elsewhere: the working directory's, from the repository's root too.
        let elsewhere = std::env::temp_dir();
        for here in [root.join("clients/crates/x"), root.clone()] {
            assert_eq!(
                nearest(Some(&elsewhere), Some(&here)),
                Some(checkout.clone())
            );
        }
        // The program's comes first.
        assert_eq!(nearest(Some(&pkg), Some(&root)), Some(package));
        assert_eq!(
            nearest(None, Some(&root.join("clients/out"))),
            Some(checkout)
        );
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(nearest(Some(&pkg), None), None);
        // Here: the checkout's, whole.
        assert!(holds(&clients_dir()));
        assert_eq!(check_data(), Ok(()));
    }

    #[test]
    fn a_name_is_taken_from_the_first_archive_that_holds_it() {
        let tables = load(&default_dir(), ALL).unwrap();
        let mut decoded: BTreeMap<(usize, String), bool> = tables
            .names()
            .into_iter()
            .map(|n| ((search(&n)[1], n), true))
            .collect();
        assert_eq!(check(&tables, &decoded).1, Vec::<String>::new());
        // The base archive's copy wins, decoded or not.
        decoded.insert((1, "CPKMAN.DEF".to_string()), false);
        decoded.remove(&(2, "CMBKDRDD.PCX".to_string()));
        let (_, problems) = check(&tables, &decoded);
        assert_eq!(
            problems,
            ["CMBKDRDD.PCX: in no archive", "CPKMAN.DEF: does not decode"]
        );
    }
}
