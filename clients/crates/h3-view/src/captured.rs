//! The captured artifacts' message after the battle's result window and Eagle Eye's message
//! (`captured_artifacts_message` 0x4772B0 from `battle_end` 0x47795D; E17 M6 T5e,
//! `docs/epics/E17-design.md` §12.21): when the window showed the winner, the artifacts its hero took
//! of the hero it beat (`battle_capture_artifacts` 0x46A070, in its order), in boxes of at most
//! eight pictures ([`crate::message::pictures`]) shown one after another, each with the same text
//! (GENRLTXT 31) and a pickup sound of its own as it opens ([`crate::eagle_eye::pickups`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};

use crate::eagle_eye::Told;
use crate::message::{Picture, SLOTS};

/// The boxes of the artifacts `taken` (by number, in the order taken): none when the window showed
/// a side that did not win (`won` false: nothing follows its window, 0x477964) or nothing was
/// taken; their pictures (type 8, `message_box_picture` 0x4F4EB0) from the artifacts' DEF `def`,
/// `size` its frames' size, the frame the artifact's number, the caption its name.
#[must_use]
pub fn boxes(
    catalogue: &Catalogue,
    won: bool,
    taken: &[u16],
    (def, size): (&str, [i32; 2]),
) -> Vec<Told> {
    if !won {
        return Vec::new();
    }
    let text = catalogue.text("result.captured", &Args::new());
    let picture = |number: &u16| Picture {
        def: String::from(def),
        frame: u32::from(*number),
        size,
        caption: catalogue.text(&format!("artifact.{number}"), &Args::new()),
    };
    taken
        .chunks(SLOTS)
        .map(|chunk| Told {
            text: text.clone(),
            pictures: chunk.iter().map(picture).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
