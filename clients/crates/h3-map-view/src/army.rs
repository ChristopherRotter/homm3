//! The army dialog on the adventure map (E24 M6 T1c1, `docs/epics/E24-design-m6.md` §6.3:
//! `army_full_dialog_create` 0x5D0B40 over `garrison_dialog_create` 0x5CE830, its hover
//! `garrison_dialog_hover` 0x5D05F0 and procedure `garrison_dialog_proc` 0x5D0910 on the town
//! manager's garrison logic): two garrison bars ([`crate::garrison`]: the other army above, the
//! hero's below), a status line, Split and OK. One dialog for a join's group with no room
//! (GAM-DEC-004), a reward's creatures with no room and an own mine's Leave Guards (ADV-MIN-002):
//! the engine's `Decision::ArmyDialog` ([`of`]). [`layout`] builds its items in the executable's
//! order; [`Open`] is the dialog on the screen, each input answering what its host does next.
//!
//! The original's rules:
//! - **The window** at (125, 102), 549 × 392 with a shadow; its background (`garrison.pcx`) in the
//!   viewing player's colours; the title: Leave Guards for a mine, else "Make room for the %s in
//!   your army" with the creature of the first filled upper slot (its singular for a count of 1,
//!   else the plural); Split disabled; the status line empty.
//! - **The mouse over an item** (the topmost whose area holds the point, hidden or disabled ones
//!   too: the slots' selection frames and the disabled Split take it): over another item than at
//!   the last move, or with Shift taken or let go, the status line is written: a slot by the
//!   town manager's garrison logic ([`Hints`]: what a click there would do), Split's text, the
//!   portrait **none** (its text the last written, the mode the hero screen's), anything else
//!   (the OK too: the hover tests the town screen's Exit 0x7800, never this OK 0x7802) emptied.
//! - **A left press** on a slot's frame or the portrait clicks in the mode the hover set (here
//!   the select alone: [`Mode::Select`]), then the hover runs again. Select: the slot's frame
//!   shown, Split enabled. **Split's click**: the split mode, the frames of every empty slot and
//!   every other slot of the selected creature shown in both bars, the selected none.
//!
//! *Not built here (T1c2):* the moves (view with Dismiss, merge, move or swap, split, the hero
//! screen), the right press's creature dialog, the OK's close. *Provisional* (the agent's): the
//! selection's frames live here until M7 T2c moves them beside the bars' drawing
//! (`map-client-sub2`'s inbox told); both bars are the hero's owner's (the owner tests of the
//! town's logic always pass here and are not built); the town's case of the hero's last stack
//! (the town screen's) is not built.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{ArmyStack, Decision, GameObservation};
use h3_ui::message::{self, MessageBox, Outcome};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown};
use serde::Deserialize;

use crate::creature::{self, Sources};
use crate::garrison::{self, Bar, Facts, SLOTS};

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`): its two titles and the
/// garrison logic's status texts ([`Hints`]; the exchange's and the town's selects with them).
pub const KEYS: [&str; 15] = [
    TITLE_GUARDS,
    TITLE_ROOM,
    "map.garrison.hint.split",
    "map.garrison.hint.last-combine",
    "map.garrison.hint.combine",
    "map.garrison.hint.split-army",
    "map.garrison.hint.view",
    "map.garrison.hint.last-move",
    "map.garrison.hint.move",
    "map.garrison.hint.exchange",
    "map.garrison.hint.empty",
    "map.garrison.hint.select-garrison",
    "map.garrison.hint.select-visiting",
    "map.garrison.hint.select-discarded",
    "map.garrison.hint.select-army",
];

/// Leave Guards' title (GENRLTXT 710).
const TITLE_GUARDS: &str = "map.army.title.guards";
/// The make-room title (GENRLTXT 36) with the creature's name.
const TITLE_ROOM: &str = "map.army.title.room";

/// The background (`garrison.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0x94;
/// The lower bar's portrait (a picture item; the upper bar has none here).
pub const PORTRAIT: u16 = 0x7C;
/// The status line's picture (`TStatBar.pcx`).
pub const STATUS_BACK: u16 = 200;
/// The status line's text.
pub const STATUS: u16 = 201;
/// Split (`iDv6432.def`), disabled until a stack is selected.
pub const SPLIT: u16 = 0x9A;
/// OK (`iOK6432.def`, Enter): it closes the dialog.
pub const OK: u16 = message::OK;
/// The title (added by `army_full_dialog_create` after the rest).
pub const TITLE: u16 = 0xCB;

