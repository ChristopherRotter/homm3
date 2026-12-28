//! The formats of the append-only logs (E22 M2 T3): the player log (`players`) and each ladder's
//! (`ladders`) say in a line of their own which format their lines have from there on, and which
//! build wrote it: `{"Format":{"version":1,"by":"h3-server 0.1.0"}}`. A new log starts with it; a
//! log of an older format gets it before the first line this build adds, in the same write
//! (`crate::journal::Log`). So a log a newer build only opened stays the older build's: one
//! that fails to start, or stops before it adds a line, locks nobody out.
//!
//! - **A newer server reads every older log**, one without a format line too (format 0: the logs
//!   of the builds before E22 M2). A step of a log's version (a new kind of line, a line's new
//!   form) keeps the reading of every format before it, with a log of that format as a test's
//!   fixture (`tests/release-0.1.0/`).
//! - **An older build that meets a newer log stops** at the format line, before the first line it
//!   might not know, with the versions and the way back ([`format`]).
//!
//! Nothing is rewritten: a log stays the lines written so far. Provisional (E22 M2): the line, its
//! place, the versions' start at 1.

use serde::{Deserialize, Serialize};

/// A log's format line.
#[derive(Serialize, Deserialize)]
struct Line {
    #[serde(rename = "Format")]
    format: Format,
}

/// What it says. A later build's may say more: unknown fields are no error here.
#[derive(Serialize, Deserialize)]
struct Format {
    /// The format of the lines after it.
    version: u32,
    /// The build that wrote it (`crate::server_name`).
    by: String,
}

/// How a format line starts: no other line of a log does.
const START: &str = "{\"Format\":";

/// The format a log has after its line `line`, if that is a format line (`None`: one of the log's
/// own lines). Why this build does not read the log on, if it knows its formats only up to
/// `known`.
pub(crate) fn format(line: &str, known: u32) -> Result<Option<u32>, String> {
    if !line.starts_with(START) {
        return Ok(None);
    }
    let Format { version, by } = serde_json::from_str::<Line>(line)
        .map_err(|e| crate::journal::json(&e))?
        .format;
    if version <= known {
        return Ok(Some(version));
    }
    // The line is another build's: its name is shown only if it looks like one.
    let named = by.len() <= 64 && by.bytes().all(|b| b.is_ascii_graphic() || b == b' ');
    let by = if named { by.as_str() } else { "a newer build" };
    Err(format!(
        "the log is in format {version} from here on, written by {by}; this build ({}) reads \
         formats up to {known}. Run that version or a newer one, or go back by restoring the \
         backup taken before the upgrade (`{} restore`)",
        crate::version::build(),
        crate::program()
    ))
}

/// The line a log in format `written` (0: without a format line) needs before this build, which
/// writes format `current`, adds a line of its own (`crate::journal::Log::needs_format`); none if
/// it says so already.
pub(crate) fn needed(written: u32, current: u32) -> Option<String> {
    (written < current).then(|| line(current))
}

/// The format line of format `version`, written by this build.
fn line(version: u32) -> String {
    let format = Format {
        version,
        by: crate::server_name(),
    };
    // A number and a string always serialize.
    serde_json::to_string(&Line { format }).unwrap_or_default()
}

/// The highest format the log `text` names in its complete lines (0 for none): what a backup says
/// of it. Why not, if this build knows its formats only up to `known`.
pub(crate) fn highest(text: &str, known: u32) -> Result<u32, String> {
    let mut highest = 0;
    for (i, line) in text.lines().enumerate() {
        let version = format(line, known).map_err(|e| format!("line {}: {e}", i + 1))?;
        highest = highest.max(version.unwrap_or(0));
    }
    Ok(highest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_line_says_the_format_and_the_build() {
        let first = needed(0, 1).unwrap();
        let by = crate::server_name();
        assert_eq!(
            first,
            format!("{{\"Format\":{{\"version\":1,\"by\":\"{by}\"}}}}")
        );
        assert_eq!(format(&first, 1), Ok(Some(1)));
        assert_eq!((needed(1, 1), needed(1, 2).is_some()), (None, true));
        assert_eq!(format("{\"Listed\":{}}", 1), Ok(None), "a log's own line");
        // A later build's line may say more.
        let more = "{\"Format\":{\"version\":1,\"by\":\"x\",\"engine\":\"0.9\"}}";
        assert_eq!(format(more, 1), Ok(Some(1)));
        assert!(format("{\"Format\":{}}", 1).is_err());
        assert_eq!(highest(&format!("{{}}\n{more}\n{{}}\n"), 1), Ok(1));
        assert_eq!(highest("{}\n", 1), Ok(0));
    }

    #[test]
    fn a_newer_format_names_the_versions_and_the_way_back() {
        let newer = "{\"Format\":{\"version\":3,\"by\":\"h3-server 0.4.0\"}}";
        let why = format(newer, 2).unwrap_err();
        for part in [
            "format 3",
            "written by h3-server 0.4.0",
            &crate::version::build(),
            "up to 2",
            "restoring the backup",
        ] {
            assert!(why.contains(part), "{part}: {why}");
        }
        // What is no build's name is not shown.
        let odd = format("{\"Format\":{\"version\":3,\"by\":\"\\u001b[2J\"}}", 2).unwrap_err();
        assert!(odd.contains("written by a newer build"), "{odd}");
        let at = highest(&format!("{{}}\n{newer}\n"), 2).unwrap_err();
        assert!(at.starts_with("line 2: the log is in format 3"), "{at}");
    }
}
