//! A host's map uploaded over the wire (E24 M8 T2c2a; ADR-0018 point 11 as amended at E24 M8 T2,
//! from the map client lane's draft `docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`;
//! design `docs/epics/E24-design-m8.md` §8.7): the connection's open upload, filled by its pieces in
//! order until the file is whole.
//!
//! - **One at a time per connection, within places**: an upload holds one of the server's
//!   `[limits] host_map_uploads` and one of its address's `host_map_uploads_per_address` from its
//!   opening until its game is created or it is refused (`net::UploadPlace`).
//! - **Its size first**: the opening names the file's size, at most `host_map_file_bytes`; the
//!   pieces fill exactly that (one past it ends the upload), so the bytes held never pass it.
//! - **Paced, not counted**: its pieces are outside the message rates (the user, at T2c2's cut);
//!   the connection's task reads its next message only when the pieces so far are within
//!   `host_map_upload_rate` ([`paced`]), so a fast client waits in its socket, and an upload not
//!   whole within `host_map_upload_ms` ends.
//! - **Refused whole**: a piece out of order, empty, not base64 or past the size ends the upload
//!   (`BadPiece`); the whole file is then accepted off the task (`registry::accept_host_map`: the
//!   parse, the import, the game's start), and its game created as `CreateMapGame` creates an
//!   offer's (`registry::create_host_map`).
//! - **Or a game in setup's Begin** (E24 M8 T7b2b; [`Purpose::Begin`]): the same pieces, places,
//!   pace and time, opened by `SetupBegin` once the setup takes it; the whole file goes to the
//!   setup's thread, which judges it, and so does the word that the upload ended without it.
//!
//! *Provisional* (E24 M8 T2c2a): the pacing, the defaults.

use std::time::Duration;

use h3_protocol::codec;
use h3_protocol::upload;
use h3_protocol::wire::{ClientMessage, Refusal};
use tokio::time::Instant;

use crate::net::UploadPlace;
use crate::whole::host::Refused;

/// What an upload's file is for.
#[derive(Debug)]
pub(crate) enum Purpose {
    /// A new game (`UploadMap`).
    Create(Creation),
    /// The bound game in setup's Begin (`SetupBegin`; E24 M8 T7b2b).
    Begin,
}

/// The game an `UploadMap` creates.
#[derive(Debug)]
pub(crate) struct Creation {
    /// The opening's sequence number, which the game's `GameCreated` echoes.
    pub seq: u32,
    /// The rules for hosts' maps it is played under: their id.
    pub rules: String,
    /// The player whose seat its creator takes.
    pub player: u8,
    /// The players the server's computer plays (E24 M8 T4b), checked once the map is accepted.
    pub computers: Vec<u8>,
    /// Whether its game takes spectators.
    pub watchable: bool,
}

/// A connection's open upload.
#[derive(Debug)]
pub(crate) struct Upload {
    /// What its file is for.
    pub purpose: Purpose,
    /// When it ends unless whole.
    pub due: Instant,
    /// Its place among the server's and its address's uploads.
    pub place: UploadPlace,
    /// The file's size, as its opening named it.
    size: usize,
    /// The bytes so far.
    bytes: Vec<u8>,
    /// The next piece's number.
    next: u32,
}

impl Upload {
    /// An upload of a file of `size` bytes for `purpose`, due at `due`, holding `place`.
    pub(crate) const fn new(
        purpose: Purpose,
        size: usize,
        due: Instant,
        place: UploadPlace,
    ) -> Self {
        Self {
            purpose,
            due,
            place,
            size,
            bytes: Vec::new(),
            next: 0,
        }
    }

    /// Adds the piece numbered `index` of base64 text `data`: how many bytes it held, or
    /// `BadPiece` (out of order, empty, not base64, past the size), which ends the upload.
    pub(crate) fn add(&mut self, index: u32, data: &str) -> Result<usize, Refusal> {
        let left = self.size - self.bytes.len();
        let piece = (index == self.next)
            .then(|| upload::decode(data))
            .flatten()
            .filter(|piece| (1..=left).contains(&piece.len()))
            .ok_or(Refusal::BadPiece)?;
        self.bytes.extend_from_slice(&piece);
        self.next = self.next.saturating_add(1);
        Ok(piece.len())
    }

    /// Whether the file is whole.
    pub(crate) fn whole(&self) -> bool {
        self.bytes.len() == self.size
    }

    /// What the file is for, and the file.
    pub(crate) fn into_file(self) -> (Purpose, File) {
        let (bytes, place) = (self.bytes, self.place);
        (self.purpose, File { bytes, place })
    }
}

/// An upload's whole file, which holds its place until it is judged.
#[derive(Debug)]
pub(crate) struct File {
    /// Its bytes.
    pub bytes: Vec<u8>,
    /// Its place among the server's and its address's uploads.
    pub place: UploadPlace,
}

/// The piece `frame` holds, if it is a `MapPiece` within `max_frame` bytes: its number and text.
pub(crate) fn piece(frame: &[u8], max_frame: usize) -> Option<(u32, String)> {
    match codec::decode_client(frame, max_frame) {
        Ok(ClientMessage::MapPiece { index, data }) => Some((index, data)),
        _ => None,
    }
}

/// When the connection's next message may be read after a piece of `bytes` bytes read at `now`,
/// at `rate` bytes a second, the pieces before it having paced it until `reading`: a client
/// slower than the pace saves up nothing.
pub(crate) fn paced(reading: Option<Instant>, now: Instant, bytes: usize, rate: u64) -> Instant {
    let from = reading.map_or(now, |at| at.max(now));
    let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
    from + Duration::from_nanos(bytes.saturating_mul(1_000_000_000) / rate.max(1))
}

impl Refused {
    /// The wire's refusal of a host's map (E24 M8 T2c2a): its kind alone, the reason is not told.
    pub(crate) const fn refusal(&self) -> Refusal {
        match self {
            Self::NoSuchRules => Refusal::NoSuchRules,
            Self::TooLarge => Refusal::MapTooLarge,
            Self::Unreadable(_) => Refusal::MapUnreadable,
            Self::Unimportable(_) => Refusal::MapUnimportable,
            Self::CannotStart(_) => Refusal::MapCannotStart,
            Self::OtherMap => Refusal::OtherMap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pieces_bytes_pace_the_next_read_and_a_slow_client_saves_up_nothing() {
        let now = Instant::now();
        let second = Duration::from_secs(1);
        assert_eq!(paced(None, now, 4096, 4096), now + second);
        // Behind the pace, the next piece waits for the ones before it.
        let later = paced(Some(now + second), now, 2048, 4096);
        assert_eq!(later, now + second + second / 2);
        // A client slower than the pace starts afresh.
        assert_eq!(
            paced(Some(now), now + second, 1024, 4096),
            now + second + second / 4
        );
    }

    #[test]
    fn a_hosts_maps_refusal_tells_its_kind_alone() {
        let why = || String::from("why");
        for (refused, refusal) in [
            (Refused::NoSuchRules, Refusal::NoSuchRules),
            (Refused::TooLarge, Refusal::MapTooLarge),
            (Refused::Unreadable(why()), Refusal::MapUnreadable),
            (Refused::Unimportable(why()), Refusal::MapUnimportable),
            (Refused::CannotStart(why()), Refusal::MapCannotStart),
            (Refused::OtherMap, Refusal::OtherMap),
        ] {
            assert_eq!(refused.refusal(), refusal);
        }
    }
}
