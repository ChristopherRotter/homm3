//! The Mage Guild's window (E24 M7 T5c1; `docs/epics/E24-design-m7.md` §7.31 to §7.33): the
//! window a press on the town's guild opens (`mage_guild_dialog_create` 0x5CC980,
//! `mage_guild_dialog_fill` 0x5D6EF0, `mage_guild_dialog_hover` 0x5CE1C0,
//! `mage_guild_dialog_proc` 0x5CE370) as its opening draws it, its hover and what a press shows.
//!
//! - **The slots** ([`Facts`]): per level the window's slots (`guild_spell_slots`, one more in a
//!   Tower with the Library ever built, none for a level the map forbids or the faction lacks)
//!   and the spells it shows (its first slots); a shown slot its scroll (frame 0) and its spell's
//!   picture (frame 70, every spell, with the Aurora Borealis ever built), an empty slot the empty
//!   scroll (frame 1), past the slots nothing.
//! - **The hover** ([`Guild::hover`]): the topmost shown item under the mouse (the kingdom bar's
//!   first), its text into the status bar once an item: a spell its name, with the Aurora
//!   GENRLTXT 715 for every scroll, Exit GENRLTXT 594, any other nothing (the resource bar too).
//! - **A press** ([`Guild::press`]): a spell its description box, with the Aurora GENRLTXT 715's,
//!   an empty scroll and anything else nothing (left an OK box, right a held one: the caller's).
//!
//! The facts are the caller's: the stills' from the engine's begun game and the original's draw
//! of the spells (the start's), play's (M7 T5d) from the view. *Provisional* (M7's review list):
//! the layout's format, the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Item, Shown, State};
use serde::Deserialize;

use super::fort::under;
use super::hall::def_item;

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`; the spells'
/// names are the `spell` family's).
pub const KEYS: [&str; 2] = ["map.town.guild-aurora", "map.town.guild-exit"];

/// The window's items' ids (the original's, `mage_guild_dialog_create`).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 0;
    /// The guild's picture.
    pub const PICTURE: u16 = 1;
    /// The status bar.
    pub const STATUS_BAR: u16 = 2;
    /// The status bar's text.
    pub const STATUS: u16 = 3;
    /// A slot's scroll, plus 6 × its level (from 0) and its slot.
    pub const SCROLL: u16 = 10;
    /// A slot's spell, as the scroll's.
    pub const SPELL: u16 = 40;
    /// The slots' room by kind.
    pub const ROOM: u16 = 30;
    /// Exit.
    pub const EXIT: u16 = 0x7800;
    /// The kingdom bar's last area.
    pub const LAST_AREA: u16 = 1015;
}

/// The spell levels.
pub const LEVELS: usize = 5;
/// The slots a level's ids leave room for.
const SLOTS: u16 = 6;
/// The spell picture that stands for every spell (`spellscr.def`'s frame 70, the Aurora's).
pub const ALL_SPELLS: u32 = 70;
/// The scroll's frames: a spell's, the empty one.
const SCROLL: u32 = 0;
/// The empty scroll.
const EMPTY: u32 = 1;
/// The Aurora Borealis (the Conflux's Grail building).
const AURORA: u8 = 26;

/// The window's layout (`[guild]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildLayout {
    /// The window's corner.
    pub place: [i32; 2],
    /// The guild's pictures by faction (`mage_guild_pictures` 0x68A31C).
    pub pictures: Vec<String>,
    /// The scrolls' DEF (`TPMageS.def`).
    pub scroll: String,
    /// The spells' DEF (`spellscr.def`).
    pub spell: String,
    /// A slot's size.
    pub size: [i32; 2],
    /// Each level's slots' places.
    pub levels: Vec<Vec<[i32; 2]>>,
    /// The window's own items: the background and the guild's picture first (the slots' go after
    /// them), then the status bar, its text and Exit.
    pub items: Vec<Item>,
}

