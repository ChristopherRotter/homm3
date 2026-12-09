//! The meeting's exchange screen on the adventure map (E24 M6 T4b1,
//! `docs/epics/E24-design-m6.md` §6.16): the window `swap_manager_open` 0x5AE750 builds
//! (`swap_screen_create` 0x5AAA80: the whole screen, 800 × 600, no shadow) and fills (the open
//! itself, `swap_selection_reset` 0x5AE5B0, `swap_screen_refresh` 0x5B0EF0 with
//! `swap_worn_refresh` 0x5AEF00, and `swap_backpack_refresh` 0x5AF150) as a meeting of two of the
//! viewer's heroes opens (GAM-DEC-003), the visitor on the left. [`of`] is what it shows of the two
//! heroes in the engine's view ([`Meeting`]: each hero as its hero screen shows it,
//! [`crate::hero::of`]), [`layout`] its items in the executable's order with what the open gives
//! them, [`Open`] its status line ([`hint`]).
//!
//! The original's rules:
//! - **The window**: its background (`trade2.pcx`, before SoD `trade.pcx`) in the viewing
//!   player's colours; with the visited hero not the viewer's (an ally's, GAM-TEM-003) the right
//!   arrow `trarrowr.pcx` over the middle (`swap_screen_create`'s branch for a local game).
//! - **Each side** (the visitor left, the visited right): the large portrait; "%s, Level %d %s"
//!   with the name, the level and the class (GENRLTXT 139); the four primary skills' totals by
//!   `%d` (99 above 99, else itself above 0, else 0 for Attack and Defense and 1 for Power and
//!   Knowledge), their four pictures shared in the middle (`pskil32.def` frames 0 to 3); the
//!   specialty (`un32.def`, the hero type's frame); the experience by `%d`, from 10 000 on in
//!   thousands by "%dk"; the spell points by `%d`; morale and luck (`imrl30.def`, `ilck30.def`)
//!   frame 3 plus the hero's own held to −3..3; the secondary skills in the hero's order
//!   (`secsk32.def`'s frame 3 × the skill + the level + 2, the places past them hidden); the army
//!   (`cprsmall.def`, frame the creature + 2, its count by `%d` in `tiny.fnt`; an empty slot's
//!   picture and count hidden); the worn artifacts at the hero screen's places moved by
//!   (−270, 158), the right side's 432 further (an empty position hidden unless a worn
//!   combination locks its slot: the slot's locks fill its highest-numbered empty positions,
//!   frame 145; the layer under each hidden); the backpack's first five; its arrows enabled only
//!   for more than five; Split disabled; the Quest Log's button. The OK button closes it (Enter).
//! - **The status line** (`TStatBar.pcx`) empty at the opening; at a mouse move over another item
//!   than the last ([`Open::moved`]: `swap_manager_proc` 0x5AFDF0 with `swap_screen_hover`
//!   0x5B08B0) that item's text, the item the one that takes the mouse: the last whose area holds
//!   it, a hidden or disabled one too. The hover formats its text into the executable's message
//!   buffer and writes the buffer into the line; over a secondary skill's place past the hero's
//!   skills it formats nothing, so the line takes the buffer as it stands: the last text the
//!   hover wrote, or at the opening the refresh's last number (the visited hero's last stack's
//!   count, [`Open::new`]).
//!
//! *Not built:* the network game's trade (its arrows and button 302) and the chat (the text 301
//! and the edit 300 over the status line: an empty edit draws what the line's picture draws).
//! *Provisional* (the agent's): the two heroes the viewer's (an ally's hero's facts: T4b3).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{Decision, GameObservation};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, Outcome, Style};
use h3_ui::stats::Memory;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};
use serde::Deserialize;

use crate::creature::{self, HERO_SCREEN, Sources};
use crate::hero::{
    self, Child, HeroLayout, Kit, PLACES, POSITIONS, Portraits, SKILL_PLACES, Screen, Told,
};

/// The catalogue's keys the screen shows beside the hero screen's ([`hero::KEYS`]) and the status
/// window's thousands (`map.status.thousands`).
pub const KEYS: [&str; 3] = [TITLE, HINT_ARMY, BOX_TRADED];

/// "%s, Level %d %s" (GENRLTXT 139): the name, the level and the class.
const TITLE: &str = "map.meeting.title";
/// "View %s Info" (HEROSCRN 1) with an army slot's creature's plural.
const HINT_ARMY: &str = "map.meeting.hint.army";
/// "This item can't be traded." (GENRLTXT 22): the Spell Book's right press (T4b2a, design §6.17).
const BOX_TRADED: &str = "map.meeting.box.traded";
/// `%d` (0x660A1C).
const NUMBER: &str = "map.hero.number";
/// "%dk" (0x660CB0).
const THOUSANDS: &str = "map.status.thousands";
const HINT_QUESTS: &str = "map.hero.hint.quests";
const HINT_PRIMARY: &str = "map.hero.hint.primary";
const HINT_MORALE: &str = "map.hero.hint.morale";
const HINT_LUCK: &str = "map.hero.hint.luck";
const HINT_EXPERIENCE: &str = "map.hero.hint.experience";
const HINT_EMPTY: &str = "map.hero.hint.empty";
const HINT_SPELLS: &str = "map.hero.hint.spells";
const HINT_ARTIFACT: &str = "map.hero.hint.artifact";
const HINT_SKILL: &str = "map.hero.hint.skill";
const HINT_MANA: &str = "map.hero.hint.mana";
const HINT_SPLIT: &str = "map.hero.hint.split";
const HINT_SPECIALTY: &str = "map.hero.hint.specialty";
const HINT_PORTRAIT: &str = "map.hero.hint.portrait";
/// "creatures" (GENRLTXT 44), Split's text's argument.
const CREATURES: &str = "map.hero.creatures";

