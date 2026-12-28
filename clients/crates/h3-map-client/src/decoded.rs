//! The archives' assets of a hosted window (E24 M6 T8, `docs/epics/E24-design-m6.md` §6.52), one way
//! for all of them: [`paint`] draws a window's draw list and decodes first what its batch lacks of
//! it. A window's inputs change what it draws in more ways than its host's answers say (the creature
//! dialog's Dismiss puts its question up as a mere change, R2-1), and a frame with a picture not
//! decoded ended play: so the frame decodes, and what a host decodes before it ([`draws`]) only
//! spares the frame the time and finds a missing asset as the window opens.

use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::scene::{self, Scene};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_ui::ui::Draw;

use crate::files;

/// `name` (a DEF, a font, a picture or a palette) decoded into `batch` from `archives` unless it is
/// already.
///
/// # Errors
/// In no archive, or it does not decode.
pub(crate) fn decode(
    batch: &mut Batch,
    archives: &[LodArchive<'_>],
    name: &str,
) -> Result<(), String> {
    let name = name.to_ascii_uppercase();
    if batch.sprite(&name).is_some()
        || batch.font(&name).is_some()
        || batch.picture(&name).is_some()
        || batch.palette(&name).is_some()
    {
        return Ok(());
    }
    let (_, data) = files::find(archives, &name)?.ok_or(format!("{name}: in no archive"))?;
    batch.add(&name, &data).map_err(|e| e.to_string())
}

/// What `list` draws decoded into `batch` from `archives` ([`decode`]).
///
/// # Errors
/// As [`decode`].
pub(crate) fn draws(
    batch: &mut Batch,
    archives: &[LodArchive<'_>],
    list: &[Draw],
    bugs: Bugs,
) -> Result<(), String> {
    let scene = Scene {
        draws: list.iter().cloned().map(scene::Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    for name in batch::names(&scene) {
        decode(batch, archives, &name)?;
    }
    Ok(())
}

/// The window's `list` drawn over `screen` from `batch`, what it lacks decoded from `archives` first.
///
/// # Errors
/// As [`decode`]; a draw's asset of another kind than it draws.
pub(crate) fn paint(
    screen: &mut Screen,
    list: &[Draw],
    (batch, archives): (&mut Batch, &[LodArchive<'_>]),
    bugs: Bugs,
) -> Result<(), String> {
    draws(batch, archives, list, bugs)?;
    for draw in list {
        h3_ui::paint::draw(screen, draw, batch, bugs)?;
    }
    Ok(())
}
