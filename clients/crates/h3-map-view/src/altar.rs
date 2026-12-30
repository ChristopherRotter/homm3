//! The Altar of Sacrifice's window (E24 M6 T6f, `docs/epics/E24-design-m6.md` §6.43 to §6.45:
//! `altar_dialog_create` 0x55FDD0, run by `altar_dialog_run` 0x5653B0): one dialog of two screens,
//! the artifacts' (§6.43) and the creatures' (§6.44), with the experience a sacrifice gives, and
//! the level-ups it brings drawn over it (§6.45). [`layout`] builds its items in the executable's
//! order; [`Open`] is the window on the screen over the engine's open Altar (`Decision::Altar`,
//! GAM-DEC-012), each input answering what its host does next ([`Answer`]).
//!
//! The original's rules:
//! - **The window** 600 × 593, centred at (100, 3), with a shadow. Both screens' items are built at once
//!   ([`layout`]); a screen shown hides the other's items (0x200/6 with 6: neither drawn nor
//!   taking the mouse). The first is the artifacts' when the hero's class's faction sacrifices
//!   them (`+0x75`), else the creatures'; each screen's button to the other is enabled by the
//!   other's flag, and leaving a screen undoes it (every artifact taken given back, the total 0;
//!   the creatures' amounts cleared when their screen shows).
//! - **The artifacts' screen** (`altar_show_artifacts` 0x562A20): the hero's worn positions and the
//!   first five of its backpack with two arrows that turn it, the altar's 22 places each with its
//!   artifact's experience below, the artifact on the cursor shown too in its own place with its
//!   experience, the backpack onto the altar, everything onto the altar. A left press on a worn
//!   position, a backpack's place or an altar's place moves an artifact between it and the cursor
//!   **at the press** ([`stage::Stage`]); the Spell Book opens the book, the Catapult tells
//!   GENRLTXT 483. With one held the positions that take it are lit (`artifact.def` frame 144
//!   over what they show).
//! - **The creatures' screen** (`altar_show_creatures` 0x563150): the army's seven slots, the same
//!   on the altar with the amounts and their experience, the slot selected shown large with its
//!   amount, the bar, its most, every creature but one. The bar's most is the stack's count, less
//!   one when every other slot is given whole or empty ([`Open::most`]).
//! - **The total** (`altar_update` 0x562500) with the experience the hero lacks for its next level,
//!   each with commas ([`number`]); **Sacrifice** enabled while the total is above 0. It gives the
//!   artifacts of the altar and the cursor, or the amounts, for the total; the window stays open
//!   and its level-ups show over it, its texts drawn again after them.
//! - **The hover** (`altar_dialog_hint` 0x5653F0, the items' own type 4): on entering another item
//!   its hint into the status line, the window drawn again; off every item nothing; a disabled
//!   button passes it on to what is under it, the disabled bar does not.
//! - **The right button:** an artifact's box, a creature type's dialog, a button's help, another
//!   item's hint, held.
//! - **Keys:** Enter Done's (its hotkey 0x1C alone: Escape nothing; in the client's profile Escape
//!   is Done's too, MCL-Q237).
//! - **The press sample** (`h3_ui::press`): the buttons'; none for a press on a picture.
//!
//! The engine's facts are the view's ([`of`]): what each artifact and creature gives, the
//! experience lacking, the screens; an amount's experience is the hero model's
//! ([`gained_experience`]), the positions that take an artifact too. A sacrifice names everything
//! it takes ([`AltarAnswer`]).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, HeroTypeId, Ruleset, SkillId, SpellId};
use h3_heroes::{
    ArtifactInstance, ArtifactPlace, HeroDetails, OfferLevels, Position, gained_experience,
};
use h3_protocol::wire::game::{
    self as wire, AltarAnswer, AltarWindow, Answer as WireAnswer, ArtifactAt, Decision,
    GameCommand, GameObservation, Manage, MovedArtifact, SkillOffer,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::input::{Did, Input};
use h3_ui::message::{self, Key, MessageBox, Outcome};
use h3_ui::press::Samples;
use h3_ui::scrollbar::{Look, Scrollbar};
use h3_ui::stats::{CREATURE, Memory, Modal};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Area, Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};
use serde::Deserialize;

pub mod stage;