/// The window's place (`dialog_base_create` 0x5FE9F0 with (0, 0)).
pub const PLACE: [i32; 2] = [0, 0];
/// Its size (800 × 600, the whole screen; flags 1: no shadow).
pub const SIZE: [i32; 2] = [800, 600];

/// The background (id 0; the ally's arrow has the id too).
pub const BACKGROUND: u16 = 0;
/// The visitor's portrait (1; the visited's 2).
pub const PORTRAIT: u16 = 1;
/// The visitor's primary skills' numbers (3 to 6; the visited's 8 to 11).
pub const PRIMARY: u16 = 3;
/// The visitor's army slots (13 to 19; the visited's 20 to 26).
pub const ARMY: u16 = 13;
/// The visitor's worn positions (27 to 45; the visited's 46 to 64).
pub const WORN: u16 = 27;
/// The visitor's army counts (65 to 71; the visited's 72 to 78).
pub const COUNTS: u16 = 65;
/// The visitor's experience (81; the visited's 82).
pub const EXPERIENCE: u16 = 81;
/// The visitor's spell points (83; the visited's 84).
pub const MANA: u16 = 83;
/// The visitor's Quest Log button (85; the visited's 86).
pub const QUESTS: u16 = 85;
/// The visitor's name, level and class (87; the visited's 88).
pub const NAME: u16 = 87;
/// The visitor's backpack places (89 to 93; the visited's 94 to 98).
pub const BACKPACK: u16 = 89;
/// The visitor's backpack's left arrow (99; the visited's 100).
pub const LEFT: u16 = 99;
/// The visitor's backpack's right arrow (101; the visited's 102).
pub const RIGHT: u16 = 101;
/// The visitor's Split (103; the visited's 104).
pub const SPLIT: u16 = 103;
/// The visitor's specialty (105; the visited's 106).
pub const SPECIALTY: u16 = 105;
/// The visitor's morale (107; the visited's 108).
pub const MORALE: u16 = 107;
/// The visitor's luck (109; the visited's 110).
pub const LUCK: u16 = 109;
/// The visitor's experience's picture (111; the visited's 112).
pub const EXPERIENCE_ICON: u16 = 111;
/// The visitor's spell points' picture (113; the visited's 114).
pub const MANA_ICON: u16 = 113;
/// The primary skills' pictures in the middle (115 to 118).
pub const PRIMARY_ICONS: u16 = 115;
/// The status line's picture.
pub const STATUS_BACK: u16 = 122;
/// The status line.
pub const STATUS: u16 = 123;
/// The visitor's layers under the worn positions (150 to 168; the visited's 169 to 187).
pub const UNDER: u16 = 150;
/// The visitor's secondary skills (200 to 207; the visited's 208 to 215).
pub const SKILLS: u16 = 200;
/// OK (Enter).
pub const OK: u16 = 0x7800;

/// The army's slots.
const SLOTS: usize = 7;
/// The Spell Book's number (`swap_worn_click` 0x5AF5DB: never traded).
const BOOK: u32 = 0;
/// Where the screen's worn positions lie from the hero screen's (`swap_screen_create`: each the
/// hero screen's corner moved by this).
const WORN_FROM_HERO: [i32; 2] = [-270, 158];
/// How far right the visited hero's worn positions, layers and backpack lie (432).
const RIGHT_WORN: i32 = 432;

/// The screen's assets and fonts (the layout's `[meeting]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeetingLayout {
    /// The background in SoD (`trade2.pcx`, 800 × 600).
    pub picture: String,
    /// The background before SoD (`trade.pcx`).
    pub picture_before: String,
    /// The arrow over the middle at a meeting with an ally's hero (`trarrowr.pcx`, 67 × 271).
    pub arrow: String,
    /// The texts' font (`smalfont.fnt`).
    pub font: String,
    /// The army's counts' font (`tiny.fnt`).
    pub count_font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The primary skills', the experience's and the spell points' pictures (`pskil32.def`).
    pub skills: String,
    /// The four primary skills' frames in it (0 to 3).
    pub primary_frames: [u32; 4],
    /// The experience's frame (4).
    pub experience_frame: u32,
    /// The spell points' frame (5).
    pub mana_frame: u32,
    /// The specialties' pictures (`un32.def`, a frame per hero type).
    pub specialty: String,
    /// Morale's pictures (`imrl30.def`).
    pub morale: String,
    /// Luck's pictures (`ilck30.def`).
    pub luck: String,
    /// The army's pictures (`cprsmall.def`).
    pub slots: String,
    /// What a creature's number adds to give its frame in [`Self::slots`] (2).
    pub creature_frame: u32,
    /// The secondary skills' pictures (`secsk32.def`: the frame as `secskill.def`'s).
    pub secondary: String,
    /// The artifacts' pictures (`artifact.def`).
    pub artifacts: String,
    /// Quest Log (`hsbtns4.def`).
    pub quests: String,
    /// Split (`tsbtns.def`).
    pub split: String,
    /// The backpack's left arrow (`hsbtns3.def`).
    pub left: String,
    /// Its right arrow (`hsbtns5.def`).
    pub right: String,
    /// The status line's picture (`TStatBar.pcx`).
    pub status: String,
    /// OK (`iOkay.def`).
    pub ok: String,
}

/// What the screen shows of a meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    /// The visitor (left), then the visited hero (right), each as its hero screen shows it.
    pub heroes: [Screen; 2],
    /// The visited hero is not the viewer's (an ally's): the right arrow shows.
    pub ally: bool,
}

