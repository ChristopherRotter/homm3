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
//!   `host_map_upload_rate`, each a whole frame's bytes whatever it holds ([`paced`]; E24 M8 T9: a
//!   file in one-byte pieces would cost the server a frame a byte), so a fast client waits in its
//!   socket; an upload not whole within `host_map_upload_ms` ends, and so does one that brings no
//!   piece within `host_map_piece_ms` (E24 M8 T9: an open one keeps a place from the others). Its
//!   end without a game leaves the lobby's deadline as it was.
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

use crate::config::Limits;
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
    /// Its place among the server's and its address's uploads.
    pub place: UploadPlace,
    /// The file's size, as its opening named it.
    size: usize,
    /// The bytes so far.
    bytes: Vec<u8>,
    /// The next piece's number.
    next: u32,
    /// When it ends unless whole.
    whole_by: Instant,
    /// When it ends unless its next piece came.
    piece_by: Instant,
}

impl Upload {
    /// An upload of a file of `size` bytes for `purpose`, holding `place`, opened at `now` within
    /// `limits`.
    pub(crate) fn new(
        purpose: Purpose,
        (size, place): (usize, UploadPlace),
        now: Instant,
        limits: &Limits,
    ) -> Self {
        let mut opened = Self {
            purpose,
            place,
            size,
            bytes: Vec::new(),
            next: 0,
            whole_by: now + Duration::from_millis(limits.host_map_upload_ms),
            piece_by: now,
        };
        opened.awaits(now, limits);
        opened
    }

    /// Its next piece is read from `at` on: it ends unless one comes within `limits`' time for a
    /// piece from then.
    pub(crate) fn awaits(&mut self, at: Instant, limits: &Limits) {
        self.piece_by = at + Duration::from_millis(limits.host_map_piece_ms);
    }

    /// When it ends as it is: its file not whole in time, or no further piece.
    pub(crate) fn due(&self) -> Instant {
        self.whole_by.min(self.piece_by)
    }

    /// Adds the piece numbered `index` of base64 text `data`, or refuses it, `BadPiece` (out of
    /// order, empty, not base64, past the size), which ends the upload.
    pub(crate) fn add(&mut self, index: u32, data: &str) -> Result<(), Refusal> {
        let left = self.size - self.bytes.len();
        let piece = (index == self.next)
            .then(|| upload::decode(data))
            .flatten()
            .filter(|piece| (1..=left).contains(&piece.len()))
            .ok_or(Refusal::BadPiece)?;
        self.bytes.extend_from_slice(&piece);
        self.next = self.next.saturating_add(1);
        Ok(())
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

/// When the connection's next message may be read after a piece read at `now`, within `limits`, the
/// pieces before it having paced it until `reading`: a client slower than the pace saves up
/// nothing. A piece costs a whole frame's bytes, however few it holds (E24 M8 T9): what it costs
/// the server is its frame's parse, and a full piece's frame is a whole one.
pub(crate) fn paced(reading: Option<Instant>, now: Instant, limits: &Limits) -> Instant {
    let from = reading.map_or(now, |at| at.max(now));
    let frame = u64::try_from(limits.max_frame).unwrap_or(u64::MAX);
    let rate = limits.host_map_upload_rate.max(1);
    from + Duration::from_nanos(frame.saturating_mul(1_000_000_000) / rate)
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
    fn a_piece_paces_the_next_read_by_a_whole_frame_and_a_slow_client_saves_up_nothing() {
        let now = Instant::now();
        let second = Duration::from_secs(1);
        // Frames of 4 KiB at 8 KiB a second.
        let limits = Limits {
            max_frame: 4096,
            host_map_upload_rate: 8192,
            ..Limits::default()
        };
        assert_eq!(paced(None, now, &limits), now + second / 2);
        // Behind the pace, the next piece waits for the ones before it.
        let later = paced(Some(now + second), now, &limits);
        assert_eq!(later, now + second + second / 2);
        // A client slower than the pace starts afresh.
        let afresh = paced(Some(now), now + second, &limits);
        assert_eq!(afresh, now + second + second / 2);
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