use stage::{PLACES, Refused, Stage};

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`; an empty worn
/// position's name is the `artifact-slot` family's).
pub const KEYS: [&str; 38] = [
    NEXT_LEVEL,
    TOTAL_LABEL_TEXT,
    ARTIFACTS,
    MOVE_ARTIFACTS,
    HERO_CREATURES,
    TITLE,
    CREATURES,
    SELECTED,
    EXPERIENCE,
    SELECT,
    KEPT,
    SELECTED_BOX,
    "map.altar.hint.done",
    "map.altar.hint.backpack",
    "map.altar.hint.all",
    "map.altar.hint.to-creatures",
    "map.altar.hint.army-count",
    "map.altar.hint.army",
    "map.altar.hint.given-count",
    "map.altar.hint.given",
    "map.altar.hint.bar",
    "map.altar.hint.max",
    "map.altar.hint.all-creatures",
    "map.altar.hint.to-artifacts",
    "map.altar.hint.slot-count",
    "map.altar.hint.place",
    "map.altar.hint.place-value",
    "map.altar.hint.sacrifice-artifacts",
    "map.altar.hint.sacrifice-creatures",
    "map.altar.help.done",
    "map.altar.help.backpack",
    "map.altar.help.all",
    "map.altar.help.to-creatures",
    "map.altar.help.max",
    "map.altar.help.all-creatures",
    "map.altar.help.to-artifacts",
    "map.altar.help.sacrifice",
    "map.altar.help.arrow",
];
const NEXT_LEVEL: &str = "map.altar.next-level";
const TOTAL_LABEL_TEXT: &str = "map.altar.total";
const ARTIFACTS: &str = "map.altar.artifacts";
const MOVE_ARTIFACTS: &str = "map.altar.move-artifacts";
const HERO_CREATURES: &str = "map.altar.hero-creatures";
const TITLE: &str = "map.altar.title";
const CREATURES: &str = "map.altar.creatures";
const SELECTED: &str = "map.altar.selected";
const EXPERIENCE: &str = "map.altar.experience";
const SELECT: &str = "map.altar.select";
const KEPT: &str = "map.altar.kept";
const SELECTED_BOX: &str = "map.altar.selected-box";

/// The artifacts' screen's background (`AltrArt2.pcx`, before SoD `AltarArt.pcx`), in the viewing
/// player's colours.
pub const BACKGROUND: u16 = 100;
/// The layer under worn position `p` (what a lit one shows) is `UNDER + 2p`, the position
/// `WORN + 2p` (the original's order, [`WORN_AT`]).
pub const UNDER: u16 = 101;
/// See [`UNDER`].
pub const WORN: u16 = 102;
/// The backpack's place `i` of the five shown is `BACKPACK + i`.
pub const BACKPACK: u16 = 139;
/// The backpack's left arrow (`hsbtns3.def`: the last first).
pub const LEFT: u16 = 144;
/// Its right arrow (`hsbtns5.def`: the first last).
pub const RIGHT: u16 = 145;
/// The experience under the altar's place `k` is `PLACE_TEXTS + 2k`, the place `PLACES_AT + 2k`.
pub const PLACE_TEXTS: u16 = 146;
/// See [`PLACE_TEXTS`].
pub const PLACE_PICTURES: u16 = 147;
/// The experience of the artifact on the cursor.
pub const HELD_TEXT: u16 = 190;
/// The artifact on the cursor in its own place.
pub const HELD: u16 = 191;
/// The backpack onto the altar (`AltEmBk.def`).
pub const FROM_BACKPACK: u16 = 192;
/// Every artifact onto the altar (`AltFill.def`).
pub const ALL: u16 = 193;
/// The creatures' screen (`AltSacC.def`).
pub const TO_CREATURES: u16 = 194;
/// The artifacts' screen's two labels (GENRLTXT 478, 479).
pub const ARTIFACTS_LABEL: u16 = 195;
/// See [`ARTIFACTS_LABEL`].
pub const MOVE_LABEL: u16 = 196;
/// The creatures' screen's background (`AltarMon.pcx`), in the viewing player's colours.
pub const CREATURES_BACKGROUND: u16 = 197;
/// The hero's creatures' label (GENRLTXT 273 with its name).
pub const HERO_LABEL: u16 = 198;
/// The slot selected's (GENRLTXT 485 with its creature's plural).
pub const SELECTED_LABEL: u16 = 199;
/// The altar's side's two labels (GENRLTXT 480, 481).
pub const TITLE_LABEL: u16 = 200;
/// See [`TITLE_LABEL`].
pub const CREATURES_LABEL: u16 = 201;
/// Army slot `s`'s count is `SLOTS + 3s`, its portrait one more, its selection's frame two more.
pub const SLOTS: u16 = 202;
/// The same on the altar's side, the amounts' experience in place of the count.
pub const GIVEN_SLOTS: u16 = 223;
/// The slot selected's amount.
pub const PICKED_TEXT: u16 = 244;
/// Its creature, large on the army's side.
pub const PICKED: u16 = 245;
/// Its amount's experience.
pub const GIVEN_TEXT: u16 = 246;
/// Its creature on the altar's side.
pub const GIVEN: u16 = 247;
/// The bar (its area: drawn by [`Open::draws`]).
pub const BAR: u16 = 248;
/// The most (`IrcBtns.def`).
pub const MAX: u16 = 249;
/// Every creature but one (`AltArmy.def`).
pub const ALL_CREATURES: u16 = 250;
/// The artifacts' screen (`AltArt.def`).
pub const TO_ARTIFACTS: u16 = 251;
/// The experience lacking's label (GENRLTXT 476).
pub const NEXT_LABEL: u16 = 252;
/// The experience the hero lacks for its next level.
pub const NEXT: u16 = 253;
/// The total's label (GENRLTXT 477).
pub const TOTAL_LABEL: u16 = 254;
/// The experience Sacrifice gives.
pub const TOTAL: u16 = 255;
/// Sacrifice (`AltSacr.def`).
pub const SACRIFICE: u16 = 256;
/// Done (`iOkay.def`, Enter).
pub const DONE: u16 = 257;
/// The status line.
pub const STATUS: u16 = 258;

/// The window's place: built at (100, 2) (`altar_dialog_create` 0x55FEFF), the visit then centres it
/// (`dialog_place` 0x5FF240 with -1, -1).
pub const PLACE: [i32; 2] = [100, 3];
/// Its size (+0x20, +0x24); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [600, 593];
/// The worn positions at most (SoD's 19; 18 before).
pub const POSITIONS: usize = 19;
/// The worn position of the Spell Book.
const BOOK_AT: usize = 17;
/// The backpack's places shown.
pub const CARRIED: usize = 5;
/// The army's slots.
pub const SLOT_COUNT: usize = 7;
/// `artifact.def`'s frame of a lit position (0x5628EC: 0x90).
const LIT: u32 = 144;
/// `twcrport.def`'s frame of a selection (0x56230F: 1).
const SELECTION: u32 = 1;

/// The worn positions' places, the original's order (0x641228).
const WORN_AT: [[i32; 2]; POSITIONS] = [
    [143, 18],
    [202, 230],
    [143, 68],
    [17, 57],
    [196, 172],
    [143, 119],
    [65, 57],
    [244, 172],
    [149, 283],
    [17, 131],
    [33, 181],
    [49, 232],
    [65, 283],
    [198, 18],
    [244, 18],
    [244, 64],
    [244, 110],
    [244, 299],
    [15, 283],
];
/// The altar's rows (`altar_slot_rows` 0x6412C0) and the places in each
/// (`altar_slot_row_counts` 0x6412E8), 54 apart.
const ROWS: [([i32; 2], i32); 5] = [
    ([314, 50], 5),
    ([314, 120], 5),
    ([314, 190], 5),
    ([314, 260], 5),
    ([395, 330], 2),
];

/// The corner of the altar's place `k`.
fn place_at(k: usize) -> [i32; 2] {
    (ROWS.iter())
        .flat_map(|&([x, y], count)| (0..count).map(move |i| [x + 54 * i, y]))
        .nth(k)
        .unwrap_or_default()
}

/// The corner of army slot `s` from the left column `x` (`altar_creatures_create` 0x5610F0's rows
/// at 0x6830A8: 3 × 2, then the seventh in the middle below).
fn slot_at(s: usize, x: i32) -> [i32; 2] {
    let s = i32::try_from(s).unwrap_or(0);
    if s < 6 {
        [x + 83 * (s % 3), 109 + 98 * (s / 3)]
    } else {
        [x + 83, 305]
    }
}
/// The army's side's and the altar's side's left columns.
const SIDES: [i32; 2] = [45, 334];

/// The id `base + step × n`.
fn nth(base: u16, step: u16, n: usize) -> u16 {
    base + step * u16::try_from(n).unwrap_or(0)
}

/// `value` with a comma every three digits (0x562660).
#[must_use]
pub fn number(value: u32) -> String {
    let digits = format!("{value}");
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The window's assets and fonts (the layout's `[altar]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AltarLayout {
    /// The artifacts' screen's background since SoD (`AltrArt2.pcx`: 19 positions).
    pub artifacts_background: String,
    /// The one before (`AltarArt.pcx`: 18).
    pub artifacts_background_before: String,
    /// The creatures' screen's background (`AltarMon.pcx`).
    pub creatures_background: String,
    /// The artifacts' pictures (`artifact.def`).
    pub artifacts: String,
    /// The creatures' portraits (`twcrport.def`, the frame the creature + 2).
    pub portraits: String,
    /// The backpack's arrows (`hsbtns3.def`, `hsbtns5.def`).
    pub left: String,
    /// See [`Self::left`].
    pub right: String,
    /// The backpack onto the altar (`AltEmBk.def`).
    pub from_backpack: String,
    /// Every artifact onto the altar (`AltFill.def`).
    pub all: String,
    /// The creatures' screen (`AltSacC.def`).
    pub to_creatures: String,
    /// The slot selected's most (`IrcBtns.def`).
    pub max: String,
    /// Every creature but one (`AltArmy.def`).
    pub all_creatures: String,
    /// The artifacts' screen (`AltArt.def`).
    pub to_artifacts: String,
    /// Sacrifice (`AltSacr.def`).
    pub sacrifice: String,
    /// Done (`iOkay.def`).
    pub done: String,
    /// The selected creature's label's font (`medfont.fnt`).
    pub label_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The bar (a horizontal bar not blue: `iGPCrDiv.def`'s buttons over `slider.pcx`).
    pub bar: Look,
}

/// Whether item `id` is the layer under a worn position (taking no mouse of its own: the position
/// over it takes it).
const fn layer(id: u16) -> bool {
    id >= UNDER && id < BACKPACK && (id - UNDER).is_multiple_of(2)
}

/// The window laid out as the executable builds it (its items in its order, the bar an area in its
/// place), the worn `positions` shown (19 since SoD), both backgrounds in the colours of `player`
/// (the viewing player's).
#[must_use]
pub fn layout(layout: &AltarLayout, positions: usize, player: u8) -> MessageBox {
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour): (&str, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align: 1,
            hint: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at: [0, 0],
            size: Some(SIZE),
            hint: None,
        })
    };
    let def = |id: u16, def: &str, at: [i32; 2], size: [i32; 2], frame: u32| {
        Item::Def(Def {
            id,
            def: Some(String::from(def)),
            at,
            size,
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
    let small = layout.font.as_str();
    let wide = [64, 32];
    let artifact = |id: u16, at: [i32; 2]| def(id, &layout.artifacts, at, [44, 44], 0);
    let positions = positions.min(POSITIONS);
    let background = if positions == POSITIONS {
        &layout.artifacts_background
    } else {
        &layout.artifacts_background_before
    };
    let mut items = alloc::vec![picture(BACKGROUND, background)];
    for (p, &at) in WORN_AT.iter().enumerate().take(positions) {
        items.extend([
            artifact(nth(UNDER, 2, p), at),
            artifact(nth(WORN, 2, p), at),
        ]);
    }
    for i in 0..CARRIED {
        let x = 43 + 44 * i32::try_from(i).unwrap_or(0);
        items.push(artifact(nth(BACKPACK, 1, i), [x, 352]));
    }
    items.extend([
        button(LEFT, &layout.left, [20, 352], [22, 46]),
        button(RIGHT, &layout.right, [264, 352], [22, 46]),
    ]);
    for k in 0..PLACES {
        let [x, y] = place_at(k);
        items.extend([
            label(
                nth(PLACE_TEXTS, 2, k),
                [x - 2, y + 47],
                [48, 16],
                (small, 1),
            ),
            artifact(nth(PLACE_PICTURES, 2, k), [x, y]),
        ]);
    }
    items.extend([
        label(HELD_TEXT, [269, 492], [66, 16], (small, 1)),
        artifact(HELD, [279, 440]),
        button(FROM_BACKPACK, &layout.from_backpack, [146, 520], wide),
        button(ALL, &layout.all, [392, 520], wide),
        button(TO_CREATURES, &layout.to_creatures, [515, 421], wide),
        label(ARTIFACTS_LABEL, [317, 23], [256, 18], (small, 7)),
        label(MOVE_LABEL, [159, 415], [283, 18], (small, 7)),
        picture(CREATURES_BACKGROUND, &layout.creatures_background),
        label(HERO_LABEL, [28, 21], [256, 18], (small, 7)),
        label(SELECTED_LABEL, [29, 56], [256, 42], (&layout.label_font, 7)),
        label(TITLE_LABEL, [317, 21], [256, 18], (small, 7)),
        label(CREATURES_LABEL, [318, 56], [256, 42], (small, 7)),
    ]);
    let portrait = |id: u16, at: [i32; 2]| def(id, &layout.portraits, at, [58, 64], SELECTION);
    for (base, x) in [SLOTS, GIVEN_SLOTS].into_iter().zip(SIDES) {
        for s in 0..SLOT_COUNT {
            let [x, y] = slot_at(s, x);
            let id = nth(base, 3, s);
            items.extend([
                label(id, [x - 4, y + 68], [66, 16], (small, 1)),
                portrait(id + 1, [x, y]),
                portrait(id + 2, [x, y]),
            ]);
        }
    }
    items.extend([
        label(PICKED_TEXT, [145, 493], [66, 16], (small, 1)),
        portrait(PICKED, [149, 421]),
        label(GIVEN_TEXT, [391, 493], [66, 16], (small, 1)),
        portrait(GIVEN, [395, 421]),
        Item::Area(Area {
            id: BAR,
            at: layout.bar.at,
            size: layout.bar.size,
            hint: None,
        }),
        button(MAX, &layout.max, [146, 520], wide),
        button(ALL_CREATURES, &layout.all_creatures, [392, 520], wide),
        button(TO_ARTIFACTS, &layout.to_artifacts, [515, 421], [54, 32]),
        label(NEXT_LABEL, [24, 414], [104, 50], (small, 7)),
        label(NEXT, [44, 468], [66, 16], (small, 1)),
        label(TOTAL_LABEL, [24, 492], [104, 42], (small, 7)),
        label(TOTAL, [41, 536], [66, 16], (small, 1)),
        button(SACRIFICE, &layout.sacrifice, [269, 520], wide),
        button(DONE, &layout.done, [515, 520], [64, 30]),
        label(STATUS, [8, 567], [584, 18], (small, 1)),
    ]);
    let mut shown = Shown::default();
    for id in [BACKGROUND, CREATURES_BACKGROUND] {
        shown.players.insert(id, player);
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

/// A stack of the hero's army, as the creatures' screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The creature (the engine's handle).
    pub creature: u16,
    /// The original's number of it (its portrait's frame less 2).
    pub number: u16,
    /// Its count.
    pub count: u32,
    /// A creature's experience before Learning.
    pub each: u32,
    /// Its slot's hint (GENRLTXT 482 with its plural).
    pub select: String,
    /// The label over the army while its slot is selected (485 with its plural).
    pub selected: String,
}

/// What the window opens on and is given again after each of its commands ([`of`]): the engine's
/// view of the Altar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The engine's hero.
    pub hero: HeroDetails,
    /// Each of its artifacts' experience by its place, none for one the Altar never takes.
    pub experience: Vec<(ArtifactPlace, Option<u32>)>,
    /// Its army by slot.
    pub army: [Option<Stack>; SLOT_COUNT],
    /// The experience it lacks for its next level.
    pub next: u32,
    /// Whether it sacrifices artifacts, and creatures.
    pub screens: [bool; 2],
}

/// The hero model's hero of the wire's `d` (its own hero's: whole).
pub(crate) fn hero(d: &wire::HeroDetails) -> HeroDetails {
    let item = |a: &wire::Artifact| ArtifactInstance {
        artifact: ArtifactTypeId::from_raw(a.artifact),
        spell: a.spell.map(SpellId::from_raw),
    };
    HeroDetails {
        hero_type: HeroTypeId::from_raw(d.hero_type),
        level: d.level,
        experience: d.experience,
        offered: OfferLevels {
            wisdom: d.offered.wisdom,
            school: d.offered.school,
        },
        primary: d.primary,
        skills: (d.skills.iter())
            .map(|s| (SkillId::from_raw(s.skill), s.level))
            .collect(),
        worn: d.worn.iter().map(|a| a.as_ref().map(item)).collect(),
        backpack: d.backpack.iter().map(item).collect(),
        spells: d.spells.iter().copied().map(SpellId::from_raw).collect(),
        mana: d.mana,
    }
}

/// The hero model's place of the wire's `place`.
fn place_of(place: wire::ArtifactPlace) -> ArtifactPlace {
    match place {
        wire::ArtifactPlace::Worn { position } => {
            ArtifactPlace::Worn(Position(usize::from(position)))
        }
        wire::ArtifactPlace::Backpack { index } => ArtifactPlace::Backpack(usize::from(index)),
    }
}

/// The wire's place of the hero model's `place`.
fn wire_place(place: ArtifactPlace) -> wire::ArtifactPlace {
    let narrow = |v: usize| u16::try_from(v).unwrap_or(u16::MAX);
    match place {
        ArtifactPlace::Worn(p) => wire::ArtifactPlace::Worn {
            position: narrow(p.0),
        },
        ArtifactPlace::Backpack(i) => wire::ArtifactPlace::Backpack { index: narrow(i) },
    }
}

/// The engine's open Altar in `view`.
#[must_use]
pub fn altar(view: &GameObservation) -> Option<&AltarWindow> {
    match &view.decision {
        Some(Decision::Altar { altar }) => Some(altar),
        _ => None,
    }
}

/// A creature's original number by its handle, none for one the client does not know.
pub type Numbers<'a> = &'a dyn Fn(u16) -> Option<u16>;

/// The army of `view`'s own hero `id` by slot, each creature's experience from `each` (by slot),
/// its texts through `texts` and its number through `numbers`.
fn army(
    (texts, numbers): (&Catalogue, Numbers<'_>),
    view: &GameObservation,
    id: u16,
    each: &dyn Fn(u8) -> u32,
) -> [Option<Stack>; SLOT_COUNT] {
    let stacks = crate::creature::own_army(view, id).unwrap_or_default();
    core::array::from_fn(|s| {
        let stack = stacks.iter().find(|a| usize::from(a.slot) == s)?;
        let number = numbers(stack.creature)?;
        let named = Args::new().text("creature", &crate::creature::plural(texts, number));
        Some(Stack {
            creature: stack.creature,
            number,
            count: stack.count,
            each: each(stack.slot),
            select: texts.text(SELECT, &named),
            selected: texts.text(SELECTED, &named),
        })
    })
}

/// What the window shows of the engine's open Altar in `view` ([`Facts`]), its creatures' texts
/// through `texts` and their original numbers through `numbers`; none without an open Altar or
/// its hero's details.
#[must_use]
pub fn of((texts, numbers): (&Catalogue, Numbers<'_>), view: &GameObservation) -> Option<Facts> {
    let window = altar(view)?;
    let details = (view.heroes.iter())
        .find(|h| h.id == window.hero)?
        .details
        .as_ref()?;
    let each = |slot: u8| {
        (window.stacks.iter())
            .find(|s| s.slot == slot)
            .map_or(0, |s| s.each)
    };
    Some(Facts {
        hero: hero(details),
        experience: (window.items.iter())
            .map(|i| (place_of(i.place), i.experience))
            .collect(),
        army: army((texts, numbers), view, window.hero, &each),
        next: window.to_next_level,
        screens: [window.artifacts, window.creatures],
    })
}

/// The window's texts: its labels, hints and right-click texts by item, the names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Texts {
    /// The labels.
    labels: BTreeMap<u16, String>,
    /// The hints of the items whose hint never changes.
    hints: BTreeMap<u16, String>,
    /// The buttons' right-click texts.
    helps: BTreeMap<u16, String>,
    /// The empty worn positions' names (their hints).
    slots: [String; POSITIONS],
    /// The hint of an empty place of the altar, of the cursor's with nothing held, and of an
    /// experience under one.
    place: [String; 2],
    /// Sacrifice's hint on the artifacts' screen and on the creatures'.
    sacrifice: [String; 2],
    /// The Catapult's refusal, the box of the large pictures with no slot selected.
    kept: String,
    selected: String,
    /// An amount's experience, [`VALUE`] for the number.
    experience: String,
}

/// What stands for the number in [`Texts::experience`].
const VALUE: &str = "\u{0}";

/// The texts through `catalogue` for the hero named `name`.
fn texts(catalogue: &Catalogue, name: &str) -> Texts {
    let plain = |key: &str| catalogue.text(key, &Args::new());
    let hero = Args::new().text("hero", name);
    let labels = [
        (NEXT_LABEL, NEXT_LEVEL),
        (TOTAL_LABEL, TOTAL_LABEL_TEXT),
        (ARTIFACTS_LABEL, ARTIFACTS),
        (MOVE_LABEL, MOVE_ARTIFACTS),
        (TITLE_LABEL, TITLE),
        (CREATURES_LABEL, CREATURES),
    ];
    let hint = |key: &str| plain(&format!("map.altar.hint.{key}"));
    let help = |key: &str| plain(&format!("map.altar.help.{key}"));
    let hints = [
        (DONE, "done"),
        (FROM_BACKPACK, "backpack"),
        (ALL, "all"),
        (TO_CREATURES, "to-creatures"),
        (PICKED_TEXT, "army-count"),
        (PICKED, "army"),
        (GIVEN_TEXT, "given-count"),
        (GIVEN, "given"),
        (BAR, "bar"),
        (MAX, "max"),
        (ALL_CREATURES, "all-creatures"),
        (TO_ARTIFACTS, "to-artifacts"),
    ];
    let count = hint("slot-count");
    let counts = [SLOTS, GIVEN_SLOTS]
        .into_iter()
        .flat_map(|base| (0..SLOT_COUNT).map(move |s| nth(base, 3, s)));
    let helps = [
        (DONE, "done"),
        (FROM_BACKPACK, "backpack"),
        (ALL, "all"),
        (TO_CREATURES, "to-creatures"),
        (MAX, "max"),
        (ALL_CREATURES, "all-creatures"),
        (TO_ARTIFACTS, "to-artifacts"),
        (SACRIFICE, "sacrifice"),
        (LEFT, "arrow"),
        (RIGHT, "arrow"),
    ];
    Texts {
        labels: (labels.into_iter().map(|(id, key)| (id, plain(key))))
            .chain([(HERO_LABEL, catalogue.text(HERO_CREATURES, &hero))])
            .collect(),
        hints: (hints.into_iter().map(|(id, key)| (id, hint(key))))
            .chain(counts.map(|id| (id, count.clone())))
            .collect(),
        helps: (helps.into_iter())
            .map(|(id, key)| (id, help(key)))
            .collect(),
        slots: core::array::from_fn(|p| plain(&format!("artifact-slot.{p}"))),
        place: [hint("place"), hint("place-value")],
        sacrifice: [hint("sacrifice-artifacts"), hint("sacrifice-creatures")],
        kept: plain(KEPT),
        selected: plain(SELECTED_BOX),
        experience: catalogue.text(EXPERIENCE, &Args::new().text("experience", VALUE)),
    }
}

/// What the host lays out over the window and gives back with [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A text in a box of style 1 (an OK, centred): the Catapult's, the backpack's refusal.
    Told(String),
    /// A right press's text held (style 4, centred).
    Popup(String),
    /// An artifact's box held (`artifact_box` 0x4D9A00: `crate::hero::artifact_box`).
    Artifact {
        /// Its number.
        artifact: u16,
        /// A Spell Scroll's spell.
        spell: Option<u16>,
    },
    /// A creature type's dialog centred (`creature_type_dialog_create` 0x5F4210), run modally or
    /// `held` by the right button.
    Creature {
        /// The creature (the engine's handle).
        creature: u16,
        /// Held.
        held: bool,
    },
    /// The hero's spell book (`spell_book_dialog` with the kind 2).
    Book,
}

/// What shows over the window while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// A box (its OK).
    Box(message::Open),
    /// What the right button holds.
    Held(MessageBox),
    /// A creature type's dialog run modally.
    Creature(Box<Modal>),
}

/// A level-up over the window (§6.45): its dialog ([`crate::levels::dialog`]), its offers'
/// descriptions (a right press on one holds it: E24 L3, `docs/epics/E24-design-last.md` §9.33)
/// and whether its OK answers the engine's decision (two offers) or tells a level given at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelBox {
    open: message::Open,
    offers: Vec<String>,
    asks: bool,
}

