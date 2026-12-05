//! The garrison bars (E24 M7 T2b; `docs/epics/E24-design-m7.md` §7.7, §7.15): a picture and seven
//! army slots that `garrison_interface_create` 0x5A9D20 puts on a dialog under fixed ids, drawn
//! by `garrison_bar_draw` 0x5A9DB0 (`garrison_bar_hero` 0x5AA060, `garrison_bar_slot` 0x5AA230).
//! The town screen has two (the garrison's and the visitor's); M6's army dialog
//! (`garrison_dialog_create` 0x5CE830) builds its own on the same functions and ids, so the bars'
//! rules live here, the places in each dialog's layout. A bar's selection (its frames) is T2c's
//! (the town screen's sequences): none is drawn here yet. *Provisional* (M7's review list).

use alloc::string::String;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Shown, State};

/// A bar's army slots.
pub const SLOTS: u16 = 7;

/// The string catalogue's keys the bars show texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 1] = ["map.garrison.count"];

/// Which of a dialog's two bars: each has its fixed ids (§7.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    /// The upper bar (bar 0, its first id 0x64): a town's garrison, the army dialog's other army.
    Upper,
    /// The lower bar (bar 1, its first id 0x7C): a town's visitor, the army dialog's hero.
    Lower,
}

/// A bar's items' ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ids {
    /// The crest (`crest58.def`), the upper bar's alone.
    pub crest: Option<u16>,
    /// The portrait (a picture item).
    pub portrait: u16,
    /// The portrait's selection frame (`twcrport.def` frame 1).
    pub portrait_frame: u16,
    /// The first slot's picture (`twcrport.def`); the others follow.
    pub slots: u16,
    /// The first slot's count; the others follow.
    pub counts: u16,
    /// The first slot's selection frame; the others follow.
    pub frames: u16,
}

impl Bar {
    /// The bar's ids (`garrison_bar_hero`, `garrison_bar_slot`: the upper bar's from 0x64, the
    /// lower's from 0x7C).
    #[must_use]
    pub const fn ids(self) -> Ids {
        match self {
            Self::Upper => Ids {
                crest: Some(0x64),
                portrait: 0x7A,
                portrait_frame: 0x7B,
                slots: 0x65,
                counts: 0x6C,
                frames: 0x73,
            },
            Self::Lower => Ids {
                crest: None,
                portrait: 0x7C,
                portrait_frame: 0x7D,
                slots: 0x7E,
                counts: 0x85,
                frames: 0x8C,
            },
        }
    }
}

/// What a bar shows as its picture (`garrison_interface_create`'s kind and picture).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    /// None (−1): a neutral town's garrison, or no visitor.
    None,
    /// A town's crest (kind 0xA1): the owner's colour, its frame in `crest58.def`.
    Crest(u8),
    /// A hero's (kind 0xA2): its large portrait (`hero_info`'s +0x34 picture).
    Portrait(String),
}

/// What a bar is built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// Its picture.
    pub picture: &'a Picture,
    /// Its army's slots, [creature, count] each (none: no army, the lower bar without a visitor).
    pub army: Option<&'a [[i32; 2]]>,
}

/// An item hidden.
const HIDDEN: State = State {
    hidden: true,
    pressed: false,
    disabled: false,
    selected: false,
};

/// What `bar` shows of `facts` with no stack selected (`garrison_bar_draw` with −1 and the bar's
/// place none), written into `shown`: the picture by `garrison_bar_hero` (on the upper bar a
/// crest shows the crest at the owner's frame and hides the portrait, a portrait shows in the
/// portrait's item and hides the crest, none hides both; the lower bar shows its portrait or
/// hides it; a crest there shows none); each slot by `garrison_bar_slot` (an empty one, with no
/// army, a creature below 0 or a count of 0 or less, its picture and count hidden, else the
/// picture at the creature + `creature_frame` in `twcrport.def` and the count by
/// `map.garrison.count`, the executable's `%d`); every selection frame hidden.
pub fn show(bar: Bar, facts: Facts<'_>, creature_frame: u32, texts: &Catalogue, shown: &mut Shown) {
    let ids = bar.ids();
    let crest = match (facts.picture, ids.crest) {
        (Picture::Crest(colour), Some(crest)) => {
            shown.frames.insert(crest, u32::from(*colour));
            true
        }
        _ => false,
    };
    if let (Some(id), false) = (ids.crest, crest) {
        shown.states.insert(id, HIDDEN);
    }
    match facts.picture {
        Picture::Portrait(picture) => {
            shown.pictures.insert(ids.portrait, picture.clone());
        }
        Picture::None | Picture::Crest(_) => {
            shown.states.insert(ids.portrait, HIDDEN);
        }
    }
    shown.states.insert(ids.portrait_frame, HIDDEN);
    for slot in 0..SLOTS {
        let stack = facts
            .army
            .and_then(|army| army.get(usize::from(slot)))
            .and_then(|&[creature, count]| u32::try_from(creature).ok().zip(Some(count)))
            .filter(|&(_, count)| count > 0);
        match stack {
            Some((creature, count)) => {
                shown
                    .frames
                    .insert(ids.slots + slot, creature.saturating_add(creature_frame));
                let args = Args::new().number("count", i64::from(count));
                shown
                    .texts
                    .insert(ids.counts + slot, texts.text(KEYS[0], &args));
            }
            None => {
                shown.states.insert(ids.slots + slot, HIDDEN);
                shown.states.insert(ids.counts + slot, HIDDEN);
            }
        }
        shown.states.insert(ids.frames + slot, HIDDEN);
    }
}

#[cfg(test)]
mod tests;
