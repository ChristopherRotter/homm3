//! What the copy ([`crate::copy`]) and the update ([`crate::update`]) of a player's start have in
//! common (E22 M4 T8): the folder each does its work in until all of it is there. A file in it says
//! what the folder is, so that one left by a start that was broken off is known for this program's own
//! and nobody else's is touched; and it is held locked while the work goes on, so that two starts do
//! not work in one folder.

use std::fs::{self, File};
use std::io::{self, Read, Seek as _, Write as _};
use std::path::Path;

use crate::writes;

/// What stands behind the name of what is not whole yet.
pub(crate) const PART: &str = ".part";

/// The bytes read at a time.
pub(crate) const PIECE: u64 = 1 << 20;

/// The bytes written before the disk is waited for: a player who watches sees it go on.
const SYNCED: u64 = 64 << 20;

/// What lies at a place this program wants for a folder of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum There {
    Nothing,
    Empty,
    /// This program's own: the file that says so is in it.
    Ours,
    /// Anything else: a file, a link, a folder with something in it.
    Another,
}

/// What lies at `folder`, whose own file would be `about`.
///
/// # Errors
/// It cannot be looked at.
pub(crate) fn look(folder: &Path, about: &str) -> Result<There, String> {
    let failed = |e: io::Error| format!("{}: {e}", folder.display());
    let there = match folder.symlink_metadata() {
        Ok(there) => there,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(There::Nothing),
        Err(e) => return Err(failed(e)),
    };
    // A link is never followed here, a junction of Windows' neither: `is_dir` is false for both.
    if !there.is_dir() {
        return Ok(There::Another);
    }
    if fs::read_dir(folder).map_err(failed)?.next().is_none() {
        return Ok(There::Empty);
    }
    Ok(if is_file(&folder.join(about)) {
        There::Ours
    } else {
        There::Another
    })
}

/// Whether `path` is a file itself, no link to one.
pub(crate) fn is_file(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|there| there.is_file())
}

/// Whether `path` is a folder itself, no link to one.
pub(crate) fn is_dir(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|there| there.is_dir())
}

/// Begins the work in `folder`: made, with the file `about` that says so in `text`, open and locked
/// for as long as the work goes on.
///
/// # Errors
/// The folder's or the file's; another start's work there.
pub(crate) fn begin(folder: &Path, about: &str, text: &str) -> io::Result<File> {
    writes::create_dir_all(folder)?;
    let mut file = writes::create_new(&folder.join(about))?;
    file.try_lock()
        .map_err(|e| io::Error::new(io::ErrorKind::WouldBlock, e.to_string()))?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(file)
}

/// Whether nobody works in `folder` now: what is there is of a start that was broken off.
///
/// # Errors
/// Somebody does, or the file `about` cannot be opened.
pub(crate) fn idle(folder: &Path, about: &str) -> Result<(), String> {
    let path = folder.join(about);
    let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.try_lock().map_err(|_| {
        format!(
            "{}: another start of this program is at work there now",
            folder.display()
        )
    })?;
    end(file);
    Ok(())
}

/// The work of `held` ([`begin`]'s) is over. The lock is given back before the file is closed: a program
/// just being started by another thread may have it open a moment longer.
pub(crate) fn end(held: File) {
    // Closed below, which gives it back as well.
    let _ = held.unlock();
}

/// Whether the files `a` and `b` hold the same.
///
/// # Errors
/// One of them does not read.
pub(crate) fn alike(a: &Path, b: &Path) -> io::Result<bool> {
    if a.metadata()?.len() != b.metadata()?.len() {
        return Ok(false);
    }
    let sum = |path| through(&mut File::open(path)?, &mut |_| Ok(true));
    Ok(sum(a)? == sum(b)?)
}

/// Copies `from`, `bytes` long, to the new file `to`: that file, still open, and whether it is the
/// same once read back; none when `tell`, given the bytes of each piece written or read back, said
/// to stop.
///
/// # Errors
/// Either file's.
pub(crate) fn copied(
    from: &Path,
    to: &Path,
    bytes: u64,
    tell: &mut dyn FnMut(u64) -> bool,
) -> io::Result<Option<(File, bool)>> {
    let mut from = File::open(from)?;
    let mut copy = writes::create_new(to)?;
    let mut waiting = 0;
    let read = through(&mut from, &mut |piece| {
        copy.write_all(piece)?;
        let bytes = piece.len() as u64;
        waiting += bytes;
        if waiting >= SYNCED {
            copy.sync_data()?;
            waiting = 0;
        }
        Ok(tell(bytes))
    })?;
    copy.sync_all()?;
    copy.rewind()?;
    let written = through(&mut copy, &mut |piece| Ok(tell(piece.len() as u64)))?;
    let (Some(read), Some(written)) = (read, written) else {
        return Ok(None);
    };
    Ok(Some((copy, read == written && read.0 == bytes)))
}

/// Reads `file` to its end, each piece given to `each`: its length and its sum; none when `each`
/// said to stop.
fn through(
    file: &mut File,
    each: &mut dyn FnMut(&[u8]) -> io::Result<bool>,
) -> io::Result<Option<(u64, u64)>> {
    let mut piece = Vec::new();
    let (mut bytes, mut sum) = (0, 0);
    loop {
        piece.clear();
        // Whole pieces but for the last, so that the sum is of the same words both times.
        let read = Read::by_ref(file).take(PIECE).read_to_end(&mut piece)?;
        if read == 0 {
            return Ok(Some((bytes, sum)));
        }
        bytes += read as u64;
        sum = summed(sum, &piece);
        if !each(&piece)? {
            return Ok(None);
        }
    }
}

/// `sum` with `piece`'s bytes in it, eight at a time: quick, and any one word changed changes it. It
/// finds a fault, not a forger.
fn summed(sum: u64, piece: &[u8]) -> u64 {
    piece.chunks(8).fold(sum, |sum, word| {
        let mut eight = [0; 8];
        eight[..word.len()].copy_from_slice(word);
        (sum.rotate_left(5) ^ u64::from_le_bytes(eight)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
    })
}

#[cfg(test)]
mod tests {
    use super::summed;

    #[test]
    fn a_word_changed_or_moved_changes_the_sum() {
        let bytes: Vec<u8> = (0..64).collect();
        let sum = summed(0, &bytes);
        for at in 0..bytes.len() {
            let mut other = bytes.clone();
            other[at] ^= 1;
            assert_ne!(summed(0, &other), sum, "{at}");
        }
        let mut other = bytes.clone();
        other.rotate_left(8);
        assert_ne!(summed(0, &other), sum);
        assert_eq!(summed(summed(0, &bytes[..32]), &bytes[32..]), sum);
    }
}