impl LevelBox {
    /// The level-up of `dialog` with an offer of each of `offers`' descriptions, `asks` its
    /// decision open.
    #[must_use]
    pub fn new(dialog: MessageBox, offers: Vec<String>, asks: bool) -> Self {
        Self {
            open: message::Open::new(dialog),
            offers,
            asks,
        }
    }

    /// The dialog.
    #[must_use]
    pub const fn message(&self) -> &MessageBox {
        &self.open.message
    }

    /// A left press at `point`: an offer's choice, else the dialog's.
    fn press(&mut self, point: [i32; 2]) -> Outcome {
        match crate::levels::offer_at(&self.open.message, point) {
            Some(n) => self.choose(n),
            None => self.open.press(point),
        }
    }

    /// The offer `n` chosen, if there is one.
    fn choose(&mut self, n: usize) -> Outcome {
        if crate::levels::choose(&mut self.open.message, n, self.offers.len()) {
            Outcome::Changed
        } else {
            Outcome::Nothing
        }
    }

    /// The description of the offer under a right press at `point` (`level_up_dialog_proc` 0x4F9780);
    /// none while the mouse holds its OK.
    fn described(&self, point: [i32; 2]) -> Option<String> {
        crate::levels::offer_at(&self.open.message, point)
            .filter(|_| !self.open.holds_mouse())
            .and_then(|n| self.offers.get(n).cloned())
    }

