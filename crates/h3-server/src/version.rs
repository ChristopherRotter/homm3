//! The build's version as an operator reads it (E22 M1 T1): `h3-server --version` prints it, the
//! start's log line names it, and a release's notes and a bug report can be held against it.
//!
//! The commit is compiled in from the environment variable `H3_BUILD_COMMIT`, which the release's
//! build script sets (`packaging/build-server.sh`: the commit's hash, `-dirty` behind it when the
//! tree was changed). A plain `cargo build` sets none and says `unknown`: it neither asks git nor
//! builds again when the commit moves. Cargo watches the variable, so a build with another one
//! compiles this crate again.
//!
//! Provisional: the line's form. Nothing on the wire comes from here: the welcome and the card name
//! the version alone ([`crate::server_name`]).

use crate::JOURNAL_FORMAT_VERSION;
use crate::journal::whole::GAME_JOURNAL_FORMAT_VERSION;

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
Copyright (c) 2026 the authors of homm3. This program comes without any warranty. It is free
software: you may pass it on under the GNU General Public License, version 3. The licence's text
is LICENSE-GPL-3.txt beside the program, packaging/licences/gpl-3.0.txt in its source.";

/// The build's version in one line: the program and its version, the commit, the protocol it
/// speaks, and the formats of the journals it writes, a battle's and a whole game's.
pub fn version() -> String {
    format!(
        "{} (commit {}, protocol {}, battle journal {JOURNAL_FORMAT_VERSION}, game journal \
         {GAME_JOURNAL_FORMAT_VERSION})",
        crate::server_name(),
        commit(),
        h3_protocol::PROTOCOL_VERSION,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_names_what_an_upgrade_depends_on() {
        let version = version();
        for part in [
            format!("h3-server {} (", env!("CARGO_PKG_VERSION")),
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