/// What the screen shows of the meeting the viewer of `view` is in (its decision's two heroes):
/// each hero as its hero screen does ([`hero::of`] with `layout` and `portraits`). None without a
/// meeting, or for a hero [`hero::of`] does not show.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout, portraits): (&HeroLayout, Portraits<'_>),
) -> Option<Meeting> {
    let Some(Decision::Meeting { heroes }) = view.decision else {
        return None;
    };
    let screen = |hero: u16| hero::of(sources, view, hero, (layout, portraits, false));
    let heroes = [screen(heroes[0])?, screen(heroes[1])?];
    let ally = heroes[1].owner != heroes[0].owner;
    Some(Meeting { heroes, ally })
}

/// The id of `first` on `side` (0 the visitor, 1 the visited) for groups of `size`.
const fn on(first: u16, side: usize, size: u16) -> u16 {
    if side == 0 { first } else { first + size }
}

/// A side's experience as shown: `%d`, from 10 000 on "%dk" with the thousands truncated
/// (0x5AE8C2).
fn experience(texts: &Catalogue, value: u32) -> String {
    if value < 10_000 {
        texts.text(NUMBER, &Args::new().number("number", i64::from(value)))
    } else {
        texts.text(
            THOUSANDS,
            &Args::new().number("thousands", i64::from(value / 1000)),
        )
    }
}

/// A text's font, colour and alignment.
type TextStyle<'a> = (&'a str, u32, u32);

/// The screen laid out as the executable builds it (`swap_screen_create` 0x5AAA80) and the open
/// fills it, its background in the colours of `player` (the viewing player's); `sod` the map's:
/// before SoD the other background and no fifth misc position (ids 45, 64, 168, 187).
#[must_use]
pub fn layout(
    layout: &MeetingLayout,
    meeting: &Meeting,
    (player, sod): (u8, bool),
    texts: &Catalogue,
) -> MessageBox {
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour, align): TextStyle<'_>| {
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
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let n = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let text = (layout.font.as_str(), 1, 1);
    let positions = if sod { POSITIONS } else { POSITIONS - 1 };
    let mut items = Vec::new();
    let background = if sod {
        &layout.picture
    } else {
        &layout.picture_before
    };
    items.push(picture(BACKGROUND, background, [0, 0], SIZE));
    if meeting.ally {
        items.push(picture(BACKGROUND, &layout.arrow, [366, 250], [67, 271]));
    }
    for (k, &frame) in layout.primary_frames.iter().enumerate() {
        items.push(def(
            PRIMARY_ICONS + i(k),
            &layout.skills,
            [384, 17 + 36 * n(k)],
            [32, 32],
            frame,
        ));
    }
    // Each side's head: its specialty, experience, spell points, morale and luck, the primary
    // skills' numbers, the name, the experience's and the spell points' numbers, then its Quest
    // Log, Split and the backpack's arrows (the visited's: x + 491, 490, 94 and y − 1, 511, 490,
    // 730 and 431).
    for side in 0..2 {
        let [dx, skill_dx, skill_dy, name_dx, button_dx, arrow_dx] = if side == 0 {
            [0, 0, 0, 0, 0, 0]
        } else {
            [490, 94, -1, 511, 730, 431]
        };
        items.push(def(
            on(SPECIALTY, side, 1),
            &layout.specialty,
            [67 + dx + i32::from(side == 1), 45],
            [32, 32],
            0,
        ));
        items.push(def(
            on(EXPERIENCE_ICON, side, 1),
            &layout.skills,
            [103 + dx, 45],
            [32, 32],
            layout.experience_frame,
        ));
        items.push(def(
            on(MANA_ICON, side, 1),
            &layout.skills,
            [139 + dx, 45],
            [32, 32],
            layout.mana_frame,
        ));
        items.push(def(
            on(MORALE, side, 1),
            &layout.morale,
            [176 + dx, 45],
            [30, 20],
            0,
        ));
        items.push(def(
            on(LUCK, side, 1),
            &layout.luck,
            [212 + dx, 45],
            [30, 20],
            0,
        ));
        for k in 0..4 {
            items.push(label(
                on(PRIMARY, side, 5) + i(k),
                [330 + skill_dx, 27 + skill_dy + 36 * n(k)],
                [46, 20],
                text,
            ));
        }
        // The visitor's name right-aligned, the visited's left-aligned.
        let align = if side == 0 { 2 } else { 0 };
        items.push(label(
            on(NAME, side, 1),
            [44 + name_dx, 17],
            [200, 20],
            (&layout.font, 1, align),
        ));
        items.push(label(
            on(EXPERIENCE, side, 1),
            [103 + dx, 63],
            [32, 20],
            text,
        ));
        items.push(label(on(MANA, side, 1), [139 + dx, 63], [32, 20], text));
        items.push(button(
            on(QUESTS, side, 1),
            &layout.quests,
            [10 + button_dx, 44],
            [52, 36],
        ));
        items.push(button(
            on(SPLIT, side, 1),
            &layout.split,
            [10 + button_dx, 132],
            [48, 30],
        ));
        items.push(button(
            on(LEFT, side, 1),
            &layout.left,
            [46 + arrow_dx, 515],
            [22, 46],
        ));
        items.push(button(
            on(RIGHT, side, 1),
            &layout.right,
            [299 + arrow_dx, 515],
            [22, 46],
        ));
    }
    items.push(picture(PORTRAIT, "", [257, 13], [58, 64]));
    items.push(picture(PORTRAIT + 1, "", [485, 13], [58, 64]));
    // The armies: the visited's slots and counts 418 right.
    for side in 0..2 {
        let dx = if side == 0 { 0 } else { 418 };
        for s in 0..SLOTS {
            items.push(def(
                on(ARMY, side, 7) + i(s),
                &layout.slots,
                [69 + dx + 36 * n(s), 131],
                [32, 32],
                0,
            ));
        }
        for s in 0..SLOTS {
            items.push(label(
                on(COUNTS, side, 7) + i(s),
                [70 + dx + 36 * n(s), 153],
                [29, 20],
                (&layout.count_font, 1, 2),
            ));
        }
    }
    let worn_at = |side: usize, p: usize| {
        let [x, y] = hero::POSITION_AT[p];
        let dx = if side == 0 { 0 } else { RIGHT_WORN };
        [x + WORN_FROM_HERO[0] + dx, y + WORN_FROM_HERO[1]]
    };
    for (first, size) in [(UNDER, 19), (WORN, 19)] {
        for side in 0..2 {
            for p in 0..positions {
                items.push(def(
                    on(first, side, size) + i(p),
                    &layout.artifacts,
                    worn_at(side, p),
                    [44, 44],
                    0,
                ));
            }
        }
    }
    for side in 0..2 {
        let dx = if side == 0 { 0 } else { RIGHT_WORN };
        for k in 0..PLACES {
            items.push(def(
                on(BACKPACK, side, 5) + i(k),
                &layout.artifacts,
                [68 + dx + 46 * n(k), 515],
                [44, 44],
                0,
            ));
        }
    }
    for side in 0..2 {
        let dx = if side == 0 { 0 } else { 454 };
        for k in 0..SKILL_PLACES {
            items.push(def(
                on(SKILLS, side, 8) + i(k),
                &layout.secondary,
                [30 + dx + 36 * n(k), 87],
                [32, 32],
                0,
            ));
        }
    }
    items.push(picture(STATUS_BACK, &layout.status, [4, 578], [724, 18]));
    items.push(label(STATUS, [4, 578], [724, 18], text));
    items.push(button(OK, &layout.ok, [732, 567], [64, 30]));
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: None,
            items,
        },
        shown: shown(layout, meeting, (player, positions), texts),
    }
}