    /// The offer its OK takes.
    fn offer(&self) -> SkillOffer {
        match crate::levels::chosen(&self.open.message, self.offers.len()) {
            Some(1) => SkillOffer::Second,
            _ => SkillOffer::First,
        }
    }
}

/// What an input did to the window, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The window changed: draw it again.
    Changed,
    /// Lay this out over the window and give it back ([`Open::give`]).
    Open(Opening),
    /// Lay this description (its text and picture) out as a popup and give it back
    /// ([`Open::describe`]): a right press over the creature's dialog run modally.
    Described(String, Option<message::Picture>),
    /// Sacrifice: the engine's answer the host sends; taken, the window is told
    /// ([`Open::sacrificed`]), then its level-ups ([`Open::level_up`]).
    Sacrifice(GameCommand),
    /// A level-up's OK: with its offer the engine's answer (`Answer::LevelUp`), without one
    /// nothing to send; the last closed, the window is given the Altar again
    /// ([`Open::again`]).
    Level(Option<SkillOffer>),
    /// Done: the engine's `AltarAnswer::Leave`, then these moves of the hero's artifacts (what the
    /// window left elsewhere), in order; the window closed.
    Leave(GameCommand, Vec<GameCommand>),
}

/// The Altar's window open: the window, the hero as it holds it, its army and the amounts, its
/// texts, its buttons' input, the item last entered, what shows over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window as it shows.
    pub window: MessageBox,
    /// The hero (the engine's id).
    pub id: u16,
    facts: Facts,
    stage: Stage,
    /// The artifacts' screen shown, else the creatures'.
    artifacts: bool,
    amounts: [u32; SLOT_COUNT],
    selected: Option<usize>,
    bar: Scrollbar,
    /// The total and the experience lacking as the texts were last written (`altar_update`: a
    /// sacrifice's stay until its level-ups are closed).
    total: u32,
    next: u32,
    texts: Texts,
    input: Input,
    samples: Samples,
    hovered: Option<u16>,
    mouse: [i32; 2],
    /// Whether the last input was a key's: a key's close or answer moves no mouse, so the status
    /// line stays until it moves (E24 M6 T9, recorded: the Hill Fort's `creature-enter`, the
    /// Altar's `creature-described`, the University's `refused-enter`).
    keyed: bool,
    child: Option<Child>,
    levels: VecDeque<LevelBox>,
    /// The artifact the cursor was last set to (`mouse_set_cursor` with 4).
    hand: Option<u32>,
    /// Each artifact's name (its hint) and the backpack's refusal of it (GENRLTXT 154), by number.
    names: BTreeMap<u16, [String; 2]>,
    /// The full backpack's refusal (153).
    full: String,
    /// The items of the screen not shown.
    away: BTreeSet<u16>,
    /// The creature types' dialogs' item last hovered (their own memory, §6.4).
    memory: Memory,
    bugs: Bugs,
}

