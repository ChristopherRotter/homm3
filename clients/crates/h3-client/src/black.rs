//! How long the window stands still and black between play's last frame and the end screen's first
//! picture (E24 M8, the second hand test; `docs/epics/E24-design-m8.md` §8.54): told on standard
//! error once a play, so that a player's own log says where the time went (the user's disk and
//! driver are not the test machine's).

use h3_render::screen::Screen as Pixels;

/// A picture: more of the frame's pixels than one in so many are not black (a cursor drawn over
/// the black is none).
const PICTURE: usize = 100;

/// Play's end on its way to the next screen's first picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Black {
    /// When play's last frame was shown, ns on the window's clock.
    last: u64,
    /// When play came back to the shell.
    back: u64,
    /// When the first frame after the fade was shown.
    black: Option<u64>,
}

impl Black {
    /// Play over at `back`, its last frame shown at `last` (ns on the window's clock).
    #[must_use]
    pub const fn new(last: u64, back: u64) -> Self {
        Self {
            last,
            back,
            black: None,
        }
    }

    /// The shell showed `frame` at `now`, `fading` play's last frame or the next screen's: the line
    /// to tell at that screen's first picture, none before it.
    pub fn shown(&mut self, (frame, fading): (&Pixels, bool), now: u64) -> Option<String> {
        if fading {
            return None;
        }
        let black = *self.black.get_or_insert(now);
        let lit = frame.pixels().iter().filter(|&&p| p != 0).count();
        let picture = lit > frame.pixels().len() / PICTURE;
        let ms = |from: u64, to: u64| to.saturating_sub(from) / 1_000_000;
        picture.then(|| {
            format!(
                "play's end: back in the shell {} ms after its last frame, faded out {} ms after \
                 it, the first picture after {} ms of black",
                ms(self.last, self.back),
                ms(self.last, black),
                ms(black, now)
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use h3_render::screen::PixelFormat;

    #[test]
    fn the_black_is_told_once_a_picture_shows() {
        let mut black = Black::new(1_000_000, 31_000_000);
        let mut frame = Pixels::new(20, 10, PixelFormat::RGB565).unwrap();
        // The fade's steps, then the black (a small cursor over it), then the clip's black frames.
        frame.fill(9);
        assert_eq!(black.shown((&frame, true), 40_000_000), None);
        frame.fill(0);
        assert_eq!(black.shown((&frame, false), 181_000_000), None);
        frame.pixels_mut()[3] = 9;
        frame.pixels_mut()[4] = 9;
        assert_eq!(black.shown((&frame, false), 500_000_000), None);
        frame.fill(9);
        assert_eq!(
            black.shown((&frame, false), 581_000_000).unwrap(),
            "play's end: back in the shell 30 ms after its last frame, faded out 180 ms after it, \
             the first picture after 400 ms of black"
        );
        // The won screen's first frame is a picture: no black at all.
        let told = Black::new(0, 0).shown((&frame, false), 150_000_000);
        assert!(
            told.unwrap()
                .ends_with("the first picture after 0 ms of black")
        );
    }
}
