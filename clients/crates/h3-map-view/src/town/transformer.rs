//! The Skeleton Transformer's dialog (E24 M7 T6a3; `docs/epics/E24-design-m7.md` §7.37 to
//! §7.39): the dialog a left click on a Necropolis's Skeleton Transformer (22) opens
//! (`transformer_dialog_create` 0x5654F0, `transformer_slot_row_create` 0x566760,
//! `transformer_slot_refresh` 0x566030, `transformer_slot_click` 0x566490) as it draws, its hover
//! and its slots' work. Its rules are the engine's (E09's TWN-TRF-001: the targets, [`Sale`]); the
//! dialog's own holding army is no state of the game (the engine's `Transform` converts one given
//! stack in place: play maps the dialog's work onto it, T6a4).
//!
//! - **The opening** ([`Transformer::open`]): the background in the viewing player's colours, the
//!   labels (GENRLTXT 486 to 489), the given army's seven slots and the holding army's (each its
//!   count, its portrait `twcrport.def` at the creature + 2 and its selection frame, hidden; a
//!   given empty slot's count and portrait hidden, a holding one's portrait blank, frame 0, until
//!   it is drawn again), Move all enabled while the given army has creatures,
//!   Convert while a holding stack's target differs from it, Cancel, the status text empty.
//! - **The hover** ([`Transformer::hover`]): the hint of what is under the mouse into the status
//!   text: a given stack GENRLTXT 482, a holding stack 490 (491, 492 when the creature is its own
//!   target), the singular for a count of 1, else the plural; an enabled button its Help.txt hint;
//!   anything else nothing.
//! - **A slot's press** ([`Transformer::press`]): nothing selected, the slot selected and its frame
//!   shown (an empty one too); a slot selected, the same creature merged into the pressed slot, a
//!   different one (or an empty slot) swapped, the frame hidden.
//! - **The buttons:** Move all ([`Transformer::move_all`]) each given slot into the holding army (at
//!   its own index when empty, else the first of the type or the first empty); Convert
//!   ([`Transformer::convert`]) each holding stack its target, its count kept; Cancel
//!   ([`Transformer::cancel`]) every holding stack back the same way, the given army after.
//!
//! The creature type's dialog (a right press, a left press on the selected slot) and the buttons'
//! held boxes are the screen's (`super::sequence`). *Provisional* (M7's review list): the layout's
//! format, the facts' shape.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Item, Shown, State};
use serde::Deserialize;

use super::hall::{Place, TextArt, def_item};

/// The string catalogue's keys the dialog shows texts by (`clients/text/keys.toml`): its four
/// labels, the given side's hint, the holding side's three, the buttons' hints and held texts.
pub const KEYS: [&str; 10] = [
    "map.town.transformer-holding",
    "map.town.transformer-title",
    "map.town.transformer-move",
    "map.town.transformer-become",
    "map.town.transformer-select",
    "map.town.transformer-will",
    "map.town.transformer-already",
    "map.town.transformer-already-many",
    "map.town.transformer-hint",
    "map.town.transformer-help",
];

/// The dialog's items' ids (the original's from 100, `transformer_dialog_create`; the labels' the
/// client's).
pub mod id {
    /// The labels (the client's ids: the original's share one).
    pub const LABELS: [u16; 4] = [1, 2, 3, 4];
    /// The background.
    pub const BACKGROUND: u16 = 100;
    /// The first slot's count; each slot three items (its count, its portrait, its selection
    /// frame), the given army's seven then the holding army's.
    pub const SLOTS: u16 = 101;
    /// Move all.
    pub const ALL: u16 = 143;
    /// Convert.
    pub const CONVERT: u16 = 144;
    /// Cancel.
    pub const CANCEL: u16 = 145;
    /// The status text.
    pub const STATUS: u16 = 146;
}

/// An army's slots.
pub const SLOTS: usize = 7;
/// Where a creature type's dialog opens over the dialog (recorded centred: design §7.38).
pub const TYPE_AT: [i32; 2] = [251, 144];
/// The given army's side.
pub const GIVEN: usize = 0;
/// The holding army's side.
pub const HOLDING: usize = 1;
/// The selection frame's frame of the portraits' DEF.
const SELECTION: u32 = 1;
/// The buttons' contexts of `map.town.transformer-hint` and `-help`.
const BUTTONS: [(u16, &str); 3] = [
    (id::ALL, "all"),
    (id::CONVERT, "convert"),
    (id::CANCEL, "cancel"),
];

