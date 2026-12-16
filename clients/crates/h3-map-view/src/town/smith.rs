//! The Blacksmith's dialog (E24 M7 T6a3; `docs/epics/E24-design-m7.md` §7.37 to §7.39): the dialog
//! a left click on a town's Blacksmith (16) or a Stronghold's Ballista Yard (22) opens for the
//! town's visitor (`blacksmith_dialog_create` 0x5D1360, `blacksmith_dialog_proc` 0x5D1C60,
//! `blacksmith_dialog_hover` 0x5D1B60, `blacksmith_dialog_right_click` 0x5D1AA0) as its opening
//! draws it, its hover and its machine's frames.
//!
//! - **The machine** ([`machine`]): the building's war machine (the engine's ruleset: the record's
//!   `war_machine` artifact, its creature, the creature's gold cost), drawn standing (group 2) over
//!   its backdrop.
//! - **The opening** ([`Smith::open`]): the background in the viewing player's colours, the title
//!   GENRLTXT 275 with the machine's singular name, the cost's label and the price, the status text
//!   empty, Buy disabled when the caller says (a current player not human, too little gold, the
//!   machine worn).
//! - **The hover** ([`Smith::hover`]): the topmost shown and enabled item under the mouse (a
//!   disabled Buy is not found), for another item than the last named its text into the status
//!   bar: Buy GENRLTXT 596, Cancel 597, any other nothing.
//! - **The clock** ([`Smith::step`]): the machine's frame on by one, modulo its group's frames.
//!
//! The purchase and the boxes are the screen's (`super::sequence`). *Provisional* (M7's review
//! list): the layout's format, the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_content::ResourceId;
use h3_game::GameRuleset;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Item, Shown, State};
use h3_view::tables::Tables;
use serde::Deserialize;

/// The string catalogue's keys the dialog and its boxes show texts by (`clients/text/keys.toml`):
/// the box without a visitor, the title, the cost's label, Buy's and Cancel's hovers, the
/// purchase's box.
pub const KEYS: [&str; 6] = [
    "map.town.smith-visitors",
    "map.town.smith-title",
    "map.town.smith-cost",
    "map.town.smith-buy",
    "map.town.smith-cancel",
    "map.town.smith-bought",
];

/// The dialog's items' ids (the original's, `blacksmith_dialog_create`).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 0;
    /// The title.
    pub const TITLE: u16 = 1;
    /// The cost's label.
    pub const COST: u16 = 2;
    /// The price.
    pub const PRICE: u16 = 3;
    /// The machine (its creature DEF).
    pub const MACHINE: u16 = 6;
    /// The status bar's text.
    pub const STATUS: u16 = 8;
    /// Cancel (Escape).
    pub const CANCEL: u16 = 0x7801;
    /// Buy (Enter).
    pub const BUY: u16 = 0x7802;
}

/// The Blacksmith of every faction (the box without a visitor names it, GENRLTXT 274: the
/// original's text by its id, a Stronghold's Ballista Yard's too).
pub const BLACKSMITH: u8 = 16;
/// The machine's standing group.
const STANDING: u32 = 2;
/// Gold's place in the core's resources (the original's order).
pub(crate) const GOLD: u16 = 6;

/// Whether a left click on `building` of a town of the faction's `creatures` is the Blacksmith's
/// (`town_screen_proc` 0x5D3935 and 0x5D3BB0: the Blacksmith, a Stronghold's Ballista Yard): since
/// E24 M7 T8 (R2-4) a building of the record that sells a war machine
/// ([`super::dwelling::TownCreatures::smiths`]).
#[must_use]
pub fn sells(creatures: &super::dwelling::TownCreatures, building: u8) -> bool {
    creatures.smiths.contains(&building)
}

/// The dialog's layout (`[smith]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmithLayout {
    /// Its corner on the screen.
    pub place: [i32; 2],
    /// Its size, its shadow's.
    pub shadow: [i32; 2],
    /// Its items in the constructor's order (the machine's DEF the caller's).
    pub items: Vec<Item>,
}

/// A building's war machine as the dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// Its creature's original number (its names).
    pub creature: u16,
    /// Its creature's battle DEF.
    pub def: String,
    /// Its artifact's original number (the right press's description).
    pub artifact: u32,
    /// Its price in gold (its creature's gold cost).
    pub price: i32,
}

