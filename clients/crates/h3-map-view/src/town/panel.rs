//! The town screen's panel (E24 M7 T2b; `docs/epics/E24-design-m7.md` §7.5 to §7.7, §7.15): the
//! town dialog's items below the view as a town's load and refresh set them
//! (`town_screen_load` 0x5C6870, `town_panel_update` 0x5C66D0, `town_creature_panel` 0x5C5B40,
//! `town_screen_list_update` 0x5C5AA0 with `town_screen_list_slot` 0x5C5970, `town_screen_bars`
//! 0x5C6E10 with the bars of [`crate::garrison`]). [`TownLayout`] is the panel's layout
//! (`clients/map/layouts/town.toml`), [`Facts`] what a town gives it, [`panel`] what its items
//! show. The hover, the presses and a stack's selection are T2c's; the facts' source is the
//! caller's (the stills' kept live parts until T3 takes the engine's view). *Provisional* (M7's
//! review list): the layout's format and the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Item, Shown, State};
use serde::Deserialize;

use super::build::BuildLayout;
use super::dwelling::DwellingArt;
use super::fort::FortLayout;
use super::guild::GuildLayout;
use super::hall::HallLayout;
use super::smith::SmithLayout;
use super::thieves::ThievesLayout;
use super::transformer::TransformerLayout;
use crate::garrison::{self, Bar};

/// The town screen's layout (`clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownLayout {
    /// The palette of the players' colours (`PLAYERS.PAL`).
    pub player_palette: String,
    /// What a creature's number adds to give its frame in `cprsmall.def` and `twcrport.def` (2:
    /// their blank and their unknown first).
    pub creature_frame: u32,
    /// A building's picture in its description box by faction (E24 M7 T2c2b:
    /// `message_box_picture`'s types 22 to 30, town_hall_icon_defs 0x67F578), its frame the
    /// building ([`super::describe`]).
    pub hall_icons: Vec<String>,
    /// The panel: the town dialog's items below the view, in the order `town_dialog_create`
    /// 0x5C34D0 adds them.
    pub panel: Dialog,
    /// A town list slot's quick view (E24 M7 T2c2b, [`super::quick`]).
    pub quick_view: Dialog,
    /// A dwelling's popup's assets (E24 M7 T2c2b, [`super::dwelling`]).
    pub dwelling: DwellingArt,
    /// The hall (E24 M7 T4c1, [`super::hall`]).
    pub hall: HallLayout,
    /// The kingdom's resource bar on the hall (E24 M7 T4c1).
    pub kingdom_bar: Dialog,
    /// A building's dialog (E24 M7 T4c1, [`super::build`]).
    pub build: BuildLayout,
    /// The fort's window (E24 M7 T5c1, [`super::fort`]).
    pub fort: FortLayout,
    /// The Mage Guild's window (E24 M7 T5c1, [`super::guild`]).
    pub guild: GuildLayout,
    /// The Blacksmith's dialog (E24 M7 T6a3, [`super::smith`]).
    pub smith: SmithLayout,
    /// The Skeleton Transformer's dialog (E24 M7 T6a3, [`super::transformer`]).
    pub transformer: TransformerLayout,
    /// The Thieves' Guild's window (E24 M7 T6b3, [`super::thieves`]).
    pub thieves: ThievesLayout,
}

impl TownLayout {
    /// The layout in `text`, each entry's `repeat` made into its copies.
    ///
    /// # Errors
    /// The text is no layout.
    pub fn parse(text: &str) -> Result<Self, String> {
        let layout: Self = toml::from_str(text).map_err(|e| alloc::format!("{e}"))?;
        Ok(Self {
            panel: layout.panel.expanded(),
            quick_view: layout.quick_view.expanded(),
            kingdom_bar: layout.kingdom_bar.expanded(),
            thieves: layout.thieves.expanded(),
            ..layout
        })
    }
}

