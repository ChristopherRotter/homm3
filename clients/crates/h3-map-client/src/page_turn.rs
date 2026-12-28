//! The spell book's page turns' clips (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md`
//! §6.58): `h3_map_view::page_turn`'s two Smacker clips read from the video archives (the
//! installation's `Data/Video.vid`, else the repository's stand-in, `original-data/
//! battle-videos.vid`), and their play over a hosted book ([`Turns`]: the cast button's
//! `crate::book_play`, the hero screen's `crate::hero_play`). Read once a play
//! (`crate::window::Session::read_page_turns`), their frames decoded as a book first turns that way.
//! A clip that is in no archive or does not read plays nothing, as the original's that does not
//! open. The battle's book plays them itself (`h3_battle_client::battle`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_map_view::batch::Batch;
use h3_map_view::book::{Book, Clips};
use h3_map_view::page_turn::{self, AT, Clip, FILES};
use h3_render::Bugs;
use h3_ui::book::{BookLayout, Turn};

use crate::window::Session;

/// How often a playing clip is looked at, ms (*provisional*: the original's loop spins).
const POLL_MS: u64 = 10;

/// The video archives the clips are looked up in, in order: the tavern's clip's
/// (`crate::tavern::archives_of`), then the repository's stand-in of the battle's clips, which holds
/// the turns'.
pub(crate) fn archives_of(install: &Path) -> Vec<PathBuf> {
    let mut archives = crate::tavern::archives_of(install);
    archives.push(h3_battle_client::assets::original_data().join("battle-videos.vid"));
    archives
}

/// The two clips' files with what their headers say (none: not found, or it does not read) and
/// what to tell of one missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageTurns {
    clips: [Option<(Clip, Vec<u8>)>; 2],
    pub(crate) missing: Vec<String>,
}

impl PageTurns {
    /// The clips in `archives`.
    pub(crate) fn read(archives: &[PathBuf]) -> Self {
        let mut missing = Vec::new();
        let clips = FILES.map(|name| {
            crate::tavern::clip_bytes(archives, name)
                .ok_or_else(|| "in no video archive".to_owned())
                .and_then(|bytes| {
                    let clip = Clip::read(&bytes).map_err(|e| format!("{e:?}"))?;
                    Ok((clip, bytes))
                })
                .map_err(|why| missing.push(format!("the page turn's {name} not shown: {why}")))
                .ok()
        });
        Self { clips, missing }
    }

    /// What a book's turns play, in the profile `bugs`.
    pub(crate) fn clips(&self, bugs: Bugs) -> Clips {
        Clips {
            clips: self.clips.each_ref().map(|c| c.as_ref().map(|c| c.0)),
            bugs,
        }
    }

    /// The pictures of `turn`'s clip's frames over the book of `layout` given to `batch`, unless they
    /// are there.
    ///
    /// # Errors
    /// The clip is not there or does not decode.
    pub(crate) fn give(
        &self,
        batch: &mut Batch,
        turn: Turn,
        (layout, bugs): (&BookLayout, Bugs),
    ) -> Result<(), String> {
        if batch.picture(&page_turn::picture(turn, 0)).is_some() {
            return Ok(());
        }
        let (_, bytes) = (self.clips[page_turn::index(turn)].as_ref()).ok_or("no clip")?;
        let at = [0, 1].map(|k| u32::try_from(layout.dialog.place[k] + AT[k]).unwrap_or(0));
        let pictures = page_turn::pictures(bytes, at, bugs).map_err(|e| format!("{e:?}"))?;
        for (frame, picture) in (0_u32..).zip(pictures) {
            batch.add_picture(&page_turn::picture(turn, frame), picture);
        }
        Ok(())
    }
}

/// A hosted book's turns: the play's clips (none: Animate SpellBook off, or none read) and the
/// host's milliseconds of the first turn and of the last look.
#[derive(Debug, Default)]
pub(crate) struct Turns {
    clips: Option<Arc<PageTurns>>,
    since: Option<u64>,
    at: u64,
}

impl Turns {
    /// The turns of `book`, just opened, as the session `s` has them now.
    pub(crate) fn of(s: &dyn Session, book: &mut Book, bugs: Bugs) -> Self {
        let clips = s.page_turns();
        if let Some(clips) = &clips {
            book.animate(clips.clips(bugs));
        }
        Self {
            clips,
            ..Self::default()
        }
    }

    /// The host's pass, or an input's end, at its `now`: a clip just opened has its pictures given
    /// to `batch` (one that does not decode is stopped, `lines` told), the playing one goes on.
    /// Whether the book's drawing changed.
    pub(crate) fn pass(
        &mut self,
        book: &mut Book,
        (batch, lines): (&mut Batch, &mut Vec<String>),
        now: u64,
    ) -> bool {
        let (Some(turn), Some(clips)) = (book.turning(), &self.clips) else {
            return false;
        };
        if let Err(why) = clips.give(batch, turn, (&book.layout, book.profile())) {
            lines.push(format!("the page turn's clip stopped: {why}"));
            book.stop();
            return true;
        }
        self.at = now;
        let since = *self.since.get_or_insert(now);
        book.tick(u32::try_from(now.saturating_sub(since)).unwrap_or(u32::MAX))
    }

    /// The host's millisecond the clip over `book` is looked at next; none while none plays.
    pub(crate) fn due(&self, book: Option<&Book>) -> Option<u64> {
        let _turn = book?.turning()?;
        Some(self.at.saturating_add(POLL_MS))
    }
}