/// What the open gives the items of `meeting` (`swap_manager_open` 0x5AE750,
/// `swap_selection_reset` 0x5AE5B0, `swap_screen_refresh` 0x5B0EF0, `swap_worn_refresh`
/// 0x5AEF00, `swap_backpack_refresh` 0x5AF150) on a screen of `positions` worn positions.
fn shown(
    layout: &MeetingLayout,
    meeting: &Meeting,
    (player, positions): (u8, usize),
    texts: &Catalogue,
) -> Shown {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let number = |n: i64| texts.text(NUMBER, &Args::new().number("number", n));
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    for (side, screen) in meeting.heroes.iter().enumerate() {
        shown
            .pictures
            .insert(on(PORTRAIT, side, 1), screen.portrait.clone());
        shown.texts.insert(
            on(NAME, side, 1),
            texts.text(
                TITLE,
                &Args::new()
                    .text("hero", &screen.name)
                    .number("level", i64::from(screen.level_number))
                    .text("class", &screen.class),
            ),
        );
        shown.texts.insert(
            on(EXPERIENCE, side, 1),
            experience(texts, screen.experience),
        );
        shown
            .texts
            .insert(on(MANA, side, 1), number(i64::from(screen.mana[0])));
        shown
            .frames
            .insert(on(SPECIALTY, side, 1), screen.specialty);
        for k in 0..SKILL_PLACES {
            let id = on(SKILLS, side, 8) + i(k);
            match screen.skills.get(k) {
                Some(skill) => {
                    shown.frames.insert(id, skill.frame);
                }
                None => {
                    shown.states.insert(id, hidden);
                }
            }
        }
        shown.states.entry(on(SPLIT, side, 1)).or_default().disabled = true;
        let shift = |value: i8| u32::try_from(i32::from(value) + 3).unwrap_or(0);
        shown
            .frames
            .insert(on(MORALE, side, 1), shift(screen.morale));
        shown.frames.insert(on(LUCK, side, 1), shift(screen.luck));
        for k in 0..PLACES {
            let id = on(BACKPACK, side, 5) + i(k);
            match screen.backpack.get(k) {
                Some(&artifact) => {
                    shown.frames.insert(id, artifact);
                }
                None => {
                    shown.states.insert(id, hidden);
                }
            }
        }
        for arrow in [on(LEFT, side, 1), on(RIGHT, side, 1)] {
            shown.states.entry(arrow).or_default().disabled = !screen.more;
        }
        for (k, &value) in screen.primary.iter().enumerate() {
            shown
                .texts
                .insert(on(PRIMARY, side, 5) + i(k), number(i64::from(value)));
        }
        for (s, stack) in screen.army.iter().enumerate() {
            let (picture, count) = (on(ARMY, side, 7) + i(s), on(COUNTS, side, 7) + i(s));
            match *stack {
                Some((creature, count_of)) => {
                    shown
                        .frames
                        .insert(picture, u32::from(creature) + layout.creature_frame);
                    shown.texts.insert(count, number(i64::from(count_of)));
                }
                None => {
                    shown.states.insert(picture, hidden);
                    shown.states.insert(count, hidden);
                }
            }
        }
        for (p, frame) in screen.worn.iter().enumerate().take(positions) {
            shown.states.insert(on(UNDER, side, 19) + i(p), hidden);
            let id = on(WORN, side, 19) + i(p);
            match *frame {
                Some(frame) => {
                    shown.frames.insert(id, frame);
                }
                None => {
                    shown.states.insert(id, hidden);
                }
            }
        }
    }
    shown.texts.insert(STATUS, String::new());
    shown
}

