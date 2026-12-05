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
//! - **A left press** on a slot's frame or the portrait clicks in the mode the hover set, then
//!   the hover runs again. Select: the slot's frame shown, Split enabled. **Split's click**: the
//!   split mode, the frames of every empty slot and every other slot of the selected creature
//!   shown in both bars, the selected none.
//! - **The moves** (E24 M6 T1c2; `town_garrison_click` 0x5D4C10's modes 1 to 5): the selected
//!   stack clicked again its creature dialog at (119, 20) ([`Opening::Creature`]: its Dismiss for
//!   an upper stack, or a lower one while the hero's army holds more than one; no town, so no
//!   Upgrade); a merge (the same creature) and a move or swap (an empty slot, another creature)
//!   the engine's `Move` ([`Answer::Command`]); the portrait the hero screen
//!   ([`Opening::Hero`]: its notice until M6 T3); the split mode's or Shift's target the split
//!   dialog ([`Opening::Split`]: the bars' flags, the lower's 1). Each but the select ends the
//!   click once its window closed or the engine's view came back ([`Open::refresh`]): nothing
//!   selected, the split mode off, both bars drawn again, Split disabled, then the hover again
//!   over the item clicked. The hero's last stack's refusals (−1) and a click over nothing (−2)
//!   do nothing but the hover.
//! - **A right press** on a slot's frame holding a stack: its creature dialog held while the
//!   button is (no buttons); on the portrait the click in the hover's mode.
//! - **The OK** closes the dialog: its host answers the decision's `Close` (the group's rest
//!   lost, a mine's guards kept).
//!
//! The windows a click opens are its host's to lay out ([`child`], with a [`Kit`]) and give back
//! ([`Open::give`]); every input is theirs until they close ([`Child`]). *Provisional* (the
//! agent's): the hover's and the clicks' logic lives here until M7 T2c shares it with the town
//! screen (`map-client-sub2`'s inbox told; the selection's frames are `garrison::frames`); both
//! bars are the hero's owner's (the owner tests of the town's logic always pass here and are not
//! built); the town's case of the hero's last stack (the town screen's) is not built; Split's
//! hotkey (`D`) and a right press over a window it opens (`MCL-STUB-101`) are not built.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    ArmyCommand, ArmyStack, Decision, GameCommand, GameObservation, Manage,
};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, Outcome};
use h3_ui::split::Answer as SplitAnswer;
use h3_ui::stats::Memory;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown};
use serde::Deserialize;

use crate::creature::{self, At, Sources, Whose};
use crate::garrison::{self, Bar, Facts, Place, SLOTS, Selection};
use crate::split::{self, Shared};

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

/// Where the creature dialog of a stack opens over the dialog (`town_garrison_click` 0x5D4D13's
/// and `garrison_dialog_proc` 0x5D09E7's (119, 20): the hero screen's place).
pub const CREATURE_AT: [i32; 2] = creature::HERO_SCREEN;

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
    /// The hero (the lower bar's army's).
    pub hero: u16,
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

/// What a left press clicks, with the slots the hover noted (the town manager's click mode and
/// its hovered, selected and target slots, +0x124 to +0x138): none for a refusal or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Click {
    /// The hovered stack selected (mode 0).
    Select((Bar, u8)),
    /// The selected stack's creature dialog (mode 1).
    View((Bar, u8)),
    /// The selected stack merged into, moved to or swapped with the target (modes 2 and 3).
    Move((Bar, u8), (Bar, u8)),
    /// The hero screen (mode 4).
    Hero,
    /// The split dialog of the selected stack and the target (mode 5).
    Split((Bar, u8), (Bar, u8)),
}

/// What the host opens over the dialog (E24 M6 T1c2: a click's or a right press's), laid out
/// and given back with [`Open::give`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// The creature dialog of stack `at` at [`CREATURE_AT`] (`creature_dialog` 0x4C6C50, no town
    /// so no Upgrade): run modally with its Dismiss offered as `dismiss` says (mode 1), or `held`
    /// while the right button is (no buttons).
    Creature {
        /// The stack.
        at: At,
        /// Its Dismiss offered.
        dismiss: bool,
        /// Held (the right press's).
        held: bool,
    },
    /// The split dialog of the selected stack and the target (mode 5: `split_dialog` 0x449E90
    /// with the flags of the two bars, the lower's 1).
    Split(Shared),
    /// The hero screen (mode 4, the portrait): its notice until M6 T3 builds it
    /// (`crate::notice::Notice::Hero`, `MCL-STUB-7`).
    Hero,
}