/// The panel's items' ids (the original's, `town_dialog_create` 0x5C34D0; the bars' are
/// [`garrison::Bar::ids`]).
pub mod id {
    /// The view's area (0x93).
    pub const AREA: u16 = 0x93;
    /// The panel's picture (0x94: `townscrn.pcx`).
    pub const PANEL: u16 = 0x94;
    /// The town's name (0x95).
    pub const NAME: u16 = 0x95;
    /// The town's picture (0x96: `itpt.def`).
    pub const PICTURE: u16 = 0x96;
    /// The status bar (0x97).
    pub const STATUS: u16 = 0x97;
    /// The town list's up arrow (0x98).
    pub const UP: u16 = 0x98;
    /// Its down arrow (0x99).
    pub const DOWN: u16 = 0x99;
    /// Split (0x9A).
    pub const SPLIT: u16 = 0x9A;
    /// The town list's first slot (0x9B); the others follow.
    pub const SLOTS: u16 = 0x9B;
    /// The hall's icon (0x9E: `itmtl.def`).
    pub const HALL: u16 = 0x9E;
    /// The fort's icon (0x9F: `itmcl.def`).
    pub const FORT: u16 = 0x9F;
    /// The income (0xA0).
    pub const INCOME: u16 = 0xA0;
    /// The town list's frame (0xA3: `ITPA.def` frame 1).
    pub const FRAME: u16 = 0xA3;
    /// The creature panel's first cell (0xA4: `cprsmall.def`); the others follow.
    pub const CELLS: u16 = 0xA4;
    /// The first cell's growth text (0xAC); the others follow.
    pub const GROWTHS: u16 = 0xAC;
    /// Exit (0x7800).
    pub const EXIT: u16 = 0x7800;
}

/// The creature panel's cells.
pub const CELLS: u16 = 8;

/// The town list's slots.
pub const LIST_SLOTS: u16 = 3;

/// The string catalogue's keys the panel shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 3] = ["map.town.income", "map.town.growth", "map.town.portal"];

/// A creature level whose dwelling was ever built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    /// Its creature: the upgraded one once the upgraded dwelling was ever built
    /// (`town_creatures`, the faction's index i or i + 7).
    pub creature: u32,
    /// The week's growth with every bonus (`town_dwelling_growth` 0x5BFB60).
    pub growth: i32,
}

/// The town list as the panel shows it: the screen player's towns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct List<'a> {
    /// Each town's picture in `ITPA.def` (`town_list_frame` 0x5BD700 with 1), in the player's
    /// order (+0x40).
    pub frames: &'a [u32],
    /// The first town shown (the dialog's +0x4C).
    pub top: usize,
    /// The shown town's place in the list (`town_screen_list_place` 0x6AAA50), none for a town
    /// not in it.
    pub place: Option<usize>,
}

/// What a town gives the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The town's name.
    pub name: &'a str,
    /// The status bar's text.
    pub status: &'a str,
    /// The viewing player's colour: the panel's picture's.
    pub viewer: u8,
    /// The town's picture in `itpt.def` (`town_list_frame` with 0).
    pub picture: u32,
    /// The hall's icon's frame in `itmtl.def` (the Village Hall 0 to the Capitol 3).
    pub hall: u32,
    /// The fort's icon's frame in `itmcl.def` (the Fort 0 to the Castle 2, none 3).
    pub fort: u32,
    /// The day's gold income (`town_gold_income` 0x5BF600).
    pub income: i32,
    /// The seven levels in order, each with its dwelling ever built.
    pub levels: &'a [Option<Level>],
    /// The Portal of Summoning's creature, with the Portal standing (a Dungeon's 22).
    pub portal: Option<u32>,
    /// The town list.
    pub list: List<'a>,
    /// The upper bar: the garrison (its hero's, or the town's crest and army).
    pub garrison: garrison::Facts<'a>,
    /// The lower bar: the visitor.
    pub visitor: garrison::Facts<'a>,
}

/// An item hidden.
const HIDDEN: State = State {
    hidden: true,
    pressed: false,
    disabled: false,
    selected: false,
};

/// An item disabled (the state 0x1000).
const DISABLED: State = State {
    hidden: false,
    pressed: false,
    disabled: true,
    selected: false,
};

