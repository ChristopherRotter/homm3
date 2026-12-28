//! The spell book's page turns (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md` §6.58; moved
//! here from `h3-map-view` on 2026-12-28, so that the battle's book plays them too): with
//! the option "Animate SpellBook" (0x698788, on by default) `spell_book_proc` 0x59D040 plays a clip
//! over the old page before it shows the new one: `PgTrnLft` or `PgTrnRgh` ([`Turn`]), Smacker clips
//! of `Video.vid` without sound (592 × 544, nine frames of 66.66 ms), at (13, 14) from the dialog's
//! corner, through `video_play_fullscreen` 0x5972D0.
//!
//! - **The clip's time:** `SmackWait` lets the first frame through a frame's time after the clip
//!   opened and each next one a frame's time later ([`smack_wait`]: the DLL's drift the comparisons',
//!   its even pace the client's); as the last frame is decoded the clip closes, so that one is
//!   never seen: the new page shows at once. The old page, its hint and all, stands meanwhile, and
//!   around the clip.
//! - **Meanwhile** the mouse is hidden and every input is the clip's: a key down (but F4), a left or
//!   a right press stops it, the new page at once; nothing else does anything.
//! - **A clip that does not open** plays nothing: the new page at once.
//!
//! The clips are the host's (its adapters read them): their headers ([`Clip::read`]) and their
//! frames' pictures ([`pictures`]).

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_assets::palette::Rgb;
use h3_assets::pcx::{Pcx, RgbImage};
use h3_render::Bugs;
use h3_smacker::check::Format;
use h3_smacker::{Decoder, Error, Rects};
use h3_ui::book::{BookLayout, Open, Turn};

use crate::scene::Draw;
use crate::shell::start::{SmackSchedule, shown_union, smack_period, smack_wait};

/// The clip's top left from the book's dialog's (0x59D1F1, 0x59D1F7).
pub const AT: [i32; 2] = [13, 14];

/// The clips' files in the video archives (the clip table's entries 0x24 and 0x25), the back's
/// and the on's.
pub const FILES: [&str; 2] = ["PgTrnLft.smk", "PgTrnRgh.smk"];

/// `turn`'s place among [`FILES`].
#[must_use]
pub const fn index(turn: Turn) -> usize {
    match turn {
        Turn::Back => 0,
        Turn::On => 1,
    }
}

/// The name of the picture of `turn`'s clip's frame `frame`, which the host gives the batch.
#[must_use]
pub fn picture(turn: Turn, frame: u32) -> String {
    format!("{}#{frame}", FILES[index(turn)])
}

/// What a clip's header says of its play: its frames and their time in 10 µs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    /// Its frames.
    pub frames: u32,
    /// A frame's time, in 10 µs.
    pub period: u32,
}

impl Clip {
    /// The clip of a Smacker file's `bytes`.
    ///
    /// # Errors
    /// The file does not read.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let clip = h3_smacker::Clip::parse(bytes)?;
        Ok(Self {
            frames: u32::try_from(clip.frames()).unwrap_or(u32::MAX),
            period: smack_period(clip.rate),
        })
    }

    /// The clip `since` ms after it opened, at its even pace (the client's profile, a
    /// [`Playing`] ticked there: a frame let through a period after the one before was due): what a
    /// viewer whose frames are drawn for a time of its clock asks (the battle's window).
    #[must_use]
    pub fn at(self, since: u32) -> Moment {
        // The `n`th frame's time (from 1), ms: the first whole one at or past its due time.
        let due = |n: u32| {
            let at = (u64::from(n) * u64::from(self.period)).div_ceil(100);
            u32::try_from(at).unwrap_or(u32::MAX)
        };
        let decoded = (u64::from(since) * 100)
            .checked_div(u64::from(self.period))
            .and_then(|n| u32::try_from(n).ok())
            .map_or(self.frames, |n| n.min(self.frames));
        let over = decoded == self.frames;
        Moment {
            frame: decoded.checked_sub(1).filter(|_| !over),
            began: due(decoded),
            next: (!over).then(|| due(decoded.saturating_add(1))),
        }
    }
}

/// A clip at a time since it opened ([`Clip::at`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// The frame on the screen: none before the first and once the last is decoded.
    pub frame: Option<u32>,
    /// When it came, ms after the clip opened (the clip's end once it is over).
    pub began: u32,
    /// When the next is decoded; none once the last is: the clip is over, the new page shows.
    pub next: Option<u32>,
}

/// A turn's clip over a book whose viewer draws for a time of its clock ([`Clip::at`]): the book as
/// it was before the turn, whose clip plays, and when it opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turning {
    before: Box<Open>,
    turn: Turn,
    clip: Clip,
    opened: u32,
}

impl Turning {
    /// `turn`'s `clip` opened at the clock's `opened` (ms) over the book as it was, `before`.
    #[must_use]
    pub fn new(before: Open, (turn, clip): (Turn, Clip), opened: u32) -> Self {
        Self {
            before: Box::new(before),
            turn,
            clip,
            opened,
        }
    }