/// What shows over the dialog while it runs (an [`Opening`] laid out by the host): every input
/// is its until it closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// The creature dialog run modally (with its Dismiss's question).
    Creature(creature::Open),
    /// The creature dialog held by the right button.
    Held(creature::Open),
    /// The split dialog.
    Split(split::Open),
    /// The hero screen's notice (a box with its OK).
    Notice(message::Open),
}

/// What an input did to the dialog, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The dialog changed: draw it again.
    Changed,
    /// Open this over the dialog: the host lays it out and gives it back ([`Open::give`]).
    Open(Opening),
    /// The engine's command the host sends (a merge, a move or a swap; a dismissal; a split),
    /// then gives the dialog the engine's view again ([`Open::refresh`]) whether the engine took
    /// it or not: the click ends there.
    Command(GameCommand),
    /// The OK closed it: the host sends the decision's `Close`.
    Ok,
}

/// An army's slots as the bars take them: [creature, count] each, [−1, 0] an empty one.
fn slots(army: &[Option<Stack>]) -> Vec<[i32; 2]> {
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
    click: Option<Click>,
    mode: Mode,
    last: Option<(Option<u16>, bool)>,
    buffer: String,
    child: Option<Child>,
    after: Option<(Option<u16>, bool)>,
    memory: Memory,
}