/// The dialog's place (`garrison_dialog_create` 0x5CE85E: its own, whoever opens it).
pub const PLACE: [i32; 2] = [125, 102];
/// Its size (549 × 392); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [549, 392];
/// The bars' pictures' corners (the upper's crest, the lower's portrait) and size; each bar's
/// slots from 64 right of it, 62 apart, their counts 49 below their tops.
const BARS_AT: [[i32; 2]; 2] = [[28, 126], [28, 222]];
const PICTURE_SIZE: [i32; 2] = [58, 64];
const SLOTS_DX: i32 = 64;
const SLOT_STEP: i32 = 62;
const COUNT_DY: i32 = 49;
const COUNT_SIZE: [i32; 2] = [58, 20];

/// The dialog's assets and fonts (the layout's `[army]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmyLayout {
    /// The background (`garrison.pcx`, 549 × 392).
    pub picture: String,
    /// The upper bar's crest (`crest58.def`, a frame per colour).
    pub crest: String,
    /// The slots' pictures and their selection frames (`twcrport.def`: frame 1 the frame).
    pub slots: String,
    /// What a creature's number adds to give its frame in [`Self::slots`] (2).
    pub creature_frame: u32,
    /// The counts' font (`Verd10B.fnt`).
    pub count_font: String,
    /// The title's font (`medfont.fnt`).
    pub title_font: String,
    /// The status line's picture (`TStatBar.pcx`).
    pub status: String,
    /// The status line's font (`smalfont.fnt`).
    pub status_font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// Split (`iDv6432.def`).
    pub split: String,
    /// OK (`iOK6432.def`).
    pub ok: String,
}

/// A stack as the dialog shows and names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The creature's original number (its picture's frame less the layout's offset).
    pub creature: u16,
    /// How many.
    pub count: u32,
    /// Its singular (the record's +0x14).
    pub singular: String,
    /// Its plural (+0x18).
    pub plural: String,
}

impl Stack {
    /// Its name for its count: the singular for 1, else the plural.
    fn name(&self) -> &str {
        if self.count == 1 {
            &self.singular
        } else {
            &self.plural
        }
    }
}

/// What the dialog shows: its title, the hero's owner (the crest's frame), the hero's portrait,
/// the two armies by slot ([`SLOTS`] each, none an empty slot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Army {
    /// The title.
    pub title: String,
    /// The hero's owner's colour.
    pub owner: u8,
    /// The hero's large portrait.
    pub portrait: String,
    /// The other army (the group, or the mine's guards).
    pub upper: Vec<Option<Stack>>,
    /// The hero's army.
    pub lower: Vec<Option<Stack>>,
}

impl Army {
    /// The bar's army.
    fn bar(&self, bar: Bar) -> &[Option<Stack>] {
        match bar {
            Bar::Upper => &self.upper,
            Bar::Lower => &self.lower,
        }
    }

    /// The stack in `slot` of `bar`.
    fn stack(&self, (bar, slot): (Bar, u8)) -> Option<&Stack> {
        self.bar(bar)
            .get(usize::from(slot))
            .and_then(Option::as_ref)
    }
}

/// The marks a template holds where a name goes.
const NAME: &str = "\u{1}";
const OTHER: &str = "\u{2}";

/// The status line's texts as templates (TCOMMAND's records; design §6.3), the names marked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hints {
    /// A stack of the upper bar with nothing selected (33: the army dialog's discarded
    /// creatures).
    select_upper: String,
    /// One of the lower (34: the hero's army).
    select_lower: String,
    /// An empty slot (11).
    empty: String,
    /// The selected slot (4).
    view: String,
    /// The same creature (2).
    combine: String,
    /// The same creature, the hero's last stack (1).
    last_combine: String,
    /// The same creature with the split mode or Shift (0), Split's with a stack selected.
    split: String,
    /// An empty slot with the split mode or Shift (3), Split's with nothing selected.
    split_army: String,
    /// An empty slot, the hero's last stack (5).
    last_move: String,
    /// An empty slot (6).
    move_to: String,
    /// Another creature (7).
    exchange: String,
}

