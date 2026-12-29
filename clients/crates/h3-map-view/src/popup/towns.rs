//! A town's and a map garrison's popups under a right press (E24 L3;
//! `docs/epics/E24-design-last.md` §9.31): the town quick view (`town_popup` 0x4167A0, its dialog
//! `town_quick_view_create` 0x530120: the town screen's list's, [`crate::town::quick`]) and the
//! garrison's (`garrison_popup` 0x416F80, `garrison_quick_view_create` 0x5307D0), their army by the
//! viewer's level (`quick_view_army` 0x530990): nothing at 0, the creatures at 1, each with its
//! count's size word at 2, with its count at 3 ([`WHOLE`]), where a town shows its hall, its
//! garrison hero's mark, its silo and its income too. The level and the facts are the engine's
//! view's in play (TWN-VEW-001 to -003, ADV-GAR-006), a recording's from memory.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;
use h3_ui::ui::{Dialog, Item, Shown};

use super::{Stand, about};
use crate::live::{Stack, TownName, TownStatus};
use crate::status::{self, SLOTS, StatusArt, id};
use crate::town::quick::{self, QuickView};

/// The level that shows a town or garrison whole.
pub const WHOLE: u8 = 3;
/// The level that shows each stack's size word.
const WORDS: u8 = 2;
/// The class of the map garrisons, whose name the garrison's popup shows (0x530887: every one's,
/// the anti-magic garrison's too).
pub const GARRISON: u32 = 33;
/// The garrison dialog's width and height (0x5307EF: 6 and 4 less than its picture's), and its
/// name's place and box (0x5308A0).
const GARRISON_SIZE: [i32; 2] = [188, 182];
const GARRISON_NAME: ([i32; 2], [i32; 2]) = ([77, 13], [110, 24]);

/// A town's popup's facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownFacts {
    /// What its quick view shows; below [`WHOLE`] its hall, mark, silo and income nothing's.
    pub quick: QuickView,
    /// The viewer's level, 0 to 3.
    pub level: u8,
}

/// A map garrison's popup's facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarrisonFacts {
    /// Its army as the level shows it, packed.
    pub army: [Option<Stack>; 7],
    /// The viewer's level, 0 to 3.
    pub level: u8,
    /// The colours its background is in: the last town's quick view's (MCL-Q518); none before the
    /// first, the picture's own.
    pub colours: Option<u8>,
}

/// `shown` with the item `id` hidden, whatever it showed.
fn hide(shown: &mut Shown, id: u16) {
    shown.texts.remove(&id);
    shown.frames.remove(&id);
    shown.states.entry(id).or_default().hidden = true;
}

/// The army's items of `shown` as `level` shows `army`, packed (`quick_view_army`).
fn army(shown: &mut Shown, army: &[Option<Stack>; 7], level: u8, texts: &Catalogue) {
    if level >= WHOLE {
        return;
    }
    for (place, stack) in (0u16..).zip(army.iter().flatten()) {
        let (picture, count) = (id::STACKS + place, id::COUNTS + place);
        if level == WORDS {
            let many = u32::try_from(stack.count).unwrap_or_default();
            let word = crate::hover::size_word(texts, "map.popup.word", many);
            shown.texts.insert(count, word);
        } else {
            hide(shown, count);
        }
        if level == 0 {
            hide(shown, picture);
        }
    }
}

/// A town's popup in the town screen's quick view `dialog`.
#[must_use]
pub fn town(
    (dialog, art): (&Dialog, &StatusArt),
    texts: &Catalogue,
    facts: &TownFacts,
    stand: Stand,
) -> MessageBox {
    let mut shown = quick::shown(art, &facts.quick, texts);
    if facts.level < WHOLE {
        let own = [
            id::HALL,
            id::GARRISON,
            id::SILO,
            id::SILO_SECOND,
            id::SILO_ONLY,
            id::INCOME,
        ];
        for id in own {
            hide(&mut shown, id);
        }
    }
    army(&mut shown, &facts.quick.status.army, facts.level, texts);
    about(dialog.clone(), shown, stand)
}

/// The garrison's dialog made of the town's quick view `dialog`: its background, its name's own
/// box and the army's places.
fn garrison_dialog(dialog: &Dialog) -> Dialog {
    let last = |first: u16| first..first + SLOTS;
    let items = dialog.items.iter().filter(|item| {
        let id = item.id();
        [id::PICTURE, id::NAME].contains(&id)
            || last(id::STACKS).contains(&id)
            || last(id::COUNTS).contains(&id)
    });
    let named = |item: &Item| match item {
        Item::Label(label) if label.id == id::NAME => {
            let mut label = label.clone();
            (label.at, label.size) = GARRISON_NAME;
            Item::Label(label)
        }
        item => item.clone(),
    };
    Dialog {
        place: dialog.place,
        shadow: Some(GARRISON_SIZE),
        items: items.map(named).collect(),
    }
}

/// A map garrison's popup, its name the class's, `dialog` the town's quick view. Its background is the
/// town's picture, which 0x5307D0 recolours for nobody: it shows as the last town's quick view left the
/// loaded picture, blue as in its file before any (recorded, `popup-garrison-colours`; MCL-Q518).
#[must_use]
pub fn garrison(
    (dialog, art): (&Dialog, &StatusArt),
    texts: &Catalogue,
    facts: &GarrisonFacts,
    stand: Stand,
) -> MessageBox {
    // The town's window's army, its other items none of the garrison's.
    let bare = TownStatus {
        name: TownName::Own(String::new()),
        buildings: 0,
        garrison: false,
        army: facts.army,
        silo: Vec::new(),
        income: 0,
    };
    let mut shown = status::town_window(art, &bare, 0, texts);
    let name = crate::hover::contents::entry(texts, "object", GARRISON, crate::hover::CLASSES);
    shown.texts.insert(id::NAME, name);
    let colours = facts.colours.map(|player| (id::PICTURE, player));
    shown.players.extend(colours);
    army(&mut shown, &facts.army, facts.level, texts);
    about(garrison_dialog(dialog), shown, stand)
}

#[cfg(test)]
mod tests;