/// What the window reads of a town.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The town's faction (the original's code).
    pub faction: u8,
    /// The viewing player (the background's colours).
    pub viewer: u8,
    /// Each level's slots in the window (`guild_spell_slots`, the Library's one more; none for a
    /// level the map forbids or the faction lacks).
    pub slots: [u8; LEVELS],
    /// Each level's spells shown (the original's numbers; the count +0xBC their number).
    pub spells: &'a [Vec<u16>],
    /// The Aurora Borealis ever built: every spell taught.
    pub aurora: bool,
}

impl Facts<'_> {
    /// The spell of `level`'s `slot`, if it shows one.
    #[must_use]
    pub fn spell(&self, level: usize, slot: usize) -> Option<u16> {
        self.spells.get(level)?.get(slot).copied()
    }
}

/// The window's slots of each level of `town` (`mage_guild_dialog_fill`): the part's
/// `guild_slots`, one more with a building of role `library` ever built, none for a level whose
/// guild building the faction lacks or the map forbids (`town_building_allowed`). None for a
/// faction without a record or a part without its parameters.
#[must_use]
pub fn slots(rules: &GameRuleset, town: &h3_towns::Town) -> Option<[u8; LEVELS]> {
    let part = rules.towns();
    let (record, params) = part.town(town.faction()).zip(part.params())?;
    let library = (town.built().iter())
        .filter_map(|b| record.building(b))
        .any(|b| b.roles.library);
    let forbidden = town.forbidden();
    let mut slots = [0; LEVELS];
    for ((level, slot), &base) in (1..).zip(&mut slots).zip(&params.guild_slots) {
        let allowed = (record.buildings.iter())
            .zip((0..).map_while(h3_towns::BuildingId::from_index))
            .any(|(b, id)| b.roles.guild == Some(level) && !forbidden.contains(id));
        if allowed {
            *slot = base + u8::from(library);
        }
    }
    Some(slots)
}

/// What a press on a slot shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    /// GENRLTXT 715, no picture (the Aurora's, every scroll: [`aurora_text`]).
    Aurora,
    /// The spell's description with its picture.
    Spell(u16),
}

/// The window open: its dialog and what its items show, the item the hover last named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guild {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The item the hover last named (the window manager's +0x3C).
    last: Option<u16>,
}