/// The dialog's layout (`[transformer]` of `clients/map/layouts/town.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransformerLayout {
    /// Its corner on the screen.
    pub place: [i32; 2],
    /// Its size, its shadow's.
    pub shadow: [i32; 2],
    /// The portraits' DEF (`twcrport.def`; its frame 1 the selection frame).
    pub portraits: String,
    /// Each side's slots' corners (the given army's, then the holding army's).
    pub sides: [Vec<[i32; 2]>; 2],
    /// A slot's portrait and selection frame from its corner.
    pub portrait: Place,
    /// A slot's count from its corner.
    pub count: TextArt,
    /// Its own items: the background and the four labels first (the slots' go after them), then
    /// the buttons and the status text.
    pub items: Vec<Item>,
}

/// A stack of a slot: its creature (the original's number) and its count; none for an empty one.
pub type Stack = Option<(u16, u32)>;

/// The Transformer's targets (the engine's `TransformerSale`, by the creatures' original numbers):
/// what it makes of a creature not in `dragons`, what of one in them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    /// What it makes of a creature not in `dragons` (the Skeleton).
    pub into: u16,
    /// What it makes of a creature in `dragons` (the Bone Dragon).
    pub dragons_into: u16,
    /// The dragons.
    pub dragons: Vec<u16>,
}

impl Sale {
    /// The creature `creature` becomes (TWN-TRF-001, the engine's `TransformerSale::target`).
    #[must_use]
    pub fn target(&self, creature: u16) -> u16 {
        if self.dragons.contains(&creature) {
            self.dragons_into
        } else {
            self.into
        }
    }
}

/// What a press on a slot did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// The slot selected (nothing was).
    Selected,
    /// The selected stack merged into the slot or swapped with it.
    Moved,
}

/// The dialog open: its dialog and what its items show, both armies, the selected slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transformer {
    /// The dialog.
    pub dialog: Dialog,
    /// What its items show.
    pub shown: Shown,
    /// The given army's slots, then the holding army's.
    pub armies: [[Stack; SLOTS]; 2],
    /// The selected slot (side, slot).
    pub selected: Option<(usize, usize)>,
    /// The holding slots not drawn again since the opening (the constructor's blank portraits).
    fresh: [bool; SLOTS],
    sale: Sale,
    sides: [Vec<[i32; 2]>; 2],
    size: [i32; 2],
    creature_frame: u32,
}