/// Morale's or luck's context by the sign of its shown value.
const fn sign(value: i8) -> &'static str {
    match value {
        1.. => "good",
        0 => "neutral",
        _ => "bad",
    }
}

/// The side and the index of item `id` in a group of two sides of `size` from `first`, if it is
/// one.
fn sided(id: u16, first: u16, size: u16) -> Option<(usize, usize)> {
    let at = id.checked_sub(first)?;
    (at < 2 * size).then(|| (usize::from(at / size), usize::from(at % size)))
}

/// The status line's text over item `id` of `meeting` (`swap_screen_hover` 0x5B08B0; design
/// §6.16), `buffer` the executable's message buffer as it stands (the hover's last text): a
/// portrait's name and class (GENRLTXT 16); a primary skill's number or picture "View %s Info"
/// with its name; an army slot's "View %s Info" with its creature's plural, an empty one
/// nothing; a worn position's or a backpack place's artifact (an empty or locked one "Empty", the
/// Spell Book "View Spells", else "View %s Info"); the Quest Log's; a Split's "Split creatures";
/// the specialty's, the experience's and the spell points' pictures' (their numbers nothing);
/// morale's and luck's by the sign of the value shown; a secondary skill's "View %s %s Info" with
/// its level and name, a place past the hero's skills the buffer; any other item nothing.
#[must_use]
pub fn hint(meeting: &Meeting, id: u16, buffer: &str, texts: &Catalogue) -> String {
    let plain = |key: &str| texts.text(key, &Args::new());
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let primary = |k: usize| {
        texts.text(
            HINT_PRIMARY,
            &Args::new().text("skill", &named(format!("primary-skill.{k}"))),
        )
    };
    let artifact = |artifact: Option<u32>| match artifact {
        None => plain(HINT_EMPTY),
        Some(0) => plain(HINT_SPELLS),
        Some(n) => texts.text(
            HINT_ARTIFACT,
            &Args::new().text("artifact", &named(format!("artifact.{n}"))),
        ),
    };
    let hero = |side: usize| &meeting.heroes[side];
    if let Some((side, _)) = sided(id, PORTRAIT, 1) {
        let screen = hero(side);
        return texts.text(
            HINT_PORTRAIT,
            &Args::new()
                .text("hero", &screen.name)
                .text("class", &screen.class),
        );
    }
    if let Some((_, k)) = sided(id, PRIMARY, 5).filter(|&(_, k)| k < 4) {
        return primary(k);
    }
    if let Some((side, s)) = sided(id, ARMY, 7) {
        return match hero(side).army.get(s).copied().flatten() {
            Some(_) => {
                let plural = hero(side).plurals.get(s).cloned().flatten();
                texts.text(
                    HINT_ARMY,
                    &Args::new().text("creature", &plural.unwrap_or_default()),
                )
            }
            None => String::new(),
        };
    }
    if let Some((side, p)) = sided(id, WORN, 19) {
        return artifact(hero(side).artifacts.get(p).copied().flatten());
    }
    if let Some((side, k)) = sided(id, BACKPACK, 5) {
        return artifact(hero(side).backpack.get(k).copied());
    }
    if let Some((side, k)) = sided(id, SKILLS, 8) {
        return hero(side).skills.get(k).map_or_else(
            || String::from(buffer),
            |skill| {
                texts.text(
                    HINT_SKILL,
                    &Args::new()
                        .text("level", &skill.level)
                        .text("skill", &skill.name),
                )
            },
        );
    }
    let side = |first: u16| sided(id, first, 1).map(|(side, _)| side);
    if side(QUESTS).is_some() {
        return plain(HINT_QUESTS);
    }
    if side(SPLIT).is_some() {
        return texts.text(HINT_SPLIT, &Args::new().text("creature", &plain(CREATURES)));
    }
    if side(SPECIALTY).is_some() {
        return plain(HINT_SPECIALTY);
    }
    if let Some(side) = side(MORALE) {
        return texts.text(HINT_MORALE, &Args::new().context(sign(hero(side).morale)));
    }
    if let Some(side) = side(LUCK) {
        return texts.text(HINT_LUCK, &Args::new().context(sign(hero(side).luck)));
    }
    if side(EXPERIENCE_ICON).is_some() {
        return plain(HINT_EXPERIENCE);
    }
    if side(MANA_ICON).is_some() {
        return plain(HINT_MANA);
    }
    match id.checked_sub(PRIMARY_ICONS) {
        Some(k @ 0..4) => primary(usize::from(k)),
        _ => String::new(),
    }
}

/// What a press on the screen shows over it ([`pressed`], design §6.17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// A box ([`hero::Told`]): the left button's OK box, the right button's held, a question a
    /// yes/no box by either.
    Told(Told),
    /// The creature dialog of the stack at this side's slot, held while the right button is at
    /// the hero screen's place (`creature_dialog` 0x4C6C50 from 0x5AF2F0: no town, no Dismiss).
    Creature(usize, u8),
    /// This side's hero's screen (`hero_screen_show` 0x4E1800 from 0x5B00DB, its Dismiss off).
    Hero(usize),
}

