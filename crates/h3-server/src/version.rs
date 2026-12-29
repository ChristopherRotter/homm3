//! The build's version as an operator reads it (E22 M1 T1): `h3-server --version` prints it, the
//! start's log line names it, and a release's notes and a bug report can be held against it.
//!
//! The commit is compiled in from the environment variable `H3_BUILD_COMMIT`, which the release's
//! build script sets (`packaging/build-server.sh`: the commit's hash, `-dirty` behind it when the
//! tree was changed). A plain `cargo build` sets none and says `unknown`: it neither asks git nor
//! builds again when the commit moves. Cargo watches the variable, so a build with another one
//! compiles this crate again.
//!
//! Provisional: the line's form. Nothing on the wire or in a file comes from here: the welcome, the
//! card, the logs' and the backups' heads name the version alone ([`crate::server_name`]).

use crate::JOURNAL_FORMAT_VERSION;
use crate::journal::whole::GAME_JOURNAL_FORMAT_VERSION;

use std::path::Path;
use std::sync::OnceLock;

/// The program's name in what it says of itself: its own file's, without Windows' `.exe`, so that
/// it is what an operator types. A release calls the server's program `hommage-server`
/// (`packaging/archive-server.sh`), cargo's build output `h3-server`.
pub fn program() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        let exe = std::env::current_exe().ok();
        (exe.as_deref().and_then(of_file)).unwrap_or_else(|| "hommage-server".to_owned())
    })
}

/// The name of the program in the file `exe`.
fn of_file(exe: &Path) -> Option<String> {
    let ends = |e: &std::ffi::OsStr| e.eq_ignore_ascii_case("exe");
    let name = if cfg!(windows) && exe.extension().is_some_and(ends) {
        exe.file_stem()
    } else {
        exe.file_name()
    };
    Some(name?.to_string_lossy().into_owned())
}

/// This build as it tells it to its operator: the program and its version.
pub(crate) fn build() -> String {
    format!("{} {}", program(), env!("CARGO_PKG_VERSION"))
}

/// The commit the build is of, `unknown` when nobody told the build.
pub fn commit() -> &'static str {
    match option_env!("H3_BUILD_COMMIT") {
        Some(commit) if !commit.is_empty() => commit,
        _ => "unknown",
    }
}

/// What the usage says of the licence (GPL version 3, section 5, d; ADR-0009, amendment 5), in words
/// true of a release and of a build from the source, which is under version 2 or any later one.
/// `h3-client` says the same (`h3_battle_client::version`; `packaging/tests/test_licence.py`).
pub const LEGAL_NOTICE: &str = "\
Copyright (c) 2026 the authors of HoMMage, an unofficial rules engine for Heroes III. This program
comes without any warranty. It is free software: you may pass it on under the GNU General Public
License, version 3. The licence's text is LICENSE-GPL-3.txt beside the program,
packaging/licences/gpl-3.0.txt in its source.";

/// The build's version in one line: the program and its version, the commit, the protocol it
/// speaks, and the formats of the journals it writes, a battle's and a whole game's.
pub fn version() -> String {
    format!(
        "{} (commit {}, protocol {}, battle journal {JOURNAL_FORMAT_VERSION}, game journal \
         {GAME_JOURNAL_FORMAT_VERSION})",
        build(),
        commit(),
        h3_protocol::PROTOCOL_VERSION,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_called_as_its_file() {
        let of = |file: &str| of_file(Path::new(file)).unwrap();
        assert_eq!(of("/opt/hommage-server/hommage-server"), "hommage-server");
        // A version in the name is no ending.
        assert_eq!(of("/opt/hommage-server-0.1.0"), "hommage-server-0.1.0");
        for file in ["hommage-server.exe", "HoMMage-Server.EXE"] {
            let bare = file.split_once('.').unwrap().0;
            assert_eq!(of(file), if cfg!(windows) { bare } else { file });
        }
        // This test's own file.
        let own = std::env::current_exe().unwrap();
        assert_eq!(program(), of_file(&own).unwrap());
    }

    #[test]
    fn the_version_names_what_an_upgrade_depends_on() {
        let version = version();
        for part in [
            format!("{} {} (", program(), env!("CARGO_PKG_VERSION")),
            format!("commit {}, ", commit()),
            format!("protocol {}, ", h3_protocol::PROTOCOL_VERSION),
            format!("battle journal {JOURNAL_FORMAT_VERSION}, "),
            format!("game journal {GAME_JOURNAL_FORMAT_VERSION})"),
        ] {
            assert!(version.contains(&part), "{version}");
        }
        assert!(!version.contains('\n') && !commit().is_empty());
    }
}
