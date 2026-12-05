//! A town list slot's quick view on the town screen (E24 M7 T2c2b; `docs/epics/E24-design-m7.md`
//! §7.8, §7.18): the held dialog a right press on a slot shows (`town_screen_proc`: the town at
//! the list's top + n, `town_quick_view_create` 0x530120 at the level 3 of an own town, held by
//! `dialog_show_held` 0x530D30 at (520, 370)). Its parts are the status window's town's
//! ([`crate::status`], 0x4521F0: the picture, the name, the hall and the fort, the garrison hero's
//! mark, the silo's resources, the gold income, the army packed from its first place with each
//! count) on `townqvbk.pcx` in the owner's colours, at the executable's places (the layout's
//! `[quick_view]`). [`QuickView`] is a town's facts, [`shown`] what the dialog's items show.
//! *Provisional* (M7's review list): the facts' source is a still's kept part until T3 takes the
//! engine's view.

use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_ui::text::Catalogue;
use h3_ui::ui::Shown;

use super::dwelling::RESOURCE_KEYS;
use super::growth::FACTION_KEYS;
use crate::live::TownStatus;
use crate::status::{self, StatusArt};

/// A town's quick view's facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickView {
    /// What the status window's town shows of it.
    pub status: TownStatus,
    /// Its picture's frame in `itpt.def` (`town_list_frame` 0x5BD700 with 0).
    pub picture: u32,
    /// The owner's colour (a neutral town's the viewer's): the background's.
    pub owner: u8,
}

/// What the quick view's items show for `quick` (the status window's town's, its background in
/// the owner's colours: `dialog_picture_player_colours` 0x450520 at 0x530248).
#[must_use]
pub fn shown(art: &StatusArt, quick: &QuickView, texts: &Catalogue) -> Shown {
    let mut shown = status::town_window(art, &quick.status, quick.picture, texts);
    shown.players.insert(status::id::PICTURE, quick.owner);
    shown
}

/// The resources a Resource Silo yields in a town of `faction` (the original's code) by `rules`,
/// in the original's order (`town_silo_income` 0x5C1280's non-zero ones); none for a faction the
/// rules lack.
#[must_use]
pub fn silo(rules: &GameRuleset, faction: u8) -> Vec<u8> {
    let core = rules.core();
    let Some(record) = FACTION_KEYS
        .get(usize::from(faction))
        .and_then(|key| core.faction_by_key(key))
        .and_then(|f| rules.towns().town(f))
    else {
        return Vec::new();
    };
    let mut out: Vec<u8> = record
        .silo
        .iter()
        .filter(|&&(_, amount)| amount > 0)
        .filter_map(|&(resource, _)| {
            let key = core
                .resources()
                .get(resource.index())
                .map_or("", |r| r.key.as_str());
            RESOURCE_KEYS
                .iter()
                .position(|&k| k == key)
                .and_then(|at| u8::try_from(at).ok())
        })
        .collect();
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests;
