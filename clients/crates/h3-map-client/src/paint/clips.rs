//! The clip over a hidden battle's result window as the painter draws it (E24 M8,
//! `docs/epics/E24-design-m8.md` §8.54): each frame decoded when it is first shown (a millisecond
//! or two, the frames being made ahead of their time: no clip waited for as the window opens) and
//! kept as a picture of the batch, the clip's 5-6-5 pixels unchanged.

use std::collections::BTreeMap;

use h3_assets::pcx::{Pcx, RgbImage};
use h3_map_view::batch::Batch;
use h3_map_view::compose::FORMAT;
use h3_map_view::timeline::{ClipFrame, clip_picture};
use h3_render::Bugs;
use h3_view::clip::{Reel, Timing};

/// The clips opened, by their files' names.
#[derive(Default)]
pub(super) struct Clips(BTreeMap<String, Reel>);

impl Clips {
    /// The clip's file `name` opened from its `bytes` in the profile `bugs`, unless it is: its
    /// timing.
    pub(super) fn open(
        &mut self,
        name: &str,
        bytes: impl FnOnce() -> Result<Vec<u8>, String>,
        bugs: Bugs,
    ) -> Result<Timing, String> {
        if let Some(reel) = self.0.get(name) {
            return Ok(reel.timing());
        }
        let reel = Reel::open(bytes()?, bugs).map_err(|e| format!("{name}: {e:?}"))?;
        let timing = reel.timing();
        self.0.insert(name.to_owned(), reel);
        Ok(timing)
    }

    /// `shown`'s picture in `batch`, the frames up to it decoded; whether it is there (a frame that
    /// does not decode leaves the slot bare from it on).
    pub(super) fn show(&mut self, shown: &ClipFrame, batch: &mut Batch) -> bool {
        let file = shown.file();
        let Some(reel) = self.0.get_mut(file) else {
            return false;
        };
        let [width, height] = reel.size().map(|v| u32::try_from(v).unwrap_or(0));
        while reel.decoded() <= shown.frame {
            let n = reel.decoded();
            let Some(Ok(pixels)) = reel.next_frame() else {
                break;
            };
            let picture = Pcx::Rgb(RgbImage {
                width,
                height,
                pixels: pixels.iter().map(|&p| FORMAT.unpack(p)).collect(),
            });
            batch.add_picture(&clip_picture(file, n), picture);
        }
        batch.picture(&clip_picture(file, shown.frame)).is_some()
    }
}
