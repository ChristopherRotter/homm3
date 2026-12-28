//! The engine's identity (E22 M1 T2; ADR-0033 points 2 and 3, ADR-0018 point 12): which builds may
//! re-run another's journals. A journal is the game's commands, and a build with another rule makes
//! another game of them, which only a state hash (every 25 commands, 250 in a whole game) might
//! notice. So a journal of another identity is void, wherever one is read as the game
//! ([`crate::journal::read`], [`crate::journal::whole::read`]: the start, a paused game's resume,
//! a result's verification, `h3-server check`).
//!
//! The identity of version `0.x.y` is `0.x`, and from 1.0 on (SemVer) the major number alone: `x`,
//! later the major number, is raised whenever the protocol, the journals, a pack or a rule changed,
//! `y`, later the minor and the patch, never then. A pre-release's or a build's mark (`-rc.1`,
//! `+b86ddf6`) counts for nothing: a pre-release is of the release it precedes, so a rule that
//! still moves between the two needs a new `x` as well.
//!
//! The version is the one the journal's first line holds already, in its replay's header (`[replay]
//! engine`, written by `h3-sim` from the workspace's version, as is this crate's). There it stays
//! informational (`ReplayHeader::check`): golden replays and archived ones are verified by later
//! builds on purpose, by their hashes; a hosted game is not theirs to try.

use serde::Deserialize;

/// The numbers of the engine version `version`, without a pre-release's or a build's mark.
fn release(version: &str) -> &str {
    version.split(['-', '+']).next().unwrap_or_default()
}

/// The identity of the engine version `version`; none for a text that is no version.
pub(crate) fn identity(version: &str) -> Option<String> {
    let numbers = (release(version).split('.'))
        .map(|number| number.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    match numbers[..] {
        [0, minor, _] => Some(format!("0.{minor}")),
        [major, _, _] => Some(major.to_string()),
        _ => None,
    }
}

/// The engine version a replay file's text names in its header, a battle's and an adventure's
/// alike, whatever the rest of its format is (a journal of another build may hold a replay this
/// one does not read: the engine is then the reason, not the file).
fn version_of(replay: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct File {
        replay: Header,
    }
    #[derive(Deserialize)]
    struct Header {
        engine: String,
    }
    // The error may quote the seed: it is dropped.
    toml::from_str::<File>(replay)
        .ok()
        .map(|file| file.replay.engine)
}

/// Whether this build may re-run the journal whose first line holds the replay `replay`: why the
/// journal is void otherwise.
pub(crate) fn check(replay: &str) -> Result<(), String> {
    same(version_of(replay).as_deref(), env!("CARGO_PKG_VERSION"))
}

/// Whether the journal of a build of version `theirs` is of the identity of version `ours`.
fn same(theirs: Option<&str>, ours: &str) -> Result<(), String> {
    let Some((theirs, identity_of)) = theirs.and_then(|v| Some((v, identity(v)?))) else {
        return Err(String::from(
            "its journal names no version of the engine it was played on",
        ));
    };
    if Some(&identity_of) == identity(ours).as_ref() {
        return Ok(());
    }
    // Only its numbers are named: what follows them in a damaged line may be anything.
    Err(format!(
        "it was played on engine {} and this is engine {ours}: the rules may have changed between \
         them, so it does not go on",
        release(theirs)
    ))
}

/// Why a journal is void whose replay header differs from this build and the offer's content in
/// `field` (`ReplayError::Incompatible`), as a person reads it.
pub(crate) fn unlike(field: &str) -> String {
    match field {
        "packs"
        | "profile"
        | "options"
        | "ruleset_hash"
        | "battle_ruleset_hash"
        | "adventure_ruleset_hash"
        | "town_ruleset_hash" => format!(
            "the content of its offer changed since it began ({field}: other packs, another \
             profile or other options)"
        ),
        _ => format!("this build does not re-run its journal ({field} differs)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_versions_identity_is_what_its_rules_are_told_by() {
        for (version, expected) in [
            ("0.1.0", Some("0.1")),
            ("0.1.17", Some("0.1")),
            ("0.10.0", Some("0.10")),
            ("1.0.0", Some("1")),
            ("1.4.2", Some("1")),
            ("12.0.3", Some("12")),
            ("0.2.0+b86ddf6", Some("0.2")),
            ("0.2.0-rc.1", Some("0.2")),
            ("1.0.0-rc.1+b86ddf6", Some("1")),
            ("", None),
            ("0.1", None),
            ("0.1.0.0", None),
            ("0.x.0", None),
            ("v0.1.0", None),
            ("-0.2.0", None),
        ] {
            assert_eq!(identity(version).as_deref(), expected, "{version}");
        }
        assert!(identity(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn a_journal_of_another_identity_is_void_and_says_which() {
        assert_eq!(same(Some("0.2.0"), "0.2.7"), Ok(()));
        assert_eq!(same(Some("0.2.7"), "0.2.0"), Ok(()), "a way back too");
        assert_eq!(same(Some("1.2.0"), "1.0.4"), Ok(()));
        for (theirs, ours) in [("0.1.0", "0.2.0"), ("0.2.0", "0.1.0"), ("0.9.0", "1.0.0")] {
            let why = same(Some(theirs), ours).unwrap_err();
            let named = format!("on engine {theirs} and this is engine {ours}:");
            assert!(why.contains(&named), "{why}");
        }
        let odd = same(Some("0.3.0-a\nb"), "0.2.0").unwrap_err();
        assert!(odd.contains("on engine 0.3.0 and"), "{odd}");
        for theirs in [None, Some("no version\nat all")] {
            let why = same(theirs, "0.1.0").unwrap_err();
            assert!(why.contains("names no version"), "{why}");
        }
    }

    #[test]
    fn a_replays_version_reads_whatever_its_format() {
        let replay = "[replay]\nformat = 99\nengine = \"0.4.2\"\nnew = [1]\n[more]\nx = 1\n";
        assert_eq!(version_of(replay).as_deref(), Some("0.4.2"));
        for other in ["", "[replay]\nformat = 1\n", "not a file"] {
            assert_eq!(version_of(other), None, "{other}");
        }
    }
}