/// The window of the engine's open Altar in `view` laid out with `layout`, its texts through
/// `texts`, its creatures by their original numbers, the engine's position of each of the
/// original's worn `positions` (`crate::hero::engine_worn`: 19 since SoD, 18 before), in the
/// colours of `player` (the viewing player's), in the profile `bugs`. None without an open Altar.
#[must_use]
pub fn open(
    (texts_of, numbers): (&Catalogue, Numbers<'_>),
    (rules, positions): (&Ruleset, Vec<usize>),
    view: &GameObservation,
    (layout_of, player, bugs): (&AltarLayout, u8, Bugs),
) -> Option<Open> {
    let id = altar(view)?.hero;
    let info = view.heroes.iter().find(|h| h.id == id)?;
    let facts = of((texts_of, numbers), view)?;
    let name = (view.hero_looks.of(info.id, info.hero_type).name)
        .unwrap_or_else(|| texts_of.text(&format!("hero.{}", info.hero_type), &Args::new()));
    let names = (facts.hero.worn.iter().flatten())
        .chain(&facts.hero.backpack)
        .map(|a| {
            let number = a.artifact.raw();
            let name =
                (texts_of.known(&format!("artifact.{number}"), &Args::new())).unwrap_or_default();
            let large = texts_of.text("map.hero.box.large", &Args::new().text("artifact", &name));
            (number, [name, large])
        })
        .collect();
    let artifacts = facts.screens[0];
    let mut open = Open {
        window: layout(layout_of, positions.len(), player),
        id,
        stage: Stage::new(facts.hero.clone(), positions),
        facts,
        artifacts,
        amounts: [0; SLOT_COUNT],
        selected: None,
        bar: Scrollbar::new(layout_of.bar.clone(), bugs),
        total: 0,
        next: 0,
        texts: texts(texts_of, &name),
        input: Input::default(),
        samples: Samples::default(),
        hovered: None,
        mouse: [0, 0],
        keyed: false,
        child: None,
        levels: VecDeque::new(),
        hand: None,
        names,
        full: texts_of.text("map.hero.box.full", &Args::new()),
        away: BTreeSet::new(),
        memory: Memory::new(bugs),
        bugs,
    };
    let labels = core::mem::take(&mut open.texts.labels);
    open.window.shown.texts.extend(labels);
    open.window.shown.texts.insert(STATUS, String::new());
    open.bar.reset(1);
    open.show(rules, artifacts);
    Some(open)
}

impl Open {
    /// Item `id`'s state changed by `f`.
    fn set(&mut self, id: u16, f: impl FnOnce(&mut State)) {
        f(self.window.shown.states.entry(id).or_default());
    }

    /// Item `id` drawn or not (it takes the mouse either way).
    fn draw(&mut self, id: u16, on: bool) {
        self.set(id, |s| s.hidden = !on);
    }

    /// Button `id`, or the bar, enabled or not.
    fn enable(&mut self, id: u16, on: bool) {
        self.set(id, |s| s.disabled = !on);
    }

    /// Item `id` drawn at `frame`, or not drawn.
    fn frame(&mut self, id: u16, frame: Option<u32>) {
        self.draw(id, frame.is_some());
        if let Some(frame) = frame {
            self.window.shown.frames.insert(id, frame);
        }
    }

    /// Text `id` drawn as `text`, or not drawn.
    fn text(&mut self, id: u16, text: Option<String>) {
        self.draw(id, text.is_some());
        if let Some(text) = text {
            self.window.shown.texts.insert(id, text);
        }
    }

    /// Whether the artifacts' screen shows.
    #[must_use]
    pub const fn shows_artifacts(&self) -> bool {
        self.artifacts
    }

    /// The hero's artifacts as the window holds them.
    #[must_use]
    pub const fn stage(&self) -> &Stage {
        &self.stage
    }

    /// The artifacts the hero wears otherwise than in the engine ([`Stage::moved`]), as the spell
    /// book's question takes them (`GameQuery::Book`).
    #[must_use]
    pub fn moved_artifacts(&self) -> Vec<MovedArtifact> {
        let moved = self.stage.moved().into_iter();
        moved
            .map(|(from, to)| MovedArtifact {
                from: wire_place(from),
                to: to.map(|q| u16::try_from(q).unwrap_or(u16::MAX)),
            })
            .collect()
    }

    /// The amounts on the altar by slot.
    #[must_use]
    pub const fn amounts(&self) -> [u32; SLOT_COUNT] {
        self.amounts
    }

    /// The slot selected.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The total shown.
    #[must_use]
    pub const fn total(&self) -> u32 {
        self.total
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// The hero's army as the window shows it.
    #[must_use]
    pub const fn army(&self) -> &[Option<Stack>; SLOT_COUNT] {
        &self.facts.army
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        (self.window.shown.texts.get(&STATUS)).map_or("", String::as_str)
    }

    /// The artifact on the cursor (`mouse_set_cursor` with 4: `artifact.def`'s frame), none while
    /// something shows over the window. In the original the button to the creatures' screen gives
    /// what is held back without setting the cursor, which keeps its picture until an artifact is
    /// next moved; in the client's profile it is the arrow again (MCL-Q239).
    #[must_use]
    pub fn cursor(&self) -> Option<u32> {
        let free = self.child.is_none() && self.levels.is_empty();
        self.hand.filter(|_| free)
    }

    /// The cursor set to what is held, else the arrow.
    fn point(&mut self) {
        self.hand = (self.stage.held())
            .and_then(|t| self.number(t.from))
            .map(u32::from);
    }

    /// The number of the artifact at the engine's `place`.
    fn number(&self, place: ArtifactPlace) -> Option<u16> {
        self.stage.artifact(place).map(|a| a.artifact.raw())
    }

    /// The experience of the artifact at the engine's `place` (0 for one the Altar never takes).
    fn worth(&self, place: ArtifactPlace) -> u32 {
        (self.facts.experience.iter())
            .find(|(at, _)| *at == place)
            .and_then(|(_, e)| *e)
            .unwrap_or(0)
    }

    /// The experience of `amount` creatures of slot `s` (`altar_set_creature_amount` 0x564C00:
    /// the Learning truncated a stack).
    fn given(&self, rules: &Ruleset, s: usize, amount: u32) -> u32 {
        let each = (self.facts.army.get(s))
            .and_then(Option::as_ref)
            .map_or(0, |a| a.each);
        gained_experience(self.stage.hero(), rules, amount.saturating_mul(each))
    }

    /// The most slot `s` gives (`altar_select_creature_slot` 0x5651DF): its count, less one when
    /// every other slot is given whole or empty (the army keeps a creature); 0 for an empty slot.
    fn most(&self, s: usize) -> u32 {
        let count = |k: usize| self.facts.army[k].as_ref().map_or(0, |a| a.count);
        let rest = (0..SLOT_COUNT).all(|k| k == s || self.amounts[k] >= count(k));
        count(s).saturating_sub(u32::from(rest))
    }

    /// The screen of the artifacts or the creatures shown (`altar_show_artifacts` 0x562A20,
    /// `altar_show_creatures` 0x563150): the other's items away, its buttons as they open, the
    /// amounts cleared as the creatures' shows, the texts.
    fn show(&mut self, rules: &Ruleset, artifacts: bool) {
        self.artifacts = artifacts;
        let creatures = CREATURES_BACKGROUND..=TO_ARTIFACTS;
        for id in BACKGROUND..NEXT_LABEL {
            self.set(id, |s| s.hidden = creatures.contains(&id) == artifacts);
        }
        self.away = if artifacts {
            creatures.collect()
        } else {
            (BACKGROUND..=MOVE_LABEL).collect()
        };
        if artifacts {
            self.layable();
            self.enable(TO_CREATURES, self.facts.screens[1]);
            self.arrows();
        } else {
            self.enable(TO_ARTIFACTS, self.facts.screens[0]);
            self.none_given();
        }
        self.update(rules);
    }

    /// The buttons that lay the backpack and everything enabled by what they would lay. In the
    /// original only as the screen shows, and the second by the backpack alone (0x562C26:
    /// `hero_worn_count` asked with 1 counts nothing); in the client's profile after each move,
    /// the second by what is worn too (MCL-Q236).
    fn layable(&mut self) {
        let carries = !self.stage.bag().is_empty();
        let wears = self.bugs == Bugs::Fixed && self.stage.wears();
        self.enable(FROM_BACKPACK, carries);
        self.enable(ALL, carries || wears);
    }

    /// The backpack's arrows enabled with more than the five shown.
    fn arrows(&mut self) {
        let on = self.stage.bag().len() > CARRIED;
        self.enable(LEFT, on);
        self.enable(RIGHT, on);
    }

    /// The creatures' screen with no amount and no slot selected (its opening, a sacrifice).
    fn none_given(&mut self) {
        self.amounts = [0; SLOT_COUNT];
        self.selected = None;
        self.enable(MAX, false);
        self.enable(BAR, false);
        let count: u64 = (self.facts.army.iter().flatten())
            .map(|a| u64::from(a.count))
            .sum();
        self.enable(ALL_CREATURES, count > 1);
    }

    /// The total and the experience lacking written, Sacrifice enabled by the total
    /// (`altar_update` 0x562500), the window as it is.
    fn update(&mut self, rules: &Ruleset) {
        self.next = self.facts.next;
        self.total = if self.artifacts {
            (self.stage.taken()).fold(0, |sum, place| sum.saturating_add(self.worth(place)))
        } else {
            (0..SLOT_COUNT).fold(0, |sum, s| {
                sum.saturating_add(self.given(rules, s, self.amounts[s]))
            })
        };
        self.enable(SACRIFICE, self.total > 0);
        self.refresh(rules);
    }

    /// Every item of the screen shown as the window's facts have it.
    fn refresh(&mut self, rules: &Ruleset) {
        self.text(NEXT, Some(number(self.next)));
        self.text(TOTAL, Some(number(self.total)));
        if self.artifacts {
            if self.bugs == Bugs::Fixed {
                self.layable();
            }
            self.artifacts_shown(rules);
        } else {
            self.creatures_shown(rules);
        }
    }

    /// The hero's positions (`altar_worn_show` 0x562840), its backpack's places, the altar's and
    /// the cursor's (`altar_place_show` 0x562C70).
    fn artifacts_shown(&mut self, rules: &Ruleset) {
        for p in 0..self.stage.positions() {
            let frame = (self.stage.worn(p))
                .and_then(|place| self.number(place))
                .map(u32::from);
            let lit = self.stage.lit(rules, p);
            let (layer, top) = if lit {
                (frame, Some(LIT))
            } else {
                (None, frame)
            };
            self.frame(nth(UNDER, 2, p), layer);
            self.frame(nth(WORN, 2, p), top);
        }
        for i in 0..CARRIED {
            let place = self.stage.bag().get(i).copied();
            let frame = place.and_then(|place| self.number(place)).map(u32::from);
            self.frame(nth(BACKPACK, 1, i), frame);
        }
        let places = (0..PLACES).map(|k| {
            let ids = (nth(PLACE_PICTURES, 2, k), nth(PLACE_TEXTS, 2, k));
            (ids, self.stage.placed(k))
        });
        let shown: Vec<_> = places
            .chain([((HELD, HELD_TEXT), self.stage.held())])
            .collect();
        for ((picture, text), taken) in shown {
            let place = taken.map(|t| t.from);
            let frame = place.and_then(|place| self.number(place)).map(u32::from);
            self.frame(picture, frame);
            self.text(text, place.map(|place| number(self.worth(place))));
        }
    }

    /// Both sides' slots and the slot selected (`altar_slot_show` 0x562DA0).
    fn creatures_shown(&mut self, rules: &Ruleset) {
        for s in 0..SLOT_COUNT {
            let amount = self.amounts[s];
            let given = self.given(rules, s, amount);
            let stack = (self.facts.army[s].as_ref()).map(|a| (a.number, a.count, given));
            let ids = [nth(SLOTS, 3, s), nth(GIVEN_SLOTS, 3, s)];
            self.side(ids, stack, amount > 0);
            let chosen = self.selected == Some(s) && stack.is_some();
            for id in ids {
                self.draw(id + 2, chosen);
            }
        }
        let picked = (self.selected).and_then(|s| {
            self.facts.army[s]
                .as_ref()
                .map(|a| (s, a.number, a.selected.clone()))
        });
        let amount = picked.as_ref().map_or(0, |(s, ..)| self.amounts[*s]);
        let stack = (picked.as_ref()).map(|(s, n, _)| (*n, amount, self.given(rules, *s, amount)));
        self.side([PICKED_TEXT, GIVEN_TEXT], stack, amount > 0);
        self.text(SELECTED_LABEL, picked.map(|(.., label)| label));
    }

    /// A slot's portraits and texts on both sides, its text `ids` (each portrait's one more): the
    /// army's side with its creature's number and count, the altar's with the experience while
    /// some is `given`.
    fn side(&mut self, ids: [u16; 2], stack: Option<(u16, u32, u32)>, given: bool) {
        let frame = stack.map(|(number, ..)| u32::from(number) + 2);
        self.frame(ids[0] + 1, frame);
        self.text(ids[0], stack.map(|(_, count, _)| number(count)));
        let other = stack.filter(|_| given);
        self.frame(ids[1] + 1, frame.filter(|_| other.is_some()));
        let text = |value: u32| self.texts.experience.replace(VALUE, &number(value));
        let text = other.map(|(.., value)| text(value));
        self.text(ids[1], text);
    }

    /// The newest item of the screen shown that takes the mouse at `point` (one not drawn too; the
    /// disabled bar, whose hint shows; a disabled button only when `disabled`): its id.
    fn under(&self, point: [i32; 2], disabled: bool) -> Option<u16> {
        let dialog = &self.window.dialog;
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        (dialog.items.iter().rev())
            .find(|item| {
                let id = item.id();
                !layer(id)
                    && !self.away.contains(&id)
                    && (disabled || id == BAR || !self.window.shown.state(id).disabled)
                    && item.area().is_some_and(|([left, top], [w, h])| {
                        (left..left + w).contains(&x) && (top..top + h).contains(&y)
                    })
            })
            .map(Item::id)
    }

    /// The hint of the artifact at the engine's `place`: its name.
    fn name(&self, place: ArtifactPlace) -> String {
        (self.number(place))
            .and_then(|n| self.names.get(&n))
            .map_or_else(String::new, |[name, _]| name.clone())
    }

    /// The part item `id` is: a worn position, a backpack's place, an altar's place, a slot's
    /// pictures (whether the altar's side) or its text, or another.
    fn part(id: u16) -> Part {
        let part = |base: u16, step: u16| usize::from((id - base) / step);
        match id {
            WORN..BACKPACK => Part::Worn(part(WORN, 2)),
            BACKPACK..LEFT => Part::Backpack(part(BACKPACK, 1)),
            PLACE_TEXTS..HELD_TEXT if (id - PLACE_TEXTS).is_multiple_of(2) => {
                Part::Value(part(PLACE_TEXTS, 2))
            }
            PLACE_TEXTS..HELD_TEXT => Part::Place(part(PLACE_TEXTS, 2)),
            SLOTS..PICKED_TEXT if !(id - SLOTS).is_multiple_of(3) => {
                let k = part(SLOTS, 3);
                Part::Slot(k % SLOT_COUNT, k >= SLOT_COUNT)
            }
            _ => Part::Other,
        }
    }

    /// The hint of item `id` (`dialog_item_set_hints`' first; none: empty).
    fn hint(&self, id: u16) -> String {
        let [empty, value] = &self.texts.place;
        let placed = |taken: Option<stage::Taken>| {
            taken.map_or_else(|| empty.clone(), |t| self.name(t.from))
        };
        let valued =
            |taken: Option<stage::Taken>| taken.map_or_else(String::new, |_| value.clone());
        match Self::part(id) {
            Part::Worn(p) => (self.stage.worn(p))
                .map_or_else(|| self.texts.slots[p].clone(), |place| self.name(place)),
            Part::Backpack(i) => {
                (self.stage.bag().get(i)).map_or_else(String::new, |&place| self.name(place))
            }
            Part::Place(k) => placed(self.stage.placed(k)),
            Part::Value(k) => valued(self.stage.placed(k)),
            Part::Slot(s, _) => {
                (self.facts.army[s].as_ref()).map_or_else(String::new, |a| a.select.clone())
            }
            Part::Other => match id {
                HELD => placed(self.stage.held()),
                HELD_TEXT => valued(self.stage.held()),
                SACRIFICE => self.texts.sacrifice[usize::from(!self.artifacts)].clone(),
                _ => self.texts.hints.get(&id).cloned().unwrap_or_default(),
            },
        }
    }

    /// The mouse at `point` on another item than the last (`altar_dialog_hint` 0x5653F0): its
    /// hint into the status line; nothing off every item or while the mouse holds a button or the
    /// bar. Whether the line was written.
    fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.input.holds_button() || self.bar.held() {
            return false;
        }
        let Some(id) = self
            .under(point, false)
            .filter(|&id| self.hovered != Some(id))
        else {
            return false;
        };
        self.hovered = Some(id);
        let hint = self.hint(id);
        self.window.shown.texts.insert(STATUS, hint);
        true
    }

    /// The window with only the shown screen's buttons (the shared input's hit tests).
    fn buttons(&self) -> Dialog {
        Dialog {
            items: (self.window.dialog.items.iter())
                .filter(|i| matches!(i, Item::Button(_)) && !self.away.contains(&i.id()))
                .cloned()
                .collect(),
            ..self.window.dialog.clone()
        }
    }

    /// The shared input's `did` as the window's answer, its press sample kept.
    fn took(&mut self, did: &Did) -> Answer {
        self.samples.did(did);
        changed(did.changed)
    }

    /// The left button pressed at `point`: what shows over the window takes it; else a picture
    /// acts at once, the bar takes it, a button goes down; its event a move there too after it.
    pub fn press(&mut self, rules: &Ruleset, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        if let Some(answer) = self.over(&|child| child.press(point), &|level| level.press(point)) {
            return answer;
        }
        if self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point, false) else {
            return Answer::Nothing;
        };
        let answer = match (Self::part(id), id) {
            (Part::Worn(p), _) => self.worn_press(rules, p),
            (Part::Backpack(i), _) => self.carried_press(rules, i),
            (Part::Place(k), _) => {
                if self.stage.held().is_none() && self.stage.placed(k).is_none() {
                    Answer::Nothing
                } else {
                    self.stage.exchange(k);
                    self.point();
                    self.refresh(rules);
                    Answer::Changed
                }
            }
            (Part::Slot(s, _), _) if self.selected != Some(s) => {
                self.select(rules, s);
                Answer::Changed
            }
            (Part::Slot(s, given), _) => self.creature(s, given, false),
            (_, PICKED | GIVEN) => {
                (self.selected).map_or(Answer::Nothing, |s| self.creature(s, id == GIVEN, false))
            }
            (_, BAR) if self.window.shown.state(BAR).disabled => Answer::Nothing,
            (_, BAR) => {
                let [x, y] = self.window.dialog.place;
                let value = self.bar.press([point[0] - x, point[1] - y]);
                self.scrolled(rules, value);
                Answer::Changed
            }
            _ => {
                let did = (self.input).press(&self.buttons(), &mut self.window.shown, point);
                self.took(&did)
            }
        };
        self.with_hover(answer, point)
    }

    /// `answer` after its event's move at `point`: a change when the status line was written.
    fn with_hover(&mut self, answer: Answer, point: [i32; 2]) -> Answer {
        match answer {
            Answer::Nothing if self.hover(point) => Answer::Changed,
            Answer::Changed => {
                self.hover(point);
                Answer::Changed
            }
            other => other,
        }
    }

    /// A left press on worn position `p` (`altar_worn_click` 0x5632A0): the Spell Book its book,
    /// one the Altar never takes GENRLTXT 483, another onto the cursor; with one held it goes
    /// there when the position takes it, the position's onto the cursor.
    fn worn_press(&mut self, rules: &Ruleset, p: usize) -> Answer {
        if self.stage.held().is_some() {
            if !self.stage.lit(rules, p) {
                return Answer::Nothing;
            }
            self.stage.wear(p);
        } else {
            let Some(place) = self.stage.worn(p) else {
                return Answer::Nothing;
            };
            if p == BOOK_AT {
                return Answer::Open(Opening::Book);
            }
            let taken = (self.facts.experience.iter()).any(|(at, e)| *at == place && e.is_some());
            if !taken {
                return Answer::Open(Opening::Told(self.texts.kept.clone()));
            }
            self.stage.take_worn(p);
        }
        self.point();
        self.update(rules);
        Answer::Changed
    }

    /// A left press on the backpack's place `i` (`altar_backpack_click` 0x5636C0): its artifact
    /// onto the cursor, or the cursor's into it, or its refusal in an OK box, still held.
    fn carried_press(&mut self, rules: &Ruleset, i: usize) -> Answer {
        if let Some(held) = self.stage.held() {
            if let Err(why) = self.stage.carry(rules, i) {
                let large = || {
                    (self.number(held.from))
                        .and_then(|n| self.names.get(&n))
                        .map_or_else(String::new, |[_, large]| large.clone())
                };
                return Answer::Open(Opening::Told(match why {
                    Refused::Full => self.full.clone(),
                    Refused::Large => large(),
                }));
            }
        } else if i < self.stage.bag().len() {
            self.stage.take_carried(i);
        } else {
            return Answer::Nothing;
        }
        self.point();
        self.arrows();
        self.update(rules);
        Answer::Changed
    }

    /// Slot `s` selected (`altar_select_creature_slot` 0x564FE0): the bar at its amount up to its
    /// most, the most button and the bar enabled while there is one.
    fn select(&mut self, rules: &Ruleset, s: usize) {
        self.selected = Some(s);
        self.ticks(s);
        let on = self.most(s) > 0;
        self.enable(BAR, on);
        self.enable(MAX, on);
        self.refresh(rules);
    }

    /// The bar's ticks and value for slot `s`.
    fn ticks(&mut self, s: usize) {
        let whole = |v: u32| i32::try_from(v).unwrap_or(i32::MAX - 1);
        self.bar.reset(whole(self.most(s)) + 1);
        self.bar.set_value(whole(self.amounts[s]));
    }

    /// The creature type's dialog of slot `s` (0x5652DC): the army's side's while any of its stack
    /// is not on the altar, the altar's side's while any is; `held` by the right button.
    fn creature(&self, s: usize, given: bool, held: bool) -> Answer {
        let Some(stack) = &self.facts.army[s] else {
            return Answer::Nothing;
        };
        let amount = self.amounts[s];
        let count = if given {
            amount
        } else {
            stack.count - amount.min(stack.count)
        };
        if count == 0 {
            return Answer::Nothing;
        }
        Answer::Open(Opening::Creature {
            creature: stack.creature,
            held,
        })
    }

    /// The bar's reported `value`, if any (`altar_slider_moved` 0x565380): the slot selected's
    /// amount.
    fn scrolled(&mut self, rules: &Ruleset, value: Option<i32>) {
        if let (Some(value), Some(s)) = (value, self.selected) {
            self.amounts[s] = u32::try_from(value).unwrap_or(0);
            self.update(rules);
        }
    }

    /// The bar's last tick (its most as it was last reset).
    fn last(&self) -> i32 {
        self.bar.ticks() - 1
    }

    /// The mouse moved to `point`: what shows over the window follows it; else the status line
    /// names the item under it, the bar or the button held follows it. Whether anything changed.
    pub fn moved(&mut self, rules: &Ruleset, point: [i32; 2]) -> bool {
        (self.mouse, self.keyed) = (point, false);
        let over = self.over(&|child| child.moved(point), &|level| {
            level.open.moved(point)
        });
        if let Some(answer) = over {
            let hinted = match &mut self.child {
                Some(Child::Creature(modal)) => modal.hover(&mut self.memory, point),
                _ => false,
            };
            return hinted || answer != Answer::Nothing;
        }
        if self.bar.held() {
            let [x, y] = self.window.dialog.place;
            let value = self.bar.moved([point[0] - x, point[1] - y]);
            self.scrolled(rules, value);
            return true;
        }
        let hovered = self.hover(point);
        let did = (self.input).moved(&self.buttons(), &mut self.window.shown, point);
        self.took(&did) != Answer::Nothing || hovered
    }

    /// The left button released: what shows over the window takes it; else the bar let go or the
    /// button held clicks; its event a move at the mouse too after it.
    pub fn release(&mut self, rules: &Ruleset) -> Answer {
        self.keyed = false;
        if let Some(answer) = self.over(&Child::release, &|level| level.open.release()) {
            return answer;
        }
        if self.bar.held() {
            let value = self.bar.release();
            self.scrolled(rules, value);
            return self.with_hover(Answer::Changed, self.mouse);
        }
        let did = self.input.release(&mut self.window.shown);
        let answer = self.clicked(rules, &did);
        self.with_hover(answer, self.mouse)
    }

    /// The right button pressed at `point` (nothing while another window shows over it or the mouse
    /// holds a button): over a level-up its offer's description there (E24 L3); over a creature type's dialog run modally the description of the item there
    /// (E24 M6 T9, design §6.49); else an artifact's box, a creature type's dialog, GENRLTXT 484 on the
    /// large pictures with no slot selected, a button's help (a disabled one's too), any other
    /// item's hint if it has one (the cursor's place's, a text's while it is drawn, the bar's:
    /// `dialog_right_click` 0x5FF790); with an artifact held none on the places.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        if let Some(Child::Creature(modal)) = &self.child {
            return match modal.describe(point) {
                Some((text, picture)) => Answer::Described(text, picture),
                None => Answer::Nothing,
            };
        }
        if self.child.is_some() {
            return Answer::Nothing;
        }
        if let Some(level) = self.levels.front() {
            return level
                .described(point)
                .map_or(Answer::Nothing, |text| Answer::Open(Opening::Popup(text)));
        }
        if self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point, true) else {
            return Answer::Nothing;
        };
        let free = self.stage.held().is_none();
        let place = match Self::part(id) {
            Part::Worn(p) => self.stage.worn(p),
            Part::Backpack(i) => self.stage.bag().get(i).copied(),
            Part::Place(k) => self.stage.placed(k).map(|t| t.from),
            Part::Slot(s, given) => return self.creature(s, given, true),
            Part::Value(_) | Part::Other => return self.other_right(id),
        };
        (place.filter(|_| free))
            .and_then(|place| self.stage.artifact(place))
            .map_or(Answer::Nothing, |a| {
                Answer::Open(Opening::Artifact {
                    artifact: a.artifact.raw(),
                    spell: a.spell.map(SpellId::raw),
                })
            })
    }

    /// The right press on item `id` that is no place and no slot.
    fn other_right(&self, id: u16) -> Answer {
        let text = match id {
            PICKED | GIVEN => match self.selected {
                Some(s) => return self.creature(s, id == GIVEN, true),
                None => Some(self.texts.selected.clone()),
            },
            // A text not drawn takes no right press (its hint it gives the mouse all the same).
            _ if self.window.shown.state(id).hidden
                && matches!(self.window.dialog.item(id), Some(Item::Label(_))) =>
            {
                None
            }
            _ => (self.texts.helps.get(&id).cloned())
                .or_else(|| Some(self.hint(id)).filter(|hint| !hint.is_empty())),
        };
        text.map_or(Answer::Nothing, |t| Answer::Open(Opening::Popup(t)))
    }

    /// The description `popup` laid out by the host for [`Answer::Described`], held over the
    /// creature's dialog until an input ends it ([`Modal::held_input`]).
    pub fn describe(&mut self, popup: MessageBox) -> Answer {
        if let Some(Child::Creature(modal)) = &mut self.child {
            modal.hold(popup);
        }
        Answer::Changed
    }

    /// The right button released: what it held closes, or the description over a creature type's
    /// dialog (so does a left press or release under it, the click dropped: `popup_run_held`
    /// 0x602A40, design §6.52); else a button the mouse holds clicks, what shows over the window's
    /// too (design §6.63).
    /// No key's button is held under it: a right press while one is holds nothing.
    pub fn right_release(&mut self, rules: &Ruleset) -> Answer {
        let over = self.over(&Child::right_release, &|level| {
            if level.open.holds_mouse() {
                level.open.release()
            } else {
                Outcome::Nothing
            }
        });
        if let Some(answer) = over {
            return answer;
        }
        let did = self.input.right_release(&mut self.window.shown);
        self.clicked(rules, &did)
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// Done's, in the client's profile Escape too (MCL-Q237); over the window what shows there
    /// takes Enter and Escape, a level-up's 1 and 2 its offers.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        self.keyed = true;
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        let offer = |level: &mut LevelBox| match scan.code {
            FIRST | SECOND => level.choose(usize::from(scan.code - FIRST)),
            _ => key.map_or(Outcome::Nothing, |_| level.open.key(Key::Ok, by)),
        };
        if let Some(answer) = self.over(&|child| child.key(key, by), &offer) {
            return answer;
        }
        let done = key == Some(Key::Ok) || (key == Some(Key::Cancel) && self.bugs == Bugs::Fixed);
        if !done || self.input.held().is_some() || self.bar.held() {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.window.shown, DONE, by);
        self.took(&did)
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, rules: &Ruleset, by: &str) -> Answer {
        self.keyed = true;
        if let Some(answer) = self.over(&|child| child.key_up(by), &|level| level.open.key_up(by)) {
            return answer;
        }
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(rules, &did)
    }

    /// The click `did` made, if any (the buttons' callbacks at the release over them).
    fn clicked(&mut self, rules: &Ruleset, did: &Did) -> Answer {
        let Some(id) = did.clicked else {
            return changed(did.changed);
        };
        match id {
            LEFT | RIGHT => {
                self.stage.turn(id == RIGHT);
                self.refresh(rules);
            }
            FROM_BACKPACK | ALL => {
                if id == ALL {
                    self.stage.lay_all();
                } else {
                    self.stage.lay_carried();
                }
                self.arrows();
                self.update(rules);
            }
            TO_CREATURES => {
                self.give_back(rules);
                if self.bugs == Bugs::Fixed {
                    self.point();
                }
                self.show(rules, false);
            }
            TO_ARTIFACTS => self.show(rules, true),
            MAX => {
                self.bar.set_value(self.last());
                self.scrolled(rules, Some(self.last()));
            }
            ALL_CREATURES => self.all_creatures(rules),
            SACRIFICE => return self.sacrifice(),
            _ => return self.done(rules),
        }
        Answer::Changed
    }

    /// Every stack whole but one creature (`altar_all_creatures` 0x564CF0: from the last slot to
    /// the first, one less where every other is whole or empty), the bar at its last tick. In the
    /// original the slot selected keeps the bar's most as it was reset at its selection, so that
    /// its most button could then give the whole army; in the client's profile the bar is reset to
    /// the slot's own most and amount (MCL-Q235).
    fn all_creatures(&mut self, rules: &Ruleset) {
        for s in (0..SLOT_COUNT).rev() {
            self.amounts[s] = self.most(s);
        }
        self.bar.set_value(self.last());
        if let Some(s) = self.selected.filter(|_| self.bugs == Bugs::Fixed) {
            self.ticks(s);
        }
        self.update(rules);
    }

    /// Sacrifice's command (`altar_sacrifice` 0x5646A0): the artifacts taken by their places in the
    /// engine, or the amounts.
    fn sacrifice(&self) -> Answer {
        let answer = if self.artifacts {
            let (mut worn, mut backpack) = (0_u32, 0_u64);
            for place in self.stage.taken() {
                match place {
                    ArtifactPlace::Worn(p) => worn |= 1_u32.checked_shl(bit(p.0)).unwrap_or(0),
                    ArtifactPlace::Backpack(i) => {
                        backpack |= 1_u64.checked_shl(bit(i)).unwrap_or(0);
                    }
                }
            }
            AltarAnswer::Artifacts { worn, backpack }
        } else {
            AltarAnswer::Creatures {
                amounts: self.amounts,
            }
        };
        Answer::Sacrifice(command(answer))
    }

    /// Everything taken given back ([`Stage::give_back`]); in the client's profile what the cursor
    /// holds first, to the place it was picked up from ([`Stage::put_back`]).
    fn give_back(&mut self, rules: &Ruleset) {
        if self.bugs == Bugs::Fixed {
            self.stage.put_back();
        }
        self.stage.give_back(rules);
    }

    /// Done (`altar_done` 0x564A80): everything taken given back, the Altar left, then the moves
    /// of what the window put elsewhere.
    fn done(&mut self, rules: &Ruleset) -> Answer {
        self.give_back(rules);
        let hero = self.id;
        let at = |place: ArtifactPlace| ArtifactAt {
            hero,
            place: wire_place(place),
        };
        let moves = (self.stage.moves(rules).into_iter())
            .map(|(from, to)| GameCommand::Manage {
                manage: Manage::Artifact {
                    from: at(from),
                    to: at(to),
                },
            })
            .collect();
        Answer::Leave(command(AltarAnswer::Leave {}), moves)
    }

    /// The engine took the sacrifice (`altar_sacrifice`, before `hero_gain_experience`): what was
    /// on the altar and the cursor gone, the army as `view` has it, the total and the experience
    /// lacking still as they were written.
    pub fn sacrificed(
        &mut self,
        (texts, numbers): (&Catalogue, Numbers<'_>),
        rules: &Ruleset,
        view: &GameObservation,
    ) {
        let details = (view.heroes.iter()).find(|h| h.id == self.id);
        let held = self.stage.held().is_some();
        if let Some(details) = details.and_then(|h| h.details.as_ref()) {
            self.stage.sacrificed(hero(details));
        }
        if held {
            self.point();
        }
        let each: Vec<u32> = (self.facts.army.iter())
            .map(|a| a.as_ref().map_or(0, |a| a.each))
            .collect();
        let each = |slot: u8| each.get(usize::from(slot)).copied().unwrap_or(0);
        self.facts.army = army((texts, numbers), view, self.id, &each);
        if !self.artifacts {
            self.bar.reset(1);
            self.none_given();
        }
        self.refresh(rules);
    }

    /// A level-up `level` over the window, after those before it.
    pub fn level_up(&mut self, level: LevelBox) {
        self.levels.push_back(level);
    }

    /// The level-up shown, if any.
    #[must_use]
    pub fn level(&self) -> Option<&LevelBox> {
        self.levels.front()
    }

    /// The engine's Altar in `view` again (after a sacrifice and its level-ups): its facts, the
    /// total and the experience lacking written. False with the Altar closed: the window closes.
    pub fn again(
        &mut self,
        (texts, numbers): (&Catalogue, Numbers<'_>),
        rules: &Ruleset,
        view: &GameObservation,
    ) -> bool {
        let Some(facts) = of((texts, numbers), view) else {
            return false;
        };
        self.stage.renewed(facts.hero.clone());
        self.facts = facts;
        self.update(rules);
        self.hovered = None;
        self.hover_again();
        true
    }

    /// The spell book over the window ([`Opening::Book`], its host's) closed with the mouse at
    /// `point`, by a key (`keyed`) or by the mouse: the item under it looked at again as after any
    /// close.
    pub fn back(&mut self, point: [i32; 2], keyed: bool) {
        (self.mouse, self.keyed) = (point, keyed);
        self.hovered = None;
        self.hover_again();
    }

    /// The status line written for the item under the mouse after a close or an answer the mouse
    /// gave ([`Self::keyed`]: none after a key's).
    fn hover_again(&mut self) {
        if !self.keyed {
            self.hover(self.mouse);
        }
    }

    /// What shows over the window, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// The creature type's dialog run modally over the window, whose creature its host steps (its
    /// procedure's idle tick, `dialog_creature_step` 0x4EB060: a held one stands) and whose cursor
    /// it shows.
    pub fn modal_mut(&mut self) -> Option<&mut Modal> {
        match &mut self.child {
            Some(Child::Creature(modal)) => Some(modal),
            _ => None,
        }
    }

    /// The picture of its creature: its DEF, group and frame.
    pub fn creature_mut(&mut self) -> Option<&mut Def> {
        let items = &mut self.modal_mut()?.open.message.dialog.items;
        items.iter_mut().find_map(|item| match item {
            Item::Def(def) if def.id == CREATURE => Some(def),
            _ => None,
        })
    }

    /// `child`, laid out by the host for the [`Answer::Open`] it was asked, over the window until
    /// it closes; none (it did not lay out): nothing shows.
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        if self.bugs == Bugs::Fixed {
            self.memory = Memory::new(self.bugs);
        }
        self.child = child;
        changed(self.child.is_some())
    }

    /// The input given to what shows over the window (`child`'s, or the level-up's), its outcome
    /// as the window's answer: closed it goes, the item last entered forgotten (a level-up's OK
    /// answered; what the right button held just goes); none with nothing over the window.
    fn over(
        &mut self,
        child: &dyn Fn(&mut Child) -> Outcome,
        level: &dyn Fn(&mut LevelBox) -> Outcome,
    ) -> Option<Answer> {
        let outcome = match (&mut self.child, self.levels.front_mut()) {
            (Some(open), _) => child(open),
            (None, Some(open)) => level(open),
            (None, None) => return None,
        };
        Some(match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) if matches!(self.child, Some(Child::Held(_))) => {
                self.child = None;
                Answer::Changed
            }
            Outcome::Closed(_) => {
                self.hovered = None;
                if self.child.take().is_some() {
                    self.hover_again();
                    Answer::Changed
                } else {
                    let closed = self.levels.pop_front();
                    Answer::Level(closed.filter(|l| l.asks).map(|l| l.offer()))
                }
            }
        })
    }

    /// The press samples its buttons started since they were last taken (`h3_ui::press`): the
    /// window's own, then what shows over it, taken.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.samples.take();
        match &mut self.child {
            Some(Child::Box(open)) => sounds.extend(open.sounds()),
            Some(Child::Creature(modal)) => sounds.extend(modal.sounds()),
            Some(Child::Held(_)) | None => {}
        }
        if let Some(level) = self.levels.front_mut() {
            sounds.extend(level.open.sounds());
        }
        sounds
    }

    /// The boxes over the window.
    fn overs(&self) -> impl Iterator<Item = &MessageBox> {
        let child: Vec<&MessageBox> = match &self.child {
            Some(Child::Box(open)) => alloc::vec![&open.message],
            Some(Child::Held(message)) => alloc::vec![message],
            Some(Child::Creature(modal)) => modal.boxes().collect(),
            None => Vec::new(),
        };
        self.levels
            .front()
            .map(LevelBox::message)
            .into_iter()
            .chain(child)
    }

    /// The draw list (in `players`' colours, a level-up's chosen offer's frame in the game
    /// palette's): the window's, the bar (darkened while disabled), then what shows over it.
    #[must_use]
    pub fn draws(&self, players: &str, palette: &str) -> Vec<Draw> {
        let dialog = &self.window.dialog;
        let mut draws = dialog.draws(&self.window.shown, players);
        if !self.artifacts {
            draws.extend(self.bar.draws(dialog.place));
            if self.window.shown.state(BAR).disabled {
                let look = self.bar.look();
                draws.push(Draw::Darken {
                    rect: [
                        dialog.place[0] + look.at[0],
                        dialog.place[1] + look.at[1],
                        look.size[0],
                        look.size[1],
                    ],
                });
            }
        }
        for over in self.overs() {
            draws.extend(over.dialog.draws(&over.shown, players));
            draws.extend(crate::levels::frame_draws(over, palette));
        }
        draws
    }

    /// The boxes shown: the window's, then what shows over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let rect = |message: &MessageBox| {
            let [x, y] = message.dialog.place;
            let [w, h] = message.dialog.shadow.unwrap_or_default();
            [x, y, w, h]
        };
        ([&self.window].into_iter().chain(self.overs()))
            .map(rect)
            .collect()
    }
}

