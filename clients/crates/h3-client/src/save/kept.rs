//! The saves of servers' games in the saves' folder (E24 M8, `docs/epics/E24-design-m8.md` §8.63,
//! *provisional*): each a small file beside this machine's own saves (`h3_map_client::saved`: where
//! the server keeps the game, its key, what a list shows), of the same names (`<name>.GM<n>`).
//!
//! - **Written** by play as the server made the save ([`write`]: its owner's alone where the system
//!   has such modes, for its key), the seat's automatic one as `AUTOSAVE.GM<n>`.
//! - **Listed** in Save's screen beside the others ([`entry`]), and by the network's load for the
//!   server open ([`of_server`]); Load Game's Single Scenario and Hot Seat leave them out (their
//!   games are the server's to load), and the network's load leaves this machine's own out
//!   (`MCL-STUB-97`: the original hosts any save).

use std::fs;
use std::io::Read as _;
use std::path::Path;

use h3_battle_client::connect::{read_pins, write_private};
use h3_map_client::saved::{BEGINS, Kept, MOST_BYTES};
use h3_map_client::setup as link;
use h3_view::shell::scenario::{Entry, Saved};

/// The save of a server's game in the file at `path`; none where the file is another's, or does not
/// open.
///
/// # Errors
/// It is one of these that does not read ([`Kept::read`]).
pub fn read(path: &Path) -> Result<Option<Kept>, String> {
    let mut text = vec![0; BEGINS.len()];
    let Ok(mut file) = fs::File::open(path) else {
        return Ok(None);
    };
    if file.read_exact(&mut text).is_err() || text != BEGINS.as_bytes() {
        return Ok(None);
    }
    let named = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    (file.take(MOST_BYTES).read_to_end(&mut text)).map_err(|e| named(&e))?;
    let text = String::from_utf8(text).map_err(|e| named(&e))?;
    Kept::read(&text).map(Some).map_err(|e| named(&e))
}

/// Writes `kept` to `path` whole, its owner's alone where the system has such modes.
///
/// # Errors
/// The file does not write.
pub fn write(path: &Path, kept: &Kept) -> Result<(), String> {
    write_private(path, &kept.write())
}

/// `kept`'s row and panel on the scenario screen, listed by its file's name `file`; its time the
/// server's when it made the save.
#[must_use]
pub fn entry(file: String, kept: &Kept) -> Entry {
    let entry = link::entry(&kept.summary);
    let saved = entry.saved.map(|saved| Saved {
        offset: h3_sdl::local_offset_at(saved.time),
        ..saved
    });
    Entry {
        file,
        saved,
        ..entry
    }
}

/// A save of a server's game and its file's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filed {
    /// The file's name in the saves' folder.
    pub file: String,
    /// The save.
    pub kept: Kept,
}

/// The saves in `dir` of the games of the server at `address`: dialed there, or at another address
/// whose server's key in the file `pins` is the same. What of the folder's does not read goes to
/// the second, a line each.
#[must_use]
pub fn of_server(dir: &Path, address: &str, pins: &Path) -> (Vec<Filed>, Vec<String>) {
    let keys = read_pins(pins).ok();
    let key = |at: &str| keys.as_ref().and_then(|keys| keys.key(at));
    let same = |at: &str| at == address || (key(at).is_some() && key(at) == key(address));
    let (mut filed, mut unread) = (Vec::new(), Vec::new());
    for (file, path) in crate::saves::files(dir).unwrap_or_default() {
        match read(&path) {
            Ok(Some(kept)) if same(&kept.address) => filed.push(Filed { file, kept }),
            // stub: MCL-STUB-97 (this machine's own saves, and another server's)
            Ok(_) => {}
            Err(why) => unread.push(why),
        }
    }
    (filed, unread)
}

#[cfg(test)]
pub(crate) mod tests;
