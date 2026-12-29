//! The build's version as a player reads it (E22 M4): the program, the release's version, the
//! commit and the protocol it speaks; and the program's and the project's names (Q2). The commit is
//! the environment variable `H3_BUILD_COMMIT` at the build, set by `packaging/client/build-client.sh`
//! as the server's script sets it (`h3-server --version`); a plain `cargo build` says `unknown`.

use std::path::Path;
use std::sync::OnceLock;

/// The project's name alone (Q2), where [`TITLE`] stands above it: in the text of a window of its own.
pub const NAME: &str = "HoMMage";

/// The project's name and what it is, which always stand together (Q2): the window's title.
pub const TITLE: &str = "HoMMage \u{2014} an unofficial rules engine for Heroes III";

/// The program's name in what it says of itself: its own file's, without Windows' `.exe`, so that
/// it is what one types to start it. A package calls the player's program `hommage`
/// (`packaging/client/archive-client.sh`), cargo's build output `h3-client`.
#[must_use]
pub fn program() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        // An adapter's ambient input.
        let exe = std::env::current_exe().ok();
        (exe.as_deref().and_then(of_file)).unwrap_or_else(|| "hommage".to_owned())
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

/// The commit the build is of, `unknown` when nobody told the build.
#[must_use]
pub fn commit() -> &'static str {
    match option_env!("H3_BUILD_COMMIT") {
        Some(commit) if !commit.is_empty() => commit,
        _ => "unknown",
    }
}

/// The version of this program ([`program`]) in one line. A server before 1.0 greets its own
/// protocol alone, so the line says whether two parts of a release belong together.
#[must_use]
pub fn line() -> String {
    format!(
        "{} {} (commit {}, protocol {})",
        program(),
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
Copyright (c) 2026 the authors of HoMMage, an unofficial rules engine for Heroes III. This program
comes without any warranty. It is free software: you may pass it on under the GNU General Public
License, version 3. The licence's text is LICENSE-GPL-3.txt beside the program,
packaging/licences/gpl-3.0.txt in its source.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_called_as_its_file() {
        let of = |file: &str| of_file(Path::new(file)).unwrap();
        assert_eq!(of("/opt/hommage-client-0.1.0/hommage"), "hommage");
        // A version in the name is no ending.
        assert_eq!(of("/opt/hommage-0.1.0"), "hommage-0.1.0");
        for file in ["hommage.exe", "HoMMage.EXE"] {
            let bare = file.split_once('.').unwrap().0;
            assert_eq!(of(file), if cfg!(windows) { bare } else { file });
        }
        assert!(TITLE.starts_with(&format!("{NAME} ")));
        // This test's own file.
        let own = std::env::current_exe().unwrap();
        assert_eq!(program(), of_file(&own).unwrap());
    }

    #[test]
    fn the_version_names_the_release_the_commit_and_the_protocol() {
        let line = line();
        let start = format!("{} {} (commit ", program(), env!("CARGO_PKG_VERSION"));
        assert!(line.starts_with(&start), "{line}");
        assert!(line.ends_with(&format!(", protocol {})", h3_protocol::PROTOCOL_VERSION)));
    }
}