/// The scan codes of a level-up's offers (the keys 1 and 2, `level_up_dialog_proc` 0x4F9780).
const FIRST: u8 = 2;
/// See [`FIRST`].
const SECOND: u8 = 3;

/// What an item of the window is ([`Open::part`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// A worn position.
    Worn(usize),
    /// A backpack's place shown.
    Backpack(usize),
    /// An altar's place.
    Place(usize),
    /// The experience under one.
    Value(usize),
    /// An army slot's pictures, on the altar's side or the army's.
    Slot(usize, bool),
    /// Another.
    Other,
}

/// What the right button holds ended by a left press or release, the click dropped
/// (`popup_run_held` 0x602A40, design §6.52).
const ENDED: Outcome = Outcome::Closed(0);

impl Child {
    /// The left button pressed at `point`.
    fn press(&mut self, point: [i32; 2]) -> Outcome {
        match self {
            Self::Box(open) => open.press(point),
            Self::Creature(modal) => modal.press(point),
            Self::Held(_) => ENDED,
        }
    }

    /// The mouse moved to `point`.
    fn moved(&mut self, point: [i32; 2]) -> Outcome {
        match self {
            Self::Box(open) => open.moved(point),
            Self::Creature(modal) => modal.moved(point),
            Self::Held(_) => Outcome::Nothing,
        }
    }