impl Hints {
    /// The army dialog's texts from `catalogue` (its selects the discarded creatures' and the
    /// hero's army's: the dialog's flag +0x6C).
    #[must_use]
    pub fn of(catalogue: &Catalogue) -> Self {
        let plain = |key: &str| catalogue.text(key, &Args::new());
        let named = |key: &str| catalogue.text(key, &Args::new().text("creature", NAME));
        Self {
            select_upper: named("map.garrison.hint.select-discarded"),
            select_lower: named("map.garrison.hint.select-army"),
            empty: plain("map.garrison.hint.empty"),
            view: named("map.garrison.hint.view"),
            combine: named("map.garrison.hint.combine"),
            last_combine: plain("map.garrison.hint.last-combine"),
            split: named("map.garrison.hint.split"),
            split_army: plain("map.garrison.hint.split-army"),
            last_move: plain("map.garrison.hint.last-move"),
            move_to: named("map.garrison.hint.move"),
            exchange: catalogue.text(
                "map.garrison.hint.exchange",
                &Args::new().text("creature", NAME).text("other", OTHER),
            ),
        }
    }
}

/// `template` with its names put in.
fn filled(template: &str, name: &str, other: &str) -> String {
    template.replace(NAME, name).replace(OTHER, other)
}

/// What a left press on a slot or the portrait does: the mode the hover set (the town
/// manager's +0x19C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Nothing (−2: no slot hovered, an empty one with nothing selected).
    None,
    /// Refused (−1: the hero's last stack).
    Refused,
    /// The hovered stack selected (0).
    Select,
    /// The selected stack's creature dialog (1).
    View,
    /// The selected stack merged into the target (2).
    Merge,
    /// The selected stack moved to an empty target or swapped with it (3).
    Move,
    /// The hero screen (4: the portrait).
    Hero,
    /// The split dialog (5).
    Split,
}

/// What an input did to the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The dialog changed: draw it again.
    Changed,
    /// A press clicked in a mode this task does not build (T1c2's moves): nothing done.
    Unbuilt(Mode),
    /// The OK closed it.
    Ok,
}