/// The war machine the building of original id `building` of a town of faction `faction` sells
/// (`blacksmith_machine_creatures` 0x642E90's by faction; the engine's `WarMachineSale`: the
/// record's `war_machine` artifact, its creature, its gold cost), numbered and drawn by the
/// battle's asset tables `tables`; none for a building that sells none.
#[must_use]
pub fn machine(
    rules: &GameRuleset,
    tables: &Tables,
    faction: u16,
    building: u8,
) -> Option<Machine> {
    let core = rules.core();
    let gold = ResourceId::from_raw(GOLD);
    rules
        .towns()
        .town(h3_content::FactionId::from_raw(faction))
        .and_then(|record| {
            record
                .buildings
                .iter()
                .find(|b| b.original_id == Some(building))
        })
        .and_then(|b| b.war_machine)
        .and_then(|artifact| {
            core.artifact(artifact)
                .and_then(|a| a.war_machine)
                .map(|handle| (artifact, handle))
        })
        .and_then(|(artifact, handle)| {
            let entry = core
                .creature_key(handle)
                .and_then(|key| tables.creatures.get(key.as_str()));
            core.creature(handle).zip(entry).map(|(info, entry)| {
                let price = info
                    .cost
                    .iter()
                    .find(|(resource, _)| *resource == gold)
                    .map_or(0, |&(_, n)| i32::try_from(n).unwrap_or(i32::MAX));
                Machine {
                    creature: entry.original,
                    def: entry.def.clone(),
                    artifact: u32::from(artifact.raw()),
                    price,
                }
            })
        })
}

/// What the dialog reads: the viewing player (the colours), the machine, Buy enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The viewing player.
    pub viewer: u8,
    /// The machine.
    pub machine: &'a Machine,
    /// Buy enabled (a human current player with the gold whose visitor lacks the machine).
    pub buy: bool,
}

/// The machine's singular name.
#[must_use]
pub fn name(machine: &Machine, texts: &Catalogue) -> String {
    let creature = i32::from(machine.creature);
    super::hover::names(creature, texts)
        .map(|(singular, _)| singular)
        .unwrap_or_default()
}

/// The dialog open: its dialog and what its items show, the item the hover last named, the
/// machine's frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Smith {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The item the hover last named (the dialog's +0x60).
    last: Option<u16>,
    /// The machine's frame in its group.
    pub frame: u32,
}

impl Smith {
    /// The dialog of `facts`' machine as `blacksmith_dialog_create` builds it from `layout`.
    #[must_use]
    pub fn open(layout: &SmithLayout, facts: &Facts<'_>, texts: &Catalogue) -> Self {
        let mut shown = Shown::default();
        let name = name(facts.machine, texts);
        let mut items = layout.items.clone();
        // The background in the viewer's colours (recorded: the backdrop, the status bar and the
        // buttons keep their own, though 0x200/0xD goes to every item).
        shown.players.insert(id::BACKGROUND, facts.viewer);
        for item in &mut items {
            if let Item::Def(def) = item
                && def.id == id::MACHINE
            {
                def.def = Some(facts.machine.def.clone());
                (def.group, def.frame) = (STANDING, 0);
            }
        }
        let title = texts.text(KEYS[1], &Args::new().text("name", &name));
        shown.texts.insert(id::TITLE, title);
        shown
            .texts
            .insert(id::COST, texts.text(KEYS[2], &Args::new()));
        let price = alloc::format!("{}", facts.machine.price);
        shown.texts.insert(id::PRICE, price);
        shown.texts.insert(id::STATUS, String::new());
        if !facts.buy {
            let disabled = State {
                disabled: true,
                ..State::default()
            };
            shown.states.insert(id::BUY, disabled);
        }
        Self {
            dialog: Dialog {
                place: layout.place,
                shadow: Some(layout.shadow),
                items,
            },
            shown,
            last: None,
            frame: 0,
        }
    }

    /// The item under `point`: the last shown and enabled one whose area holds it.
    #[must_use]
    pub fn under(&self, point: [i32; 2]) -> Option<u16> {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        self.dialog
            .items
            .iter()
            .rev()
            .filter(|item| {
                let state = self.shown.state(item.id());
                !state.hidden && !state.disabled
            })
            .find(|item| {
                item.area().is_some_and(|([ix, iy], [w, h])| {
                    x >= ix && x < ix + w && y >= iy && y < iy + h
                })
            })
            .map(Item::id)
    }

    /// The mouse moved to `point` (`blacksmith_dialog_hover`): for another item than the last
    /// named its text into the status bar; whether the text was set.
    pub fn hover(&mut self, point: [i32; 2], machine: &Machine, texts: &Catalogue) -> bool {
        let Some(item) = self.under(point) else {
            return false;
        };
        if self.last == Some(item) {
            return false;
        }
        self.last = Some(item);
        let name = name(machine, texts);
        let text = match item {
            id::BUY => texts.text(KEYS[3], &Args::new().text("name", &name)),
            id::CANCEL => texts.text(KEYS[4], &Args::new().text("name", &name)),
            _ => String::new(),
        };
        self.shown.texts.insert(id::STATUS, text);
        true
    }

    /// The machine's frame on by one, modulo its group's `frames` (`dialog_def_set_frame`):
    /// whether it moved.
    pub fn step(&mut self, frames: u32) -> bool {
        let next = (self.frame + 1) % frames.max(1);
        if next == self.frame {
            return false;
        }
        self.frame = next;
        for item in &mut self.dialog.items {
            if let Item::Def(def) = item
                && def.id == id::MACHINE
            {
                def.frame = next;
            }
        }
        true
    }

    /// Whether Buy is enabled.
    #[must_use]
    pub fn buys(&self) -> bool {
        !self.shown.state(id::BUY).disabled
    }

    /// The status bar's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }
}

#[cfg(test)]
mod tests;