/// What a press of the right button (`right`) or the left on item `id` of `meeting` shows over it
/// (`swap_manager_proc` 0x5AFDF0's 0x200/12 and 14 by the item, design §6.17), none for an item
/// without one; with an artifact held (T4b2c's) the original shows none of these:
/// - either button: a primary skill's number its box (`hero_primary_skill_box` 0x4D9990: the
///   description with its picture captioned by the side's value, at [`hero::BOX_TOP`]), the
///   pictures in the middle the **visited hero's** (0x5B05BC); the specialty's, the experience's
///   and the spell points' pictures, morale's, luck's and a secondary skill's boxes as the hero
///   screen's ([`hero::specialty_box`] and the others; a skill place past the hero's skills
///   none); a portrait of the viewer's hero that hero's screen ([`Pressed::Hero`]: the visitor's,
///   the visited's but an ally's);
/// - the right button alone: a stack's or its count's creature dialog held ([`Pressed::Creature`];
///   the left's selection is T4b2b's); a worn artifact's box (`swap_worn_click` 0x5AF590): the
///   Spell Book's "can't be traded" (GENRLTXT 22) at [`hero::BOX_TOP`], else the hero screen's
///   ([`hero::worn_box`]: a question in SoD, else the description); a carried artifact of the
///   viewer's hero its description (`swap_backpack_click` 0x5AF990: [`hero::artifact_box`]); Split
///   its text (HeroScrn 32, disabled too). The Quest Log, the arrows, OK, the names, the
///   experience's and the spell points' numbers show none.
#[must_use]
pub fn pressed(meeting: &Meeting, id: u16, right: bool, texts: &Catalogue) -> Option<Pressed> {
    let hero = |side: usize| &meeting.heroes[side];
    let own = |side: usize| side == 0 || !meeting.ally;
    let told = |told: Told| Some(Pressed::Told(told));
    if let Some((side, _)) = sided(id, PORTRAIT, 1) {
        return own(side).then_some(Pressed::Hero(side));
    }
    if let Some((side, k)) = sided(id, PRIMARY, 5) {
        return (k < 4).then(|| Pressed::Told(hero::primary_box(hero(side), k, texts)));
    }
    if let Some((side, s)) = sided(id, ARMY, 7).or_else(|| sided(id, COUNTS, 7)) {
        let stack = hero(side).army.get(s).copied().flatten();
        let slot = u8::try_from(s).unwrap_or(u8::MAX);
        return (right && stack.is_some()).then_some(Pressed::Creature(side, slot));
    }
    if let Some((side, p)) = sided(id, WORN, 19).filter(|_| right) {
        let screen = hero(side);
        return match screen.artifacts.get(p).copied().flatten()? {
            BOOK => told(Told {
                top: Some(hero::BOX_TOP),
                ..Told::plain(texts.text(BOX_TRADED, &Args::new()))
            }),
            _ => hero::worn_box(screen, p, texts).map(Pressed::Told),
        };
    }
    if let Some((side, k)) = sided(id, BACKPACK, 5).filter(|&(side, _)| right && own(side)) {
        let screen = hero(side);
        let artifact = *screen.backpack.get(k)?;
        let spell = screen.backpack_scrolls.get(k).copied().flatten();
        return told(hero::artifact_box(texts, artifact, spell));
    }
    if let Some((side, k)) = sided(id, SKILLS, 8) {
        return hero::skill_box(hero(side), k, texts).map(Pressed::Told);
    }
    let side = |first: u16| sided(id, first, 1).map(|(side, _)| side);
    if side(SPLIT).is_some() {
        return right.then(|| Pressed::Told(hero::button_box("split", texts)));
    }
    if let Some(side) = side(SPECIALTY) {
        return told(hero::specialty_box(hero(side), texts));
    }
    if let Some(side) = side(MORALE) {
        return told(hero::morale_box(hero(side), texts));
    }
    if let Some(side) = side(LUCK) {
        return told(hero::luck_box(hero(side), texts));
    }
    if let Some(side) = side(EXPERIENCE_ICON) {
        return told(hero::experience_box(hero(side), texts));
    }
    if let Some(side) = side(MANA_ICON) {
        return told(hero::mana_box(hero(side), texts));
    }
    match id.checked_sub(PRIMARY_ICONS) {
        Some(k @ 0..4) => told(hero::primary_box(hero(1), usize::from(k), texts)),
        _ => None,
    }
}

/// Whether the box a press on item `id` shows leaves its text in the executable's message buffer
/// (design §6.17): the specialty's, the experience's, the spell points' and a secondary skill's
/// are formatted or copied there (0x5B03AC, 0x5B02EE, 0x5B036B, 0x5B006E), luck's too
/// (`hero_luck_box` 0x4F357F); the others' are not (morale's, a primary skill's, an artifact's
/// and a button's: their texts' own strings). It stays there after a right press alone: the left
/// button's runs `swap_screen_refresh` after its case, whose numbers overwrite it. *Not built:*
/// the held creature dialog's lines write it too (`creature_dialog_attack_line` 0x5F5340 and the
/// others), their last not read: the buffer is kept across it.
fn leaves_buffer(id: u16) -> bool {
    let side = |first: u16| sided(id, first, 1).is_some();
    side(SPECIALTY)
        || side(EXPERIENCE_ICON)
        || side(MANA_ICON)
        || side(LUCK)
        || sided(id, SKILLS, 8).is_some()
}

/// What the host opens over the screen (a press's), laid out ([`child`]) and given back with
/// [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A box of this style: a left press's OK box, a right press's held one (`Style::Popup`), a
    /// question (`Style::OkCancel`, modal by either button).
    Told(Told, Style),
    /// The creature dialog of the stack at this side's slot, held at [`HERO_SCREEN`].
    Creature(usize, u8),
}

/// What an input did to the screen, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The screen changed: draw it again.
    Changed,
    /// Open this over the screen: the host lays it out ([`child`]) and gives it back
    /// ([`Open::give`]).
    Open(Opening),
    /// This side's hero's screen: the host shows it over the screen (its Dismiss off) and gives
    /// it every input until it closes, then the screen back ([`Open::returned`]).
    Hero(usize),
}