impl Guild {
    /// The window of `facts`' town as `mage_guild_dialog_create` and `mage_guild_dialog_fill`
    /// build it from `layout`: the background in the viewer's colours, the faction's guild, each
    /// slot's scroll and spell, the status text empty.
    #[must_use]
    pub fn open(layout: &GuildLayout, facts: &Facts<'_>) -> Self {
        let mut items = layout.items.clone();
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, facts.viewer);
        let picture = layout
            .pictures
            .get(usize::from(facts.faction))
            .cloned()
            .unwrap_or_default();
        shown.pictures.insert(id::PICTURE, picture);
        shown.texts.insert(id::STATUS, String::new());
        let hidden = State {
            hidden: true,
            ..State::default()
        };
        let mut scrolls = Vec::new();
        let mut spells = Vec::new();
        for (level, places) in layout.levels.iter().enumerate().take(LEVELS) {
            let slots = facts.slots.get(level).copied().unwrap_or(0);
            for (slot, &at) in (0..SLOTS).zip(places) {
                let k = SLOTS * u16::try_from(level).unwrap_or(0) + slot;
                let spell = facts.spell(level, usize::from(slot));
                let (scroll, frame) = match spell {
                    Some(_) if facts.aurora => (SCROLL, ALL_SPELLS),
                    Some(n) => (SCROLL, u32::from(n)),
                    None if slot < u16::from(slots) => (EMPTY, 0),
                    None => (SCROLL, 0),
                };
                scrolls.push(def_item(
                    id::SCROLL + k,
                    &layout.scroll,
                    (at, layout.size),
                    scroll,
                ));
                spells.push(def_item(
                    id::SPELL + k,
                    &layout.spell,
                    (at, layout.size),
                    frame,
                ));
                if slot >= u16::from(slots) {
                    shown.states.insert(id::SCROLL + k, hidden);
                }
                if spell.is_none() || slot >= u16::from(slots) {
                    shown.states.insert(id::SPELL + k, hidden);
                }
            }
        }
        // The slots' items after the background and the guild (the constructor's order).
        let rest = items.split_off(2.min(items.len()));
        items.extend(scrolls);
        items.extend(spells);
        items.extend(rest);
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: None,
                items,
            },
            shown,
            last: None,
        }
    }

    /// The slot of a scroll's or a spell's `item`: its level (from 0) and slot.
    #[must_use]
    pub const fn slot_of(item: u16) -> Option<(usize, usize)> {
        let k = if item >= id::SCROLL && item < id::SCROLL + id::ROOM {
            item - id::SCROLL
        } else if item >= id::SPELL && item < id::SPELL + id::ROOM {
            item - id::SPELL
        } else {
            return None;
        };
        Some(((k / SLOTS) as usize, (k % SLOTS) as usize))
    }

    /// The item under `point`: the topmost shown one of `bar`'s items (the kingdom bar, added
    /// after the window's), then of the window's, whose area holds it.
    #[must_use]
    pub fn under(&self, bar: &Dialog, point: [i32; 2]) -> Option<u16> {
        let shown = self.shown_only();
        under(&[bar, &shown], point, id::LAST_AREA)
    }

    /// The window's dialog without its hidden items.
    fn shown_only(&self) -> Dialog {
        Dialog {
            items: (self.dialog.items.iter())
                .filter(|item| !self.shown.state(item.id()).hidden)
                .cloned()
                .collect(),
            ..self.dialog.clone()
        }
    }

    /// The mouse moved to `point` (`mage_guild_dialog_hover`): for an item other than the last
    /// named its text into the status bar; whether the text was set.
    pub fn hover(
        &mut self,
        (bar, point): (&Dialog, [i32; 2]),
        facts: &Facts<'_>,
        texts: &Catalogue,
    ) -> bool {
        let Some(item) = self.under(bar, point) else {
            return false;
        };
        if self.last == Some(item) {
            return false;
        }
        self.last = Some(item);
        let text = text(item, facts, texts);
        self.shown.texts.insert(id::STATUS, text);
        true
    }

    /// What a press at `point` shows (`mage_guild_dialog_proc`): a shown slot with the Aurora
    /// its text, else a spell its description; none for an empty scroll or anything else.
    #[must_use]
    pub fn press(&self, (bar, point): (&Dialog, [i32; 2]), facts: &Facts<'_>) -> Option<Shows> {
        let (level, slot) = self.under(bar, point).and_then(Self::slot_of)?;
        if facts.aurora {
            return Some(Shows::Aurora);
        }
        facts.spell(level, slot).map(Shows::Spell)
    }

    /// The status bar's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }
}

/// The Aurora's text in a town of `faction`: GENRLTXT 715 with the Aurora Borealis' name.
#[must_use]
pub fn aurora_text(faction: u8, texts: &Catalogue) -> String {
    let name = super::hall::name(faction, AURORA, texts);
    texts.text(KEYS[0], &Args::new().text("name", &name))
}

/// The status text of a shown `item`: a scroll or a spell with the Aurora GENRLTXT 715, else a
/// spell its name, an empty scroll nothing; Exit GENRLTXT 594; any other nothing.
#[must_use]
pub fn text(item: u16, facts: &Facts<'_>, texts: &Catalogue) -> String {
    if item == id::EXIT {
        return texts.text(KEYS[1], &Args::new());
    }
    let Some((level, slot)) = Guild::slot_of(item) else {
        return String::new();
    };
    if facts.aurora {
        return aurora_text(facts.faction, texts);
    }
    facts
        .spell(level, slot)
        .and_then(|n| texts.known(&alloc::format!("spell.{n}"), &Args::new()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