/// The panel as a town's load and refresh leave it with no stack selected: the layout's dialog
/// with the list's frame at the shown town's slot, and what its items show, the texts in
/// `texts`.
///
/// - `town_screen_load`: the name (the original passes it to `c_sprintf` as the format: a `%` in
///   a name would be read as a conversion; ours writes it as it is), the status bar's text, the
///   picture, Split disabled, the panel's picture in the viewer's colours;
/// - `town_panel_update`: the icons, the income by `map.town.income` from its low 16 bits, signed
///   (0x5C681D, as the status window's: MCL-Q16);
/// - `town_creature_panel`: each level with its dwelling ever built in the next free cell (no gap)
///   at its creature's frame with its growth by `map.town.growth` ("+%d"), then the Portal's
///   creature in the next by `map.town.portal` ("+0"), the cells left hidden with their
///   texts;
/// - the town list: a slot at or past the towns' count (the slot n, not top + n, is tested) at
///   frame 0 and kept shown (the original takes away its state 2 alone), else the town's frame;
///   the frame hidden, then shown at the shown town's slot when the list shows it; the up arrow
///   disabled at the top, the down one at count − 3 or past;
/// - the bars ([`garrison::show`]).
#[must_use]
pub fn panel(layout: &TownLayout, facts: &Facts<'_>, texts: &Catalogue) -> (Dialog, Shown) {
    let mut dialog = layout.panel.clone();
    let mut shown = Shown::default();
    shown.players.insert(id::PANEL, facts.viewer);
    shown.texts.insert(id::NAME, String::from(facts.name));
    shown.texts.insert(id::STATUS, String::from(facts.status));
    shown.frames.insert(id::PICTURE, facts.picture);
    shown.states.insert(id::SPLIT, DISABLED);
    shown.frames.insert(id::HALL, facts.hall);
    shown.frames.insert(id::FORT, facts.fort);
    let [low, high, ..] = facts.income.to_le_bytes();
    let income = Args::new().number("income", i64::from(i16::from_le_bytes([low, high])));
    shown.texts.insert(id::INCOME, texts.text(KEYS[0], &income));
    cells(layout, facts, texts, &mut shown);
    list(&mut dialog, facts.list, &mut shown);
    let frame = layout.creature_frame;
    garrison::show(Bar::Upper, facts.garrison, frame, texts, &mut shown);
    garrison::show(Bar::Lower, facts.visitor, frame, texts, &mut shown);
    (dialog, shown)
}

/// The creature panel's cells (`town_creature_panel`).
fn cells(layout: &TownLayout, facts: &Facts<'_>, texts: &Catalogue, shown: &mut Shown) {
    let levels = facts.levels.iter().flatten().map(|level| {
        let args = Args::new().number("growth", i64::from(level.growth));
        (level.creature, texts.text(KEYS[1], &args))
    });
    let portal = facts
        .portal
        .map(|creature| (creature, texts.text(KEYS[2], &Args::new())));
    let mut filled = levels.chain(portal).take(usize::from(CELLS));
    for cell in 0..CELLS {
        if let Some((creature, text)) = filled.next() {
            shown.frames.insert(
                id::CELLS + cell,
                creature.saturating_add(layout.creature_frame),
            );
            shown.texts.insert(id::GROWTHS + cell, text);
        } else {
            shown.states.insert(id::CELLS + cell, HIDDEN);
            shown.states.insert(id::GROWTHS + cell, HIDDEN);
        }
    }
}

/// The town list (`town_screen_list_update`, `town_screen_list_slot`): its slots, its frame
/// moved to the shown town's slot (subtype 0x35: the slot's y) and its arrows.
fn list(dialog: &mut Dialog, list: List<'_>, shown: &mut Shown) {
    let count = list.frames.len();
    let mut frame_at = None;
    for slot in 0..LIST_SLOTS {
        let n = usize::from(slot);
        if n >= count {
            continue;
        }
        let town = list.top.saturating_add(n);
        if let Some(&frame) = list.frames.get(town) {
            shown.frames.insert(id::SLOTS + slot, frame);
        }
        if list.place == Some(town) {
            frame_at = dialog
                .item(id::SLOTS + slot)
                .and_then(Item::area)
                .map(|(at, _)| at);
        }
    }
    match frame_at {
        Some(at) => {
            for item in &mut dialog.items {
                match item {
                    Item::Def(frame) if frame.id == id::FRAME => frame.at = at,
                    _ => {}
                }
            }
        }
        None => {
            shown.states.insert(id::FRAME, HIDDEN);
        }
    }
    if list.top == 0 {
        shown.states.insert(id::UP, DISABLED);
    }
    if list.top.saturating_add(usize::from(LIST_SLOTS)) >= count {
        shown.states.insert(id::DOWN, DISABLED);
    }
}

#[cfg(test)]
mod tests;