/// The child of `opening` over `open` laid out from `view` with `kit` (the hero screen's): a box
/// (modal, or held for a right press's popup), the creature dialog held at [`HERO_SCREEN`]; none
/// when it does not lay out.
#[must_use]
pub fn child(
    open: &mut Open,
    kit: &Kit<'_>,
    view: &GameObservation,
    opening: Opening,
) -> Option<Child> {
    match opening {
        Opening::Told(told, style) => {
            let laid = (kit.told)(&told, style)?;
            Some(if style == Style::Popup {
                Child::Held(laid)
            } else {
                Child::Told(message::Open::new(laid))
            })
        }
        Opening::Creature(side, slot) => {
            let hero = open.meeting.heroes.get(side)?.hero;
            let dialog = creature::open(
                kit.sources,
                view,
                ((hero, slot).into(), false, (false, None)),
                (kit.stats, HERO_SCREEN, kit.player, kit.sizes),
                kit.question.clone(),
                &mut open.memory,
            )?;
            Some(Child::Held(dialog.modal.open.message))
        }
    }
}

/// The items the return from a hero's screen leaves as they were (design §6.17: after the
/// portrait's `hero_screen_show` the window is drawn again and `swap_selection_reset` gives
/// morale and luck again; the left button's press then runs `swap_screen_refresh` 0x5B0EF0, the
/// primary skills, the armies and the worn positions; nothing gives the backpacks and their
/// arrows again, `swap_backpack_refresh` 0x5AF150 not called: MCL-Q207).
fn kept(id: u16, right: bool) -> bool {
    let backpack = (BACKPACK..SPLIT).contains(&id);
    let refreshed = sided(id, PRIMARY, 5).is_some()
        || sided(id, ARMY, 7).is_some()
        || sided(id, COUNTS, 7).is_some()
        || sided(id, WORN, 19).is_some()
        || sided(id, UNDER, 19).is_some();
    backpack || (right && refreshed)
}

/// The message buffer at the opening: the refresh's last number (`swap_screen_refresh`'s last
/// `%d`, the visited hero's last stack's count; its fourth primary skill without one).
fn opening_buffer(meeting: &Meeting, texts: &Catalogue) -> String {
    let visited = &meeting.heroes[1];
    let last = visited
        .army
        .iter()
        .rev()
        .find_map(|stack| stack.map(|(_, count)| i64::from(count)))
        .unwrap_or_else(|| i64::from(visited.primary[3]));
    texts.text(NUMBER, &Args::new().number("number", last))
}

/// The meeting's screen open: its window, what it shows, the item at the last mouse move (the
/// window manager's +0x3C), the executable's message buffer (the hover's last text, or a box's),
/// what shows over it and the creature dialogs' memory.
#[derive(Debug, Clone)]
pub struct Open {
    /// The laid-out screen ([`layout`]) and its buttons' input.
    pub window: message::Open,
    /// What it shows ([`of`]).
    pub meeting: Meeting,
    last: Option<Option<u16>>,
    buffer: String,
    child: Option<Child>,
    memory: Memory,
}

impl Open {
    /// The screen `window` showing `meeting`, no mouse move yet, the message buffer the refresh's
    /// last number ([`opening_buffer`]), nothing over it; the creature dialogs it opens
    /// remembering in `memory`.
    #[must_use]
    pub fn new(window: MessageBox, meeting: Meeting, memory: Memory, texts: &Catalogue) -> Self {
        let buffer = opening_buffer(&meeting, texts);
        Self {
            window: message::Open::new(window),
            meeting,
            last: None,
            buffer,
            child: None,
            memory,
        }
    }

    /// The item under the mouse at `point` (on the screen): the last whose area holds it, a
    /// hidden or disabled one too (the window manager's naming, as the hero screen's).
    #[must_use]
    pub fn item_at(&self, point: [i32; 2]) -> Option<u16> {
        self.window.message.dialog.item_at(point).map(Item::id)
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

    /// The mouse moved to `point`: over a box shown over the screen its own (a held one none);
    /// else over another item than at the last move, the status line takes that item's text
    /// ([`hint`]; the buffer takes it too, items 122 and 123 drawn again). Whether anything
    /// changed.
    pub fn moved(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        match &mut self.child {
            Some(Child::Told(open)) => return open.moved(point) != Outcome::Nothing,
            Some(_) => return false,
            None => {}
        }
        let now = self.item_at(point);
        if self.last == Some(now) {
            return false;
        }
        self.last = Some(now);
        // No item (off the screen, which the window covers whole): as an item of no case.
        let text = now.map_or_else(String::new, |id| {
            hint(&self.meeting, id, &self.buffer, texts)
        });
        self.buffer.clone_from(&text);
        self.window.message.shown.texts.insert(STATUS, text);
        true
    }

    /// A button pressed at `point`, the right (`right`) or the left: a modal box over the screen
    /// takes the left; an enabled button takes the left itself (its click: T4b2b's and T4b2c's; a
    /// disabled one passes it on, recorded: `buffer-split`); else the
    /// press's box, dialog or hero screen ([`pressed`]). The buffer then: the right button's box's
    /// text where the original formats it there ([`leaves_buffer`]); after the left button's case
    /// the refresh's last number (`swap_screen_refresh` 0x5B0EF0 from 0x5B060C, a hero screen's
    /// at its return: [`Self::returned`]). Unlike the hero screen's, the press leaves the last
    /// move's item (the window manager's +0x3C) as it was: the procedure writes it at a move
    /// alone.
    pub fn press(&mut self, point: [i32; 2], right: bool, texts: &Catalogue) -> Answer {
        if let Some(child) = &mut self.child {
            let Child::Told(open) = child else {
                return Answer::Nothing;
            };
            if right {
                return Answer::Nothing;
            }
            let outcome = open.press(point);
            return self.outcome(outcome);
        }
        let Some(id) = self.item_at(point) else {
            return Answer::Nothing;
        };
        let message = &self.window.message;
        let enabled = |button: u16| !message.shown.state(button).disabled;
        if !right && message.dialog.button_at(point).is_some_and(enabled) {
            return Answer::Nothing;
        }
        let answer = match pressed(&self.meeting, id, right, texts) {
            Some(Pressed::Told(told)) => {
                if right && leaves_buffer(id) {
                    self.buffer.clone_from(&told.text);
                }
                let style = match (told.asks, right) {
                    (true, _) => Style::OkCancel,
                    (false, true) => Style::Popup,
                    (false, false) => Style::Ok,
                };
                Answer::Open(Opening::Told(told, style))
            }
            Some(Pressed::Creature(side, slot)) => Answer::Open(Opening::Creature(side, slot)),
            Some(Pressed::Hero(side)) => return Answer::Hero(side),
            None => Answer::Nothing,
        };
        if !right {
            self.buffer = opening_buffer(&self.meeting, texts);
        }
        answer
    }

    /// A box's `outcome`: its close ends the press (a question's yes too: the assembly and the
    /// disassembly are T4b2c's).
    fn outcome(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => {
                self.child = None;
                Answer::Changed
            }
        }
    }