/// The split dialog `open`'s `answer` as the army dialog takes it: its OK's counts the engine's
/// command (none when they are as before), its Cancel none; else (`Err`) its answer as it is.
fn split_result(open: &split::Open, answer: SplitAnswer) -> Result<Option<GameCommand>, Answer> {
    match answer {
        SplitAnswer::Nothing => Err(Answer::Nothing),
        SplitAnswer::Changed => Err(Answer::Changed),
        SplitAnswer::Ok(after) => Ok(open.command(after)),
        SplitAnswer::Cancel => Ok(None),
    }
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
    /// The dialog `window` ([`layout`]) showing `army`, its status texts `hints`, the creature
    /// dialogs it opens remembering in `memory` (`h3_ui::stats::Memory`: their profile).
    #[must_use]
    pub fn new(window: MessageBox, army: Army, hints: Hints, memory: Memory) -> Self {
        Self {
            window: message::Open::new(window),
            army,
            hints,
            selected: None,
            split: false,
            click: None,
            mode: Mode::None,
            last: None,
            buffer: String::new(),
            child: None,
            after: None,
            memory,
        }
    }

    /// What shows over the dialog, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the dialog, to change what it draws (a recording's creature's frame).
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// The memory the creature dialogs it opens use (`creature::open`'s).
    pub const fn memory(&mut self) -> &mut Memory {
        &mut self.memory
    }

    /// What it shows: the armies as last given.
    #[must_use]
    pub const fn army(&self) -> &Army {
        &self.army
    }

    /// The stack's place of `slot` of `bar`: the upper bar the group's, the lower the hero's.
    const fn at(&self, (bar, slot): (Bar, u8)) -> At {
        let whose = match bar {
            Bar::Upper => Whose::Group,
            Bar::Lower => Whose::Hero(self.army.hero),
        };
        At { whose, slot }
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the dialog
    /// until it closes; none (it did not lay out) ends the click at once, as one closed.
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        match child {
            Some(child) => self.child = Some(child),
            None => self.end(),
        }
        Answer::Changed
    }

    /// The armies after the host's command (an [`Answer::Command`]): `army` the engine's view of
    /// them now (its title kept: the original sets it once), the bars drawn again
    /// (`garrison::show` with the layout's `creature_frame` and the counts by `texts`); then the
    /// click's end ([`Self::end`]) when one waits.
    pub fn refresh(&mut self, army: Army, creature_frame: u32, texts: &Catalogue) {
        let title = core::mem::take(&mut self.army.title);
        self.army = Army { title, ..army };
        let shown = &mut self.window.message.shown;
        let crest = garrison::Picture::Crest(self.army.owner);
        let portrait = garrison::Picture::Portrait(self.army.portrait.clone());
        for (bar, picture) in [(Bar::Upper, &crest), (Bar::Lower, &portrait)] {
            let ids = bar.ids();
            for slot in 0..SLOTS {
                shown.states.remove(&(ids.slots + slot));
                shown.states.remove(&(ids.counts + slot));
            }
            let army = slots(self.army.bar(bar));
            let facts = Facts {
                picture,
                army: Some(&army),
            };
            garrison::show(bar, facts, creature_frame, texts, shown);
        }
        if self.after.is_some() {
            self.end();
        } else {
            self.frames();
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

    /// The mouse moved to `point`, Shift held or not: over what shows over the dialog, its own
    /// (the creature dialog's button and status line, the split dialog's, the notice's button);
    /// else a button the mouse holds follows it; else over another item than at the last move,
    /// or with Shift changed, the hover. Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2], shift: bool) -> bool {
        if let Some(child) = &mut self.child {
            return match child {
                Child::Creature(open) => {
                    let button = open.moved(point) != creature::Answer::Nothing;
                    open.hover(&mut self.memory, point) || button
                }
                Child::Held(_) => false,
                Child::Split(open) => {
                    let button = open.dialog.moved(point) != SplitAnswer::Nothing;
                    open.dialog.hover(point) || button
                }
                Child::Notice(open) => open.moved(point) != Outcome::Nothing,
            };
        }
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

    /// The left button pressed at `point`, Shift held or not: what shows over the dialog takes
    /// it; else a button there goes down; on a slot's frame or the portrait the click in the
    /// hover's mode, then the hover again (after a move's or a window's at the click's end:
    /// [`Self::end`]).
    pub fn press(&mut self, point: [i32; 2], shift: bool) -> Answer {
        match &mut self.child {
            Some(Child::Creature(open)) => {
                let answer = open.press(point);
                return self.creature_answer(answer);
            }
            Some(Child::Held(_)) => return Answer::Nothing,
            Some(Child::Split(open)) => {
                let answer = open.dialog.press(point);
                let result = split_result(open, answer);
                return self.split_done(result);
            }
            Some(Child::Notice(open)) => {
                let outcome = open.press(point);
                return self.notice_answer(outcome);
            }
            None => {}
        }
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
        self.clicked(id, shift)
    }

    /// The click in the hover's mode with the mouse over `id`, Shift held or not: the hover
    /// again at once, or at the click's end when it opened a window or sent a move.
    fn clicked(&mut self, id: Option<u16>, shift: bool) -> Answer {
        let answer = self.click();
        match answer {
            Answer::Open(_) | Answer::Command(_) => self.after = Some((id, shift)),
            _ => self.hover(id, shift),
        }
        answer
    }

    /// The left button released: what shows over the dialog takes it; else the button it held
    /// clicks. Split's click the split mode, the OK's the close.
    pub fn release(&mut self) -> Answer {
        match &mut self.child {
            Some(Child::Creature(open)) => {
                let answer = open.release();
                return self.creature_answer(answer);
            }
            Some(Child::Held(_)) => return Answer::Nothing,
            Some(Child::Split(open)) => {
                let answer = open.dialog.release();
                let result = split_result(open, answer);
                return self.split_done(result);
            }
            Some(Child::Notice(open)) => {
                let outcome = open.release();
                return self.notice_answer(outcome);
            }
            None => {}
        }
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

    /// The right button pressed at `point` (`garrison_dialog_proc` 0x5D0959): on a slot's frame
    /// that slot becomes the hovered one and, holding a stack, its creature dialog is held there
    /// (no Dismiss); on the portrait the click in the hover's mode, as a left press's; nothing
    /// else (nor while something shows over the dialog: the creature dialog's own descriptions
    /// held over it are not built, `MCL-STUB-101`).
    // stub: MCL-STUB-101 (a held description over the army dialog's creature dialog)
    pub fn right_press(&mut self, point: [i32; 2], shift: bool) -> Answer {
        if self.child.is_some() || self.window.holds_mouse() {
            return Answer::Nothing;
        }
        let id = self.item_at(point);
        if id == Some(PORTRAIT) {
            return self.clicked(id, shift);
        }
        // The slot becomes the hovered one (0x5D0982), as the hover made it already.
        let Some(at) = id
            .and_then(slot_of)
            .filter(|&at| self.army.stack(at).is_some())
        else {
            return Answer::Nothing;
        };
        Answer::Open(Opening::Creature {
            at: self.at(at),
            dismiss: false,
            held: true,
        })
    }

    /// The right button released: the creature dialog it held closes.
    pub fn right_release(&mut self) -> Answer {
        if matches!(self.child, Some(Child::Held(_))) {
            self.child = None;
            return Answer::Changed;
        }
        Answer::Nothing
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): the
    /// split dialog's (its edits', its OK's and Cancel's), else Enter the OK's and Escape the
    /// Cancel's of what shows over the dialog (the creature dialog's OK takes both), else Enter
    /// the dialog's own OK. Split's hotkey (`D`) is not built (*provisional*).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.key(scan, by);
                let result = split_result(open, answer);
                self.split_done(result)
            }
            Some(Child::Creature(open)) => match key {
                Some(key) => {
                    let answer = open.key(key, by);
                    self.creature_answer(answer)
                }
                None => Answer::Nothing,
            },
            Some(Child::Notice(open)) => match key {
                Some(key) => {
                    let outcome = open.key(key, by);
                    self.notice_answer(outcome)
                }
                None => Answer::Nothing,
            },
            Some(Child::Held(_)) => Answer::Nothing,
            None => match key {
                Some(Key::Ok) => Self::window_answer(self.window.key(Key::Ok, by)),
                _ => Answer::Nothing,
            },
        }
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.key_up(by);
                let result = split_result(open, answer);
                self.split_done(result)
            }
            Some(Child::Creature(open)) => {
                let answer = open.key_up(by);
                self.creature_answer(answer)
            }
            Some(Child::Notice(open)) => {
                let outcome = open.key_up(by);
                self.notice_answer(outcome)
            }
            Some(Child::Held(_)) => Answer::Nothing,
            None => Self::window_answer(self.window.key_up(by)),
        }
    }

    /// A character typed (the client's profile: the window's text input): the split dialog's
    /// focused edit's.
    pub fn typed(&mut self, c: char) -> Answer {
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.typed(c);
                let result = split_result(open, answer);
                self.split_done(result)
            }
            _ => Answer::Nothing,
        }
    }

    /// The dialog's own button's `outcome` (the OK alone takes a key).
    const fn window_answer(outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Closed(_) => Answer::Ok,
            Outcome::Changed => Answer::Changed,
            Outcome::Nothing => Answer::Nothing,
        }
    }

    /// The creature dialog's `answer`: its close ends the click, its dismissal is the engine's
    /// command (the click's end after it, at the refresh).
    fn creature_answer(&mut self, answer: creature::Answer) -> Answer {
        match answer {
            creature::Answer::Nothing => Answer::Nothing,
            creature::Answer::Changed => Answer::Changed,
            creature::Answer::Closed(_) => {
                self.child = None;
                self.end();
                Answer::Changed
            }
            creature::Answer::Dismissed(command) => {
                self.child = None;
                Answer::Command(command)
            }
        }
    }

    /// The split dialog's `result` ([`split_result`]): its OK's command, or the click's end when
    /// it has none (the counts as before, the Cancel); else its answer as it is.
    fn split_done(&mut self, result: Result<Option<GameCommand>, Answer>) -> Answer {
        let command = match result {
            Ok(command) => command,
            Err(answer) => return answer,
        };
        self.child = None;
        match command {
            Some(command) => Answer::Command(command),
            None => {
                self.end();
                Answer::Changed
            }
        }
    }

    /// The notice's `outcome`: its OK ends the click.
    fn notice_answer(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => {
                self.child = None;
                self.end();
                Answer::Changed
            }
        }
    }

    /// The click in the hover's mode (`town_garrison_click` 0x5D4C10, read whole at E09 T62 and
    /// for T1c2; design §6.3): the select; the selected stack's creature dialog (mode 1: its
    /// Dismiss for an upper stack, or a lower one while the hero's army holds more than one); a
    /// merge (2) and a move or swap (3) as the engine's `Move`; the hero screen (4); the split
    /// dialog (5: the flags the bars', the lower's set). Refused (−1) and none (−2) do nothing.
    fn click(&mut self) -> Answer {
        let at = |s: &Self, slot| s.at(slot);
        match self.click {
            Some(Click::Select(slot)) => {
                self.selected = Some(slot);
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
            Some(Click::View(target)) => {
                let stacks = self.army.lower.iter().flatten().count();
                Answer::Open(Opening::Creature {
                    at: at(self, target),
                    dismiss: target.0 != Bar::Lower || stacks > 1,
                    held: false,
                })
            }
            Some(Click::Move(from, to)) => Answer::Command(GameCommand::Manage {
                manage: Manage::Army {
                    command: ArmyCommand::Move {
                        from: at(self, from).slot(),
                        to: at(self, to).slot(),
                    },
                },
            }),
            Some(Click::Hero) => Answer::Open(Opening::Hero),
            Some(Click::Split(from, to)) => Answer::Open(Opening::Split(Shared {
                from: at(self, from),
                to: at(self, to),
                keep: [from.0 == Bar::Lower, to.0 == Bar::Lower],
            })),
            None => Answer::Nothing,
        }
    }

    /// The click's end (`town_garrison_click` 0x5D5016 to 0x5D5108, after modes 1 to 5): nothing
    /// selected, no target, the split mode off, both bars drawn again, Split disabled; then the
    /// hover again over the item the click was on (`garrison_dialog_proc` 0x5D0A94).
    fn end(&mut self) {
        self.selected = None;
        self.split = false;
        self.frames();
        self.window
            .message
            .shown
            .states
            .entry(SPLIT)
            .or_default()
            .disabled = true;
        // The item the click was on (always noted by the click).
        let after = self.after.take();
        self.hover(
            after.and_then(|(id, _)| id),
            after.is_some_and(|(_, shift)| shift),
        );
    }

    /// The selection's frames, both bars' (`garrison::frames`): in the split mode every empty
    /// slot's and every slot of the selected creature's but the selected one's; else the
    /// selected slot's alone.
    fn frames(&mut self) {
        let selected = self.selected;
        let creature = selected
            .and_then(|s| self.army.stack(s))
            .map(|s| i32::from(s.creature));
        for bar in [Bar::Upper, Bar::Lower] {
            let army = slots(self.army.bar(bar));
            let place = selected
                .filter(|s| s.0 == bar)
                .map(|s| Place::Slot(u16::from(s.1)));
            let selection = match creature.filter(|_| self.split) {
                Some(creature) => Selection::Split { creature, place },
                None => Selection::Place(place),
            };
            garrison::frames(bar, Some(&army), selection, &mut self.window.message.shown);
        }
    }

    /// The hover over item `id` (`garrison_dialog_hover` 0x5D05F0), Shift held or not: the mode
    /// and the status line.
    fn hover(&mut self, id: Option<u16>, shift: bool) {
        self.mode = Mode::None;
        self.click = None;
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
                Some(PORTRAIT) => (self.mode, self.click) = (Mode::Hero, Some(Click::Hero)),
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
        match self.army.stack(at) {
            Some(s) => {
                let template = match at.0 {
                    Bar::Upper => &self.hints.select_upper,
                    Bar::Lower => &self.hints.select_lower,
                };
                self.buffer = filled(template, s.name(), "");
                (self.mode, self.click) = (Mode::Select, Some(Click::Select(at)));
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
        self.click = match mode {
            Mode::View => Some(Click::View(target)),
            Mode::Merge | Mode::Move => Some(Click::Move(selected, target)),
            Mode::Split => Some(Click::Split(selected, target)),
            _ => None,
        };
    }

    /// The draw list of the dialog, its player's colours from `players` (`PLAYERS.PAL`).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        let boxed = |m: &MessageBox| m.dialog.draws(&m.shown, players);
        match &self.child {
            Some(Child::Creature(open) | Child::Held(open)) => {
                draws.extend(boxed(&open.modal.open.message));
                if let Some(asked) = &open.asked {
                    draws.extend(boxed(&asked.message));
                }
            }
            Some(Child::Split(open)) => draws.extend(open.dialog.draws(players)),
            Some(Child::Notice(open)) => draws.extend(boxed(&open.message)),
            None => {}
        }
        draws
    }

    /// The boxes shown, the dialog's first, then each over it (`[x, y, width, height]`): what a
    /// recording compares.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let rect = |m: &MessageBox, size: Option<[i32; 2]>| {
            let [x, y] = m.dialog.place;
            let [w, h] = size.or(m.dialog.shadow).unwrap_or_default();
            [x, y, w, h]
        };
        let mut boxes = vec![rect(&self.window.message, Some(SIZE))];
        match &self.child {
            Some(Child::Creature(open) | Child::Held(open)) => {
                boxes.push(rect(&open.modal.open.message, None));
                if let Some(asked) = &open.asked {
                    boxes.push(rect(&asked.message, None));
                }
            }
            Some(Child::Split(open)) => boxes.push(rect(&open.dialog.window.message, None)),
            Some(Child::Notice(open)) => boxes.push(rect(&open.message, None)),
            None => {}
        }
        boxes
    }
}

