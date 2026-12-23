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
//! - **The engine's work** (E24 M7 T6a4, design-m7 §7.40; [`Transformer::work`]): each stack keeps
//!   the given slots its creatures came from and each given slot how often its creatures became
//!   their target, so Cancel's given army is made of the engine's commands on the given army: the
//!   given slots transformed in place, then the stacks gathered and moved to their slots after
//!   Cancel (a split exchanging two stacks of one creature).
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

/// One of the engine's commands the dialog's work is made of (E24 M7 T6a4: [`Transformer::work`]),
/// on the given army's slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The stack in the slot transformed: its creature its target (the engine's `Transform`).
    Transform(u8),
    /// The stack moved onto the slot: merged into the same creature, moved into an empty slot,
    /// else swapped (the engine's army `Move`).
    Move {
        /// The stack's slot.
        from: u8,
        /// Where it goes.
        to: u8,
    },
    /// Two stacks of one creature exchanged: `to` left with `count`, `from` with the other's (the
    /// engine's army `Split`).
    Split {
        /// The stack's slot.
        from: u8,
        /// The other's.
        to: u8,
        /// `to`'s count after it.
        count: u32,
    },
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
    /// The given army at the opening (E24 M7 T6a4: the engine's army before the work).
    opening: [Stack; SLOTS],
    /// Each stack's given slots at the opening, a bit each (E24 M7 T6a4: [`Self::work`]).
    origins: [[u8; SLOTS]; 2],
    /// How often each given slot's creatures became their target (E24 M7 T6a4).
    changes: [u8; SLOTS],
    sale: Sale,
    sides: [Vec<[i32; 2]>; 2],
    size: [i32; 2],
    creature_frame: u32,
    /// On another player's turn (E24 M8 T5b2c3b, MCL-Q103 (a)): Move all and Convert disabled
    /// ([`Self::wait`]).
    waiting: bool,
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
            opening: given,
            origins: [
                core::array::from_fn(|k| if given[k].is_some() { 1 << k } else { 0 }),
                [0; SLOTS],
            ],
            changes: [0; SLOTS],
            sale,
            sides: layout.sides.clone(),
            size: layout.portrait.size,
            creature_frame,
            waiting: false,
        };
        open.refresh();
        open
    }

    /// The dialog on another player's turn (E24 M8 T5b2c3b, MCL-Q103 (a), the user: the original
    /// opens it with no test of the turn, its work taking the current player's): its changing
    /// controls disabled, Move all and Convert here (the slots' presses the screen's to drop).
    pub fn wait(&mut self) {
        self.waiting = true;
        self.refresh();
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
        self.shown
            .states
            .insert(id::ALL, disabled(all && !self.waiting));
        let convert = self.armies[HOLDING]
            .iter()
            .flatten()
            .any(|&(creature, _)| self.sale.target(creature) != creature);
        self.shown
            .states
            .insert(id::CONVERT, disabled(convert && !self.waiting));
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
        (self.button_under(point)).filter(|&button| !self.shown.state(button).disabled)
    }

    /// The button under `point`, a disabled one too: a right press's (`def_button_message`
    /// 0x4567AD tests no disabled state: recorded, `transformer-right`), none.
    #[must_use]
    pub fn button_under(&self, point: [i32; 2]) -> Option<u16> {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        BUTTONS.iter().map(|&(button, _)| button).find(|&button| {
            self.dialog
                .item(button)
                .and_then(Item::area)
                .is_some_and(|([ix, iy], [w, h])| x >= ix && x < ix + w && y >= iy && y < iy + h)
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
        let moved = self.origins[from_side][from];
        match (source, target) {
            (Some((a, n)), Some((b, m))) if a == b => {
                self.armies[side][slot] = Some((b, m + n));
                self.armies[from_side][from] = None;
                self.origins[side][slot] |= moved;
                self.origins[from_side][from] = 0;
            }
            _ => {
                self.armies[side][slot] = source;
                self.armies[from_side][from] = target;
                self.origins[from_side][from] = self.origins[side][slot];
                self.origins[side][slot] = moved;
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
            self.place(GIVEN, slot);
        }
        self.fresh = [false; SLOTS];
        self.refresh();
    }

    /// The creature of the last holding stack [`Self::convert`] changes (E24 M7 T8b): the one
    /// whose death sound is heard. `transformer_convert` 0x566C20 plays each changed stack's
    /// (0x566CE9: `%skill.82M` of the creature's record +0x8, `wav_load` at volume 127, then
    /// `play_sample` in the WAV's category 0, whose one handle each start takes from the one
    /// before in the same pass), so only the last one sounds. None when nothing changes.
    #[must_use]
    pub fn last_converted(&self) -> Option<u16> {
        self.armies[HOLDING]
            .iter()
            .flatten()
            .map(|&(creature, _)| creature)
            .rfind(|&creature| self.sale.target(creature) != creature)
    }

    /// Convert: each holding stack its target, its count kept.
    pub fn convert(&mut self) {
        for (stack, &origins) in self.armies[HOLDING].iter_mut().zip(&self.origins[HOLDING]) {
            let Some((creature, _)) = stack else {
                continue;
            };
            let target = self.sale.target(*creature);
            if target == *creature {
                continue;
            }
            *creature = target;
            for (k, changes) in self.changes.iter_mut().enumerate() {
                if origins & (1 << k) != 0 {
                    *changes += 1;
                }
            }
        }
        self.refresh();
    }

    /// Cancel: every holding stack back into the given army; the given army after it.
    #[must_use]
    pub fn cancel(&mut self) -> [Stack; SLOTS] {
        for slot in 0..SLOTS {
            self.place(HOLDING, slot);
        }
        self.armies[GIVEN]
    }

    /// The stack in `slot` of `side` placed into the other side ([`place`]), its given slots with
    /// it; one with no room stays.
    fn place(&mut self, side: usize, slot: usize) {
        let Some(stack) = self.armies[side][slot] else {
            return;
        };
        let other = 1 - side;
        if let Some(to) = place(&mut self.armies[other], slot, stack) {
            self.armies[side][slot] = None;
            self.origins[other][to] |= core::mem::take(&mut self.origins[side][slot]);
        }
    }

    /// The engine's work of the dialog ended by Cancel now (E24 M7 T6a4, design-m7 §7.40): the
    /// holding army is no state of the game, so the given army's change is made of the engine's
    /// commands on it: first each given slot's creatures transformed in place as often as they
    /// became their target ([`Step::Transform`]: the engine's one-stack `Transform`), then the
    /// stacks Cancel merged gathered ([`Step::Move`] onto the first of their given slots, one
    /// creature), then each stack moved to its slot after Cancel in slot order ([`Step::Move`]: into
    /// an empty slot or swapped with another creature's; [`Step::Split`] exchanging two stacks of
    /// one creature, which a move would merge). None when the given army ends as it was opened (no
    /// command; the screen takes no facts after it).
    #[must_use]
    pub fn work(&self) -> Option<Vec<Step>> {
        let mut ended = self.clone();
        let after = ended.cancel();
        if after == self.opening {
            return None;
        }
        let mut steps: Vec<Step> = (0..SLOTS)
            .flat_map(|k| core::iter::repeat_n(Step::Transform(slot_u8(k)), self.changes[k].into()))
            .collect();
        // The engine's army after the transformations: each given slot's creatures of the
        // creature of the stack they end in.
        let mut army = self.opening;
        for (stack, &origins) in after.iter().zip(&ended.origins[GIVEN]) {
            let Some((creature, _)) = *stack else {
                continue;
            };
            for (k, slot) in army.iter_mut().enumerate() {
                if let Some((c, _)) = slot
                    && origins & (1 << k) != 0
                {
                    *c = creature;
                }
            }
        }
        // Each stack after Cancel at one of its given slots (its own slot after Cancel where that
        // is one, else the first), the others merged into it.
        let mut at: [Option<usize>; SLOTS] = [None; SLOTS];
        let mut held: [Option<usize>; SLOTS] = [None; SLOTS];
        for (s, &origins) in ended.origins[GIVEN].iter().enumerate() {
            let slots = (0..SLOTS).filter(|&k| origins & (1 << k) != 0);
            let Some(first) = (origins & (1 << s) != 0)
                .then_some(s)
                .or_else(|| slots.clone().next())
            else {
                continue;
            };
            for k in slots.filter(|&k| k != first) {
                steps.push(Step::Move {
                    from: slot_u8(k),
                    to: slot_u8(first),
                });
                let (_, n) = army[k].take().unwrap_or_default();
                army[first] = army[first].map(|(c, m)| (c, m + n));
            }
            at[s] = Some(first);
            held[first] = Some(s);
        }
        // Each stack to its slot: a move into an empty slot or a swap with another creature's; a
        // split for one of the same creature (a move would merge them).
        for s in 0..SLOTS {
            let Some(from) = at[s].filter(|&from| from != s) else {
                continue;
            };
            let ((creature, count), there) = (army[from].unwrap_or_default(), army[s]);
            let (from_u8, to_u8) = (slot_u8(from), slot_u8(s));
            steps.push(match there {
                Some((c, _)) if c == creature => Step::Split {
                    from: from_u8,
                    to: to_u8,
                    count,
                },
                _ => Step::Move {
                    from: from_u8,
                    to: to_u8,
                },
            });
            army.swap(from, s);
            if let Some(other) = held[s] {
                at[other] = Some(from);
            }
            held[from] = held[s];
            held[s] = Some(s);
            at[s] = Some(s);
        }
        Some(steps)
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
/// the first stack of its creature, else the first empty slot; the slot it went to (none: no
/// room, it stays behind).
fn place(army: &mut [Stack; SLOTS], from: usize, (creature, count): (u16, u32)) -> Option<usize> {
    let to = (army[from].is_none().then_some(from))
        .or_else(|| {
            army.iter()
                .position(|s| s.is_some_and(|(c, _)| c == creature))
        })
        .or_else(|| army.iter().position(Option::is_none))?;
    army[to] = Some(match army[to] {
        Some((c, n)) => (c, n + count),
        None => (creature, count),
    });
    Some(to)
}

/// A slot's index as the engine's commands name it.
fn slot_u8(slot: usize) -> u8 {
    u8::try_from(slot).unwrap_or(u8::MAX)
}

/// The name of `count` of `creature`: its singular for 1, else its plural.
fn named(creature: u16, count: u32, texts: &Catalogue) -> String {
    let (singular, plural) = super::hover::names(i32::from(creature), texts).unwrap_or_default();
    if count == 1 { singular } else { plural }
}

#[cfg(test)]
mod tests;