impl Transformer {
    /// The dialog of the `given` army with the targets `sale` as `transformer_dialog_create` builds
    /// it from `layout` in the colours of `viewer` (a creature's portrait at its number +
    /// `creature_frame`).
    #[must_use]
    pub fn open(
        layout: &TransformerLayout,
        (given, sale): ([Stack; SLOTS], Sale),
        (viewer, creature_frame): (u8, u32),
        texts: &Catalogue,
    ) -> Self {
        let mut items = layout.items.clone();
        let rest = items.split_off(5.min(items.len()));
        for (side, places) in layout.sides.iter().enumerate() {
            for (slot, &[x, y]) in places.iter().enumerate().take(SLOTS) {
                let [count, portrait, frame] = slot_ids(side, slot);
                let at = [x + layout.portrait.at[0], y + layout.portrait.at[1]];
                items.push(layout.count.label(count, [x, y]));
                items.push(def_item(
                    portrait,
                    &layout.portraits,
                    (at, layout.portrait.size),
                    0,
                ));
                items.push(def_item(
                    frame,
                    &layout.portraits,
                    (at, layout.portrait.size),
                    SELECTION,
                ));
            }
        }
        items.extend(rest);
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, viewer);
        for (k, &label) in id::LABELS.iter().enumerate() {
            shown.texts.insert(label, texts.text(KEYS[k], &Args::new()));
        }
        shown.texts.insert(id::STATUS, String::new());
        let mut open = Self {
            dialog: Dialog {
                place: layout.place,
                shadow: Some(layout.shadow),
                items,
            },
            shown,
            armies: [given, [None; SLOTS]],
            selected: None,
            fresh: [true; SLOTS],
            sale,
            sides: layout.sides.clone(),
            size: layout.portrait.size,
            creature_frame,
        };
        open.refresh();
        open
    }

    /// The slots and the buttons drawn again (`transformer_slot_refresh`, the buttons' states).
    fn refresh(&mut self) {
        let hidden = State {
            hidden: true,
            ..State::default()
        };
        for (side, army) in self.armies.iter().enumerate() {
            for (slot, stack) in army.iter().enumerate() {
                let [count, portrait, frame] = slot_ids(side, slot);
                match *stack {
                    Some((creature, n)) => {
                        self.shown.states.remove(&count);
                        self.shown.states.remove(&portrait);
                        self.shown.texts.insert(count, alloc::format!("{n}"));
                        let frame = u32::from(creature) + self.creature_frame;
                        self.shown.frames.insert(portrait, frame);
                    }
                    // A holding slot not drawn since the opening its blank portrait (frame 0) and
                    // no count (recorded: hidden once drawn again empty, after Move all).
                    None if side == HOLDING && self.fresh[slot] => {
                        self.shown.states.remove(&count);
                        self.shown.states.remove(&portrait);
                        self.shown.texts.insert(count, String::new());
                        self.shown.frames.insert(portrait, 0);
                    }
                    None => {
                        self.shown.states.insert(count, hidden);
                        self.shown.states.insert(portrait, hidden);
                    }
                }
                if self.selected == Some((side, slot)) {
                    self.shown.states.remove(&frame);
                } else {
                    self.shown.states.insert(frame, hidden);
                }
            }
        }
        let disabled = |on: bool| State {
            disabled: !on,
            ..State::default()
        };
        let all = self.armies[GIVEN].iter().any(Option::is_some);
        self.shown.states.insert(id::ALL, disabled(all));
        let convert = self.armies[HOLDING]
            .iter()
            .flatten()
            .any(|&(creature, _)| self.sale.target(creature) != creature);
        self.shown.states.insert(id::CONVERT, disabled(convert));
    }

    /// The slot (side, slot) whose portrait's area holds `point`, whether its items show or not.
    #[must_use]
    pub fn slot_at(&self, point: [i32; 2]) -> Option<(usize, usize)> {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        let [w, h] = self.size;
        (0..2).find_map(|side| {
            self.sides[side]
                .iter()
                .take(SLOTS)
                .position(|&[sx, sy]| x >= sx && x < sx + w && y >= sy && y < sy + h)
                .map(|slot| (side, slot))
        })
    }

    /// The enabled button under `point`, none.
    #[must_use]
    pub fn button_at(&self, point: [i32; 2]) -> Option<u16> {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        BUTTONS
            .iter()
            .map(|&(button, _)| button)
            .filter(|&button| !self.shown.state(button).disabled)
            .find(|&button| {
                self.dialog
                    .item(button)
                    .and_then(Item::area)
                    .is_some_and(|([ix, iy], [w, h])| {
                        x >= ix && x < ix + w && y >= iy && y < iy + h
                    })
            })
    }

    /// The mouse at `point` (the base dialog's `dialog_mouse_move`): the hint of what is under it
    /// into the status text; whether the text changed.
    pub fn hover(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        let text = self.hint(point, texts);
        let status = self.shown.texts.entry(id::STATUS).or_default();
        if *status == text {
            return false;
        }
        *status = text;
        true
    }

    /// The hint under `point`: a stack's (the module's documentation), an enabled button's, else
    /// nothing.
    fn hint(&self, point: [i32; 2], texts: &Catalogue) -> String {
        if let Some(button) = self.button_at(point) {
            return BUTTONS
                .iter()
                .find(|&&(b, _)| b == button)
                .map(|&(_, context)| texts.text(KEYS[8], &Args::new().context(context)))
                .unwrap_or_default();
        }
        let Some((side, slot)) = self.slot_at(point) else {
            return String::new();
        };
        let Some((creature, count)) = self.armies[side][slot] else {
            return String::new();
        };
        let name = named(creature, count, texts);
        if side == GIVEN {
            return texts.text(KEYS[4], &Args::new().text("name", &name));
        }
        let target = self.sale.target(creature);
        if target != creature {
            let becomes = named(target, count, texts);
            let args = Args::new().text("name", &name).text("target", &becomes);
            return texts.text(KEYS[5], &args);
        }
        let key = if count == 1 { KEYS[6] } else { KEYS[7] };
        texts.text(key, &Args::new().text("name", &name))
    }

    /// The held text of a right press on `button` (Help.txt's second field).
    #[must_use]
    pub fn help(button: u16, texts: &Catalogue) -> Option<String> {
        BUTTONS
            .iter()
            .find(|&&(b, _)| b == button)
            .map(|&(_, context)| texts.text(KEYS[9], &Args::new().context(context)))
    }

    /// A left press on the slot `(side, slot)` (`transformer_slot_click`; not the selected one,
    /// whose press the creature's dialog is): nothing selected, the slot selected; else the
    /// selected stack merged into it (the same creature) or swapped with it, nothing selected.
    pub fn press(&mut self, (side, slot): (usize, usize)) -> Pressed {
        let Some((from_side, from)) = self.selected.take() else {
            self.selected = Some((side, slot));
            self.refresh();
            return Pressed::Selected;
        };
        let source = self.armies[from_side][from];
        let target = self.armies[side][slot];
        match (source, target) {
            (Some((a, n)), Some((b, m))) if a == b => {
                self.armies[side][slot] = Some((b, m + n));
                self.armies[from_side][from] = None;
            }
            _ => {
                self.armies[side][slot] = source;
                self.armies[from_side][from] = target;
            }
        }
        // Both slots drawn again.
        for (s, k) in [(side, slot), (from_side, from)] {
            if s == HOLDING {
                self.fresh[k] = false;
            }
        }
        self.refresh();
        Pressed::Moved
    }

    /// Move all: each given stack into the holding army, every slot drawn again.
    pub fn move_all(&mut self) {
        for slot in 0..SLOTS {
            if let Some(stack) = self.armies[GIVEN][slot] {
                self.armies[GIVEN][slot] = place(&mut self.armies[HOLDING], slot, stack);
            }
        }
        self.fresh = [false; SLOTS];
        self.refresh();
    }

    /// Convert: each holding stack its target, its count kept.
    pub fn convert(&mut self) {
        for stack in self.armies[HOLDING].iter_mut().flatten() {
            stack.0 = self.sale.target(stack.0);
        }
        self.refresh();
    }

    /// Cancel: every holding stack back into the given army; the given army after it.
    #[must_use]
    pub fn cancel(&mut self) -> [Stack; SLOTS] {
        for slot in 0..SLOTS {
            if let Some(stack) = self.armies[HOLDING][slot] {
                self.armies[HOLDING][slot] = place(&mut self.armies[GIVEN], slot, stack);
            }
        }
        self.armies[GIVEN]
    }

    /// The status text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.shown.texts.get(&id::STATUS).map_or("", String::as_str)
    }
}