    /// The left button released: a modal box's button it held clicks.
    pub fn release(&mut self) -> Answer {
        let Some(Child::Told(open)) = &mut self.child else {
            return Answer::Nothing;
        };
        let outcome = open.release();
        self.outcome(outcome)
    }

    /// The right button released: the box or dialog it held closes.
    pub fn right_release(&mut self) -> Answer {
        if matches!(self.child, Some(Child::Held(_))) {
            self.child = None;
            return Answer::Changed;
        }
        Answer::Nothing
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// the OK's (a question's yes) and Escape the Cancel's of a modal box over the screen.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        let key = match scan.code {
            RETURN => Key::Ok,
            ESCAPE => Key::Cancel,
            _ => return Answer::Nothing,
        };
        let Some(Child::Told(open)) = &mut self.child else {
            return Answer::Nothing;
        };
        let outcome = open.key(key, by);
        self.outcome(outcome)
    }

    /// A key up (`by`): the box's button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let Some(Child::Told(open)) = &mut self.child else {
            return Answer::Nothing;
        };
        let outcome = open.key_up(by);
        self.outcome(outcome)
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the screen
    /// until it closes; none (it did not lay out) ends the press at once.
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        self.child = child;
        Answer::Changed
    }

    /// Back from a hero's screen ([`Answer::Hero`]) opened by the `right` button or the left:
    /// `window` laid out again from the engine's view and `meeting` what it shows now, but for
    /// the items the original leaves as they were ([`kept`]: the backpacks always, MCL-Q207; with
    /// the right button the primary skills, the armies and the worn positions too); the status
    /// line kept; the item the hero screen's last mouse move named its `hovered` (the window
    /// manager's +0x3C, none when it had none: kept); with the left button the message buffer the
    /// refresh's last number ([`opening_buffer`]). *Not built:* the buffer the hero screen leaves
    /// after the right button's (its refresh's and hover's formats, not read): kept.
    pub fn returned(
        &mut self,
        window: MessageBox,
        meeting: Meeting,
        (hovered, right): (Option<Option<u16>>, bool),
        texts: &Catalogue,
    ) {
        let old = core::mem::take(&mut self.window.message.shown);
        let status = old.texts.get(&STATUS).cloned().unwrap_or_default();
        self.window = message::Open::new(window);
        let shown = &mut self.window.message.shown;
        for id in self.window.message.dialog.items.iter().map(Item::id) {
            if !kept(id, right) {
                continue;
            }
            let mut take = |id: u16| {
                for (from, to) in [
                    (&old.texts, &mut shown.texts),
                    (&old.defs, &mut shown.defs),
                    (&old.pictures, &mut shown.pictures),
                ] {
                    to.remove(&id);
                    if let Some(value) = from.get(&id) {
                        to.insert(id, value.clone());
                    }
                }
                shown.frames.remove(&id);
                if let Some(&frame) = old.frames.get(&id) {
                    shown.frames.insert(id, frame);
                }
                shown.states.remove(&id);
                if let Some(&state) = old.states.get(&id) {
                    shown.states.insert(id, state);
                }
            };
            take(id);
        }
        shown.texts.insert(STATUS, status);
        if !right {
            self.buffer = opening_buffer(&meeting, texts);
        }
        self.meeting = meeting;
        if let Some(hovered) = hovered {
            self.last = Some(hovered);
        }
    }

    /// The screen's draws and what shows over it (in the players' colours of the palette
    /// `players`).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        let over = match &self.child {
            Some(Child::Told(open)) => Some(&open.message),
            Some(Child::Held(held)) => Some(held),
            _ => None,
        };
        if let Some(over) = over {
            draws.extend(over.dialog.draws(&over.shown, players));
        }
        draws
    }

    /// The boxes shown (`[x, y, width, height]`), the screen's first, then a box or dialog over
    /// it: what a recording compares.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.message.dialog.place;
        let [w, h] = SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        let over = match &self.child {
            Some(Child::Told(open)) => Some(&open.message),
            Some(Child::Held(held)) => Some(held),
            _ => None,
        };
        if let Some(over) = over {
            let [x, y] = over.dialog.place;
            let [w, h] = over.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }
}