/// The dialog at [`PLACE`] laid out as the executable builds it (0x5CE830, then the title), its
/// background in the colours of `player` (the viewing player's), its bars as
/// `garrison::show` draws them with nothing selected (their counts by `texts`), Split disabled,
/// the status line empty.
#[must_use]
pub fn layout(layout: &ArmyLayout, army: &Army, player: u8, texts: &Catalogue) -> MessageBox {
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour, align): (&str, u32, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align,
            hint: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        })
    };
    let def = |id: u16, def: &str, at: [i32; 2], frame: u32| {
        Item::Def(Def {
            id,
            def: Some(String::from(def)),
            at,
            size: PICTURE_SIZE,
            frame,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
        })
    };
    let button = |id: u16, def: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size,
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    let mut items = Vec::new();
    items.push(picture(BACKGROUND, &layout.picture, [0, 0], SIZE));
    let [upper, lower] = BARS_AT;
    let crest = Bar::Upper.ids().crest.unwrap_or(0x64);
    items.push(def(crest, &layout.crest, upper, 0));
    items.push(picture(PORTRAIT, "", lower, PICTURE_SIZE));
    for (bar, [x, y]) in [(Bar::Upper, upper), (Bar::Lower, lower)] {
        let ids = bar.ids();
        let at = |i: u16| [x + SLOTS_DX + SLOT_STEP * i32::from(i), y];
        for i in 0..SLOTS {
            items.push(def(ids.slots + i, &layout.slots, at(i), 0));
        }
        for i in 0..SLOTS {
            let [cx, cy] = at(i);
            items.push(label(
                ids.counts + i,
                [cx, cy + COUNT_DY],
                COUNT_SIZE,
                (&layout.count_font, 4, 2),
            ));
        }
        for i in 0..SLOTS {
            items.push(def(ids.frames + i, &layout.slots, at(i), 1));
        }
    }
    items.push(picture(STATUS_BACK, &layout.status, [7, 369], [535, 19]));
    items.push(label(
        STATUS,
        [0, 369],
        [SIZE[0], 19],
        (&layout.status_font, 4, 1),
    ));
    items.push(button(SPLIT, &layout.split, [88, 314], [64, 32]));
    items.push(button(OK, &layout.ok, [399, 314], [64, 30]));
    items.push(label(
        TITLE,
        [0, 20],
        [SIZE[0], 30],
        (&layout.title_font, 7, 1),
    ));
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(TITLE, army.title.clone());
    shown.texts.insert(STATUS, String::new());
    shown.states.entry(SPLIT).or_default().disabled = true;
    let slots = |army: &[Option<Stack>]| -> Vec<[i32; 2]> {
        army.iter()
            .map(|s| {
                s.as_ref().map_or([-1, 0], |s| {
                    [
                        i32::from(s.creature),
                        i32::try_from(s.count).unwrap_or(i32::MAX),
                    ]
                })
            })
            .collect()
    };
    let (up, down) = (slots(&army.upper), slots(&army.lower));
    let crest_picture = garrison::Picture::Crest(army.owner);
    let portrait = garrison::Picture::Portrait(army.portrait.clone());
    for (bar, picture, slots) in [
        (Bar::Upper, &crest_picture, &up),
        (Bar::Lower, &portrait, &down),
    ] {
        let facts = Facts {
            picture,
            army: Some(slots),
        };
        garrison::show(bar, facts, layout.creature_frame, texts, &mut shown);
    }
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// The dialog on the screen: its window, what it shows, the garrison logic's state (the town
/// manager's: the selected stack, the split mode, the hovered slot, the click's mode, the status
/// line's buffer) and the item and Shift of the last mouse move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The laid-out dialog and its buttons' input.
    pub window: message::Open,
    army: Army,
    hints: Hints,
    selected: Option<(Bar, u8)>,
    split: bool,
    hovered: Option<(Bar, u8)>,
    mode: Mode,
    last: Option<(Option<u16>, bool)>,
    buffer: String,
}

/// The slot whose selection frame is item `id`, if one is.
fn slot_of(id: u16) -> Option<(Bar, u8)> {
    [Bar::Upper, Bar::Lower].into_iter().find_map(|bar| {
        let first = bar.ids().frames;
        (first..first + SLOTS)
            .contains(&id)
            .then(|| (bar, u8::try_from(id - first).unwrap_or(0)))
    })
}

impl Open {
    /// The dialog `window` ([`layout`]) showing `army`, its status texts `hints`.
    #[must_use]
    pub fn new(window: MessageBox, army: Army, hints: Hints) -> Self {
        Self {
            window: message::Open::new(window),
            army,
            hints,
            selected: None,
            split: false,
            hovered: None,
            mode: Mode::None,
            last: None,
            buffer: String::new(),
        }
    }

    /// The mode a left press on a slot or the portrait clicks in.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .message
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// The item under the mouse at `point`: the topmost whose area holds it, hidden or disabled
    /// ones too (design §6.3: the slots' hidden frames and the disabled Split take the hover).
    fn item_at(&self, point: [i32; 2]) -> Option<u16> {
        self.window.message.dialog.item_at(point).map(Item::id)
    }

    /// The mouse moved to `point`, Shift held or not: a button the mouse holds follows it; else
    /// over another item than at the last move, or with Shift changed, the hover. Whether the
    /// dialog changed.
    pub fn moved(&mut self, point: [i32; 2], shift: bool) -> bool {
        if self.window.holds_mouse() {
            return self.window.moved(point) != Outcome::Nothing;
        }
        let now = (self.item_at(point), shift);
        if self.last == Some(now) {
            return false;
        }
        self.last = Some(now);
        self.hover(now.0, shift);
        true
    }

