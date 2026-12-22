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
