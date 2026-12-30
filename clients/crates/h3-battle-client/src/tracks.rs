//! The music's tracks decoded while they play (E24 L11, `docs/epics/E24-design-last.md` §9.113):
//! the original's music thread opens a track's file and starts its stream at once
//! (`music_thread` 0x59A9F4, 0x59AB2F), so a track asked for is heard within a few milliseconds.
//! Ours was decoded whole first, a fifth of a second for two minutes of it: a silence between two
//! tracks the original has not.
//!
//! A track is read and decoded on a thread of its own ([`open`]): its length by its frames' headers
//! and its first [`PART_MS`] at once ([`Decoding::take`]), then the rest a part at a time, hundreds
//! of times faster than it plays. The host's sound ([`crate::audio::HostSound`]) plays it from
//! there; the loop's end needs the length alone.
//!
//! An adapter: it reads the installation's `MP3` folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use nanomp3::SliceReader;

use crate::audio::Music;
use crate::gate::find_ci;

/// How much of a track each part holds, in ms (the music is queued a second ahead).
const PART_MS: usize = 2_000;

/// A track of the music as far as it is decoded: its format and length, its samples so far and,
/// while its thread decodes, the rest to come.
#[derive(Debug)]
pub struct Track {
    /// Its rate, its channels and the samples decoded.
    music: Music,
    /// Its length in frames.
    frames: u64,
    /// The parts to come, none once whole.
    rest: Option<Receiver<Vec<i16>>>,
}

impl From<Music> for Track {
    /// A track decoded whole.
    fn from(music: Music) -> Self {
        let frames = music.2.len() / usize::from(music.1.max(1));
        Self {
            music,
            frames: u64::try_from(frames).unwrap_or(u64::MAX),
            rest: None,
        }
    }
}

impl Track {
    /// Its rate and channels.
    #[must_use]
    pub const fn format(&self) -> (u32, u16) {
        (self.music.0, self.music.1)
    }

    /// Its length in frames.
    #[must_use]
    pub const fn frames(&self) -> u64 {
        self.frames
    }

    /// Its samples from frame `from`, `frames` of them, waited for where its thread has not decoded
    /// them yet (a few milliseconds a second); none past its end.
    pub fn samples(&mut self, from: u64, frames: u64) -> &[i16] {
        let channels = usize::from(self.music.1);
        let at = |frame: u64| {
            let frame = usize::try_from(frame.min(self.frames)).unwrap_or(usize::MAX);
            frame.saturating_mul(channels)
        };
        let (start, end) = (at(from), at(from.saturating_add(frames)));
        self.decoded(end);
        self.music.2.get(start..end).unwrap_or_default()
    }

    /// The parts come so far taken, none waited for.
    pub fn collect(&mut self) {
        self.decoded(0);
    }

    /// The parts taken until `until` samples are there, waited for, then those come besides; past
    /// the last one the track is whole: a length its headers gave and its frames do not is silence,
    /// so that the music goes on by the length it knows.
    fn decoded(&mut self, until: usize) {
        while let Some(rest) = &self.rest {
            let part = if self.music.2.len() < until {
                rest.recv().map_err(|_| TryRecvError::Disconnected)
            } else {
                rest.try_recv()
            };
            match part {
                Ok(part) => self.music.2.extend(part),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    let whole = usize::try_from(self.frames).unwrap_or(usize::MAX);
                    (self.music.2).resize(whole.saturating_mul(usize::from(self.music.1)), 0);
                    self.rest = None;
                }
            }
        }
    }
}

/// A track being opened on its thread: its first part comes with its length ([`Decoding::take`]).
#[derive(Debug)]
pub struct Decoding {
    opened: Receiver<Result<Track, String>>,
    /// What [`Decoding::ready`] found.
    found: Option<Result<Track, String>>,
}

/// The track `name` of the installation at `install` (`MP3/<name>.mp3`, found ignoring case) read
/// and decoded on a thread of its own.
#[must_use]
pub fn open(install: &Path, name: &str) -> Decoding {
    let (first, opened) = channel();
    let (install, name): (PathBuf, String) = (install.to_owned(), name.to_owned());
    // One the system refuses drops its channel: told at the take as a failure.
    let _ = thread::Builder::new()
        .name(format!("music {name}"))
        .spawn(move || decode(&install, &name, &first));
    Decoding {
        opened,
        found: None,
    }
}

impl Decoding {
    /// Whether [`Decoding::take`] waits for nothing.
    pub fn ready(&mut self) -> bool {
        if self.found.is_none() {
            self.found = match self.opened.try_recv() {
                Ok(found) => Some(found),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err(STOPPED.to_owned())),
            };
        }
        self.found.is_some()
    }

    /// The track with its first part, waited for (its file read, its headers counted, two seconds
    /// decoded: a few milliseconds).
    ///
    /// # Errors
    /// The file is missing or cannot be read, or holds no audio.
    pub fn take(self) -> Result<Track, String> {
        let found = self.found.or_else(|| self.opened.recv().ok());
        found.unwrap_or_else(|| Err(STOPPED.to_owned()))
    }
}

/// Why a track whose thread ended before its first part has none.
const STOPPED: &str = "its decoding stopped";