/// The ids of the slot `slot` of `side`: its count, its portrait, its selection frame.
#[must_use]
pub fn slot_ids(side: usize, slot: usize) -> [u16; 3] {
    let k = u16::try_from(3 * (SLOTS * side + slot)).unwrap_or(u16::MAX);
    [id::SLOTS + k, id::SLOTS + k + 1, id::SLOTS + k + 2]
}

/// `stack` placed into `army` from the slot `from` of the other: at `from` when empty, else into
/// the first stack of its creature, else the first empty slot; what stays behind (none when
/// placed).
fn place(army: &mut [Stack; SLOTS], from: usize, (creature, count): (u16, u32)) -> Stack {
    let to = (army[from].is_none().then_some(from))
        .or_else(|| {
            army.iter()
                .position(|s| s.is_some_and(|(c, _)| c == creature))
        })
        .or_else(|| army.iter().position(Option::is_none));
    let Some(to) = to else {
        return Some((creature, count));
    };
    army[to] = Some(match army[to] {
        Some((c, n)) => (c, n + count),
        None => (creature, count),
    });
    None
}

/// The name of `count` of `creature`: its singular for 1, else its plural.
fn named(creature: u16, count: u32, texts: &Catalogue) -> String {
    let (singular, plural) = super::hover::names(i32::from(creature), texts).unwrap_or_default();
    if count == 1 { singular } else { plural }
}

#[cfg(test)]
mod tests;