    /// The left button pressed at `point`, Shift held or not: a button there goes down; on a
    /// slot's frame or the portrait the click in the hover's mode, then the hover again.
    pub fn press(&mut self, point: [i32; 2], shift: bool) -> Answer {
        let id = self.item_at(point);
        if self.window.message.dialog.button_at(point).is_some() {
            return match self.window.press(point) {
                Outcome::Nothing => Answer::Nothing,
                _ => Answer::Changed,
            };
        }
        if !id.is_some_and(|i| i == PORTRAIT || slot_of(i).is_some()) {
            return Answer::Nothing;
        }
        let answer = self.click();
        self.hover(id, shift);
        answer
    }

    /// The left button released: the button it held clicks. Split's click the split mode, the
    /// OK's the close.
    pub fn release(&mut self) -> Answer {
        match self.window.release() {
            Outcome::Closed(SPLIT) => {
                self.split = true;
                self.frames();
                Answer::Changed
            }
            Outcome::Closed(_) => Answer::Ok,
            Outcome::Changed => Answer::Changed,
            Outcome::Nothing => Answer::Nothing,
        }
    }

    /// The click in the hover's mode (`town_garrison_click` 0x5D4C10): the select, the rest
    /// T1c2's.
    fn click(&mut self) -> Answer {
        match self.mode {
            // The hover that set the mode noted its slot.
            Mode::Select => {
                self.selected = self.hovered;
                self.frames();
                self.window
                    .message
                    .shown
                    .states
                    .entry(SPLIT)
                    .or_default()
                    .disabled = false;
                Answer::Changed
            }
            Mode::None | Mode::Refused => Answer::Nothing,
            mode => Answer::Unbuilt(mode),
        }
    }

    /// The selection's frames (`garrison_bar_draw`'s, both bars): in the split mode every empty
    /// slot's and every slot of the selected creature's but the selected one's; else the
    /// selected slot's alone.
    fn frames(&mut self) {
        let creature = self
            .split
            .then(|| self.selected.and_then(|s| self.army.stack(s)))
            .flatten()
            .map(|s| s.creature);
        let selected = self.selected;
        for bar in [Bar::Upper, Bar::Lower] {
            let first = bar.ids().frames;
            for slot in 0..SLOTS {
                let at = (bar, u8::try_from(slot).unwrap_or(0));
                let shown = match creature {
                    Some(c) => {
                        Some(at) != selected && self.army.stack(at).is_none_or(|s| s.creature == c)
                    }
                    None => Some(at) == selected,
                };
                self.window
                    .message
                    .shown
                    .states
                    .entry(first + slot)
                    .or_default()
                    .hidden = !shown;
            }
        }
    }

    /// The hover over item `id` (`garrison_dialog_hover` 0x5D05F0), Shift held or not: the mode
    /// and the status line.
    fn hover(&mut self, id: Option<u16>, shift: bool) {
        self.mode = Mode::None;
        match id.and_then(slot_of) {
            Some(target) => {
                let source = self
                    .selected
                    .and_then(|s| self.army.stack(s).cloned().map(|stack| (s, stack)));
                match source {
                    Some(source) => self.hover_selected(source, target, self.split || shift),
                    None => self.hover_other(target),
                }
            }
            None => match id {
                Some(PORTRAIT) => self.mode = Mode::Hero,
                Some(SPLIT) => {
                    self.buffer = match self.selected.and_then(|s| self.army.stack(s)) {
                        Some(s) => filled(&self.hints.split, &s.plural, ""),
                        None => self.hints.split_army.clone(),
                    };
                }
                _ => self.buffer.clear(),
            },
        }
        self.window
            .message
            .shown
            .texts
            .insert(STATUS, self.buffer.clone());
    }

    /// `town_garrison_hover_other` 0x5C8080 (nothing selected): a stack's select, an empty
    /// slot's text.
    fn hover_other(&mut self, at: (Bar, u8)) {
        self.hovered = Some(at);
        match self.army.stack(at) {
            Some(s) => {
                let template = match at.0 {
                    Bar::Upper => &self.hints.select_upper,
                    Bar::Lower => &self.hints.select_lower,
                };
                self.buffer = filled(template, s.name(), "");
                self.mode = Mode::Select;
            }
            None => self.buffer.clone_from(&self.hints.empty),
        }
    }

