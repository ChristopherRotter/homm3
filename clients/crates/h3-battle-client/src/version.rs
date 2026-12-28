//! The build's version as a player reads it (E22 M4): the program, the release's version, the
//! commit and the protocol it speaks. The commit is the environment variable `H3_BUILD_COMMIT`
//! at the build, set by `packaging/client/build-client.sh` as the server's script sets it
//! (`h3-server --version`); a plain `cargo build` says `unknown`.

/// The commit the build is of, `unknown` when nobody told the build.
#[must_use]
pub fn commit() -> &'static str {
    match option_env!("H3_BUILD_COMMIT") {
        Some(commit) if !commit.is_empty() => commit,
        _ => "unknown",
    }
}

/// The version of `program` in one line. A server before 1.0 greets its own protocol alone, so
/// the line says whether two parts of a release belong together.
#[must_use]
pub fn line(program: &str) -> String {
    format!(
        "{program} {} (commit {}, protocol {})",
        env!("CARGO_PKG_VERSION"),
        commit(),
        h3_protocol::PROTOCOL_VERSION
    )
}

/// What the player's program says of its licence beside its version, its usage and at its start
/// (GPL version 3, section 5, d; ADR-0009, amendment 5), in words true of a package and of a build
/// from the source, which is under version 2 or any later one. The server says the same
/// (`h3_server::LEGAL_NOTICE`; `packaging/tests/test_licence.py`).
pub const LEGAL_NOTICE: &str = "\
Copyright (c) 2026 the authors of homm3. This program comes without any warranty. It is free
software: you may pass it on under the GNU General Public License, version 3. The licence's text
is LICENSE-GPL-3.txt beside the program, packaging/licences/gpl-3.0.txt in its source.";

#[cfg(test)]
mod tests {
    #[test]
    fn the_version_names_the_release_the_commit_and_the_protocol() {
        let line = super::line("h3-client");
        assert!(line.starts_with(concat!(
            "h3-client ",
            env!("CARGO_PKG_VERSION"),
            " (commit "
        )));
        assert!(line.ends_with(&format!(", protocol {})", h3_protocol::PROTOCOL_VERSION)));
    }
}