    /// The left button released.
    fn release(&mut self) -> Outcome {
        match self {
            Self::Box(open) => open.release(),
            Self::Creature(modal) => modal.release(),
            Self::Held(_) => ENDED,
        }
    }

    /// The right button released: what it holds ends; the button the mouse holds clicks.
    fn right_release(&mut self) -> Outcome {
        match self {
            Self::Box(open) if open.holds_mouse() => open.release(),
            Self::Box(_) => Outcome::Nothing,
            Self::Creature(modal) => modal.right_release(),
            Self::Held(_) => ENDED,
        }
    }

    /// The key `key` (Enter's or Escape's) down.
    fn key(&mut self, key: Option<Key>, by: &str) -> Outcome {
        match (self, key) {
            (Self::Box(open), Some(key)) => open.key(key, by),
            (Self::Creature(modal), Some(_)) => modal.key(by),
            _ => Outcome::Nothing,
        }
    }

    /// A key up.
    fn key_up(&mut self, by: &str) -> Outcome {
        match self {
            Self::Box(open) => open.key_up(by),
            Self::Creature(modal) => modal.key_up(by),
            Self::Held(_) => Outcome::Nothing,
        }
    }
}

/// The engine's answer `answer` of the Altar's decision.
const fn command(answer: AltarAnswer) -> GameCommand {
    GameCommand::Answer {
        answer: WireAnswer::Altar { answer },
    }
}

/// A place's bit.
fn bit(place: usize) -> u32 {
    u32::try_from(place).unwrap_or(u32::MAX)
}

/// Changed or nothing.
const fn changed(changed: bool) -> Answer {
    if changed {
        Answer::Changed
    } else {
        Answer::Nothing
    }
}