    /// The clip at the clock's `t`, its times the clock's.
    #[must_use]
    pub fn at(&self, t: u32) -> Moment {
        let moment = self.clip.at(t.saturating_sub(self.opened));
        Moment {
            frame: moment.frame,
            began: self.opened.saturating_add(moment.began),
            next: moment.next.map(|next| self.opened.saturating_add(next)),
        }
    }

    /// The battle's draws at the clock's `t` (as [`crate::book::draws`]): the book as it was with
    /// the clip's frame ([`picture`], the host's) over it; none once the clip is over: the book as
    /// it is.
    #[must_use]
    pub fn draws(
        &self,
        t: u32,
        layout: &BookLayout,
        (players, player): (&str, u8),
    ) -> Option<Vec<Draw>> {
        let moment = self.at(t);
        moment.next?;
        let mut list = crate::book::draws(&self.before, layout, players, player);
        let [x, y] = layout.dialog.place;
        list.extend(moment.frame.map(|frame| {
            Draw::Dialog(h3_ui::ui::Draw::Picture {
                picture: picture(self.turn, frame),
                x: x + AT[0],
                y: y + AT[1],
                player: None,
                size: None,
            })
        }));
        Some(list)
    }
}

/// A clip under way: whose turn's, its time and the frames decoded so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playing {
    turn: Turn,
    clip: Clip,
    schedule: SmackSchedule,
    decoded: u32,
}

impl Playing {
    /// `turn`'s clip opened: its time runs from the first [`Playing::tick`].
    #[must_use]
    pub fn new(turn: Turn, clip: Clip) -> Self {
        Self {
            turn,
            clip,
            schedule: SmackSchedule::default(),
            decoded: 0,
        }
    }

    /// The clip's turn.
    #[must_use]
    pub const fn turn(&self) -> Turn {
        self.turn
    }

    /// The frame on the screen, none before the first.
    #[must_use]
    pub const fn frame(&self) -> Option<u32> {
        self.decoded.checked_sub(1)
    }

    /// The clip at the clock's `now` (ms) in the profile `bugs`: whether a frame came, and whether
    /// it goes on (not once its last frame is decoded).
    pub fn tick(&mut self, now: u32, bugs: Bugs) -> (bool, bool) {
        let before = self.decoded;
        while self.decoded < self.clip.frames
            && smack_wait(&mut self.schedule, now, self.clip.period, bugs)
        {
            self.decoded += 1;
        }
        (self.decoded != before, self.decoded < self.clip.frames)
    }
}

/// The pictures the frames of a Smacker file's `bytes` leave on the screen with the clip's corner
/// at `at` there (the last, never seen, with them): in the original's profile
/// ([`Bugs::Original`]) the DLL's copy of each frame's written blocks and `video_show`'s rectangle
/// of it, as the shell's clips (E27 design §10); in the client's every pixel. Each as a 24-bit
/// picture whose truncation to the 5-6-5 screen gives its pixels back.
///
/// # Errors
/// The file does not read or a frame does not decode.
pub fn pictures(bytes: &[u8], at: [u32; 2], bugs: Bugs) -> Result<Vec<Pcx>, Error> {
    let clip = h3_smacker::Clip::parse(bytes)?;
    let mut decoder = Decoder::new(&clip)?;
    let size = [clip.width, clip.height];
    let [width, height] = size.map(|v| v as usize);
    let mut rects = Rects::new(size, at);
    let mut back = vec![0; width * height];
    let mut screen = back.clone();
    let mut out = Vec::new();
    for packet in clip.reader() {
        decoder.decode(&packet?)?;
        rects.decoded();
        let every = bugs == Bugs::Fixed;
        let frame = decoder.frame();
        frame.copy_16(Format::Rgb565, every, &mut back, width, [0, 0]);
        if every {
            screen.clone_from(&back);
        } else {
            let shown: Vec<[i32; 4]> = (rects.shown(frame).iter())
                .map(|r| r.map(|v| i32::try_from(v).unwrap_or(i32::MAX)))
                .collect();
            let [x, y, w, h] = shown_union(&shown).unwrap_or_default();
            let from = |v: i32, less: u32| usize::try_from(i64::from(v) - i64::from(less));
            let (x, y) = (from(x, at[0]).unwrap_or(0), from(y, at[1]).unwrap_or(0));
            let (w, h) = (from(w, 0).unwrap_or(0), from(h, 0).unwrap_or(0));
            let rows = (screen.chunks_mut(width).zip(back.chunks(width)))
                .skip(y)
                .take(h);
            for (shown, drawn) in rows {
                for (to, from) in shown.iter_mut().zip(drawn).skip(x).take(w) {
                    *to = *from;
                }
            }
        }
        out.push(Pcx::Rgb(RgbImage {
            width: clip.width,
            height: clip.height,
            pixels: screen.iter().map(|&p| rgb(p)).collect(),
        }));
    }
    Ok(out)
}

/// A 5-6-5 pixel as the 24-bit colour whose top bits it is.
fn rgb(p: u16) -> Rgb {
    let byte = |v: u16| u8::try_from(v & 0xFF).unwrap_or(0);
    Rgb {
        r: byte((p >> 11) << 3),
        g: byte((p >> 5 & 63) << 2),
        b: byte((p & 31) << 3),
    }
}

#[cfg(test)]
mod tests;