/// The thread's work: the track read, its first part sent with its length on `first`, then the rest.
fn decode(install: &Path, name: &str, first: &Sender<Result<Track, String>>) {
    let bytes = match read(install, name) {
        Ok(bytes) => bytes,
        Err(e) => {
            let _ = first.send(Err(e));
            return;
        }
    };
    let mut reader = SliceReader::<i16>::new(&bytes);
    let (rate, channels) = (
        reader.sample_rate(),
        reader.channels().map_or(0, |c| c as u16),
    );
    let frames = reader.total_samples().unwrap_or(0);
    // A track whose frames do not decode holds no samples (M2 T6a, the reviewer's R2-1: the music's
    // fade waited for them for ever).
    let size = usize::try_from(rate).unwrap_or(0) * usize::from(channels) * PART_MS / 1_000;
    let mut left = usize::try_from(frames).unwrap_or(0) * usize::from(channels);
    let mut part = || {
        let mut samples = vec![0; size.min(left)];
        let n = reader.read(&mut samples).unwrap_or(0);
        samples.truncate(n);
        left -= n;
        samples
    };
    let mut start = part();
    if start.is_empty() {
        let _ = first.send(Err(format!("MP3/{name}.mp3: holds no audio")));
        return;
    }
    // The whole track's room made here, not as the parts come where it plays.
    start.reserve_exact(usize::try_from(frames).unwrap_or(0) * usize::from(channels) - start.len());
    let (more, rest) = channel();
    let track = Track {
        music: (rate, channels, start),
        frames,
        rest: Some(rest),
    };
    let mut wanted = first.send(Ok(track)).is_ok();
    while wanted {
        let samples = part();
        wanted = !samples.is_empty() && more.send(samples).is_ok();
    }
}

/// The bytes of the track `name` of the installation at `install`.
fn read(install: &Path, name: &str) -> Result<Vec<u8>, String> {
    let file = format!("{name}.mp3");
    let path = find_ci(install, "MP3")
        .and_then(|folder| find_ci(&folder, &file))
        .map_err(|e| format!("MP3/{file}: {e}"))?;
    fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The installation the tests read, if the checkout has one.
    fn install() -> Option<PathBuf> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../original-data/install");
        path.join("MP3").is_dir().then_some(path)
    }

    /// A track of `parts` of `each` samples, `frames` frames of 2 channels by its headers.
    fn coming(parts: Vec<Vec<i16>>, frames: u64) -> Track {
        let (more, rest) = channel();
        for part in parts {
            more.send(part).unwrap();
        }
        Track {
            music: (44_100, 2, vec![1, 2]),
            frames,
            rest: Some(rest),
        }
    }

    #[test]
    fn a_track_s_samples_come_as_its_thread_decodes_them() {
        // The first part alone, the rest taken as the music asks for it; past the last one whole.
        let mut track = coming(vec![vec![3, 4], vec![5, 6]], 3);
        assert_eq!((track.format(), track.frames()), ((44_100, 2), 3));
        assert_eq!(track.samples(0, 1), [1, 2]);
        assert_eq!(track.samples(1, 5), [3, 4, 5, 6]);
        assert_eq!(track.samples(3, 1), [0_i16; 0]);
        track.collect();
        assert!(track.rest.is_none());
        assert_eq!(track.samples(2, 1), [5, 6]);
        // A length its headers gave past its frames: silence to it; one short of them: no more.
        assert_eq!(coming(Vec::new(), 3).samples(0, 3), [1, 2, 0, 0, 0, 0]);
        let mut long = coming(vec![vec![3, 4], vec![5, 6]], 2);
        assert_eq!(long.samples(0, 9), [1, 2, 3, 4]);
        // One decoded whole.
        let mut whole = Track::from((44_100, 2, vec![7, 8, 9, 9]));
        assert_eq!((whole.frames(), whole.samples(1, 1)), (2, &[9, 9][..]));
    }

    #[test]
    fn a_track_that_is_missing_or_holds_no_audio_says_why() {
        let dir = std::env::temp_dir().join(format!("h3-tracks-{}", std::process::id()));
        fs::create_dir_all(dir.join("MP3")).unwrap();
        fs::write(dir.join("MP3/Noise.mp3"), [0; 600]).unwrap();
        let mut gone = open(&dir, "Gone");
        while !gone.ready() {
            thread::yield_now();
        }
        assert!(gone.take().unwrap_err().starts_with("MP3/Gone.mp3: "));
        let noise = open(&dir, "noise").take().unwrap_err();
        assert_eq!(noise, "MP3/noise.mp3: holds no audio");
        fs::remove_dir_all(&dir).unwrap();
        // A thread that ended without a word.
        let (first, opened) = channel();
        drop(first);
        let mut dead = Decoding {
            opened,
            found: None,
        };
        assert!(dead.ready());
        assert_eq!(dead.take().unwrap_err(), STOPPED);
    }

    #[test]
    fn the_installation_s_tracks_decode_in_parts_as_whole() {
        // Every track of the user's: the parts one after another the whole decoding's samples, as
        // many frames as its headers count (skipped without an installation).
        let Some(install) = install() else {
            eprintln!("skipped: no installation");
            return;
        };
        for entry in fs::read_dir(install.join("MP3")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let whole = nanomp3::decode_all::<i16>(&fs::read(&path).unwrap());
            let mut track = open(&install, &name).take().unwrap();
            assert_eq!(track.format(), (whole.sample_rate, 2), "{name}");
            let frames = track.frames();
            assert_eq!(frames * 2, whole.samples.len() as u64, "{name}");
            assert!(track.samples(0, frames) == whole.samples, "{name}");
        }
    }
}