    /// `town_garrison_hover` 0x5C7400 (the stack `source` selected in its slot, no town), the
    /// mouse over `target`, `split` the split mode or Shift.
    fn hover_selected(
        &mut self,
        (selected, source): ((Bar, u8), Stack),
        target: (Bar, u8),
        split: bool,
    ) {
        let stacks = self.army.bar(selected.0).iter().flatten().count();
        let last = stacks == 1 && selected.0 == Bar::Lower && target.0 != selected.0;
        let hints = &self.hints;
        let (text, mode) = if selected == target {
            (filled(&hints.view, &source.plural, ""), Mode::View)
        } else {
            match self.army.stack(target) {
                Some(t) if t.creature == source.creature => {
                    if split {
                        (filled(&hints.split, &source.singular, ""), Mode::Split)
                    } else if last {
                        (hints.last_combine.clone(), Mode::Refused)
                    } else {
                        (filled(&hints.combine, &source.singular, ""), Mode::Merge)
                    }
                }
                None if split => (hints.split_army.clone(), Mode::Split),
                None if last => (hints.last_move.clone(), Mode::Refused),
                None => (filled(&hints.move_to, &source.plural, ""), Mode::Move),
                Some(t) => (
                    filled(&hints.exchange, &source.plural, &t.plural),
                    Mode::Move,
                ),
            }
        };
        self.buffer = text;
        self.mode = mode;
    }

    /// The draw list of the dialog, its player's colours from `players` (`PLAYERS.PAL`).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        message.dialog.draws(&message.shown, players)
    }
}

/// What the army dialog shows of the viewer's decision in `view` (`Decision::ArmyDialog`): its
/// hero's army below and the group (a join's or a reward's, or a mine's guards) above by slot,
/// each stack named by the catalogue, the hero's owner and its large portrait (`portraits` by
/// its type: a map's own portrait is MCL-Q61's, T3), the title; none without such a decision or
/// a stack the tables lack.
#[must_use]
pub fn of(sources: &Sources<'_>, view: &GameObservation, portraits: &[String]) -> Option<Army> {
    let Some(Decision::ArmyDialog { hero, group, mine }) = &view.decision else {
        return None;
    };
    let army = creature::own_army(view, *hero)?;
    let owner = view.adventure.heroes.iter().find(|h| h.id == *hero);
    let info = view.heroes.iter().find(|h| h.id == *hero);
    let portrait = info.and_then(|h| portraits.get(usize::from(h.hero_type)));
    let (owner, portrait) = owner.map(|h| h.owner).zip(portrait.cloned())?;
    let by_slot = |stacks: &[ArmyStack]| -> Option<Vec<Option<Stack>>> {
        (0..SLOTS)
            .map(
                |slot| match stacks.iter().find(|s| u16::from(s.slot) == slot) {
                    Some(s) => stack(sources, s).map(Some),
                    None => Some(None),
                },
            )
            .collect()
    };
    let (upper, lower) = by_slot(group).zip(by_slot(army))?;
    let title = if mine.is_some() {
        sources.catalogue.text(TITLE_GUARDS, &Args::new())
    } else {
        let name = upper.iter().flatten().next().map_or("", Stack::name);
        sources
            .catalogue
            .text(TITLE_ROOM, &Args::new().text("creature", name))
    };
    Some(Army {
        title,
        owner,
        portrait,
        upper,
        lower,
    })
}

/// Stack `s` as the dialog shows it: its creature's original number and names; none when the
/// tables lack it.
fn stack(sources: &Sources<'_>, s: &ArmyStack) -> Option<Stack> {
    let number = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(s.creature))
        .and_then(|key| sources.tables.creatures.get(key))?
        .original;
    Some(Stack {
        creature: number,
        count: s.count,
        singular: sources
            .catalogue
            .text(&format!("creature.{number}"), &Args::new().count(1)),
        plural: creature::plural(sources.catalogue, number),
    })
}

/// The dialog [`of`] shows of the viewer's decision, laid out with `layout` at its own place in
/// the colours of `player` (the viewing player's). None as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout_, portraits, player): (&ArmyLayout, &[String], u8),
) -> Option<Open> {
    let army = of(sources, view, portraits)?;
    let window = layout(layout_, &army, player, sources.catalogue);
    Some(Open::new(window, army, Hints::of(sources.catalogue)))
}

#[cfg(test)]
mod tests;
