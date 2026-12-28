//! The spells' numbers (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.59, *provisional* in its shape):
//! a spell on the wire is the engine's content handle, by the packs' order, but the catalogue's
//! `spell.<n>` and `spell-text.<n>` and the spells' pictures (`spellint.def`, `spellscr.def`) are by
//! the original's number, as the creatures' are ([`crate::engine::Creatures`]). The packs list the
//! original's spells in its order but for one: Titan's Lightning Bolt (57) is SoD's pack's, loaded
//! after the base game's.

use h3_content::Ruleset;

/// Titan's Lightning Bolt's number and its key.
const TITAN: (u16, &str) = (57, "sod:titans_lightning_bolt");

/// The original's number of the spell `handle` of `core`: the base game's from 58 on one more than
/// their handles, Titan's Lightning Bolt its own; a later pack's own spells (none in the original)
/// their handles.
#[must_use]
pub fn number(core: &Ruleset, handle: u16) -> u16 {
    let (titan, key) = TITAN;
    match core.spell_by_key(key).map(|s| s.raw()) {
        Some(own) if handle == own => titan,
        Some(own) if handle > own => handle,
        _ if handle >= titan => handle.saturating_add(1),
        _ => handle,
    }
}