/// What a child of `opening` needs that the dialog does not hold: the game's sources and the
/// view, the layouts and the viewing player.
#[derive(Debug, Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources (`creature::Sources`).
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a h3_ui::stats::StatsLayout,
    /// The pictures' sizes of morale's and luck's descriptions (the layout's `morale_described`
    /// and `luck_described`).
    pub sizes: [[i32; 2]; 2],
    /// The Dismiss's question laid out (`creature::question`).
    pub question: &'a MessageBox,
    /// The split dialog's layout.
    pub split: &'a h3_ui::split::SplitLayout,
    /// The hero screen's notice laid out (`crate::notice::Notice::Hero`, a box of style 1).
    pub hero: Option<&'a MessageBox>,
    /// The viewing player (the colours).
    pub player: u8,
}

/// The child of `opening` over `open` laid out from `view` with `kit`: the creature dialog at
/// [`CREATURE_AT`] (modal or held), the split dialog at its own place, the hero screen's notice;
/// none when it does not lay out (the view lacks the stack, the host no notice).
#[must_use]
pub fn child(
    open: &mut Open,
    kit: &Kit<'_>,
    view: &GameObservation,
    opening: Opening,
) -> Option<Child> {
    match opening {
        Opening::Creature { at, dismiss, held } => {
            let dialog = creature::open(
                kit.sources,
                view,
                (at, !held, (dismiss && !held, None)),
                (kit.stats, CREATURE_AT, kit.player, kit.sizes),
                kit.question.clone(),
                open.memory(),
            )?;
            Some(if held {
                Child::Held(dialog)
            } else {
                Child::Creature(dialog)
            })
        }
        Opening::Split(shared) => {
            split::open(kit.sources, view, shared, (kit.split, kit.player)).map(Child::Split)
        }
        Opening::Hero => kit
            .hero
            .map(|notice| Child::Notice(message::Open::new(notice.clone()))),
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
        hero: *hero,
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
    memory: Memory,
) -> Option<Open> {
    let army = of(sources, view, portraits)?;
    let window = layout(layout_, &army, player, sources.catalogue);
    Some(Open::new(
        window,
        army,
        Hints::of(sources.catalogue),
        memory,
    ))
}

/// The dialog `open` given the engine's view `view` after its host's command
/// ([`Open::refresh`]): what [`of`] shows of it, or the armies as they were when the decision is
/// gone or lacks a stack.
pub fn again(
    open: &mut Open,
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout_, portraits): (&ArmyLayout, &[String]),
) {
    let army = of(sources, view, portraits).unwrap_or_else(|| open.army.clone());
    open.refresh(army, layout_.creature_frame, sources.catalogue);
}

// The dialog's tests are the crate's integration tests (`tests/army_open.rs`, `tests/army.rs`):
// its code measured in one build of the library (the coverage gate counts each build apart).
